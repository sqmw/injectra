// Win32 UI thread marshaling and window discovery for the Windows x64 WebView2 COM agent.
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
  const SetWindowLongPtrW = new NativeFunction(modUser32.getExportByName('SetWindowLongPtrW'), 'pointer', ['pointer', 'int', 'pointer']);
  const CallWindowProcW = new NativeFunction(modUser32.getExportByName('CallWindowProcW'), 'pointer', ['pointer', 'pointer', 'uint32', 'pointer', 'pointer']);
  const SendMessageTimeoutW = new NativeFunction(modUser32.getExportByName('SendMessageTimeoutW'), 'pointer', ['pointer', 'uint32', 'pointer', 'pointer', 'uint32', 'uint32', 'pointer']);
  const GetCurrentProcessId = new NativeFunction(modKernel32.getExportByName('GetCurrentProcessId'), 'uint32', []);
  const CoTaskMemFree = new NativeFunction(modOle32.getExportByName('CoTaskMemFree'), 'void', ['pointer']);

  const GWLP_WNDPROC = -4;
  const WM_USER_WV2 = 0x8000 + 0x517;
  const SMTO_ABORTIFHUNG = 0x0002;

  function findHostUiWindow() {
    const selfPid = GetCurrentProcessId();
    const pidBuf = Memory.alloc(4);
    const clsBuf = Memory.alloc(256);
    const candidates = [];

    const childHasChromiumWidget = (parentHwnd) => {
      let found = false;
      const childCb = new NativeCallback((childHwnd, _lp) => {
        const len = GetClassNameW(childHwnd, clsBuf, 128);
        if (len > 0 && clsBuf.readUtf16String(len) === 'Chrome_WidgetWin_0') {
          found = true;
          return 0;
        }
        return 1;
      }, 'int', ['pointer', 'pointer']);
      EnumChildWindows(parentHwnd, childCb, ptr(0));
      return found;
    };

    const topCb = new NativeCallback((hwnd, _lp) => {
      GetWindowThreadProcessId(hwnd, pidBuf);
      if (pidBuf.readU32() === selfPid) {
        const visible = IsWindowVisible(hwnd) !== 0;
        const hasChild = visible && childHasChromiumWidget(hwnd);
        candidates.push({ hwnd, visible, hasChild });
      }
      return 1;
    }, 'int', ['pointer', 'pointer']);
    EnumWindows(topCb, ptr(0));

    return (
      candidates.find((c) => c.hasChild) ||
      candidates.find((c) => c.visible) ||
      candidates[0] ||
      null
    )?.hwnd || null;
  }

  function marshalToUiThread(hwnd, fn) {
    let result = null;
    let thrown = null;
    let origProc = ptr(0);
    const newProc = new NativeCallback((h, msg, wp, lp) => {
      if (msg === WM_USER_WV2) {
        SetWindowLongPtrW(hwnd, GWLP_WNDPROC, origProc);
        try {
          result = fn();
        } catch (err) {
          thrown = err;
        }
        return ptr(1);
      }
      return CallWindowProcW(origProc, h, msg, wp, lp);
    }, 'pointer', ['pointer', 'uint32', 'pointer', 'pointer']);

    origProc = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, newProc);
    if (origProc.isNull()) {
      throw new Error('SetWindowLongPtrW failed for host UI window');
    }
    try {
      const outBuf = Memory.alloc(8);
      const sent = SendMessageTimeoutW(hwnd, WM_USER_WV2, ptr(0), ptr(0), SMTO_ABORTIFHUNG, 5000, outBuf);
      if (sent.isNull()) {
        throw new Error('SendMessageTimeoutW timed out dispatching onto host UI thread');
      }
    } finally {
      SetWindowLongPtrW(hwnd, GWLP_WNDPROC, origProc);
    }
    if (thrown) throw thrown;
    return result;
  }

  return { CoTaskMemFree, findHostUiWindow, marshalToUiThread };
}
