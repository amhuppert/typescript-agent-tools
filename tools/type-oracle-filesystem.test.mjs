import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { test } from 'node:test';
import { captureFileSystem, fixtureScope } from './type-oracle-filesystem.mjs';
import { compilerHookOracle, frozenFixture, typeOracle } from './type-oracle.mjs';
import { lineStarts, loadSemanticApi, position } from './semantic-oracle.mjs';

const globals = fs.readFileSync(new URL('../fixtures/types/native-module-specifiers/globals.d.ts', import.meta.url), 'utf8');
function fixture(t, files, config = {}) {
  const root = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'type-oracle-fs-')));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  for (const [name, text] of Object.entries({ 'globals.d.ts': globals, ...files })) {
    fs.mkdirSync(path.dirname(path.join(root, name)), { recursive: true });
    fs.writeFileSync(path.join(root, name), text);
  }
  fs.writeFileSync(path.join(root, 'tsconfig.json'), JSON.stringify({
    compilerOptions: { noLib: true, strict: true, types: [], target: 'ESNext', module: 'Preserve', moduleResolution: 'Bundler' },
    files: ['globals.d.ts', ...Object.keys(files).filter(name => /cases\.[cm]?ts$/.test(name))], ...config,
  }));
  return root;
}
function request(root, file, display = false) {
  const source = fs.readFileSync(path.join(root, file), 'utf8').replace(/^\uFEFF/, '');
  const marker = '/*#query*/';
  assert.ok(source.includes(marker));
  return { history: 'cold', at: { file, ...position(lineStarts(source), source.indexOf(marker) + marker.length) },
    ...(display ? { inspectSymbolDisplay: true, symbolDisplayEnclosing: true } : {}) };
}
const display = answer => Buffer.from(answer.symbolDisplayBytes, 'base64').toString('utf8');

test('raw resolutions retain positive existence for unadmitted TSX and JS without inventing reads', async t => {
  const root = fixture(t, {
    'cases.ts': 'import "./other.tsx";\nimport "./loose.js";\nimport "./absent";\nimport "./empty";\nimport { present } from /*#query*/"./target.js";\n',
    'other.tsx': 'export const other = 1;\n', 'loose.js': 'export const other = 2;\n',
    'target.d.ts': 'export declare const present: 1;\n',
  });
  fs.mkdirSync(path.join(root, 'empty'));
  const answer = await compilerHookOracle(path.join(root, 'tsconfig.json'), request(root, 'cases.ts', true));
  assert.equal(display(answer), '"./target.js"');
  assert.deepEqual(answer.importResolutionModes.map(({ text, resolvedPath }) => [text, resolvedPath]), [
    ['./other.tsx', 'other.tsx'], ['./loose.js', 'loose.js'], ['./absent', null], ['./empty', null], ['./target.js', 'target.d.ts'],
  ]);
  assert.equal(answer.inputFiles.includes(path.join(root, 'other.tsx')), false, 'existence is not a content read');
  assert.equal(answer.inputFiles.includes(path.join(root, 'loose.js')), false, 'unadmitted JS remains unread');
  assert.deepEqual(answer.demandFailures, []);
});

test('directory enumeration, symlinks, empty contents and original BOM bytes replay the final type', async t => {
  const source = '\uFEFFimport { value } from "linked";\nexport const /*#query*/query = value;\n';
  const root = fixture(t, {
    'src/cases.ts': source, 'src/empty.ts': '',
    'package/package.json': '{"name":"linked","types":"index.d.ts"}',
    'package/index.d.ts': 'export declare const value: "linked-value";\n',
  }, { files: ['globals.d.ts'], include: ['src/**/*.ts'] });
  fs.mkdirSync(path.join(root, 'node_modules'));
  fs.symlinkSync(path.join(root, 'package'), path.join(root, 'node_modules', 'linked'), 'dir');
  const config = path.join(root, 'tsconfig.json'), at = request(root, 'src/cases.ts');
  const native = await typeOracle(config, at), answer = await compilerHookOracle(config, at);
  assert.equal(answer.summary, '"linked-value"');
  assert.equal(answer.summary, native.summary);
  for (const name of ['src/cases.ts', 'src/empty.ts', 'package/index.d.ts']) {
    const file = path.join(root, name), expected = createHash('sha256').update(fs.readFileSync(file)).digest('hex');
    assert.equal(answer.inputHashes.find(row => row.file === file)?.sha256, expected, name);
  }
  assert.deepEqual(answer.demandFailures, []);
});

for (const collision of [false, true]) {
  test(`hook-only index sibling probes restart a fresh replay (collision=${collision})`, async t => {
    const root = fixture(t, {
      'cases.cts': 'import type { present } from "./target/index" with { "resolution-mode": "import" };\nimport { present as other } from /*#query*/"./target/index";\n',
      'target/index.d.ts': 'export declare const present: 1;\n',
      ...(collision ? { 'target.ts': 'export const separate = 2;\n' } : {}),
    });
    const answer = await compilerHookOracle(path.join(root, 'tsconfig.json'), request(root, 'cases.cts', true));
    assert.equal(display(answer), collision ? '"./target/index"' : '"./target"');
    assert.ok(answer.fileSystemReplay.additionalOperations.some(probe => probe.operation === 'fileExists' && probe.path === path.join(root, 'target.ts')),
      JSON.stringify(answer.fileSystemReplay));
    assert.equal(answer.inputFiles.includes(path.join(root, 'target.ts')), false);
    assert.deepEqual(answer.demandFailures, []);
  });
}

test('bundled libraries retain their pinned virtual filesystem owner', async t => {
  const root = fixture(t, { 'cases.ts': 'export const /*#query*/query = ["text"].length;\n' }, {
    files: ['cases.ts'], compilerOptions: { strict: true, types: [], lib: ['es5'] },
  });
  const answer = await compilerHookOracle(path.join(root, 'tsconfig.json'), request(root, 'cases.ts'));
  assert.equal(answer.summary, 'number');
  assert.deepEqual(answer.demandFailures, []);
});

test('a later observation cannot overwrite the original captured source', async t => {
  const root = fixture(t, { 'cases.ts': 'export const /*#query*/query = 1;\n' });
  const at = request(root, 'cases.ts'), file = path.join(root, 'cases.ts');
  const readFile = fs.readFileSync;
  let reads = 0;
  fs.readFileSync = function (name, ...args) {
    if (name === file && ++reads === 2) fs.writeFileSync(file, 'export const /*#query*/query = 2;\n');
    return readFile.call(this, name, ...args);
  };
  try {
    await assert.rejects(compilerHookOracle(path.join(root, 'tsconfig.json'), at), /Oracle filesystem changed during capture/);
  } finally { fs.readFileSync = readFile; }
});

test('filesystem failures do not become absent module probes', async t => {
  const root = fixture(t, { 'cases.ts': 'import "./loop";\nexport const /*#query*/query = 1;\n' });
  fs.symlinkSync('loop.ts', path.join(root, 'loop.ts'));
  await assert.rejects(compilerHookOracle(path.join(root, 'tsconfig.json'), request(root, 'cases.ts')), /ELOOP|too many (levels of )?symbolic links/);
});

test('NodeNext uses the parent scope and package only in an ordinary project, then honors both locally', async t => {
  const parent = fixture(t, {
    'package.json': '{"type":"commonjs"}',
    'node_modules/dual/package.json': '{"exports":{".":{"import":"./index.d.mts","require":"./index.d.cts"}}}',
    'node_modules/dual/index.d.mts': 'export declare const value: "import";',
    'node_modules/dual/index.d.cts': 'export declare const value: "require";',
    'project/cases.ts': 'import { value } from "dual";\nexport const /*#query*/query = value;\n',
  });
  const root = path.join(parent, 'project'), config = path.join(root, 'tsconfig.json');
  fs.copyFileSync(path.join(parent, 'globals.d.ts'), path.join(root, 'globals.d.ts'));
  fs.writeFileSync(config, JSON.stringify({
    compilerOptions: { noLib: true, strict: true, types: [], module: 'NodeNext', target: 'ESNext' },
    files: ['globals.d.ts', 'cases.ts'],
  }));
  const query = request(root, 'cases.ts');
  const check = async (oracles, summary) => {
    const api = await oracles.typeOracle(config, { ...query, diagnostics: true });
    const hook = await oracles.compilerHookOracle(config, query);
    assert.equal(api.summary, summary);
    assert.equal(hook.summary, summary);
    assert.deepEqual(api.diagnostics.map(d => d.code), summary === 'any' ? [2307] : []);
    return hook;
  };
  const ordinary = { typeOracle, compilerHookOracle };
  await check(ordinary, '"require"');
  const manifest = path.join(parent, 'package.json');
  fs.writeFileSync(manifest, '{"type":"module"}');
  const external = await check(ordinary, '"import"');
  assert.ok(external.inputFiles.includes(manifest));
  assert.ok(external.inputFiles.includes(path.join(parent, 'node_modules/dual/index.d.mts')));

  // A bare import and the compiler's implicit tslib search can make exactly
  // the same ancestor directoryExists probe. Such imports cannot rely on it.
  const frozen = frozenFixture(root);
  const unresolved = await check(frozen, 'any');
  assert.deepEqual(unresolved.inputFiles, ['cases.ts', 'globals.d.ts', 'tsconfig.json'].map(name => path.join(root, name)));
  fs.renameSync(manifest, path.join(root, 'package.json'));
  fs.renameSync(path.join(parent, 'node_modules'), path.join(root, 'node_modules'));
  const local = await check(frozen, '"import"');
  for (const name of ['package.json', 'node_modules/dual/package.json', 'node_modules/dual/index.d.mts']) {
    const file = path.join(root, name);
    assert.equal(local.inputHashes.find(input => input.file === file)?.sha256,
      createHash('sha256').update(fs.readFileSync(file)).digest('hex'));
  }
});

test('frozen project creation rejects outside config, source, module and symlink dependencies', async t => {
  const parent = fixture(t, {
    'base.json': '{}', 'package.json': '{}', 'project-other/value.ts': 'export const value = 2;',
    'project/cases.ts': 'export const /*#query*/query = 1;',
  });
  const root = path.join(parent, 'project'), config = path.join(root, 'tsconfig.json');
  const query = request(root, 'cases.ts'), frozen = frozenFixture(root);
  const open = () => frozen.typeOracle(config, query);
  const options = { compilerOptions: { noLib: true, types: [], resolveJsonModule: true }, files: ['cases.ts'] };
  await assert.rejects(frozen.typeOracle(path.join(parent, 'base.json'), query), /Outside frozen fixture/);
  for (const patch of [{ extends: '../base.json' }, { extends: '../package.json' },
    { files: ['cases.ts', '../project-other/value.ts'] }, { files: ['cases.ts', '../package.json'] }]) {
    fs.writeFileSync(config, JSON.stringify({ ...options, ...patch }));
    await assert.rejects(open(), /Outside frozen fixture/);
  }
  fs.writeFileSync(config, JSON.stringify(options));
  const source = path.join(root, 'cases.ts');
  for (const specifier of ['../project-other/value', '../package.json']) {
    fs.writeFileSync(source, `export const query = 1; import "${specifier}";`);
    await assert.rejects(open(), /Outside frozen fixture/);
  }
  fs.writeFileSync(source, 'export const query = 1; import "./linked/value";');
  const link = path.join(root, 'linked');
  fs.symlinkSync('../project-other', link, 'dir');
  await assert.rejects(open(), /Symlink in frozen fixture/);
  assert.throws(() => frozenFixture(link), /Symlink in frozen fixture/);
  const linkedConfig = path.join(root, 'alias.json');
  fs.symlinkSync('../base.json', linkedConfig);
  await assert.rejects(frozen.typeOracle(linkedConfig, query), /Symlink in frozen fixture/);
});

test('frozen replay completes late index probes on a fresh checker and propagates read failures', async t => {
  const root = fixture(t, {
    'cases.cts': 'import type { present } from "./target/index" with { "resolution-mode": "import" };\nimport { present as other } from /*#query*/"./target/index";\n',
    'target/index.d.ts': 'export declare const present: 1;\n',
    'target.ts': 'export const separate = 2;\n',
  });
  const config = path.join(root, 'tsconfig.json'), query = request(root, 'cases.cts', true);
  const frozen = frozenFixture(root);
  const answer = await frozen.compilerHookOracle(config, query);
  assert.equal(display(answer), '"./target/index"');
  assert.equal(answer.checkerCount, 1);
  assert.ok(answer.fileSystemReplay.additionalOperations.some(probe =>
    probe.operation === 'fileExists' && probe.path === path.join(root, 'target.ts')));
  const failure = Object.assign(new Error('synthetic read failure'), { code: 'EIO' });
  const read = fs.readFileSync;
  fs.readFileSync = function (file, ...args) {
    if (file === path.join(root, 'target/index.d.ts')) throw failure;
    return read.call(this, file, ...args);
  };
  try {
    for (const oracle of [frozen.typeOracle, frozen.compilerHookOracle])
      await assert.rejects(oracle(config, query), error => error === failure);
  } finally { fs.readFileSync = read; }
});

test('capture, completion and verification share strict ancestry and only two outside misses', t => {
  const parent = fixture(t, {
    'package.json': '{}', 'node_modules/dep/index.ts': '', 'Z/empty': '', 'é/sub/file': '\uFEFFtext',
  });
  const root = path.join(parent, 'é'), other = path.join(parent, 'Z');
  const scope = fixtureScope([root, other]);
  const capture = captureFileSystem(scope, file => file);
  const { callbacks: fsView } = capture;
  for (const directory of [parent, path.dirname(parent), '/']) {
    assert.equal(fsView.directoryExists(directory), true);
    assert.equal(fsView.fileExists(directory), false);
    assert.equal(fsView.realpath(directory), directory);
    assert.throws(() => fsView.readFile(directory), { code: 'EISDIR' });
    const names = directory === parent ? ['Z', 'é'] : [path.relative(directory, parent).split('/')[0]];
    assert.deepEqual(fsView.getAccessibleEntries(directory), { files: [], directories: names });
  }
  const manifest = path.join(parent, 'package.json'), modules = path.join(parent, 'node_modules');
  const stat = fs.statSync, lstat = fs.lstatSync;
  const guard = fn => function (file, ...args) {
    assert.ok(file !== manifest && file !== modules, file);
    return fn.call(this, file, ...args);
  };
  fs.statSync = guard(stat);
  fs.lstatSync = guard(lstat);
  try {
    for (const [file, allowed] of [[manifest, 'fileExists'], [modules, 'directoryExists']]) {
      capture.complete({ operation: allowed, path: file });
      assert.equal(fsView[allowed](file), false);
      for (const operation of Object.keys(fsView)) if (operation !== allowed)
        assert.throws(() => capture.complete({ operation, path: file }), /Outside frozen fixture/);
    }
    capture.verify();
  } finally { fs.statSync = stat; fs.lstatSync = lstat; }
  for (const file of [root + '-extra', path.join(parent, 'z'), manifest + '.bak', modules + '/dep', path.join(parent, 'PACKAGE.JSON')])
    assert.throws(() => fsView.fileExists(file), /Outside frozen fixture/);
  const folded = captureFileSystem(scope, file => file.toLowerCase()).callbacks;
  assert.equal(folded.fileExists(path.join(parent, 'PACKAGE.JSON')), false);
  assert.equal(folded.directoryExists(path.join(parent, 'NODE_MODULES')), false);
  assert.throws(() => fsView.directoryExists(path.join(parent, 'NODE_MODULES')), /Outside frozen fixture/);
  assert.throws(() => fsView.fileExists(root + '/../package.json'), /normalized absolute/);
  assert.throws(() => fsView.fileExists(root + '\\file'), /normalized absolute/);
  for (const missing of [path.join(root, 'missing'), path.join(other, 'empty/child')]) {
    assert.equal(fsView.fileExists(missing), false);
    assert.equal(fsView.directoryExists(missing), false);
    assert.equal(fsView.readFile(missing), null);
    assert.equal(fsView.realpath(missing), missing);
    assert.deepEqual(fsView.getAccessibleEntries(missing), { files: [], directories: [] });
  }
  const file = path.join(root, 'sub/file'), empty = path.join(other, 'empty');
  for (const name of [file, empty]) capture.complete({ operation: 'readFile', path: name });
  assert.deepEqual({ ...capture.files }, { [file]: '\uFEFFtext', [empty]: '' });
  capture.verify();
  const failure = Object.assign(new Error('late probe failed'), { code: 'EIO' });
  fs.lstatSync = function (name, ...args) {
    if (name === file) throw failure;
    return lstat.call(this, name, ...args);
  };
  try {
    assert.throws(() => capture.verify(), error => error === failure);
    assert.throws(() => capture.complete({ operation: 'fileExists', path: file }), error => error === failure);
  } finally { fs.lstatSync = lstat; }
  fs.unlinkSync(file);
  fs.symlinkSync(manifest, file);
  assert.throws(() => capture.verify(), /Symlink in frozen fixture/);
  assert.throws(() => fsView.getAccessibleEntries(path.dirname(file)), /Symlink in frozen fixture/);
  assert.throws(() => capture.complete({ operation: 'realpath', path: file }), /Symlink in frozen fixture/);
});

test('a frozen snapshot stays live across await and closes after the action settles', async t => {
  const root = fixture(t, { 'cases.ts': 'export const value = 1;' });
  const config = path.join(root, 'tsconfig.json');
  const semantic = await loadSemanticApi();
  const snapshot = await frozenFixture(root).withSnapshot(semantic, config, async current => {
    await new Promise(resolve => setImmediate(resolve));
    assert.equal(current.getProject(config).program.getCompilerOptions().strict, true);
    return current;
  });
  assert.ok(snapshot.isDisposed());
});

test('NodeNext diagnostic extension probes preserve late filesystem failures through channel shutdown', async t => {
  const root = fixture(t, { 'cases.mts': 'import { value } from "./missing"; export { value };' }, {
    compilerOptions: { noLib: true, types: [], module: 'NodeNext', target: 'ESNext' },
  });
  const config = path.join(root, 'tsconfig.json'), semantic = await loadSemanticApi();
  const frozen = frozenFixture(root);
  const failure = Object.assign(new Error('late .mts probe'), { code: 'EIO' });
  const stat = fs.statSync;
  for (const deferred of [false, true]) {
    let probed = false, disposed = false, closed = false;
    try {
      await assert.rejects(frozen.withSnapshot(semantic, config, (snapshot, { api }) => {
        const program = snapshot.getProject(config).program;
        const dispose = snapshot.dispose.bind(snapshot), close = api.client.close.bind(api.client);
        snapshot.dispose = () => { disposed = true; dispose(); };
        api.client.close = () => {
          close();
          closed = true;
          if (deferred) throw new Error('secondary close failure');
        };
        // ESM resolution skips implicit extensions. getSuggestedImportExtension
        // probes them later, while producing semantic diagnostics.
        fs.statSync = function (file, ...args) {
          if (file === path.join(root, 'missing.mts')) {
            probed = true;
            throw failure;
          }
          return stat.call(this, file, ...args);
        };
        const diagnose = () => program.getSemanticDiagnostics();
        return deferred ? Promise.resolve().then(diagnose) : diagnose();
      }), error => error === failure);
      assert.ok(probed);
      assert.equal(disposed, false, 'release would use the failed RPC channel');
      assert.ok(closed);
    } finally { fs.statSync = stat; }
  }
});

test('snapshot cleanup reports its own failure only when the action succeeded', async t => {
  const root = fixture(t, { 'cases.ts': 'export const value = 1;' });
  const config = path.join(root, 'tsconfig.json'), semantic = await loadSemanticApi();
  const cleanup = new Error('close failed'), action = new Error('action failed');
  const frozen = frozenFixture(root);
  for (const reject of [false, true]) {
    await assert.rejects(frozen.withSnapshot(semantic, config, async (snapshot, { api }) => {
      const close = api.close.bind(api);
      api.close = () => { close(); throw cleanup; };
      await Promise.resolve();
      if (reject) throw action;
    }), error => error === (reject ? action : cleanup));
  }
});

test('folded compiler paths cannot open a distinct physical sibling', t => {
  const parent = fixture(t, { 'Z/local.ts': 'local' });
  const root = path.join(parent, 'Z'), sibling = path.join(parent, 'z');
  // Distinct directories on Linux. Also reject the alternate spelling on
  // volumes where these names refer to the same directory.
  if (!fs.existsSync(sibling)) fs.mkdirSync(sibling);
  const outside = path.join(sibling, 'extra.ts');
  fs.writeFileSync(outside, 'outside');
  const capture = captureFileSystem(fixtureScope([root]), file => file.toLowerCase());
  const touches = [];
  const lstat = fs.lstatSync, read = fs.readFileSync;
  const watch = fn => function (file, ...args) {
    if (file === sibling || file === outside) touches.push(file);
    return fn.call(this, file, ...args);
  };
  fs.lstatSync = watch(lstat);
  fs.readFileSync = watch(read);
  try {
    assert.equal(capture.callbacks.readFile(path.join(root, 'local.ts')), 'local');
    for (const operation of Object.keys(capture.callbacks)) {
      for (const file of [outside, sibling])
        assert.throws(() => capture.callbacks[operation](file), /Outside frozen fixture/);
      assert.throws(() => capture.complete({ operation, path: outside }), /Outside frozen fixture/);
    }
    assert.deepEqual(touches, []);
    assert.deepEqual(capture.callbacks.getAccessibleEntries(parent), { files: [], directories: ['Z'] });
  } finally { fs.lstatSync = lstat; fs.readFileSync = read; }
});

test('a folded realpath cannot escape the physical root', t => {
  const parent = fixture(t, { 'Z/value.ts': 'local' });
  const root = path.join(parent, 'Z'), file = path.join(root, 'value.ts');
  const capture = captureFileSystem(fixtureScope([root]), name => name.toLowerCase());
  const realpath = fs.realpathSync;
  fs.realpathSync = (name, options) => name === file ? Buffer.from(path.join(parent, 'z/value.ts')) : realpath(name, options);
  try {
    assert.throws(() => capture.callbacks.realpath(file), /Outside frozen fixture/);
  } finally { fs.realpathSync = realpath; }
});

test('physical spelling is required for secondary roots too', t => {
  const parent = fixture(t, { 'project/source.ts': '', 'base/globals.d.ts': '' });
  const root = path.join(parent, 'project'), secondary = path.join(parent, 'base');
  // Simulate a case-insensitive volume returning a different physical spelling.
  const native = fs.realpathSync.native;
  fs.realpathSync.native = (file, options) => file === secondary ? path.join(parent, 'Base') : native(file, options);
  try {
    assert.throws(() => frozenFixture(root, secondary), /physical spelling/);
  } finally { fs.realpathSync.native = native; }
});
