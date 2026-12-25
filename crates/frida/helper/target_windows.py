"""Exact Windows image path and process-generation verification via kernel32."""
from contextlib import contextmanager
import ctypes
import ntpath
import sys
import time
from ctypes import wintypes
from errors import BridgeError

_TH32CS_SNAPMODULE = 0x00000008
_TH32CS_SNAPMODULE32 = 0x00000010
_INVALID_HANDLE_VALUE = ctypes.c_void_p(-1).value
_ERROR_BAD_LENGTH = 24
_ERROR_PARTIAL_COPY = 299


class _MODULEENTRY32W(ctypes.Structure):
    _fields_ = [
        ("dwSize", wintypes.DWORD),
        ("th32ModuleID", wintypes.DWORD),
        ("th32ProcessID", wintypes.DWORD),
        ("GlblcntUsage", wintypes.DWORD),
        ("ProccntUsage", wintypes.DWORD),
        ("modBaseAddr", ctypes.POINTER(ctypes.c_byte)),
        ("modBaseSize", wintypes.DWORD),
        ("hModule", wintypes.HMODULE),
        ("szModule", ctypes.c_wchar * 256),
        ("szExePath", ctypes.c_wchar * 260),
    ]


def _has_frida_agent_module(pid):
    """Return True if a Frida agent DLL is still mapped in target pid, None if loader list is mutating."""
    if sys.platform != "win32":
        return False
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.CreateToolhelp32Snapshot.argtypes = [wintypes.DWORD, wintypes.DWORD]
    kernel.CreateToolhelp32Snapshot.restype = wintypes.HANDLE
    kernel.Module32FirstW.argtypes = [wintypes.HANDLE, ctypes.POINTER(_MODULEENTRY32W)]
    kernel.Module32FirstW.restype = wintypes.BOOL
    kernel.Module32NextW.argtypes = [wintypes.HANDLE, ctypes.POINTER(_MODULEENTRY32W)]
    kernel.Module32NextW.restype = wintypes.BOOL
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]

    snap = kernel.CreateToolhelp32Snapshot(_TH32CS_SNAPMODULE | _TH32CS_SNAPMODULE32, int(pid))
    if not snap or snap == _INVALID_HANDLE_VALUE:
        err = ctypes.get_last_error()
        if err in (_ERROR_BAD_LENGTH, _ERROR_PARTIAL_COPY):
            return None
        return False
    try:
        entry = _MODULEENTRY32W()
        entry.dwSize = ctypes.sizeof(_MODULEENTRY32W)
        ok = kernel.Module32FirstW(snap, ctypes.byref(entry))
        while ok:
            mod_name = (entry.szModule or "").lower()
            mod_path = (entry.szExePath or "").lower()
            if "frida-agent" in mod_name or "\\frida-" in mod_path:
                return True
            ok = kernel.Module32NextW(snap, ctypes.byref(entry))
        return False
    finally:
        kernel.CloseHandle(snap)


def wait_frida_agent_unloaded(pid, timeout=2.0, settle_after_detach=False):
    """Wait until any previous Frida agent DLL finishes FreeLibraryAndExitThread in target pid."""
    if sys.platform != "win32":
        return
    deadline = time.monotonic() + timeout
    saw_active = False
    while time.monotonic() < deadline:
        present = _has_frida_agent_module(pid)
        if present is False:
            if saw_active or settle_after_detach:
                # Allow FreeLibraryAndExitThread's ExitThread / CLR DLL_THREAD_DETACH epilogue to complete.
                time.sleep(0.06)
            return
        saw_active = True
        time.sleep(0.02)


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

    live_win32 = sys.platform == "win32" and frida_mod is None
    if frida_mod is None:
        try:
            import frida as frida_mod
        except Exception as error:
            raise BridgeError("unsupported", f"Frida Python package unavailable: {error}", "NotExecuted") from error

    if live_win32:
        wait_frida_agent_unloaded(pid, timeout=2.0)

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
            if live_win32:
                wait_frida_agent_unloaded(pid, timeout=2.0, settle_after_detach=True)
