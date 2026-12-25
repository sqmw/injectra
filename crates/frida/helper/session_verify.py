"""Verify an existing Frida Gadget/WebKit session file without exposing secret tokens."""
from connection import Connection
from deadline import deadline
from session_store import read_session

IDENTITY_PROBE = (
    "rpc.exports={identity(){return {pid:Process.id,arch:Process.arch,"
    "executable:Process.mainModule.path};}};"
)


def verify_session(session_path, route=None, *, connection_cls=Connection):
    state = read_session(session_path)
    if route is not None:
        state.route(route)
    conn = None
    try:
        with deadline(10):
            conn = connection_cls(state)
            conn.load(IDENTITY_PROBE)
    finally:
        with deadline(5):
            if conn is not None:
                conn.detach()
    return {
        "valid": True,
        "schema": 1 if state.legacy else 2,
        "legacy": state.legacy,
        "device": {
            "provider": state.device.provider,
            "platform": state.device.platform,
        },
        "process": {
            "pid": state.process.pid,
            "arch": state.process.arch,
            "executable": state.process.executable,
        },
        "routes": sorted(state.routes.keys()),
    }
