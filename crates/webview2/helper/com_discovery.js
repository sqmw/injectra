// Dynamic IID_ICoreWebView2 vtable & live COM instance discovery with per-module caching,
// multi-STA thread probing, crash-safe candidate filtering, and real DocumentTitle retrieval.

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

  // Official Microsoft WebView2.h ICoreWebView2Vtbl slots (frozen COM ABI):
  // 0: QueryInterface, 1: AddRef, 2: Release, 4: get_Source, 29: ExecuteScript, 48: get_DocumentTitle
  const SLOT_GET_SOURCE = 4;
  const SLOT_EXECUTE_SCRIPT = 29;
  const SLOT_GET_DOCUMENT_TITLE = 48;

  const HEAP_SCAN_CHUNK_BYTES = 16 * 1024 * 1024;
  const MAX_RANGE_SCAN_BYTES = 256 * 1024 * 1024;
  const MAX_HEAP_CANDIDATES = 512;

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
      return { ok: true, vtables: cachedVtables.vtables, vtblSet: cachedVtables.vtblSet };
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

    const modStart = BigInt(base.toString());
    const modEnd = modStart + BigInt(mod.size);
    const isExecInModule = (fnPtr) => {
      const addr = BigInt(fnPtr.toString());
      if (addr < modStart || addr >= modEnd) return false;
      const r = Process.findRangeByAddress(fnPtr);
      return Boolean(r && r.protection.includes('x'));
    };

    const allVtables = [];
    const strictVtables = [];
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
                allVtables.push(m.address);
                try {
                  const s4 = m.address.add(SLOT_GET_SOURCE * 8).readPointer();
                  const s29 = m.address.add(SLOT_EXECUTE_SCRIPT * 8).readPointer();
                  const s48 = m.address.add(SLOT_GET_DOCUMENT_TITLE * 8).readPointer();
                  if (
                    !s4.equals(s29) &&
                    isExecInModule(s4) &&
                    isExecInModule(s29) &&
                    isExecInModule(s48)
                  ) {
                    strictVtables.push(m.address);
                  }
                } catch (_e) {}
              }
            } catch (_e) {}
          }
        } catch (_e) {}
      }
    }
    const vtables = strictVtables.length > 0 ? strictVtables : allVtables;
    const vtblSet = new Set(vtables.map((v) => v.toString().toLowerCase()));
    cachedVtables = { key: cacheKey, vtables, vtblSet };
    return { ok: true, vtables, vtblSet };
  }

  function buildVtableScanPatterns(vtables) {
    if (vtables.length <= 2) {
      return vtables.map((v) => ({ pattern: ptrToScanPattern(v), exact: true }));
    }
    const groupByPrefix = (wildcardPrefixBytes) => {
      const buckets = new Map();
      for (const v of vtables) {
        const full = ptrToScanPattern(v).split(' ');
        const suffix = full.slice(wildcardPrefixBytes).join(' ');
        const bucket = buckets.get(suffix);
        if (bucket) bucket.push(v);
        else buckets.set(suffix, [v]);
      }
      return buckets;
    };
    // Prefer 64 KiB buckets (6 fixed bytes) when <= 2 passes; otherwise 16 MiB buckets (5 fixed bytes, typically 1 pass).
    const buckets6 = groupByPrefix(2);
    const chosen = buckets6.size <= 2 ? { buckets: buckets6, wildcards: '?? ??' } : { buckets: groupByPrefix(3), wildcards: '?? ?? ??' };
    const plans = [];
    for (const [suffix, items] of chosen.buckets.entries()) {
      if (items.length === 1) {
        plans.push({ pattern: ptrToScanPattern(items[0]), exact: true });
      } else {
        plans.push({ pattern: `${chosen.wildcards} ${suffix}`, exact: false });
      }
    }
    return plans;
  }

  function buildModuleBounds() {
    const bounds = [];
    for (const m of Process.enumerateModules()) {
      const start = BigInt(m.base.toString());
      bounds.push([start, start + BigInt(m.size)]);
    }
    bounds.sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0));
    return bounds;
  }

  function overlapsModule(rangeBase, rangeSize, modBounds) {
    const start = BigInt(rangeBase.toString());
    const end = start + BigInt(rangeSize);
    let lo = 0;
    let hi = modBounds.length - 1;
    while (lo <= hi) {
      const mid = (lo + hi) >> 1;
      const [mStart, mEnd] = modBounds[mid];
      if (end <= mStart) hi = mid - 1;
      else if (start >= mEnd) lo = mid + 1;
      else return true;
    }
    return false;
  }

  function clusterHeapCandidates(hits, vtablesCount) {
    if (hits.length === 0) return [];
    const sorted = hits
      .map((addr) => ({ addr, num: BigInt(addr.toString()) }))
      .sort((a, b) => (a.num < b.num ? -1 : a.num > b.num ? 1 : 0));

    // A live EmbeddedBrowserWebView CoreWebView2 C++ instance implements ICoreWebView2 plus
    // ICoreWebView2_2..N via multiple inheritance, placing >=2 distinct vtable pointers inside
    // one <=0x200-byte object layout. Lone stray pointers (e.g. .NET RCW/copied/freed slots)
    // lack sibling sub-interface vtables and must never be passed to QueryInterface/Release.
    const CLUSTER_SPAN = 0x200n;
    const clusters = [];
    for (const item of sorted) {
      const last = clusters.length > 0 ? clusters[clusters.length - 1] : null;
      if (last && item.num - last.baseNum <= CLUSTER_SPAN) {
        last.items.push(item);
      } else {
        clusters.push({ baseNum: item.num, items: [item] });
      }
    }

    if (vtablesCount >= 2) {
      const confirmed = [];
      for (const c of clusters) {
        if (c.items.length < 2) continue;
        const distinctVtbls = new Set();
        for (const it of c.items) {
          try {
            distinctVtbls.add(it.addr.readPointer().toString().toLowerCase());
          } catch (_e) {}
        }
        if (distinctVtbls.size >= 2) {
          confirmed.push(c.items[0].addr);
        }
      }
      return confirmed;
    }
    return clusters.map((c) => c.items[0].addr);
  }

  function findHeapCandidateInstances(vtables, vtblSet) {
    const ranges = Process.enumerateRanges({ protection: 'rw-', coalesce: false });
    const modBounds = buildModuleBounds();
    const privateRanges = [];
    for (const r of ranges) {
      // Live COM objects reside on private anonymous heaps, never inside image-backed DLL/EXE sections.
      if (r.size < 16 || (r.file && r.file.path) || overlapsModule(r.base, r.size, modBounds)) continue;
      privateRanges.push(r);
    }
    const plans = buildVtableScanPatterns(vtables);
    const hits = [];
    const seen = new Set();
    for (const plan of plans) {
      for (const r of privateRanges) {
        const limit = Math.min(r.size, MAX_RANGE_SCAN_BYTES);
        for (let offset = 0; offset < limit; offset += HEAP_SCAN_CHUNK_BYTES) {
          const chunkSize = Math.min(HEAP_SCAN_CHUNK_BYTES, limit - offset);
          let matches = [];
          try {
            matches = Memory.scanSync(r.base.add(offset), chunkSize, plan.pattern);
          } catch (_e) {
            continue;
          }
          for (const m of matches) {
            if ((m.address.toUInt32() & 7) !== 0) continue;
            if (!plan.exact) {
              let actualVtbl;
              try {
                actualVtbl = m.address.readPointer().toString().toLowerCase();
              } catch (_e) {
                continue;
              }
              if (!vtblSet.has(actualVtbl)) continue;
            }
            const k = m.address.toString().toLowerCase();
            if (!seen.has(k)) {
              seen.add(k);
              hits.push(m.address);
              if (hits.length >= MAX_HEAP_CANDIDATES) {
                return clusterHeapCandidates(hits, vtables.length);
              }
            }
          }
        }
      }
    }
    return clusterHeapCandidates(hits, vtables.length);
  }

  function readCoreWebView2BstrProp(corePtr, slotIndex) {
    try {
      const cv = corePtr.readPointer();
      const fnPtr = cv.add(slotIndex * 8).readPointer();
      const range = Process.findRangeByAddress(fnPtr);
      if (!range || !range.protection.includes('x')) {
        return null;
      }
      const getter = new NativeFunction(fnPtr, 'int32', ['pointer', 'pointer']);
      const strBuf = Memory.alloc(8);
      strBuf.writePointer(ptr(0));
      const hr = getter(corePtr, strBuf);
      const strPtr = strBuf.readPointer();
      if (hr !== 0 || strPtr.isNull()) {
        return null;
      }
      const value = strPtr.readUtf16String() || '';
      ui.CoTaskMemFree(strPtr);
      return value;
    } catch (_e) {
      return null;
    }
  }

  function readCoreWebView2Source(corePtr) {
    return readCoreWebView2BstrProp(corePtr, SLOT_GET_SOURCE);
  }

  function readCoreWebView2Title(corePtr) {
    return readCoreWebView2BstrProp(corePtr, SLOT_GET_DOCUMENT_TITLE);
  }

  function probeCandidatesOnUiThread(hwnd, tid, candidates, vtblSet, alreadyFound, claimedCandidates) {
    return ui.marshalToUiThread(hwnd, () => {
      const found = [];
      const outPtr = Memory.alloc(8);
      for (const obj of candidates) {
        const objKey = obj.toString().toLowerCase();
        if (claimedCandidates.has(objKey)) {
          continue;
        }
        let corePtr = ptr(0);
        let relFn = null;
        try {
          const vtbl = obj.readPointer();
          if (!vtblSet.has(vtbl.toString().toLowerCase())) {
            continue;
          }
          const qiPtr = vtbl.readPointer();
          const qi = new NativeFunction(qiPtr, 'int32', ['pointer', 'pointer', 'pointer']);
          outPtr.writePointer(ptr(0));
          const hr = qi(obj, IID_ICOREWEBVIEW2_BUF, outPtr);
          corePtr = outPtr.readPointer();
          if (hr !== 0 || corePtr.isNull()) {
            corePtr = ptr(0);
            continue;
          }
          const coreRange = Process.findRangeByAddress(corePtr);
          if (!coreRange || !coreRange.protection.includes('r')) {
            corePtr = ptr(0);
            continue;
          }
          const cv = corePtr.readPointer();
          const relPtr = cv.add(16).readPointer();
          relFn = new NativeFunction(relPtr, 'uint32', ['pointer']);
          const key = corePtr.toString().toLowerCase();
          if (!alreadyFound.has(key)) {
            const url = readCoreWebView2Source(corePtr);
            if (url !== null) {
              const docTitle = readCoreWebView2Title(corePtr);
              const title = docTitle && docTitle.length > 0 ? docTitle : url;
              alreadyFound.add(key);
              claimedCandidates.add(objKey);
              found.push({ core_ptr: key, url, title, hwnd, tid });
            }
          } else {
            claimedCandidates.add(objKey);
          }
        } catch (_e) {
          // Ignore stale/false-positive heap hits (e.g. .NET RCW/freed native blocks) cleanly.
        } finally {
          if (relFn && !corePtr.isNull()) {
            try {
              relFn(corePtr);
            } catch (_e) {}
          }
        }
      }
      return found;
    });
  }

  function enumerateLiveWebViews() {
    const uiThreads = ui.findHostUiWindowsByThread();
    if (uiThreads.length === 0) {
      return { ok: false, error: unsupported('No host window found in target process') };
    }
    const resolved = resolveCoreWebView2Vtables();
    if (!resolved.ok) return resolved;
    const candidates = findHeapCandidateInstances(resolved.vtables, resolved.vtblSet);
    if (candidates.length === 0) {
      cachedLive = { ok: true, views: [] };
      return cachedLive;
    }

    const hostThreads = uiThreads.filter((t) => t.childScore > 0);
    const fallbackThreads = uiThreads.filter((t) => t.childScore === 0 && !t.auxiliary);
    const primaryBatch = hostThreads.length > 0 ? hostThreads : fallbackThreads.length > 0 ? fallbackThreads : uiThreads;

    const views = [];
    const seenKeys = new Set();
    const claimedCandidates = new Set();
    let lastUiError = null;
    const probeBatch = (batch) => {
      for (const threadWin of batch) {
        try {
          const discovered = probeCandidatesOnUiThread(
            threadWin.hwnd,
            threadWin.tid,
            candidates,
            resolved.vtblSet,
            seenKeys,
            claimedCandidates,
          );
          for (const v of discovered) views.push(v);
        } catch (err) {
          lastUiError = err;
        }
      }
    };

    probeBatch(primaryBatch);
    if (views.length === 0 && hostThreads.length > 0 && fallbackThreads.length > 0) {
      probeBatch(fallbackThreads);
    }
    if (views.length === 0 && lastUiError) {
      return {
        ok: false,
        error: failure('connection', String(lastUiError && lastUiError.message ? lastUiError.message : lastUiError), 'NotExecuted'),
      };
    }
    cachedLive = { ok: true, views };
    return cachedLive;
  }

  function getCachedOrEnumerate(corePtrStr, expectedUrl) {
    const wanted = String(corePtrStr).toLowerCase();
    if (cachedLive && cachedLive.ok) {
      const hit = cachedLive.views.find((v) => v.core_ptr === wanted && v.url === expectedUrl);
      if (hit) {
        return { ok: true, hwnd: hit.hwnd, view: hit };
      }
    }
    const fresh = enumerateLiveWebViews();
    if (!fresh.ok) return fresh;
    const hit = fresh.views.find((v) => v.core_ptr === wanted && v.url === expectedUrl);
    if (!hit) {
      return { ok: false, error: failure('target_not_found', 'WebView2 target changed; run targets again', 'NotExecuted') };
    }
    return { ok: true, hwnd: hit.hwnd, view: hit };
  }

  return { enumerateLiveWebViews, getCachedOrEnumerate, readCoreWebView2Source, readCoreWebView2Title };
}
