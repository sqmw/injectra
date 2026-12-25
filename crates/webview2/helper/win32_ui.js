// Win32 UI thread marshaling and multi-STA window discovery for the Windows x64 WebView2 COM agent.
'use strict';

function unsupported(message) {
  return { ok: false, kind: 'unsupported', certainty: 'NotExecuted', message };
}

function failure(kind, message, certainty) {
  return { ok: false, kind, certainty, message };
}

function createWin32UiBridge() {
  const modUser32 = Process.getModuleByName('user32.dll');
  const modKernel32 = Process.getModuleByName('kernel32.dll');
  const modOle32 = Process.findModuleByName('ole32.dll') || Process.load('ole32.dll');

  const EnumWindows = new NativeFunction(modUser32.getExportByName('EnumWindows'), 'int', ['pointer', 'pointer']);
  const EnumChildWindows = new NativeFunction(modUser32.getExportByName('EnumChildWindows'), 'int', ['pointer', 'pointer', 'pointer']);
  const GetWindowThreadProcessId = new NativeFunction(modUser32.getExportByName('GetWindowThreadProcessId'), 'uint32', ['pointer', 'pointer']);
  const GetClassNameW = new NativeFunction(modUser32.getExportByName('GetClassNameW'), 'int', ['pointer', 'pointer', 'int']);
  const IsWindowVisible = new NativeFunction(modUser32.getExportByName('IsWindowVisible'), 'int', ['pointer']);
  const GetWindowLongPtrW = new NativeFunction(modUser32.getExportByName('GetWindowLongPtrW'), 'pointer', ['pointer', 'int']);
  const SetWindowLongPtrW = new NativeFunction(modUser32.getExportByName('SetWindowLongPtrW'), 'pointer', ['pointer', 'int', 'pointer']);
  const CallWindowProcW = new NativeFunction(modUser32.getExportByName('CallWindowProcW'), 'pointer', ['pointer', 'pointer', 'uint32', 'pointer', 'pointer']);
  const SetWindowsHookExW = new NativeFunction(modUser32.getExportByName('SetWindowsHookExW'), 'pointer', ['int', 'pointer', 'pointer', 'uint32']);
  const UnhookWindowsHookEx = new NativeFunction(modUser32.getExportByName('UnhookWindowsHookEx'), 'int', ['pointer']);
  const CallNextHookEx = new NativeFunction(modUser32.getExportByName('CallNextHookEx'), 'pointer', ['pointer', 'int', 'pointer', 'pointer']);
  const SendMessageTimeoutW = new NativeFunction(modUser32.getExportByName('SendMessageTimeoutW'), 'pointer', ['pointer', 'uint32', 'pointer', 'pointer', 'uint32', 'uint32', 'pointer']);
  const GetCurrentProcessId = new NativeFunction(modKernel32.getExportByName('GetCurrentProcessId'), 'uint32', []);
  const CoTaskMemFree = new NativeFunction(modOle32.getExportByName('CoTaskMemFree'), 'void', ['pointer']);

  const GWLP_WNDPROC = -4;
  const WH_CALLWNDPROC = 4;
  const WM_NULL = 0x0000;
  const WM_USER_WV2 = 0x8000 + 0x517;
  const SMTO_ABORTIFHUNG = 0x0002;
  let dispatchSeq = 1;

  const pendingTrampolines = new Set();
  let onPinRequired = null;
  let onTrampolineDrained = null;

  function setLifecycleHooks(hooks) {
    onPinRequired = hooks && typeof hooks.onPinRequired === 'function' ? hooks.onPinRequired : null;
    onTrampolineDrained = hooks && typeof hooks.onTrampolineDrained === 'function' ? hooks.onTrampolineDrained : null;
  }

  function pendingUiCallbacks() {
    return pendingTrampolines.size;
  }

  function classifyChildWindowHost(parentHwnd, clsBuf) {
    // Score 3: classic Chromium widget (Win32/WinForms/WPF/Tauri/Wails)
    // Score 2: WinUI 3 / Windows App SDK desktop composition bridge
    let bestChildScore = 0;
    const childCb = new NativeCallback((childHwnd, _lp) => {
      const len = GetClassNameW(childHwnd, clsBuf, 128);
      if (len > 0) {
        const cls = clsBuf.readUtf16String(len);
        if (cls === 'Chrome_WidgetWin_0' || cls === 'Chrome_WidgetWin_1') {
          bestChildScore = 3;
          return 0;
        }
        if (
          cls === 'Windows.UI.Composition.DesktopWindowContentBridge' ||
          cls === 'Microsoft.UI.Content.DesktopChildSiteBridge'
        ) {
          if (bestChildScore < 2) bestChildScore = 2;
        }
      }
      return 1;
    }, 'int', ['pointer', 'pointer']);
    EnumChildWindows(parentHwnd, childCb, ptr(0));
    return bestChildScore;
  }

  const AUX_WINDOW_CLASSES = new Set([
    'GDI+ Hook Window Class',
    'MSCTFIME UI',
    'IME',
    'CicMarshalWndClass',
    'OleMainThreadWndClass',
    'BroadcastEventWindow',
  ]);

  function isAuxiliaryWindowClass(cls) {
    if (!cls) return false;
    return AUX_WINDOW_CLASSES.has(cls) || cls.startsWith('.NET-BroadcastEventWindow');
  }

  function findHostUiWindowsByThread() {
    const selfPid = GetCurrentProcessId();
    const pidBuf = Memory.alloc(4);
    const clsBuf = Memory.alloc(256);
    const byThread = new Map();

    const topCb = new NativeCallback((hwnd, _lp) => {
      const tid = GetWindowThreadProcessId(hwnd, pidBuf);
      if (tid !== 0 && pidBuf.readU32() === selfPid) {
        const clsLen = GetClassNameW(hwnd, clsBuf, 128);
        const cls = clsLen > 0 ? clsBuf.readUtf16String(clsLen) : '';
        const auxiliary = isAuxiliaryWindowClass(cls);
        const visible = IsWindowVisible(hwnd) !== 0;
        const childScore = auxiliary ? 0 : classifyChildWindowHost(hwnd, clsBuf);
        const score = (auxiliary ? -10 : 0) + (visible ? 10 : 0) + childScore;
        const prev = byThread.get(tid);
        if (!prev || score > prev.score) {
          byThread.set(tid, { tid, hwnd, visible, childScore, auxiliary, cls, score });
        }
      }
      return 1;
    }, 'int', ['pointer', 'pointer']);
    EnumWindows(topCb, ptr(0));

    return Array.from(byThread.values()).sort((a, b) => b.score - a.score || a.tid - b.tid);
  }

  function findHostUiWindow() {
    const threads = findHostUiWindowsByThread();
    return threads.length > 0 ? threads[0].hwnd : null;
  }

  function tryRestoreWndProc(hwnd, expectedProc, origProc) {
    try {
      const current = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
      if (current.equals(expectedProc)) {
        SetWindowLongPtrW(hwnd, GWLP_WNDPROC, origProc);
        return true;
      }
    } catch (_e) {}
    return false;
  }

  function releaseEntryIfIdle(entry) {
    if (entry.unhooked && entry.inFlight === 0 && pendingTrampolines.has(entry)) {
      pendingTrampolines.delete(entry);
      if (onTrampolineDrained) onTrampolineDrained();
    }
  }

  function marshalViaCallWndProcHook(hwnd, tid, fn) {
    let result = null;
    let thrown = null;
    const token = ptr((0x494a0000 + (dispatchSeq++ & 0xffff)) >>> 0);
    const entry = {
      hhook: ptr(0),
      hookProc: null,
      done: false,
      retired: false,
      unhooked: false,
      inFlight: 0,
    };

    // CWPSTRUCT on x64: { LPARAM lParam (0); WPARAM wParam (8); UINT message (16); HWND hwnd (24); }
    const hookProc = new NativeCallback((nCode, wParam, lParam) => {
      entry.inFlight += 1;
      try {
        if (nCode >= 0 && !entry.done && !entry.retired && !lParam.isNull()) {
          const msg = lParam.add(16).readU32();
          if (msg === WM_USER_WV2) {
            const msgWp = lParam.add(8).readPointer();
            const msgHwnd = lParam.add(24).readPointer();
            if (msgWp.equals(token) && msgHwnd.equals(hwnd)) {
              entry.done = true;
              try {
                result = fn();
              } catch (err) {
                thrown = err;
              }
            }
          }
        }
        return CallNextHookEx(ptr(0), nCode, wParam, lParam);
      } finally {
        entry.inFlight -= 1;
        releaseEntryIfIdle(entry);
      }
    }, 'pointer', ['int', 'pointer', 'pointer']);
    entry.hookProc = hookProc;

    if (onPinRequired) onPinRequired();
    pendingTrampolines.add(entry);

    entry.hhook = SetWindowsHookExW(WH_CALLWNDPROC, hookProc, ptr(0), tid);
    if (entry.hhook.isNull()) {
      entry.unhooked = true;
      releaseEntryIfIdle(entry);
      return { installed: false };
    }

    const outBuf = Memory.alloc(8);
    const sent = SendMessageTimeoutW(hwnd, WM_USER_WV2, token, ptr(0), SMTO_ABORTIFHUNG, 5000, outBuf);
    entry.retired = true;
    UnhookWindowsHookEx(entry.hhook);
    // Synchronous WM_NULL barrier guarantees the UI thread has drained any KiUserCallbackDispatcher
    // frame that fetched hookProc just before UnhookWindowsHookEx completed, eliminating teardown UAF.
    const barrier = SendMessageTimeoutW(hwnd, WM_NULL, ptr(0), ptr(0), SMTO_ABORTIFHUNG, 1500, outBuf);
    if (!barrier.isNull()) {
      entry.unhooked = true;
      releaseEntryIfIdle(entry);
    }

    if (sent.isNull() || !entry.done) {
      throw new Error('SendMessageTimeoutW timed out dispatching onto host UI thread');
    }
    if (thrown) throw thrown;
    return { installed: true, result };
  }

  function marshalViaSubclassFallback(hwnd, fn) {
    let result = null;
    let thrown = null;
    const initialOrig = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
    if (initialOrig.isNull()) {
      throw new Error('GetWindowLongPtrW returned null for host UI window');
    }
    const entry = {
      origProc: initialOrig,
      newProc: null,
      done: false,
      retired: false,
      restored: false,
      unhooked: false,
      inFlight: 0,
    };

    const newProc = new NativeCallback((h, msg, wp, lp) => {
      entry.inFlight += 1;
      try {
        if (msg === WM_USER_WV2) {
          entry.restored = tryRestoreWndProc(hwnd, newProc, entry.origProc);
          if (!entry.retired) {
            try {
              result = fn();
            } catch (err) {
              thrown = err;
            }
          }
          entry.done = true;
          return ptr(1);
        }
        return CallWindowProcW(entry.origProc, h, msg, wp, lp);
      } finally {
        entry.inFlight -= 1;
        releaseEntryIfIdle(entry);
      }
    }, 'pointer', ['pointer', 'uint32', 'pointer', 'pointer']);
    entry.newProc = newProc;

    if (onPinRequired) onPinRequired();
    pendingTrampolines.add(entry);

    const prevProc = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, newProc);
    if (prevProc.isNull()) {
      entry.unhooked = true;
      releaseEntryIfIdle(entry);
      throw new Error('SetWindowLongPtrW failed for host UI window');
    }
    entry.origProc = prevProc;

    const outBuf = Memory.alloc(8);
    const sent = SendMessageTimeoutW(hwnd, WM_USER_WV2, ptr(0), ptr(0), SMTO_ABORTIFHUNG, 5000, outBuf);
    if (sent.isNull() || !entry.done) {
      entry.retired = true;
      if (tryRestoreWndProc(hwnd, newProc, entry.origProc)) {
        entry.restored = true;
        const barrier = SendMessageTimeoutW(hwnd, WM_NULL, ptr(0), ptr(0), SMTO_ABORTIFHUNG, 1500, outBuf);
        if (entry.done && !barrier.isNull()) {
          entry.unhooked = true;
          releaseEntryIfIdle(entry);
        }
      }
      throw new Error('SendMessageTimeoutW timed out dispatching onto host UI thread');
    }

    if (!entry.restored && tryRestoreWndProc(hwnd, newProc, entry.origProc)) {
      entry.restored = true;
    }
    if (entry.restored) {
      const barrier = SendMessageTimeoutW(hwnd, WM_NULL, ptr(0), ptr(0), SMTO_ABORTIFHUNG, 1500, outBuf);
      if (!barrier.isNull()) {
        entry.unhooked = true;
        releaseEntryIfIdle(entry);
      }
    }
    if (thrown) throw thrown;
    return result;
  }

  function marshalToUiThread(hwnd, fn) {
    // Prefer non-invasive thread-specific WH_CALLWNDPROC hook so WinForms NativeWindow
    // and WPF HwndWrapper WndProc chains are never mutated or left re-entrantly on stack.
    const pidBuf = Memory.alloc(4);
    const tid = GetWindowThreadProcessId(hwnd, pidBuf);
    if (tid !== 0) {
      const hookRes = marshalViaCallWndProcHook(hwnd, tid, fn);
      if (hookRes.installed) return hookRes.result;
    }
    return marshalViaSubclassFallback(hwnd, fn);
  }

  return {
    CoTaskMemFree,
    findHostUiWindow,
    findHostUiWindowsByThread,
    marshalToUiThread,
    pendingUiCallbacks,
    setLifecycleHooks,
  };
}
