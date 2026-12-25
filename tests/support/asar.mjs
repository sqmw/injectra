// Test-only ASAR fixture builder and JS append-rewrite helper (re-exports production read-only API).
import fs from 'node:fs';
import fsp from 'node:fs/promises';
import path from 'node:path';
import { finished, pipeline } from 'node:stream/promises';
import { createHash } from 'node:crypto';
import {
  getRawHeader,
  statFile,
  extractFile,
} from '../../crates/preparation/helper/archive.mjs';

const DEFAULT_BLOCK_SIZE = 4 * 1024 * 1024;
const hash = (b) => createHash('sha256').update(b).digest('hex');

export { getRawHeader, statFile, extractFile };

export function encodePickleHeader(text) {
  const textBuf = Buffer.from(text, 'utf8');
  const pad = (4 - (textBuf.length % 4)) % 4;
  const stringObjSize = 4 + textBuf.length + pad;
  const headerSize = stringObjSize + 4;
  const out = Buffer.alloc(8 + headerSize);
  out.writeUInt32LE(4, 0);
  out.writeUInt32LE(headerSize, 4);
  out.writeUInt32LE(stringObjSize, 8);
  out.writeUInt32LE(textBuf.length, 12);
  textBuf.copy(out, 16);
  return out;
}

function fileIntegrity(bytes, blockSize = DEFAULT_BLOCK_SIZE) {
  const blocks = [];
  let offset = 0;
  while (offset + blockSize <= bytes.length) {
    blocks.push(hash(bytes.subarray(offset, offset + blockSize)));
    offset += blockSize;
  }
  blocks.push(hash(bytes.subarray(offset)));
  return { algorithm: 'SHA256', hash: hash(bytes), blockSize, blocks };
}

export async function createPackage(srcDir, destAsar) {
  const rootReal = fs.realpathSync(srcDir);
  const chunks = [];
  let offset = 0;
  function walk(dir) {
    const files = {};
    const entries = fs
      .readdirSync(dir, { withFileTypes: true })
      .sort((a, b) => a.name.localeCompare(b.name));
    for (const ent of entries) {
      const full = path.join(dir, ent.name);
      const lstat = fs.lstatSync(full);
      if (lstat.isSymbolicLink()) {
        const target = fs.realpathSync(full);
        if (!target.startsWith(rootReal + path.sep) && target !== rootReal) {
          throw Error('Unsupported: symlink escapes source root');
        }
        const rel = path.relative(rootReal, target).split(path.sep).join('/');
        files[ent.name] = { link: rel };
      } else if (lstat.isDirectory()) {
        files[ent.name] = walk(full);
      } else if (lstat.isFile()) {
        const bytes = fs.readFileSync(full);
        const node = { size: bytes.length, offset: String(offset), integrity: fileIntegrity(bytes) };
        if (process.platform !== 'win32' && (lstat.mode & 0o111) !== 0) node.executable = true;
        files[ent.name] = node;
        chunks.push(bytes);
        offset += bytes.length;
      }
    }
    return { files };
  }
  const header = walk(rootReal);
  const headerString = JSON.stringify(header);
  await fsp.mkdir(path.dirname(destAsar), { recursive: true });
  const out = fs.createWriteStream(destAsar);
  out.write(encodePickleHeader(headerString));
  for (const chunk of chunks) out.write(chunk);
  out.end();
  await finished(out);
  return hash(headerString);
}

export const builtinAsar = { getRawHeader, statFile, extractFile, createPackage };

// Preserve vendor archive payload and opaque metadata; replace only declared owned entries.
export async function appendRewrite({ asar = builtinAsar, source, destination, replacements }) {
  const raw = asar.getRawHeader(source);
  const header = JSON.parse(raw.headerString);
  const packedLength = fs.statSync(source).size - 8 - raw.headerSize;
  if (packedLength < 0) throw Error('Invalid ASAR header boundary');
  const appended = [];
  let offset = packedLength;
  if (fs.existsSync(source + '.unpacked')) {
    await fsp.cp(source + '.unpacked', destination + '.unpacked', {
      recursive: true,
      dereference: false,
    });
  }
  for (const [name, bytes] of replacements) {
    const parts = name.split('/');
    if (parts.some((p) => !p || p === '.' || p === '..' || p.includes('\\') || p.includes('\0'))) {
      throw Error('Unsafe replacement path');
    }
    let parent = header;
    for (const part of parts.slice(0, -1)) {
      parent.files ??= {};
      if (!Object.hasOwn(parent.files, part)) {
        Object.defineProperty(parent.files, part, {
          value: { files: {} },
          enumerable: true,
          writable: true,
          configurable: true,
        });
      }
      parent = parent.files[part];
      if (!parent.files || parent.link) throw Error('Replacement parent is not a directory');
    }
    parent.files ??= {};
    const leaf = parts.at(-1);
    const old = Object.hasOwn(parent.files, leaf) ? parent.files[leaf] : {};
    if (old.files || old.link) throw Error('Replacement is not a regular file');
    const blockSize = old.integrity?.blockSize ?? DEFAULT_BLOCK_SIZE;
    if (!Number.isSafeInteger(blockSize) || blockSize < 1) {
      throw Error('Invalid integrity block size');
    }
    const node = { ...old, size: bytes.length, integrity: fileIntegrity(bytes, blockSize) };
    if (old.unpacked) {
      const output = path.join(destination + '.unpacked', ...parts);
      await fsp.mkdir(path.dirname(output), { recursive: true });
      await fsp.writeFile(output, bytes);
    } else {
      node.offset = String(offset);
      offset += bytes.length;
      appended.push(bytes);
    }
    Object.defineProperty(parent.files, leaf, {
      value: node,
      enumerable: true,
      writable: true,
      configurable: true,
    });
  }
  const text = JSON.stringify(header);
  const out = fs.createWriteStream(destination);
  out.write(encodePickleHeader(text));
  await pipeline(fs.createReadStream(source, { start: 8 + raw.headerSize }), out, { end: false });
  for (const bytes of appended) out.write(bytes);
  out.end();
  await finished(out);
  for (const [name, bytes] of replacements) {
    if (hash(asar.extractFile(destination, path.normalize(name))) !== hash(bytes)) {
      throw Error('Appended replacement mismatch');
    }
  }
  return hash(text);
}
