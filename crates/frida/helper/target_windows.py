"""Exact Windows image path and process-generation verification via kernel32."""
from contextlib import contextmanager
import ctypes
import ntpath
import sys
from ctypes import wintypes
from errors import BridgeError


def identity(pid):
    if sys.platform != "win32":
        raise RuntimeError("Windows process identity verification requires win32")
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel.OpenProcess.restype = wintypes.HANDLE
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    kernel.GetProcessTimes.argtypes = [wintypes.HANDLE] + [
        ctypes.POINTER(wintypes.FILETIME)
    ] * 4
    kernel.QueryFullProcessImageNameW.argtypes = [
        wintypes.HANDLE,
        wintypes.DWORD,
        wintypes.LPWSTR,
        ctypes.POINTER(wintypes.DWORD),
    ]
    handle = kernel.OpenProcess(0x1000, False, int(pid))
    if not handle:
        raise OSError(ctypes.get_last_error(), "Cannot query target process")
    try:
        created, exited, kernel_time, user_time = [wintypes.FILETIME() for _ in range(4)]
        if not kernel.GetProcessTimes(
            handle,
            ctypes.byref(created),
            ctypes.byref(exited),
            ctypes.byref(kernel_time),
            ctypes.byref(user_time),
        ):
            raise OSError(ctypes.get_last_error(), "Cannot query process creation time")
        size = wintypes.DWORD(32768)
        path = ctypes.create_unicode_buffer(size.value)
        if not kernel.QueryFullProcessImageNameW(handle, 0, path, ctypes.byref(size)):
            raise OSError(ctypes.get_last_error(), "Cannot query process image path")
        ticks = ((created.dwHighDateTime << 32) | created.dwLowDateTime) + 504911232000000000
        return {
            "started": ticks,
            "exe": ntpath.normcase(ntpath.normpath(path.value)),
        }
    finally:
        kernel.CloseHandle(handle)


@contextmanager
def attach_verified(
    pid,
    *,
    expected_exe=None,
    expected_started=None,
    frida_mod=None,
    identity_fn=None,
):
    """Attach to a Windows PID with pre- and post-attach image/generation verification."""
    id_fn = identity_fn or identity
    try:
        before = id_fn(pid)
    except Exception as error:
        raise BridgeError("target_not_found", f"Cannot verify target PID {pid}: {error}", "NotExecuted") from error

    if expected_exe is not None:
        norm_expected = ntpath.normcase(ntpath.normpath(expected_exe))
        if before["exe"] != norm_expected:
            raise BridgeError(
                "target_not_found",
                f"Target executable mismatch for PID {pid}: expected {norm_expected}, found {before['exe']}",
                "NotExecuted",
            )
    if expected_started is not None and before["started"] != int(expected_started):
        raise BridgeError(
            "target_not_found",
            f"Target generation mismatch for PID {pid}",
            "NotExecuted",
        )

    if frida_mod is None:
        try:
            import frida as frida_mod
        except Exception as error:
            raise BridgeError("unsupported", f"Frida Python package unavailable: {error}", "NotExecuted") from error

    session = None
    try:
        session = frida_mod.attach(pid)
        after = id_fn(pid)
        if after["exe"] != before["exe"] or after["started"] != before["started"]:
            raise BridgeError(
                "target_not_found",
                f"Target generation changed during attach for PID {pid}",
                "NotExecuted",
            )
        yield session, before
    finally:
        if session is not None:
            try:
                session.detach()
            except Exception:
                pass
