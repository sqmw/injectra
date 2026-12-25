"""Controller-side Frida Gadget session facade (launch, register, verify)."""
import sys

import frida

from connection import Connection
from errors import BridgeError
from rpc_io import err_response, ok_response, run_cli
from session_launch import BOOTSTRAP, launch_session
from session_register import register_session
from session_verify import verify_session as _verify_session


def verify_session(session_path, route=None):
    return _verify_session(session_path, route, connection_cls=Connection)


def _dispatch(request):
    if not isinstance(request, dict) or request.get("schema") != 1:
        raise BridgeError("invalid_input", "Invalid session request schema")
    op = request.get("operation")
    payload = request.get("payload")
    if not isinstance(payload, dict):
        raise BridgeError("invalid_input", "Missing session request payload")
    if op == "launch":
        return launch_session(
            payload["app"],
            payload["gadget"],
            payload.get("arguments", []),
            payload.get("route", "electron-gadget"),
            payload.get("launcher", "direct"),
            payload.get("output"),
            emit_progress=False,
            terminate_on_failure=True,
        )
    if op == "register":
        return register_session(
            payload["state"],
            payload["output"],
            payload.get("route", "electron-gadget"),
        )
    if op == "verify":
        return verify_session(payload["session"], payload.get("route"))
    raise BridgeError("invalid_input", "Unsupported session operation")


def _handle(request):
    try:
        return ok_response(_dispatch(request))
    except frida.OperationCancelledError:
        return err_response("timeout", "NotExecuted", "Frida session operation deadline exceeded")
    except BridgeError as error:
        return err_response(error.kind, error.certainty, str(error))
    except Exception as error:
        return err_response("connection", "NotExecuted", type(error).__name__ + ": " + str(error))


__all__ = ["BOOTSTRAP", "Connection", "launch_session", "register_session", "verify_session"]


if __name__ == "__main__":
    run_cli(sys.argv, _handle)
