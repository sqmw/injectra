"""Contract tests for crates/frida/helper/v8_attach.py using DI stubs (no Windows host required)."""
import pathlib
import sys
import unittest
from unittest import mock

FRIDA_HELPER_DIR = pathlib.Path(__file__).resolve().parents[2] / "crates" / "frida" / "helper"
if str(FRIDA_HELPER_DIR) not in sys.path:
    sys.path.insert(0, str(FRIDA_HELPER_DIR))

import v8_attach  # noqa: E402


class FakeV8Exports:
    def __init__(self, script, *, start_error=None, messages=None, stop_info=None):
        self._script = script
        self._start_error = start_error
        self._messages = messages or []
        self._stop_info = stop_info or {"attempted": 1}
        self.stop_called = False

    def start(self, _module):
        if self._start_error:
            raise RuntimeError(self._start_error)
        return {"hooked": True}

    def execute(self, _id, _source):
        for msg in self._messages:
            self._script.emit(msg)

    def stop(self):
        self.stop_called = True
        return self._stop_info


class FakeV8Script:
    def __init__(self, *, start_error=None, messages=None, stop_info=None):
        self._handlers = []
        self.exports_sync = FakeV8Exports(
            self,
            start_error=start_error,
            messages=messages,
            stop_info=stop_info,
        )
        self.loaded = False

    def on(self, event, callback):
        if event == "message":
            self._handlers.append(callback)

    def emit(self, msg):
        for cb in self._handlers:
            cb(msg, None)

    def load(self):
        self.loaded = True


class FakeV8Session:
    def __init__(self, script):
        self._script = script
        self.detached = False
        self.runtime = None

    def create_script(self, _source, runtime=None):
        self.runtime = runtime
        return self._script

    def detach(self):
        self.detached = True


class FakeFrida:
    def __init__(self, session):
        self.session = session

    def attach(self, _pid):
        return self.session


class V8AttachContractTests(unittest.TestCase):
    def _req(self, **overrides):
        payload = {"pid": 99, "exe": "C:\\App\\Host.exe", "source": "1+1"}
        payload.update(overrides)
        return {"schema": 1, "operation": "attach-v8", "payload": payload}

    def test_rejects_non_win32_and_malformed_requests(self):
        with mock.patch.object(sys, "platform", "darwin"):
            res = v8_attach.run_request(self._req())
        self.assertFalse(res["ok"])
        self.assertEqual(res["error"]["kind"], "unsupported")
        self.assertEqual(res["error"]["certainty"], "NotExecuted")

        with mock.patch.object(sys, "platform", "win32"):
            bad = v8_attach.run_request({"schema": 1, "operation": "other", "payload": {}})
            self.assertEqual(bad["error"]["kind"], "protocol")
            bad_pid = v8_attach.run_request(self._req(pid=0))
            self.assertEqual(bad_pid["error"]["kind"], "invalid_input")

    def test_rejects_exe_or_generation_mismatch_before_attach(self):
        called = []

        class GuardFrida:
            def attach(self, pid):
                called.append(pid)
                raise AssertionError("must not attach on identity mismatch")

        with mock.patch.object(sys, "platform", "win32"):
            res = v8_attach.run_request(
                self._req(exe="C:\\App\\Host.exe"),
                frida_mod=GuardFrida(),
                identity_fn=lambda _pid: {"exe": "c:\\other\\wrong.exe", "started": 10},
                agent_source="//stub",
            )
            self.assertEqual(res["error"]["kind"], "target_not_found")
            self.assertEqual(res["error"]["certainty"], "NotExecuted")
            self.assertEqual(called, [])

            res2 = v8_attach.run_request(
                self._req(started=10),
                frida_mod=GuardFrida(),
                identity_fn=lambda _pid: {"exe": "c:\\app\\host.exe", "started": 20},
                agent_source="//stub",
            )
            self.assertEqual(res2["error"]["kind"], "target_not_found")
            self.assertEqual(res2["error"]["certainty"], "NotExecuted")

    def test_dispatches_successfully_and_maps_timeout_and_errors(self):
        identity_ok = lambda _pid: {"exe": "c:\\app\\host.exe", "started": 55}
        with mock.patch.object(sys, "platform", "win32"):
            sess_ok = FakeV8Session(
                FakeV8Script(messages=[{"type": "send", "payload": {"event": "v8-run", "returned": True}}])
            )
            res = v8_attach.run_request(
                self._req(),
                frida_mod=FakeFrida(sess_ok),
                identity_fn=identity_ok,
                agent_source="//stub",
                poll_iterations=2,
                poll_sleep=0,
            )
            self.assertTrue(res["ok"])
            self.assertEqual(res["value"]["certainty"], "Executed")
            self.assertEqual(sess_ok.runtime, "qjs")
            self.assertTrue(sess_ok.detached)
            self.assertTrue(sess_ok._script.exports_sync.stop_called)

            sess_zero = FakeV8Session(FakeV8Script(messages=[], stop_info={"attempted": 0}))
            res_timeout = v8_attach.run_request(
                self._req(),
                frida_mod=FakeFrida(sess_zero),
                identity_fn=identity_ok,
                agent_source="//stub",
                poll_iterations=1,
                poll_sleep=0,
            )
            self.assertFalse(res_timeout["ok"])
            self.assertEqual(res_timeout["error"]["kind"], "timeout")
            self.assertEqual(res_timeout["error"]["certainty"], "NotExecuted")

            sess_unsup = FakeV8Session(
                FakeV8Script(start_error="unable to find export GetCurrent")
            )
            res_unsup = v8_attach.run_request(
                self._req(),
                frida_mod=FakeFrida(sess_unsup),
                identity_fn=identity_ok,
                agent_source="//stub",
                poll_iterations=1,
                poll_sleep=0,
            )
            self.assertFalse(res_unsup["ok"])
            self.assertEqual(res_unsup["error"]["kind"], "unsupported")
            self.assertEqual(res_unsup["error"]["certainty"], "NotExecuted")


if __name__ == "__main__":
    unittest.main()
