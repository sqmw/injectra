import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import {copyTree} from '../../crates/preparation/helper/copy_tree.mjs';

test('internal directory links target the copy; external links reject before mutation', async () => {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'injectra-copy-'));
  try {
    const source = path.join(root, 'source'), output = path.join(root, 'copy');
    await fs.mkdir(path.join(source, 'engine', 'native'), {recursive:true});
    await fs.writeFile(path.join(source, 'engine', 'native', 'marker'), 'original');
    const kind = process.platform === 'win32' ? 'junction' : 'dir';
    await fs.symlink(path.join(source, 'engine', 'native'), path.join(source, 'native'), kind);
    assert.deepEqual(await copyTree(source, output), [{path:'native', target:path.join('engine', 'native')}]);
    await fs.writeFile(path.join(output, 'native', 'marker'), 'changed');
    assert.equal(await fs.readFile(path.join(source, 'native', 'marker'), 'utf8'), 'original');
    await fs.symlink(root, path.join(source, 'outside'), kind);
    const rejected = path.join(root, 'rejected');
    await assert.rejects(copyTree(source, rejected), /leaves copied package/);
    await assert.rejects(fs.stat(rejected), {code:'ENOENT'});
  } finally { await fs.rm(root, {recursive:true, force:true}); }
});

test('read-only installer files become writable in the derived copy without mutating source', async () => {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'injectra-copy-ro-'));
  const source = path.join(root, 'source'), output = path.join(root, 'copy');
  const roFile = path.join(source, 'resources', 'app.asar');
  try {
    await fs.mkdir(path.dirname(roFile), {recursive:true});
    await fs.writeFile(roFile, 'readonly-source');
    await fs.chmod(roFile, 0o444);
    await copyTree(source, output);
    const copiedFile = path.join(output, 'resources', 'app.asar');
    await fs.writeFile(copiedFile, 'patched-derived');
    assert.equal(await fs.readFile(copiedFile, 'utf8'), 'patched-derived');
    assert.equal(await fs.readFile(roFile, 'utf8'), 'readonly-source');
    assert.equal(((await fs.stat(roFile)).mode & 0o200), 0);
  } finally {
    await fs.chmod(roFile, 0o644).catch(() => {});
    await fs.rm(root, {recursive:true, force:true});
  }
});
