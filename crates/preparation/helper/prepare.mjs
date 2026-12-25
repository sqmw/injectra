import fs from 'node:fs';
import fsp from 'node:fs/promises';
import path from 'node:path';
import crypto from 'node:crypto';
import { createRequire } from 'node:module';
import { execFileSync } from 'node:child_process';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { inspectMain, delegateSource, esmDelegateSource } from './entry.mjs';
import { builtinAsar as asar } from './archive.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const tools = createRequire(path.join(process.env.INJECTRA_PREPARATION_TOOLS, 'package.json'));
const acorn = tools('acorn');
const input = JSON.parse(fs.readFileSync(0, 'utf8'));

const hash = (b) => crypto.createHash('sha256').update(b).digest('hex');
const fileHash = (p) => hash(fs.readFileSync(p));
const relative = (p) =>
  typeof p === 'string' &&
  p.length > 0 &&
  !path.posix.isAbsolute(p) &&
  !p.includes('\\') &&
  !p.includes('\0') &&
  path.posix.normalize(p) === p &&
  !p.startsWith('../');
const samePath = (a, b) =>
  process.platform === 'win32'
    ? path.resolve(a).toLowerCase() === path.resolve(b).toLowerCase()
    : path.resolve(a) === path.resolve(b);
const sameBaseline = (a, b) => {
  const ak = Object.keys(a).sort();
  const bk = Object.keys(b).sort();
  return ak.length === bk.length && ak.every((k, i) => k === bk[i] && a[k] === b[k]);
};

function platformMac(op, app, payload = {}) {
  try {
    const r = JSON.parse(
      execFileSync('/usr/bin/python3', [path.join(here, 'platform.py'), op, app], {
        input: JSON.stringify(payload),
        encoding: 'utf8',
        maxBuffer: 8 * 1024 * 1024,
      }),
    );
    if (!r.ok) throw Error(r.message);
    return r.value;
  } catch (e) {
    if (e.stdout) {
      try {
        throw Error(JSON.parse(String(e.stdout)).message);
      } catch (parsed) {
        if (parsed instanceof SyntaxError) throw e;
        throw parsed;
      }
    }
    throw e;
  }
}

function validateArchiveEntries(node, prefix = '') {
  return Object.entries(node.files ?? {}).flatMap(([name, n]) => {
    const p = prefix ? prefix + '/' + name : name;
    if (!relative(p)) throw Error('Unsupported: unsafe archive path');
    if (n.link && !relative(n.link)) throw Error('Unsupported: unsafe archive symlink');
    return [{ path: p, node: n }, ...validateArchiveEntries(n, p)];
  });
}

function validateNoReservedNamespace(base, layout) {
  if (layout === 'asar') {
    const header = asar.getRawHeader(base).header;
    validateArchiveEntries(header);
    if (header.files?.['.injectra']) {
      throw Error('Unsupported: package already contains reserved .injectra namespace');
    }
  } else if (fs.existsSync(path.join(base, '.injectra'))) {
    throw Error('Unsupported: package already contains reserved .injectra namespace');
  }
}

function entryData(base, layout, file) {
  if (!relative(file)) throw Error('Unsupported: unsafe package entry');
  if (layout === 'asar') return asar.extractFile(base, file);
  const target = fs.realpathSync(path.join(base, file));
  if (!target.startsWith(fs.realpathSync(base) + path.sep)) {
    throw Error('Unsupported: entry resolves outside package');
  }
  return fs.readFileSync(target);
}

function buildReplacements(p, config) {
  const bootstrap = fs.readFileSync(path.join(here, 'bootstrap.cjs'));
  const evaluation = fs.readFileSync(path.join(here, 'evaluation.cjs'));
  const configBytes = Buffer.from(JSON.stringify(config));
  const entry = p.public.main_entry;
  const replacements = new Map([
    ['.injectra/bootstrap.cjs', bootstrap],
    ['.injectra/evaluation.cjs', evaluation],
    ['.injectra/config.json', configBytes],
  ]);
  if (p.strategy === 'main-delegate') {
    replacements.set('package.json', Buffer.from(JSON.stringify({ ...p.pkg, main: './.injectra/entry.cjs' }, null, 2) + '\n'));
    replacements.set('.injectra/entry.cjs', Buffer.from(delegateSource(entry)));
  } else if (p.strategy === 'esm-delegate') {
    replacements.set('package.json', Buffer.from(JSON.stringify({ ...p.pkg, main: './.injectra/entry.mjs' }, null, 2) + '\n'));
    replacements.set('.injectra/entry.mjs', Buffer.from(esmDelegateSource(entry)));
  } else {
    const requirePath = path.posix.relative(path.posix.dirname(entry), '.injectra/bootstrap.cjs');
    const addition =
      '\n;module.require(' +
      JSON.stringify(requirePath.startsWith('./') || requirePath.startsWith('../') ? requirePath : './' + requirePath) +
      ');\n';
    replacements.set(entry, Buffer.from(p.sourceText.slice(0, p.insert) + addition + p.sourceText.slice(p.insert)));
  }
  return replacements;
}

async function applyReplacements(dest, p, replacements) {
  if (p.public.layout === 'asar') {
    const stageRoot = path.join(path.dirname(dest), 'staged-replacements');
    await fsp.mkdir(stageRoot, { recursive: true });
    const list = [];
    let idx = 0;
    for (const [rel, bytes] of replacements) {
      const stagedPath = path.join(stageRoot, `${idx++}.bin`);
      await fsp.writeFile(stagedPath, bytes);
      list.push({ rel, staged_path: stagedPath, sha256: hash(bytes) });
    }
    return list;
  }
  const list = [];
  for (const [file, bytes] of replacements) {
    const out = path.join(dest, p.public.package_root, file);
    await fsp.mkdir(path.dirname(out), { recursive: true });
    await fsp.writeFile(out, bytes);
    list.push({ rel: file, sha256: hash(bytes) });
  }
  return list;
}

function planPayload(p, dataMode, signingPolicy) {
  const isDelegate = p.strategy === 'main-delegate' || p.strategy === 'esm-delegate';
  const reason =
    p.strategy === 'esm-delegate'
      ? 'Delegate original ESM main through .injectra/entry.mjs; preserve original entry bytes'
      : p.strategy === 'main-delegate'
      ? 'Delegate original main through host loader; preserve original entry bytes'
      : 'Load bootstrap after directives, preserving original CJS module identity';
  return {
    probe: p.public,
    data_mode: dataMode,
    changes: [
      {
        path: p.public.package_root + '/' + (isDelegate ? 'package.json' : p.public.main_entry),
        origin: 'injectra',
        reason,
        before: isDelegate ? p.packageHash : p.public.baseline['entry:' + p.public.main_entry],
        after: null,
      },
      {
        path: p.public.package_root + '/.injectra',
        origin: 'injectra',
        reason: 'Owned generic bootstrap and configuration',
        before: null,
        after: null,
      },
    ],
    signing_policy: signingPolicy,
  };
}

function buildReplacementChanges(p, staged) {
  const entry = p.public.main_entry;
  return staged.replacements.map(({ rel, sha256 }) => ({
    path: p.public.package_root + '/' + rel,
    origin: 'injectra',
    reason: rel === entry ? 'Bootstrap insertion after CJS directives' : 'Owned preparation resource',
    before:
      rel === 'package.json'
        ? staged.package_hash
        : rel === entry
        ? staged.baseline['entry:' + entry]
        : null,
    after: sha256,
  }));
}

// --- macOS .app adapter ---
const macOsAdapter = {
  signingPolicy: 'local ad-hoc with local-library entitlement; existing runtime and ASAR/fuses retained',
  async probe(source) {
    const app = fs.realpathSync(source);
    const description = platformMac('describe', app);
    const resources = path.join(app, 'Contents/Resources');
    const hasAsar = fs.existsSync(path.join(resources, 'app.asar'));
    const hasDirectory = fs.existsSync(path.join(resources, 'app/package.json'));
    if (hasAsar === hasDirectory) {
      throw Error('Unsupported: expected exactly one app.asar or directory package');
    }
    const layout = hasAsar ? 'asar' : 'directory';
    const packageRoot = hasAsar ? 'Contents/Resources/app.asar' : 'Contents/Resources/app';
    const base = path.join(app, packageRoot);
    validateNoReservedNamespace(base, layout);
    const packageBytes = entryData(base, layout, 'package.json');
    const pkg = JSON.parse(packageBytes.toString('utf8').replace(/^\uFEFF/, ''));
    const packageHash = hash(packageBytes);
    const entry = inspectMain(base, layout, pkg, { asar, acorn });
    const critical = [
      'Contents/Info.plist',
      'Contents/MacOS/' + description.info.CFBundleExecutable,
      'Contents/_CodeSignature/CodeResources',
      layout === 'asar' ? packageRoot : packageRoot + '/package.json',
    ];
    const baseline = Object.fromEntries(critical.map((p) => [p, fileHash(path.join(app, p))]));
    baseline['entry:' + entry.main] = hash(entry.bytes);
    if (entry.archive) baseline[path.relative(app, entry.archive)] = fileHash(entry.archive);
    const framework = path.join(app, description.electron_framework.executable);
    if (!fs.existsSync(framework)) throw Error('Unsupported: Electron Framework was not found');
    const digest = fs.readFileSync(framework).includes(Buffer.from('AGbevlPCksUGKNL8TSn7wGmJEuJsXb2A'));
    return {
      public: {
        source_app: app,
        executable: path.join(app, 'Contents/MacOS', description.info.CFBundleExecutable),
        bundle_id: description.info.CFBundleIdentifier,
        version: description.info.CFBundleShortVersionString,
        layout,
        package_root: packageRoot,
        main_entry: entry.main,
        sandboxed: description.sandboxed,
        baseline,
        integrity_digest: digest,
        entry_strategy: entry.strategy,
      },
      description,
      ...entry,
      pkg,
      packageHash,
    };
  },
  validateDataMode(p, dataMode) {
    if (dataMode === 'isolated' && p.public.sandboxed) {
      throw Error(
        'Unsupported: sandbox container isolation requires a supported target profile; select explicitly approved shared data',
      );
    }
  },
  async copyAndPrepareStage(p, dest) {
    const source = p.public.source_app;
    const allowed = new Set(p.description.sealed.map((rel) => 'Contents/' + rel));
    for (const rel of [
      'Contents/Info.plist',
      'Contents/_CodeSignature/CodeResources',
      'Contents/PkgInfo',
      'Contents/MacOS/' + p.description.info.CFBundleExecutable,
    ]) {
      allowed.add(rel);
    }
    const include = (rel) =>
      !rel ||
      allowed.has(rel) ||
      rel.startsWith('Contents/_CodeSignature/') ||
      [...allowed].some((entry) => entry.startsWith(rel + '/'));
    const excluded = [];
    await fsp.cp(source, dest, {
      recursive: true,
      dereference: false,
      verbatimSymlinks: true,
      preserveTimestamps: true,
      filter: (from) => {
        const rel = path.relative(source, from);
        const keep = include(rel);
        if (!keep) {
          excluded.push(rel);
          return false;
        }
        if (fs.lstatSync(from).isSymbolicLink() && !fs.realpathSync(from).startsWith(source + path.sep)) {
          throw Error('Unsupported: source symlink escapes application');
        }
        return true;
      },
    });
    const signing = platformMac('sign-nested', dest);
    return { excluded, extraStage: { signing_nested: signing.signed } };
  },
  async afterDirectoryWrite() {},
  async finish(p, dest, req) {
    const signing = platformMac('finish', dest, { asar_hash: req.asar_hash ?? null });
    const extraChanges = [];
    for (const signedPath of req.staged.signing_nested) {
      extraChanges.push({
        path: signedPath,
        origin: 'injectra',
        reason: 'Local test signing of nested native code',
        before: null,
        after: null,
      });
    }
    const exeRel = 'Contents/MacOS/' + p.description.info.CFBundleExecutable;
    extraChanges.push({
      path: exeRel,
      origin: 'injectra',
      reason: 'Local test signing of app executable',
      before: req.staged.baseline[exeRel],
      after: fileHash(path.join(dest, exeRel)),
    });
    extraChanges.push({
      path: 'Contents/Info.plist',
      origin: 'injectra',
      reason: 'Derived identity and integrity metadata',
      before: req.staged.baseline['Contents/Info.plist'],
      after: fileHash(path.join(dest, 'Contents/Info.plist')),
    });
    extraChanges.push({
      path: 'Contents/_CodeSignature',
      origin: 'injectra',
      reason: 'Local signing of outer and nested code; does not preserve vendor identity',
      before: null,
      after: null,
    });
    return { signing, extraChanges };
  },
};

// --- Windows directory / executable adapter ---
const WIN_SKIP_TOP = new Set(['Files', 'User Data', 'userdata', 'Crashpad', 'Cache', 'logs']);

function isAuxiliaryWinExe(name) {
  const lower = name.toLowerCase();
  return (
    lower.startsWith('unins') ||
    lower.startsWith('uninstall') ||
    lower === 'update.exe' ||
    lower === 'squirrel.exe' ||
    lower.endsWith('_executionstub.exe') ||
    lower.endsWith('_proxy.exe') ||
    lower.endsWith('_helper.exe') ||
    lower.endsWith('_launcher.exe') ||
    lower.endsWith('_guard.exe') ||
    lower.endsWith('_downloader.exe') ||
    lower.endsWith('_doctor.exe') ||
    lower.endsWith('cmd.exe') ||
    lower.includes('updater') ||
    lower.includes('crashpad') ||
    lower.includes('crash_handler') ||
    lower.includes('crash_reporter') ||
    lower.includes('dump_reporter') ||
    lower.includes('elevat')
  );
}

function findWindowsPackages(rootDir) {
  const found = [];
  function walk(dir, depth) {
    for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
      if (ent.isSymbolicLink()) continue;
      if (depth === 0 && WIN_SKIP_TOP.has(ent.name)) continue;
      const full = path.join(dir, ent.name);
      if (ent.isFile() && ent.name === 'app.asar') {
        found.push({ layout: 'asar', base: full, packageRoot: path.relative(rootDir, full).split(path.sep).join('/') });
      } else if (ent.isDirectory() && ent.name === 'app' && fs.existsSync(path.join(full, 'package.json'))) {
        found.push({ layout: 'directory', base: full, packageRoot: path.relative(rootDir, full).split(path.sep).join('/') });
      } else if (ent.isDirectory() && depth < 3) {
        walk(full, depth + 1);
      }
    }
  }
  walk(rootDir, 0);
  return found;
}

function selectWindowsExe(rootDir, componentDir, explicitExe) {
  if (explicitExe) return explicitExe;
  const rootStem = path.basename(rootDir).toLowerCase();
  const ranked = [];
  for (const [dirIdx, dir] of [componentDir, rootDir].entries()) {
    const exes = fs
      .readdirSync(dir, { withFileTypes: true })
      .filter((e) => e.isFile() && /\.exe$/i.test(e.name))
      .map((e) => e.name);
    for (const name of exes) {
      if (isAuxiliaryWinExe(name)) continue;
      const full = path.join(dir, name);
      const stem = path.parse(name).name.toLowerCase();
      ranked.push({ full, name, match: stem === rootStem ? 1 : 0, inComp: dirIdx === 0 ? 1 : 0, size: fs.statSync(full).size });
    }
  }
  ranked.sort((a, b) => b.match - a.match || b.inComp - a.inComp || b.size - a.size || a.name.localeCompare(b.name));
  if (ranked.length) return ranked[0].full;
  for (const dir of [componentDir, rootDir]) {
    const exes = fs
      .readdirSync(dir, { withFileTypes: true })
      .filter((e) => e.isFile() && /\.exe$/i.test(e.name))
      .map((e) => e.name)
      .sort();
    if (exes.length) return path.join(dir, exes[0]);
  }
  throw Error('Unsupported: no Windows host executable found');
}

function versionSortKey(dirPath) {
  const name = path.basename(dirPath);
  return name
    .split(/[^0-9]+/)
    .filter(Boolean)
    .map((part) => Number.parseInt(part, 10));
}

function compareVersionKeys(a, b) {
  const len = Math.max(a.length, b.length);
  for (let i = 0; i < len; i++) {
    const va = a[i] ?? -1;
    const vb = b[i] ?? -1;
    if (va !== vb) return vb - va;
  }
  return 0;
}

function selectWindowsPackage(packages) {
  if (!packages.length) {
    throw Error('Unsupported: expected app.asar or directory package under Windows target');
  }
  const byResources = new Map();
  for (const pkg of packages) {
    const resDir = path.dirname(pkg.base);
    const list = byResources.get(resDir) ?? [];
    list.push(pkg);
    byResources.set(resDir, list);
  }
  const candidates = [];
  for (const [resDir, list] of byResources.entries()) {
    if (list.length > 1) {
      throw Error('Unsupported: ambiguous app.asar and directory package in the same resources directory');
    }
    candidates.push({ pkg: list[0], resDir, key: versionSortKey(path.dirname(resDir)) });
  }
  candidates.sort((a, b) => compareVersionKeys(a.key, b.key) || b.resDir.localeCompare(a.resDir));
  return candidates[0].pkg;
}

const windowsAdapter = {
  signingPolicy:
    'Windows derived copy with PE INTEGRITY/ELECTRONASAR update when present; Authenticode signature on mutated binaries is not preserved',
  async probe(sourceInput) {
    const { hasIntegrityResource } = await import('./pe_integrity.mjs');
    const resolved = fs.realpathSync(sourceInput);
    const stat = fs.statSync(resolved);
    const sourceRoot = stat.isFile() ? path.dirname(resolved) : resolved;
    const explicitExe = stat.isFile() ? resolved : null;
    const packages = findWindowsPackages(sourceRoot);
    const { layout, base, packageRoot } = selectWindowsPackage(packages);
    validateNoReservedNamespace(base, layout);
    const componentDir = path.dirname(path.dirname(base));
    const executable = selectWindowsExe(sourceRoot, componentDir, explicitExe);
    const relExe = path.relative(sourceRoot, executable).split(path.sep).join('/');
    if (!relExe || relExe.startsWith('..') || path.isAbsolute(relExe)) {
      throw Error('Unsupported: executable outside target root');
    }
    const packageBytes = entryData(base, layout, 'package.json');
    const pkg = JSON.parse(packageBytes.toString('utf8').replace(/^\uFEFF/, ''));
    const packageHash = hash(packageBytes);
    const entry = inspectMain(base, layout, pkg, { asar, acorn });
    const baseline = {
      [relExe]: fileHash(executable),
      [layout === 'asar' ? packageRoot : packageRoot + '/package.json']: fileHash(
        layout === 'asar' ? base : path.join(base, 'package.json'),
      ),
      ['entry:' + entry.main]: hash(entry.bytes),
    };
    if (entry.archive) {
      baseline[path.relative(sourceRoot, entry.archive).split(path.sep).join('/')] = fileHash(entry.archive);
    }
    const pe = await import(pathToFileURL(tools.resolve('resedit')).href);
    let digest = hasIntegrityResource({ library: pe, binary: executable });
    if (!digest) {
      for (const name of fs.readdirSync(componentDir).filter((n) => /\.(exe|dll)$/i.test(n)).slice(0, 32)) {
        if (hasIntegrityResource({ library: pe, binary: path.join(componentDir, name) })) {
          digest = true;
          break;
        }
      }
    }
    return {
      public: {
        source_app: sourceRoot,
        executable,
        bundle_id: typeof pkg.name === 'string' ? pkg.name : '',
        version: typeof pkg.version === 'string' ? pkg.version : 'unknown',
        layout,
        package_root: packageRoot,
        main_entry: entry.main,
        sandboxed: false,
        baseline,
        integrity_digest: digest,
        entry_strategy: entry.strategy,
      },
      ...entry,
      pkg,
      packageHash,
      componentDir,
      relExe,
    };
  },
  validateDataMode() {},
  async copyAndPrepareStage(p, dest) {
    const { copyTree } = await import('./copy_tree.mjs');
    const excluded = [];
    await copyTree(p.public.source_app, dest, (item) => {
      const rel = path.relative(p.public.source_app, item);
      if (!rel) return true;
      const top = rel.split(path.sep)[0];
      if (WIN_SKIP_TOP.has(top) && !p.public.package_root.startsWith(top + '/')) {
        excluded.push(rel);
        return false;
      }
      if (rel.toLowerCase().endsWith('.log')) {
        excluded.push(rel);
        return false;
      }
      return true;
    });
    return { excluded, extraStage: {} };
  },
  async afterDirectoryWrite(p, dest) {
    if (p.archive) {
      const relArch = path.relative(p.public.source_app, p.archive).split(path.sep).join('/');
      if (fileHash(path.join(dest, relArch)) !== p.public.baseline[relArch]) {
        throw Error('Original nested archive changed');
      }
    }
  },
  async finish(p, dest, req) {
    const { updateIntegrity } = await import('./pe_integrity.mjs');
    const pe = await import(pathToFileURL(tools.resolve('resedit')).href);
    const nativeChanges = [];
    if (p.public.layout === 'asar') {
      const archive = path.join(dest, p.public.package_root);
      const destComponent = path.dirname(path.dirname(archive));
      for (const name of fs.readdirSync(destComponent).filter((n) => /\.(exe|dll)$/i.test(n))) {
        const binary = path.join(destComponent, name);
        let result;
        try {
          result = updateIntegrity({
            library: pe,
            binary,
            archive,
            before: req.asar_old_hash,
            after: req.asar_hash,
            ownedRoot: dest,
          });
        } catch (error) {
          if (/baseline|Unsupported/.test(error.message)) throw error;
          continue;
        }
        if (result.updates) {
          nativeChanges.push({ path: path.relative(dest, binary).split(path.sep).join('/'), ...result });
        }
      }
    }
    const extraChanges = nativeChanges.map((nc) => ({
      path: nc.path,
      origin: 'injectra',
      reason: 'Updated Windows PE INTEGRITY/ELECTRONASAR header digest',
      before: req.staged.baseline[nc.path] ?? null,
      after: fileHash(path.join(dest, nc.path)),
    }));
    return {
      signing: { signature_preserved: nativeChanges.length === 0, pe_updates: nativeChanges.length },
      extraChanges,
    };
  },
};

function selectAdapter() {
  if (process.platform === 'darwin' && process.arch === 'arm64') return macOsAdapter;
  if (process.platform === 'win32' && ['x64', 'ia32'].includes(process.arch)) return windowsAdapter;
  throw Error('Unsupported: preparation requires macOS arm64 or Windows x64/x86');
}

// --- Shared Template Method workflow ---
async function runWorkflow(adapter, req) {
  const p = await adapter.probe(req.source_app);
  if (req.operation === 'probe') return p.public;
  adapter.validateDataMode(p, req.data_mode);
  if (req.operation === 'plan') return planPayload(p, req.data_mode, adapter.signingPolicy);

  const dest = req.app;
  const owner = JSON.parse(fs.readFileSync(path.join(path.dirname(dest), 'ownership.json'), 'utf8'));
  if (
    owner.owner !== 'injectra.preparation.v1' ||
    !samePath(owner.app, dest) ||
    !samePath(owner.source_app, p.public.source_app) ||
    samePath(dest, p.public.source_app)
  ) {
    throw Error('Invalid owned destination');
  }

  if (req.operation === 'prepare-stage') {
    if (fs.existsSync(dest)) throw Error('Destination already exists');
    const { excluded, extraStage } = await adapter.copyAndPrepareStage(p, dest);
    const replacements = buildReplacements(p, req.config);
    const list = await applyReplacements(dest, p, replacements);
    if (p.public.layout !== 'asar') await adapter.afterDirectoryWrite(p, dest);
    return {
      replacements: list,
      ...extraStage,
      excluded_unsealed: excluded,
      baseline: p.public.baseline,
      package_hash: p.packageHash,
    };
  }

  if (req.operation === 'prepare-finish') {
    const { signing, extraChanges } = await adapter.finish(p, dest, req);
    const again = (await adapter.probe(req.source_app)).public;
    if (!sameBaseline(again.baseline, req.staged.baseline)) {
      throw Error('Source application changed during preparation');
    }
    const changes = [...buildReplacementChanges(p, req.staged), ...extraChanges];
    return {
      probe: p.public,
      changes,
      signing,
      excluded_unsealed: req.staged.excluded_unsealed,
    };
  }

  throw Error('Unsupported preparation operation: ' + req.operation);
}

try {
  const value = await runWorkflow(selectAdapter(), input);
  console.log(JSON.stringify({ ok: true, value }));
} catch (error) {
  console.log(
    JSON.stringify({
      ok: false,
      kind: String(error.message).startsWith('Unsupported:') ? 'Unsupported' : 'Prepare',
      message: String(error.message),
    }),
  );
  process.exitCode = 1;
}
