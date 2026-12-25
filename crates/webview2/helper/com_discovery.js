// Dynamic IID_ICoreWebView2 vtable & live COM instance discovery with per-module caching.

function createComDiscovery(ui) {
  const IID_ICOREWEBVIEW2_BYTES = [
    0xcb, 0xea, 0xec, 0x76, 0x62, 0x04, 0x94, 0x4d,
    0xac, 0x83, 0x42, 0x3a, 0x67, 0x93, 0x77, 0x5e,
  ];
  const IID_ICOREWEBVIEW2_PAT = IID_ICOREWEBVIEW2_BYTES.map((b) => b.toString(16).padStart(2, '0')).join(' ');
  const IID_ICOREWEBVIEW2_BUF = (() => {
    const b = Memory.alloc(16);
    for (let i = 0; i < 16; i++) b.add(i).writeU8(IID_ICOREWEBVIEW2_BYTES[i]);
    return b;
  })();

  let cachedVtables = null;
  let cachedLive = null;

  function ptrToScanPattern(ptrVal) {
    let x = BigInt(ptrVal.toString());
    const bytes = [];
    for (let i = 0; i < 8; i++) {
      bytes.push(Number(x & 0xffn).toString(16).padStart(2, '0'));
      x >>= 8n;
    }
    return bytes.join(' ');
  }

  function resolveCoreWebView2Vtables() {
    const mod = Process.findModuleByName('EmbeddedBrowserWebView.dll');
    if (!mod) {
      return { ok: false, error: unsupported('EmbeddedBrowserWebView.dll is not loaded in target process') };
    }
    const cacheKey = `${mod.base.toString().toLowerCase()}:${mod.size}`;
    if (cachedVtables && cachedVtables.key === cacheKey) {
      return { ok: true, vtables: cachedVtables.vtables };
    }
    const base = mod.base;
    const peOff = base.add(0x3c).readU32();
    const optOff = base.add(peOff + 24);
    const optMagic = optOff.readU16();
    if (optMagic !== 0x20b) {
      return { ok: false, error: unsupported(`EmbeddedBrowserWebView.dll is not PE32+ (magic 0x${optMagic.toString(16)})`) };
    }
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

    const targetNums = new Set(iidAddrs.map((a) => BigInt(a.toString())));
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
    cachedVtables = { key: cacheKey, vtables };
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
    ui.CoTaskMemFree(strPtr);
    return url;
  }

  function enumerateLiveWebViews() {
    const hwnd = ui.findHostUiWindow();
    if (!hwnd) {
      return { ok: false, error: unsupported('No host window found in target process') };
    }
    const resolved = resolveCoreWebView2Vtables();
    if (!resolved.ok) return resolved;
    const candidates = findHeapCandidateInstances(resolved.vtables);
    if (candidates.length === 0) {
      cachedLive = { ok: true, hwnd, views: [] };
      return cachedLive;
    }

    const views = ui.marshalToUiThread(hwnd, () => {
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
    cachedLive = { ok: true, hwnd, views };
    return cachedLive;
  }

  function getCachedOrEnumerate(corePtrStr, expectedUrl) {
    const wanted = String(corePtrStr).toLowerCase();
    if (cachedLive && cachedLive.ok) {
      const hit = cachedLive.views.find((v) => v.core_ptr === wanted && v.url === expectedUrl);
      if (hit) {
        return { ok: true, hwnd: cachedLive.hwnd, view: hit };
      }
    }
    const fresh = enumerateLiveWebViews();
    if (!fresh.ok) return fresh;
    const hit = fresh.views.find((v) => v.core_ptr === wanted && v.url === expectedUrl);
    if (!hit) {
      return { ok: false, error: failure('target_not_found', 'WebView2 target changed; run targets again', 'NotExecuted') };
    }
    return { ok: true, hwnd: fresh.hwnd, view: hit };
  }

  return { enumerateLiveWebViews, getCachedOrEnumerate, readCoreWebView2Source };
}
