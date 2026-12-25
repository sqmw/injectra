// Zero-dependency Node built-in read-only ASAR reader for preparation probing.
// Formal CLI `prepare` delegates macOS rebuild and Windows append-rewrite to pure-Rust `crates/asar/`.
import fs from 'node:fs';
import path from 'node:path';

const MAX_HEADER_BYTES = 16 * 1024 * 1024;
const normRel = (p) => String(p ?? '').replaceAll('\\', '/').replace(/^\.\//, '');
const relative = (p) =>
  p &&
  !path.posix.isAbsolute(p) &&
  !p.includes('\\') &&
  !p.includes('\0') &&
  path.posix.normalize(p) === p &&
  !p.startsWith('../');

export function getRawHeader(asarPath) {
  const fd = fs.openSync(asarPath, 'r');
  try {
    const prefix = Buffer.alloc(16);
    if (fs.readSync(fd, prefix, 0, 16, 0) !== 16) throw Error('Invalid ASAR header prefix');
    const headerSize = prefix.readUInt32LE(4);
    const jsonLen = prefix.readUInt32LE(12);
    if (jsonLen === 0 || jsonLen > MAX_HEADER_BYTES || headerSize < jsonLen + 8) {
      throw Error('Invalid ASAR pickle header boundary');
    }
    const jsonBuf = Buffer.alloc(jsonLen);
    if (fs.readSync(fd, jsonBuf, 0, jsonLen, 16) !== jsonLen) {
      throw Error('Truncated ASAR header JSON');
    }
    const headerString = jsonBuf.toString('utf8');
    return { headerSize, headerString, header: JSON.parse(headerString) };
  } finally {
    fs.closeSync(fd);
  }
}

export function statFile(asarPath, relPath) {
  const rel = normRel(relPath);
  if (!relative(rel)) throw Error('Unsafe archive path');
  const { header } = getRawHeader(asarPath);
  let node = header;
  for (const part of rel.split('/')) {
    if (!node?.files || !Object.hasOwn(node.files, part)) return null;
    node = node.files[part];
  }
  return node;
}

export function extractFile(asarPath, relPath) {
  const rel = normRel(relPath);
  if (!relative(rel)) throw Error('Unsafe archive path');
  const raw = getRawHeader(asarPath);
  let node = raw.header;
  for (const part of rel.split('/')) {
    if (!node?.files || !Object.hasOwn(node.files, part)) throw Error('ASAR entry not found: ' + rel);
    node = node.files[part];
  }
  if (node.files || node.link) throw Error('ASAR entry is not a regular file: ' + rel);
  if (node.unpacked) {
    const rootReal = fs.realpathSync(asarPath + '.unpacked');
    const candidate = fs.realpathSync(path.join(asarPath + '.unpacked', ...rel.split('/')));
    if (!candidate.startsWith(rootReal + path.sep) && candidate !== rootReal) {
      throw Error('Unsupported: unpacked entry escapes directory');
    }
    return fs.readFileSync(candidate);
  }
  const size = Number(node.size);
  const offset = Number(node.offset);
  if (!Number.isSafeInteger(size) || size < 0 || !Number.isSafeInteger(offset) || offset < 0) {
    throw Error('Invalid ASAR entry bounds');
  }
  const out = Buffer.alloc(size);
  if (size === 0) return out;
  const fd = fs.openSync(asarPath, 'r');
  try {
    const read = fs.readSync(fd, out, 0, size, 8 + raw.headerSize + offset);
    if (read !== size) throw Error('Truncated ASAR entry payload');
    return out;
  } finally {
    fs.closeSync(fd);
  }
}

export const builtinAsar = { getRawHeader, statFile, extractFile };
