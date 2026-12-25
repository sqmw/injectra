"""Shared single-request JSON RPC I/O framing for Frida Python helpers."""
import json
import sys
from pathlib import Path


def reconfigure_utf8_stdout():
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")


def ok_response(value):
    return {"schema": 1, "ok": True, "value": value}


def err_response(kind, certainty, message):
    return {
        "schema": 1,
        "ok": False,
        "error": {
            "kind": kind,
            "certainty": certainty,
            "message": str(message),
        },
    }


def emit_json(payload, *, ensure_ascii=False):
    print(json.dumps(payload, ensure_ascii=ensure_ascii), flush=True)


def run_cli(argv, handler, *, ensure_ascii=False):
    reconfigure_utf8_stdout()
    try:
        request = json.loads(Path(argv[1]).read_text(encoding="utf-8"))
        result = handler(request)
    except Exception as error:
        result = err_response(
            "invalid_input",
            "NotExecuted",
            type(error).__name__ + ": " + str(error),
        )
    emit_json(result, ensure_ascii=ensure_ascii)
