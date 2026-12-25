"""Windows x64 WebView2 COM helper for injectra-frida."""
import hashlib
import pathlib
import sys

from contracts import close_pinned_agent, select_exact_target
from errors import BridgeError
from rpc_io import err_response, ok_response, run_cli
from target_windows import attach_verified

AGENT_PARTS = ("win32_ui.js", "com_discovery.js", "com_exec.js", "webview2_agent.js")


def build_target_id(pid, core_ptr, url):
    digest = hashlib.sha256(str(url).encode("utf-8")).hexdigest()[:16]
    return f"webview2:{int(pid)}:{str(core_ptr).lower()}:{digest}"


def load_agent_source():
    base = pathlib.Path(__file__).parent
    return "\n".join((base / name).read_text(encoding="utf-8") for name in AGENT_PARTS)


def unwrap_agent(result, default_certainty):
    if not isinstance(result, dict):
        return False, None, ("protocol", default_certainty, "Invalid agent response")
    if result.get("ok"):
        return True, result.get("value"), None
    return (
        False,
        None,
        (
            result.get("kind") or "execution",
            result.get("certainty") or default_certainty,
            result.get("message") or "WebView2 COM operation failed",
        ),
    )


def _drain_script(script):
    if script is None:
        return
    exports = getattr(script, "exports_sync", None)
    if exports is not None and hasattr(exports, "shutdown") and hasattr(exports, "status"):
        close_pinned_agent(
            script,
            is_closed=lambda st: bool(st.get("closed")),
            timeout=3.0,
            timeout_message="Native WebView2 callback still outstanding; detach refused",
        )
    unload = getattr(script, "unload", None)
    if callable(unload):
        unload()


def run_request(request, frida_mod=None, identity_fn=None, agent_source=None):
    if not isinstance(request, dict) or request.get("schema") != 1:
        return False, None, ("protocol", "NotExecuted", "Unsupported webview2 helper request")

    operation = request.get("operation")
    payload = request.get("payload") or {}
    if operation not in ("targets", "evaluate"):
        return False, None, ("unsupported", "NotExecuted", f"Unsupported operation: {operation}")

    if sys.platform != "win32":
        return False, None, ("unsupported", "NotExecuted", "Windows WebView2 COM backend requires Windows x64")

    pid = payload.get("pid")
    if not isinstance(pid, int) or isinstance(pid, bool) or pid <= 0:
        return False, None, ("invalid_input", "NotExecuted", "Target PID must be a positive integer")

    if operation == "evaluate":
        target = payload.get("target")
        source = payload.get("source")
        if not isinstance(target, str) or not target or not isinstance(source, str) or not source.strip():
            return False, None, ("invalid_input", "NotExecuted", "target and source are required")

    if agent_source is None:
        agent_source = load_agent_source()

    certainty = "NotExecuted"
    script = None
    try:
        with attach_verified(pid, frida_mod=frida_mod, identity_fn=identity_fn) as (session, _actual):
            try:
                script = session.create_script(agent_source, runtime="qjs")
                script.load()
                ok, raw_views, err = unwrap_agent(script.exports_sync.targets(), "NotExecuted")
                if not ok:
                    return False, None, err

                views = []
                for view in raw_views or []:
                    core_ptr = view.get("core_ptr")
                    url = view.get("url")
                    title = view.get("title")
                    if not isinstance(core_ptr, str) or not isinstance(url, str):
                        continue
                    views.append(
                        {
                            "id": build_target_id(pid, core_ptr, url),
                            "core_ptr": core_ptr,
                            "title": title if isinstance(title, str) and title else url,
                            "url": url,
                        }
                    )

                if operation == "targets":
                    return True, [{"id": v["id"], "title": v["title"], "url": v["url"]} for v in views], None

                chosen = select_exact_target(
                    views,
                    payload["target"],
                    "WebView2 target changed; run targets again",
                )
                certainty = "Unknown"
                ok, val, err = unwrap_agent(
                    script.exports_sync.evaluate(chosen["core_ptr"], chosen["url"], payload["source"], 15000),
                    "Unknown",
                )
                if not ok:
                    return False, None, err
                return True, val, None
            finally:
                try:
                    _drain_script(script)
                except BridgeError:
                    raise
                except Exception:
                    pass
    except BridgeError as error:
        return False, None, (error.kind, error.certainty, str(error))
    except Exception as error:
        return False, None, ("connection", certainty, str(error))


def _cli_handler(request):
    ok, value, err = run_request(request)
    if ok:
        return ok_response(value)
    return err_response(*err)


if __name__ == "__main__":
    run_cli(sys.argv, _cli_handler, ensure_ascii=True)
