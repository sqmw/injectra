"""Run one embedded helper without passing the caller's output pipes on."""
from pathlib import Path
import subprocess
import sys


def main(entry: str, request: str) -> int:
    # On Windows, redirecting the three streams alone does not exclude other
    # inheritable handles. Only give the worker its own request streams.
    finished = Path(request).with_name(".worker-exited")
    try:
        child = subprocess.Popen(
            [sys.executable, "-B", entry, request],
            stdin=subprocess.DEVNULL,
            stdout=sys.stdout,
            stderr=sys.stderr,
            close_fds=True,
        )
    except OSError:
        finished.touch(exist_ok=False)  # No worker started.
        raise
    status = child.wait()
    # Never publish completion on an interrupted wait. The controller can
    # time out first; the worker remains free to finish writing diagnostics.
    finished.touch(exist_ok=False)
    return status


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
