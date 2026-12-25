// Pinned ICoreWebView2::ExecuteScript dispatcher with COM-compliant refcounting
// and graceful native callback drain on view teardown or agent shutdown.

function createComExecutor(ui, discovery) {
  // IID_IUnknown = {00000000-0000-0000-C000-000000000046}
  const IID_IUNKNOWN_BYTES = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46,
  ];
  // IID_ICoreWebView2ExecuteScriptCompletedHandler = {49511172-CC67-4BCA-9923-137112F4C4CC}
  const IID_EXEC_HANDLER_BYTES = [
    0x72, 0x11, 0x51, 0x49, 0x67, 0xcc, 0xca, 0x4b,
    0x99, 0x23, 0x13, 0x71, 0x12, 0xf4, 0xc4, 0xcc,
  ];
  const E_NOINTERFACE = -2147467262; // 0x80004002
  const E_ABORT = -2147467260;       // 0x80004004

  const activeHandlers = new Set();
  let pinned = false;
  let shutdownRequested = false;

  function guidMatches(riidPtr, expectedBytes) {
    if (riidPtr.isNull()) return false;
    try {
      for (let i = 0; i < 16; i++) {
        if (riidPtr.add(i).readU8() !== expectedBytes[i]) return false;
      }
      return true;
    } catch (_e) {
      return false;
    }
  }

  function totalPending() {
    const uiPending = typeof ui.pendingUiCallbacks === 'function' ? ui.pendingUiCallbacks() : 0;
    return activeHandlers.size + uiPending;
  }

  function ensurePinned() {
    if (!pinned && typeof Script !== 'undefined' && typeof Script.pin === 'function') {
      Script.pin();
      pinned = true;
    }
  }

  function releasePinIfIdle() {
    if (shutdownRequested && pinned && totalPending() === 0 && typeof Script !== 'undefined' && typeof Script.unpin === 'function') {
      pinned = false;
      Script.unpin();
    }
  }

  if (typeof ui.setLifecycleHooks === 'function') {
    ui.setLifecycleHooks({
      onPinRequired: ensurePinned,
      onTrampolineDrained: releasePinIfIdle,
    });
  }

  function buildExecCompletedHandler(onDone) {
    ensurePinned();
    const entry = {
      keepAlive: [],
      refCount: 1,
      addRefSeen: false,
      invoked: false,
      completed: false,
    };

    const finalizeEntry = (aborted) => {
      if (entry.completed) return;
      entry.completed = true;
      activeHandlers.delete(entry);
      if (aborted && !entry.invoked) {
        try {
          onDone(E_ABORT, null);
        } catch (_e) {}
      }
      releasePinIfIdle();
    };

    const qi = new NativeCallback((thisPtr, riid, ppv) => {
      if (guidMatches(riid, IID_IUNKNOWN_BYTES) || guidMatches(riid, IID_EXEC_HANDLER_BYTES)) {
        entry.refCount += 1;
        entry.addRefSeen = true;
        ppv.writePointer(thisPtr);
        return 0;
      }
      ppv.writePointer(ptr(0));
      return E_NOINTERFACE;
    }, 'int32', ['pointer', 'pointer', 'pointer']);

    const addRef = new NativeCallback((_thisPtr) => {
      entry.refCount += 1;
      entry.addRefSeen = true;
      return entry.refCount;
    }, 'uint32', ['pointer']);

    const release = new NativeCallback((_thisPtr) => {
      if (entry.refCount > 0) entry.refCount -= 1;
      const remaining = entry.refCount;
      if (remaining === 0) {
        // View released the handler either after Invoke or during teardown without Invoke.
        finalizeEntry(!entry.invoked);
      }
      return remaining;
    }, 'uint32', ['pointer']);

    const invoke = new NativeCallback((_thisPtr, hr, jsonPtr) => {
      const jsonStr = jsonPtr.isNull() ? null : jsonPtr.readUtf16String();
      entry.invoked = true;
      try {
        onDone(hr, jsonStr);
      } finally {
        // If runtime never AddRef'd, retire immediately; otherwise wait for its Release() to drop refCount to 0.
        if (!entry.addRefSeen || entry.refCount <= 0) {
          finalizeEntry(false);
        }
      }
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

    function releaseCreatorRef() {
      if (entry.addRefSeen) {
        if (entry.refCount > 0) entry.refCount -= 1;
        if (entry.refCount === 0) {
          finalizeEntry(!entry.invoked);
        }
      }
    }

    function discardUnused() {
      entry.refCount = 0;
      finalizeEntry(false);
    }

    return { obj, entry, releaseCreatorRef, discardUnused };
  }

  function invokeExecuteScript(hwnd, corePtrStr, expectedUrl, scriptText, callback) {
    return ui.marshalToUiThread(hwnd, () => {
      const corePtr = ptr(corePtrStr);
      const url = discovery.readCoreWebView2Source(corePtr);
      if (url === null || url !== expectedUrl) {
        return { matched: false };
      }
      const cv = corePtr.readPointer();
      const execFn = new NativeFunction(cv.add(29 * 8).readPointer(), 'int32', ['pointer', 'pointer', 'pointer']);
      const ws = Memory.allocUtf16String(scriptText);
      const handler = buildExecCompletedHandler(callback);
      const hr = execFn(corePtr, ws, handler.obj);
      if (hr !== 0) {
        handler.discardUnused();
      } else {
        handler.releaseCreatorRef();
      }
      return { matched: true, hr };
    });
  }

  function evaluate(corePtrStr, expectedUrl, source, timeoutMs) {
    return new Promise((resolve) => {
      let finished = false;
      const finish = (payload) => {
        if (finished) return;
        finished = true;
        resolve(payload);
      };

      try {
        if (shutdownRequested) {
          finish(failure('connection', 'WebView2 agent is shutting down', 'NotExecuted'));
          return;
        }
        const resolved = discovery.getCachedOrEnumerate(corePtrStr, expectedUrl);
        if (!resolved.ok) {
          finish(resolved.error);
          return;
        }

        const hwnd = resolved.hwnd;
        const found = resolved.view;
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
          if (finished || shutdownRequested) return;
          if (Date.now() >= deadline) {
            finish(failure('timeout', 'Timed out waiting for WebView2 ExecuteScript result', 'Unknown'));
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
                finish(failure('execution', `WebView2 poll failed with HRESULT 0x${(cbHr >>> 0).toString(16)}`, 'Unknown'));
                return;
              }
              let parsed = null;
              try {
                parsed = cbJson ? JSON.parse(cbJson) : null;
              } catch (e) {
                finish(failure('protocol', `Invalid WebView2 JSON response: ${e}`, 'Unknown'));
                return;
              }
              if (!parsed || parsed.missing) {
                finish(failure('execution', 'WebView2 execution slot vanished during navigation or reload', 'Unknown'));
                return;
              }
              if (!parsed.done) {
                setTimeout(schedulePoll, 25);
                return;
              }
              if (parsed.ok) {
                finish({ ok: true, value: parsed.value === undefined ? null : parsed.value });
              } else {
                finish(failure(parsed.kind || 'execution', parsed.message || 'WebView2 execution failed', 'Executed'));
              }
            });
            if (!st.matched) {
              pollInFlight = false;
              finish(failure('target_not_found', 'WebView2 target navigated or closed during evaluation', 'Unknown'));
            } else if (st.hr !== 0) {
              pollInFlight = false;
              finish(failure('execution', `WebView2 poll rejected with HRESULT 0x${(st.hr >>> 0).toString(16)}`, 'Unknown'));
            }
          } catch (e) {
            pollInFlight = false;
            finish(failure('connection', String(e && e.message ? e.message : e), 'Unknown'));
          }
        };

        const kick = invokeExecuteScript(hwnd, found.core_ptr, expectedUrl, kickSource, (cbHr, cbJson) => {
          if (finished) return;
          if (cbHr !== 0) {
            finish(failure('execution', `WebView2 ExecuteScript failed with HRESULT 0x${(cbHr >>> 0).toString(16)}`, 'Executed'));
            return;
          }
          if (cbJson !== 'true') {
            finish(failure('execution', 'WebView2 ExecuteScript failed to compile or initialize payload', 'Executed'));
            return;
          }
          setTimeout(schedulePoll, 15);
        });

        if (!kick.matched) {
          finish(failure('target_not_found', 'WebView2 target changed; run targets again', 'NotExecuted'));
        } else if (kick.hr !== 0) {
          finish(failure('execution', `WebView2 ExecuteScript rejected with HRESULT 0x${(kick.hr >>> 0).toString(16)}`, 'NotExecuted'));
        }
      } catch (e) {
        finish(failure('connection', String(e && e.message ? e.message : e), 'Unknown'));
      }
    });
  }

  function shutdown() {
    shutdownRequested = true;
    releasePinIfIdle();
    const pending = totalPending();
    return { closed: pending === 0, pending };
  }

  function status() {
    const pending = totalPending();
    return { closed: pending === 0, pending };
  }

  return { evaluate, shutdown, status };
}
