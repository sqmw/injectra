"""Explicit-target Windows MSVC V8 dispatch helper for injectra-frida."""
import pathlib
import sys
import time

from errors import BridgeError
from rpc_io import err_response, ok_response, run_cli
from target_windows import attach_verified


def run_request(
    request,
    *,
    frida_mod=None,
    identity_fn=None,
    agent_source=None,
    poll_iterations=150,
    poll_sleep=0.1,
):
    if not isinstance(request, dict) or request.get("schema") != 1 or request.get("operation") != "attach-v8":
        return err_response("protocol", "NotExecuted", "Unsupported v8_attach operation")
    if sys.platform != "win32":
        return err_response("unsupported", "NotExecuted", "Windows V8 attach requires Windows")

    payload = request.get("payload") or {}
    pid = payload.get("pid")
    exe = payload.get("exe")
    started = payload.get("started")
    module = payload.get("module") or exe
    source = payload.get("source")
    if not isinstance(pid, int) or isinstance(pid, bool) or pid <= 0 or not isinstance(exe, str) or not isinstance(source, str):
        return err_response("invalid_input", "NotExecuted", "pid, exe, and source are required")

    if agent_source is None:
        agent_source = pathlib.Path(__file__).with_name("v8_windows.js").read_text(encoding="utf-8")

    events = []
    certainty = "NotExecuted"
    agent_info = None
    detach_info = None
    actual = None
    script = None
    try:
        with attach_verified(
            pid,
            expected_exe=exe,
            expected_started=started,
            frida_mod=frida_mod,
            identity_fn=identity_fn,
        ) as (session, actual):
            try:
                script = session.create_script(agent_source, runtime="qjs")
                script.on("message", lambda msg, _data: events.append(msg))
                script.load()
                agent_info = script.exports_sync.start(module)
                certainty = "Unknown"
                script.exports_sync.execute("injectra-v8", source)
                for _ in range(poll_iterations):
                    if any(
                        m.get("payload", {}).get("event") in ("v8-run", "v8-error")
                        or m.get("type") == "error"
                        for m in events
                    ):
                        break
                    if poll_sleep > 0:
                        time.sleep(poll_sleep)
            finally:
                if script is not None and detach_info is None:
                    try:
                        detach_info = script.exports_sync.stop()
                    except Exception:
                        pass
    except BridgeError as error:
        return err_response(error.kind, error.certainty, str(error))
    except Exception as error:
        if certainty == "Unknown" and detach_info and detach_info.get("attempted") == 0:
            certainty = "NotExecuted"
        err_kind = "connection" if certainty == "NotExecuted" else "execution"
        err_msg = str(error)
        if (
            "Windows x86/x64 only" in err_msg
            or "Explicit engine module" in err_msg
            or "unable to find export" in err_msg.lower()
        ):
            err_kind = "unsupported"
        return err_response(err_kind, certainty, err_msg)

    run_event = next(
        (m.get("payload") for m in events if m.get("payload", {}).get("event") == "v8-run"),
        None,
    )
    err_event = next(
        (m.get("payload") for m in events if m.get("payload", {}).get("event") == "v8-error"),
        None,
    )
    script_err = next((m for m in events if m.get("type") == "error"), None)

    if run_event and run_event.get("returned"):
        return ok_response(
            {
                "pid": pid,
                "exe": actual["exe"],
                "started": actual["started"],
                "module": module,
                "dispatched": True,
                "certainty": "Executed",
                "agent": agent_info,
                "detach": detach_info,
            }
        )
    if err_event:
        return err_response("execution", "Executed", err_event.get("message", "V8 script error"))
    if run_event and not run_event.get("returned"):
        return err_response("execution", "Executed", "V8 script threw an uncaught exception")
    if script_err:
        return err_response(
            "execution",
            "Unknown",
            script_err.get("description") or script_err.get("stack") or "Frida agent error",
        )
    if detach_info and detach_info.get("attempted") == 0:
        return err_response(
            "timeout",
            "NotExecuted",
            "V8 event pump did not trigger before deadline; zero dispatch attempts confirmed",
        )
    return err_response("timeout", "Unknown", "Timed out waiting for V8 dispatch result")


if __name__ == "__main__":
    run_cli(sys.argv, run_request)
