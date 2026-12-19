"""Exercise the process boundary with a local worker and no application."""
import importlib.util
import os
from pathlib import Path
import tempfile
import threading
import time
import unittest


RUNNER = Path(__file__).resolve().parents[2] / "crates/frida/helper/request_runner.py"


class RequestRunnerTest(unittest.TestCase):
    def test_unrelated_pipe_closes_while_worker_is_still_running(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            worker = root / "worker.py"
            worker.write_text(
                "from pathlib import Path\n"
                "import time\n"
                "root = Path(__file__).parent\n"
                "(root / 'ready').touch()\n"
                "for _ in range(500):\n"
                "    if (root / 'stop').exists(): break\n"
                "    time.sleep(.02)\n",
                encoding="utf-8",
            )
            # Run the supervisor in this process so that only its child
            # could retain the extra writer after Popen completes.
            spec = importlib.util.spec_from_file_location("request_runner", RUNNER)
            runner = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(runner)
            reader, writer = os.pipe()
            os.set_inheritable(writer, True)
            eof = threading.Event()

            def read_pipe():
                if os.read(reader, 1) == b"":
                    eof.set()

            thread = threading.Thread(target=read_pipe, daemon=True)
            thread.start()
            status = []
            supervisor = threading.Thread(
                target=lambda: status.append(runner.main(str(worker), str(root / "request.json")))
            )
            supervisor.start()
            try:
                for _ in range(200):
                    if (root / "ready").exists():
                        break
                    time.sleep(.02)
                self.assertTrue((root / "ready").exists())
                os.close(writer)
                writer = None
                self.assertTrue(eof.wait(2), "worker retained the caller's pipe")
                self.assertTrue(supervisor.is_alive())
                self.assertFalse((root / ".worker-exited").exists())
            finally:
                (root / "stop").touch()
                if writer is not None:
                    os.close(writer)
                supervisor.join(12)
                thread.join(2)
                os.close(reader)
            self.assertEqual(status, [0])
            self.assertTrue((root / ".worker-exited").is_file())
