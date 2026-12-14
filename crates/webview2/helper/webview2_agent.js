// Windows x64 WebView2 COM page agent: locates live ICoreWebView2 instances without hardcoded RVAs or RTTI
// and executes page evaluations asynchronously via ICoreWebView2::ExecuteScript on the host UI thread.
'use strict';

function unsupported(message) {
  return { ok: false, kind: 'unsupported', certainty: 'NotExecuted', message };
}

function failure(kind, certainty, message) {
  return { ok: false, kind, certainty, message };
}

if (Process.platform !== 'windows' || Process.arch !== 'x64') {
  rpc.exports = {
    targets: () => unsupported('Windows WebView2 COM agent requires a Windows x64 target'),
    evaluate: () => unsupported('Windows WebView2 COM agent requires a Windows x64 target'),
  };
} else {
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
  const IID_ICOREWEBVIEW2_BYTES = [0xcb, 0xea, 0xec, 0x76, 0x62, 0x04, 0x94, 0x4d, 0xac, 0x83, 0x42, 0x3a, 0x67, 0x93, 0x77, 0x5e];
  const IID_ICOREWEBVIEW2_PAT = IID_ICOREWEBVIEW2_BYTES.map(b => b.toString(16).padStart(2, '0')).join(' ');
  const IID_ICOREWEBVIEW2_BUF = (() => {
    const b = Memory.alloc(16);
    for (let i = 0; i < 16; i++) b.add(i).writeU8(IID_ICOREWEBVIEW2_BYTES[i]);
    return b;
  })();

  const activeHandlers = new Set();

  function ptrToScanPattern(ptrVal) {
    let x = BigInt(ptrVal.toString());
    const bytes = [];
    for (let i = 0; i < 8; i++) {
      bytes.push(Number(x & 0xffn).toString(16).padStart(2, '0'));
      x >>= 8n;
    }
    return bytes.join(' ');
  }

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
      candidates.find(c => c.hasChild) ||
      candidates.find(c => c.visible) ||
      candidates[0] ||
      null
    )?.hwnd || null;
  }

  function resolveCoreWebView2Vtables() {
    const mod = Process.findModuleByName('EmbeddedBrowserWebView.dll');
    if (!mod) {
      return { ok: false, error: unsupported('EmbeddedBrowserWebView.dll is not loaded in target process') };
    }
    const base = mod.base;
    const peOff = base.add(0x3c).readU32();
    const optOff = base.add(peOff + 24);
    const pdataRva = optOff.add(136).readU32();
    const pdataSize = optOff.add(140).readU32();
    const funcs = [];
    if (pdataRva > 0 && pdataSize >= 12) {
      const pdata = base.add(pdataRva);
      const count = Math.floor(pdataSize / 12);
      for (let i = 0; i < count; i++) {
        const e = pdata.add(i * 12);
        funcs.push([e.readU32(), e.add(4).readU32()]);
      }
    }
    const findFuncStartRva = (rva) => {
      let lo = 0;
      let hi = funcs.length - 1;
      while (lo <= hi) {
        const mid = (lo + hi) >> 1;
        const [s, e] = funcs[mid];
        if (rva < s) hi = mid - 1;
        else if (rva >= e) lo = mid + 1;
        else return s;
      }
      return null;
    };

    const rdataRanges = mod.enumerateRanges('r--');
    const execRanges = mod.enumerateRanges('r-x');
    const iidAddrs = [];
    for (const r of rdataRanges) {
      try {
        for (const m of Memory.scanSync(r.base, r.size, IID_ICOREWEBVIEW2_PAT)) {
          iidAddrs.push(m.address);
        }
      } catch (_e) {}
    }
    if (iidAddrs.length === 0) {
      return { ok: false, error: unsupported('IID_ICoreWebView2 signature not found in EmbeddedBrowserWebView.dll') };
    }

    const targetNums = new Set(iidAddrs.map(a => BigInt(a.toString())));
    for (const iidAddr of iidAddrs) {
      const pPat = ptrToScanPattern(iidAddr);
      for (const r of rdataRanges) {
        try {
          for (const m of Memory.scanSync(r.base, r.size, pPat)) {
            const slotAddr = BigInt(m.address.toString());
            for (const back of [0n, 8n, 16n, 24n]) targetNums.add(slotAddr - back);
          }
        } catch (_e) {}
      }
    }

    const ripPats = [
      { pat: '48 8d 05', len: 7 }, { pat: '48 8d 0d', len: 7 }, { pat: '48 8d 15', len: 7 },
      { pat: '48 8d 1d', len: 7 }, { pat: '48 8d 35', len: 7 }, { pat: '48 8d 3d', len: 7 },
      { pat: '4c 8d 05', len: 7 }, { pat: '4c 8d 0d', len: 7 }, { pat: '4c 8d 15', len: 7 },
      { pat: 'f3 0f 6f 05', len: 8 }, { pat: 'f3 0f 6f 0d', len: 8 }, { pat: 'f3 0f 6f 15', len: 8 },
    ];
    const qiFuncAddrs = new Set();
    for (const r of execRanges) {
      for (const rp of ripPats) {
        try {
          for (const m of Memory.scanSync(r.base, r.size, rp.pat)) {
            const insn = m.address;
            try {
              const disp = insn.add(rp.len - 4).readS32();
              const target = BigInt(insn.add(rp.len).toString()) + BigInt(disp);
              if (targetNums.has(target)) {
                const rva = Number(BigInt(insn.toString()) - BigInt(base.toString()));
                const fnStartRva = findFuncStartRva(rva);
                if (fnStartRva !== null) {
                  qiFuncAddrs.add(base.add(fnStartRva).toString().toLowerCase());
                }
              }
            } catch (_e) {}
          }
        } catch (_e) {}
      }
    }

    const vtables = [];
    const seenVtbls = new Set();
    for (const r of rdataRanges) {
      for (const qf of qiFuncAddrs) {
        const qfPat = ptrToScanPattern(qf);
        try {
          for (const m of Memory.scanSync(r.base, r.size, qfPat)) {
            if ((m.address.toUInt32() & 7) !== 0) continue;
            const key = m.address.toString().toLowerCase();
            if (seenVtbls.has(key)) continue;
            try {
              const s1 = m.address.add(8).readPointer();
              const s2 = m.address.add(16).readPointer();
              const r1 = Process.findRangeByAddress(s1);
              const r2 = Process.findRangeByAddress(s2);
              if (r1 && r1.protection.includes('x') && r2 && r2.protection.includes('x')) {
                seenVtbls.add(key);
                vtables.push(m.address);
              }
            } catch (_e) {}
          }
        } catch (_e) {}
      }
    }
    return { ok: true, vtables };
  }

  function findHeapCandidateInstances(vtables) {
    const ranges = Process.enumerateRanges({ protection: 'rw-', coalesce: false });
    const hits = [];
    const seen = new Set();
    for (const vtbl of vtables) {
      const pattern = ptrToScanPattern(vtbl);
      for (const r of ranges) {
        if (r.size < 16 || r.size > 32 * 1024 * 1024) continue;
        let matches = [];
        try {
          matches = Memory.scanSync(r.base, r.size, pattern);
        } catch (_e) {
          continue;
        }
        for (const m of matches) {
          if ((m.address.toUInt32() & 7) === 0) {
            const k = m.address.toString().toLowerCase();
            if (!seen.has(k)) {
              seen.add(k);
              hits.push(m.address);
              if (hits.length >= 128) return hits;
            }
          }
        }
      }
    }
    return hits;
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

  function buildExecCompletedHandler(onDone) {
    const entry = { keepAlive: [] };
    const qi = new NativeCallback((thisPtr, _riid, ppv) => {
      ppv.writePointer(thisPtr);
      return 0;
    }, 'int32', ['pointer', 'pointer', 'pointer']);
    const addRef = new NativeCallback(_thisPtr => 2, 'uint32', ['pointer']);
    const release = new NativeCallback(_thisPtr => 1, 'uint32', ['pointer']);
    const invoke = new NativeCallback((_thisPtr, hr, jsonPtr) => {
      const jsonStr = jsonPtr.isNull() ? null : jsonPtr.readUtf16String();
      activeHandlers.delete(entry);
      onDone(hr, jsonStr);
      return 0;
    }, 'int32', ['pointer', 'int32', 'pointer']);

    const vtbl = Memory.alloc(4 * Process.pointerSize);
    vtbl.writePointer(qi);
    vtbl.add(8).writePointer(addRef);
    vtbl.add(16).writePointer(release);
    vtbl.add(24).writePointer(invoke);
    const obj = Memory.alloc(Process.pointerSize);
    obj.writePointer(vtbl);
    entry.keepAlive = [qi, addRef, release, invoke, vtbl, obj];
    activeHandlers.add(entry);
    return { obj, entry };
  }

  function readCoreWebView2Source(corePtr) {
    const cv = corePtr.readPointer();
    const getSource = new NativeFunction(cv.add(4 * 8).readPointer(), 'int32', ['pointer', 'pointer']);
    const uriBuf = Memory.alloc(8);
    uriBuf.writePointer(ptr(0));
    const hr = getSource(corePtr, uriBuf);
    const strPtr = uriBuf.readPointer();
    if (hr !== 0 || strPtr.isNull()) {
      return null;
    }
    const url = strPtr.readUtf16String() || '';
    CoTaskMemFree(strPtr);
    return url;
  }

  function enumerateLiveWebViews() {
    const hwnd = findHostUiWindow();
    if (!hwnd) {
      return { ok: false, error: unsupported('No host window found in target process') };
    }
    const resolved = resolveCoreWebView2Vtables();
    if (!resolved.ok) return resolved;
    const candidates = findHeapCandidateInstances(resolved.vtables);
    if (candidates.length === 0) {
      return { ok: true, hwnd, views: [] };
    }

    const views = marshalToUiThread(hwnd, () => {
      const dedup = new Map();
      const outPtr = Memory.alloc(8);
      for (const obj of candidates) {
        let vtbl;
        try {
          vtbl = obj.readPointer();
        } catch (_e) {
          continue;
        }
        const qi = new NativeFunction(vtbl.readPointer(), 'int32', ['pointer', 'pointer', 'pointer']);
        outPtr.writePointer(ptr(0));
        const hr = qi(obj, IID_ICOREWEBVIEW2_BUF, outPtr);
        const corePtr = outPtr.readPointer();
        if (hr !== 0 || corePtr.isNull()) continue;

        const cv = corePtr.readPointer();
        const relFn = new NativeFunction(cv.add(16).readPointer(), 'uint32', ['pointer']);
        const key = corePtr.toString().toLowerCase();
        if (!dedup.has(key)) {
          const url = readCoreWebView2Source(corePtr);
          if (url !== null) {
            dedup.set(key, { core_ptr: key, url, title: url });
          }
        }
        relFn(corePtr);
      }
      return Array.from(dedup.values());
    });
    return { ok: true, hwnd, views };
  }

  function invokeExecuteScript(hwnd, corePtrStr, expectedUrl, scriptText, callback) {
    const status = marshalToUiThread(hwnd, () => {
      const corePtr = ptr(corePtrStr);
      const url = readCoreWebView2Source(corePtr);
      if (url === null || url !== expectedUrl) {
        return { matched: false };
      }
      const cv = corePtr.readPointer();
      const execFn = new NativeFunction(cv.add(29 * 8).readPointer(), 'int32', ['pointer', 'pointer', 'pointer']);
      const ws = Memory.allocUtf16String(scriptText);
      const handler = buildExecCompletedHandler(callback);
      const hr = execFn(corePtr, ws, handler.obj);
      if (hr !== 0) {
        activeHandlers.delete(handler.entry);
      }
      return { matched: true, hr };
    });
    return status;
  }

  rpc.exports = {
    targets() {
      try {
        const res = enumerateLiveWebViews();
        if (!res.ok) return res.error;
        return { ok: true, value: res.views };
      } catch (e) {
        return failure('connection', 'NotExecuted', String(e && e.message ? e.message : e));
      }
    },

    evaluate(corePtrStr, expectedUrl, source, timeoutMs) {
      return new Promise((resolve) => {
        let finished = false;
        const finish = (payload) => {
          if (finished) return;
          finished = true;
          resolve(payload);
        };

        try {
          const live = enumerateLiveWebViews();
          if (!live.ok) {
            finish(live.error);
            return;
          }
          const found = live.views.find(v => v.core_ptr === String(corePtrStr).toLowerCase() && v.url === expectedUrl);
          if (!found) {
            finish(failure('target_not_found', 'NotExecuted', 'WebView2 target changed; run targets again'));
            return;
          }

          const hwnd = live.hwnd;
          const token = `wv2_${Date.now()}_${Math.random().toString(16).slice(2)}`;
          const tokenLit = JSON.stringify(token);
          const kickSource = `(() => {
  const reg = globalThis.__injectra_wv2 || (globalThis.__injectra_wv2 = Object.create(null));
  const slot = reg[${tokenLit}] = { done: false };
  Promise.resolve().then(() => (${source})).then(
    (val) => {
      try {
        const normalized = val === undefined ? null : val;
        JSON.stringify(normalized);
        slot.payload = { done: true, ok: true, value: normalized };
      } catch (serErr) {
        slot.payload = {
          done: true,
          ok: false,
          kind: 'result_encoding',
          message: 'WebView2 evaluation result is not JSON-serializable: ' + String(serErr && serErr.message ? serErr.message : serErr),
        };
      }
      slot.done = true;
    },
    (err) => {
      slot.payload = {
        done: true,
        ok: false,
        kind: 'execution',
        message: String(err && err.message ? err.message : err),
      };
      slot.done = true;
    }
  );
  return true;
})()`;

          const pollSource = `(() => {
  const reg = globalThis.__injectra_wv2;
  if (!reg) return { missing: true };
  const slot = reg[${tokenLit}];
  if (!slot) return { missing: true };
  if (!slot.done) return { done: false };
  delete reg[${tokenLit}];
  return slot.payload;
})()`;

          const deadline = Date.now() + (typeof timeoutMs === 'number' && timeoutMs > 0 ? timeoutMs : 15000);
          let pollInFlight = false;

          const schedulePoll = () => {
            if (finished) return;
            if (Date.now() >= deadline) {
              finish(failure('timeout', 'Unknown', 'Timed out waiting for WebView2 ExecuteScript result'));
              return;
            }
            if (pollInFlight) {
              setTimeout(schedulePoll, 25);
              return;
            }
            pollInFlight = true;
            try {
              const st = invokeExecuteScript(hwnd, found.core_ptr, expectedUrl, pollSource, (cbHr, cbJson) => {
                pollInFlight = false;
                if (finished) return;
                if (cbHr !== 0) {
                  finish(failure('execution', 'Unknown', `WebView2 poll failed with HRESULT 0x${(cbHr >>> 0).toString(16)}`));
                  return;
                }
                let parsed = null;
                try {
                  parsed = cbJson ? JSON.parse(cbJson) : null;
                } catch (e) {
                  finish(failure('protocol', 'Unknown', `Invalid WebView2 JSON response: ${e}`));
                  return;
                }
                if (!parsed || parsed.missing) {
                  finish(failure('execution', 'Unknown', 'WebView2 execution slot vanished during navigation or reload'));
                  return;
                }
                if (!parsed.done) {
                  setTimeout(schedulePoll, 25);
                  return;
                }
                if (parsed.ok) {
                  finish({ ok: true, value: parsed.value === undefined ? null : parsed.value });
                } else {
                  finish(failure(parsed.kind || 'execution', 'Executed', parsed.message || 'WebView2 execution failed'));
                }
              });
              if (!st.matched) {
                pollInFlight = false;
                finish(failure('target_not_found', 'Unknown', 'WebView2 target navigated or closed during evaluation'));
              } else if (st.hr !== 0) {
                pollInFlight = false;
                finish(failure('execution', 'Unknown', `WebView2 poll rejected with HRESULT 0x${(st.hr >>> 0).toString(16)}`));
              }
            } catch (e) {
              pollInFlight = false;
              finish(failure('connection', 'Unknown', String(e && e.message ? e.message : e)));
            }
          };

          const kick = invokeExecuteScript(hwnd, found.core_ptr, expectedUrl, kickSource, (cbHr, cbJson) => {
            if (finished) return;
            if (cbHr !== 0) {
              finish(failure('execution', 'Executed', `WebView2 ExecuteScript failed with HRESULT 0x${(cbHr >>> 0).toString(16)}`));
              return;
            }
            if (cbJson !== 'true') {
              finish(failure('execution', 'Executed', 'WebView2 ExecuteScript failed to compile or initialize payload'));
              return;
            }
            setTimeout(schedulePoll, 15);
          });

          if (!kick.matched) {
            finish(failure('target_not_found', 'NotExecuted', 'WebView2 target changed; run targets again'));
          } else if (kick.hr !== 0) {
            finish(failure('execution', 'NotExecuted', `WebView2 ExecuteScript rejected with HRESULT 0x${(kick.hr >>> 0).toString(16)}`));
          }
        } catch (e) {
          finish(failure('connection', 'Unknown', String(e && e.message ? e.message : e)));
        }
      });
    },
  };
}
