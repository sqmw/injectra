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
  const SendMessageTimeoutW = new NativeFunction(modUser32.getExportByName('SendMessageTimeoutW'), 'pointer', ['pointer', 'uint32', 'pointer', 'pointer', 'uint32', 'uint32', 'pointer']);
  const GetCurrentProcessId = new NativeFunction(modKernel32.getExportByName('GetCurrentProcessId'), 'uint32', []);
  const CoTaskMemFree = new NativeFunction(modOle32.getExportByName('CoTaskMemFree'), 'void', ['pointer']);

  const GWLP_WNDPROC = -4;
  const WM_USER_WV2 = 0x8000 + 0x517;
  const SMTO_ABORTIFHUNG = 0x0002;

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

  function marshalToUiThread(hwnd, fn) {
    let result = null;
    let thrown = null;
    const entry = {
      origProc: ptr(0),
      newProc: null,
      done: false,
      retired: false,
      unhooked: false,
    };

    const newProc = new NativeCallback((h, msg, wp, lp) => {
      if (msg === WM_USER_WV2) {
        entry.unhooked = tryRestoreWndProc(hwnd, newProc, entry.origProc);
        if (!entry.retired) {
          try {
            result = fn();
          } catch (err) {
            thrown = err;
          }
        }
        entry.done = true;
        if (entry.unhooked) {
          pendingTrampolines.delete(entry);
          if (onTrampolineDrained) onTrampolineDrained();
        }
        return ptr(1);
      }
      return CallWindowProcW(entry.origProc, h, msg, wp, lp);
    }, 'pointer', ['pointer', 'uint32', 'pointer', 'pointer']);
    entry.newProc = newProc;

    // Pin trampoline before installing WndProc so a SendMessageTimeoutW timeout can never UAF.
    if (onPinRequired) onPinRequired();
    pendingTrampolines.add(entry);

    entry.origProc = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, newProc);
    if (entry.origProc.isNull()) {
      pendingTrampolines.delete(entry);
      if (onTrampolineDrained) onTrampolineDrained();
      throw new Error('SetWindowLongPtrW failed for host UI window');
    }

    const outBuf = Memory.alloc(8);
    const sent = SendMessageTimeoutW(hwnd, WM_USER_WV2, ptr(0), ptr(0), SMTO_ABORTIFHUNG, 5000, outBuf);
    if (sent.isNull() || !entry.done) {
      // Timed out or window closed before handling WM_USER_WV2. Mark retired so late delivery is a no-op.
      entry.retired = true;
      if (tryRestoreWndProc(hwnd, newProc, entry.origProc)) {
        entry.unhooked = true;
        // Keep entry pinned until agent shutdown when timed out without confirmation,
        // because the UI thread may already have read newProc before restoration.
        if (entry.done) {
          pendingTrampolines.delete(entry);
          if (onTrampolineDrained) onTrampolineDrained();
        }
      }
      throw new Error('SendMessageTimeoutW timed out dispatching onto host UI thread');
    }

    if (!entry.unhooked && tryRestoreWndProc(hwnd, newProc, entry.origProc)) {
      entry.unhooked = true;
      pendingTrampolines.delete(entry);
      if (onTrampolineDrained) onTrampolineDrained();
    }
    if (thrown) throw thrown;
    return result;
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
