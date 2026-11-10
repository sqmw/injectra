"""Read-only Windows process identity for owned test launcher descendants."""
import ctypes
import json
import os
import sys
from ctypes import wintypes as w

assert sys.platform == "win32"
k = ctypes.WinDLL("kernel32", use_last_error=True)

class Entry(ctypes.Structure):
    _fields_ = [("size", w.DWORD), ("usage", w.DWORD), ("pid", w.DWORD),
                ("heap", ctypes.c_size_t), ("module", w.DWORD), ("threads", w.DWORD),
                ("parent", w.DWORD), ("priority", w.LONG), ("flags", w.DWORD),
                ("exe", w.WCHAR * 260)]

k.CreateToolhelp32Snapshot.argtypes = [w.DWORD, w.DWORD]
k.CreateToolhelp32Snapshot.restype = w.HANDLE
k.Process32FirstW.argtypes = k.Process32NextW.argtypes = [w.HANDLE, ctypes.POINTER(Entry)]
k.CloseHandle.argtypes = [w.HANDLE]
k.OpenProcess.argtypes = [w.DWORD, w.BOOL, w.DWORD]
k.OpenProcess.restype = w.HANDLE
k.QueryFullProcessImageNameW.argtypes = [w.HANDLE, w.DWORD, w.LPWSTR, ctypes.POINTER(w.DWORD)]
k.ProcessIdToSessionId.argtypes = [w.DWORD, ctypes.POINTER(w.DWORD)]
snapshot = k.CreateToolhelp32Snapshot(2, 0)
if snapshot == ctypes.c_void_p(-1).value:
    raise ctypes.WinError(ctypes.get_last_error())
parents = {}
try:
    row = Entry()
    row.size = ctypes.sizeof(Entry)
    found = k.Process32FirstW(snapshot, ctypes.byref(row))
    while found:
        parents[row.pid] = row.parent
        found = k.Process32NextW(snapshot, ctypes.byref(row))
finally:
    k.CloseHandle(snapshot)
root, target = map(int, sys.argv[1:3])
chain, current = [], target
while current in parents and current not in chain and len(chain) < 64:
    chain.append(current)
    if current == root:
        break
    current = parents[current]
if root not in chain:
    raise RuntimeError("Target is not the owned launcher's descendant")
handle = k.OpenProcess(0x1000, False, target)
if not handle:
    raise ctypes.WinError(ctypes.get_last_error())
try:
    path, size = ctypes.create_unicode_buffer(32768), w.DWORD(32768)
    if not k.QueryFullProcessImageNameW(handle, 0, path, ctypes.byref(size)):
        raise ctypes.WinError(ctypes.get_last_error())
finally:
    k.CloseHandle(handle)
if os.path.normcase(os.path.realpath(path.value)) != os.path.normcase(os.path.realpath(sys.argv[3])):
    raise RuntimeError("Browser executable identity mismatch")
session = w.DWORD()
if not k.ProcessIdToSessionId(target, ctypes.byref(session)) or session.value == 0:
    raise RuntimeError("Browser did not run on an interactive desktop")
print(json.dumps({"rootPid": root, "pid": target, "chain": chain,
                  "executable": path.value, "sessionId": session.value}))
