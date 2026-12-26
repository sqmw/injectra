// Minimal stateless Node helper dispatcher for Rust-orchestrated preparation.
// Lazily loads `acorn` only for entry inspection and `resedit` only for Windows PE integrity updates.
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';
import { inspectMain, delegateSource, esmDelegateSource } from './entry.mjs';
import { builtinAsar as asar } from './archive.mjs';

const input = JSON.parse(fs.readFileSync(0, 'utf8'));

function toolsRequire() {
  const toolsDir = process.env.INJECTRA_PREPARATION_TOOLS;
  if (!toolsDir) throw Error('Unsupported: Preparation tools are missing; set INJECTRA_PREPARATION_TOOLS or, in a source checkout, run make setup-preparation / node scripts/setup-preparation-tools.mjs');
  return createRequire(path.join(toolsDir, 'package.json'));
}

async function handle(req) {
  if (req.operation === 'inspect-entry') {
    const acorn = toolsRequire()('acorn');
    const info = inspectMain(req.base, req.layout, req.pkg, { asar, acorn });
    const result = {
      strategy: info.strategy,
      main: info.main,
      archive: info.archive ?? null,
    };
    if (info.strategy === 'cjs-insert') {
      result.insert_byte_offset = Buffer.byteLength(info.sourceText.slice(0, info.insert), 'utf8');
    } else if (info.strategy === 'main-delegate') {
      result.delegate_source = delegateSource(info.main);
    } else if (info.strategy === 'esm-delegate') {
      result.delegate_source = esmDelegateSource(info.main);
    }
    return result;
  }

  if (req.operation === 'copy-tree') {
    const { copyTree } = await import('./copy_tree.mjs');
    const skipTop = new Set(req.skip_top ?? []);
    const packageRoot = req.package_root ?? '';
    const excluded = [];
    await copyTree(req.source, req.destination, (item) => {
      const rel = path.relative(req.source, item);
      if (!rel) return true;
      const top = rel.split(path.sep)[0];
      if (skipTop.has(top) && !packageRoot.startsWith(top + '/')) {
        excluded.push(rel);
        return false;
      }
      if (rel.toLowerCase().endsWith('.log')) {
        excluded.push(rel);
        return false;
      }
      return true;
    });
    return { excluded };
  }

  if (req.operation === 'update-pe-integrity') {
    const { updateIntegrity } = await import('./pe_integrity.mjs');
    const pe = await import(pathToFileURL(toolsRequire().resolve('resedit')).href);
    const updated = [];
    for (const binary of req.binaries ?? []) {
      let result;
      try {
        result = updateIntegrity({
          library: pe,
          binary,
          archive: req.archive,
          before: req.before,
          after: req.after,
          ownedRoot: req.owned_root,
        });
      } catch (error) {
        if (/baseline|Unsupported|outside owned copy/.test(error.message)) throw error;
        continue;
      }
      if (result.updates) {
        updated.push({ binary, ...result });
      }
    }
    return { updated };
  }

  throw Error('Unsupported preparation helper operation: ' + req.operation);
}

try {
  const value = await handle(input);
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
