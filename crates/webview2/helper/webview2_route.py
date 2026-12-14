"""Windows x64 WebView2 COM helper for injectra-frida."""
import hashlib
import json
import pathlib
import sys

from target_windows import identity


def build_target_id(pid, core_ptr, url):
    digest = hashlib.sha256(str(url).encode("utf-8")).hexdigest()[:16]
    return f"webview2:{int(pid)}:{str(core_ptr).lower()}:{digest}"


def reply_ok(value):
    print(json.dumps({"schema": 1, "ok": True, "value": value}, ensure_ascii=True))


def reply_err(kind, certainty, message):
    print(
        json.dumps(
            {
                "schema": 1,
                "ok": False,
                "error": {
                    "kind": kind,
                    "certainty": certainty,
                    "message": str(message),
                },
            },
            ensure_ascii=True,
        )
    )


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

    id_fn = identity_fn or identity
    try:
        before = id_fn(pid)
    except Exception as error:
        return False, None, ("target_not_found", "NotExecuted", f"Cannot verify target PID {pid}: {error}")

    if frida_mod is None:
        try:
            import frida as frida_mod
        except Exception as error:
            return False, None, ("unsupported", "NotExecuted", f"Frida Python package unavailable: {error}")

    if agent_source is None:
        agent_path = pathlib.Path(__file__).with_name("webview2_agent.js")
        agent_source = agent_path.read_text(encoding="utf-8")

    session = None
    certainty = "NotExecuted"
    try:
        session = frida_mod.attach(pid)
        after = id_fn(pid)
        if after["exe"] != before["exe"] or after["started"] != before["started"]:
            return False, None, ("target_not_found", "NotExecuted", f"Target PID {pid} generation changed during attach")

        script = session.create_script(agent_source)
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

        matches = [v for v in views if v["id"] == payload["target"]]
        if len(matches) != 1:
            return False, None, ("target_not_found", "NotExecuted", "WebView2 target changed; run targets again")

        chosen = matches[0]
        certainty = "Unknown"
        ok, val, err = unwrap_agent(
            script.exports_sync.evaluate(chosen["core_ptr"], chosen["url"], payload["source"], 15000),
            "Unknown",
        )
        if not ok:
            return False, None, err
        return True, val, None
    except Exception as error:
        return False, None, ("connection", certainty, str(error))
    finally:
        if session is not None:
            try:
                session.detach()
            except Exception:
                pass


def main():
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    try:
        request = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
    except Exception as error:
        reply_err("invalid_input", "NotExecuted", f"Invalid request: {error}")
        return
    ok, value, err = run_request(request)
    if ok:
        reply_ok(value)
    else:
        reply_err(*err)


if __name__ == "__main__":
    main()
