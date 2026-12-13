// Scoped-boundary evidence: use the existing dynamic oracle, with explicit
// roots. Since V4a2, the C-V0l fixtures are assumption controls: what external
// code does there by changing built-in objects is credited to
// `unmodified_builtins`, and the static answers are complete.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { runOracle } from './value-flow-oracle.mjs';

test('a getter external code installs on Object.prototype is credited to unmodified_builtins', () => {
  const report = runOracle({ fixtures: [fileURLToPath(new URL('../fixtures/value-flow/scoped-boundary-stop/', import.meta.url))] });
  assert.equal(report.status, 'passed', JSON.stringify(report));
  assert.deepEqual(report.failures, []);
  assert.equal(report.tools.native.version, 'Version 7.0.2');
  assert.equal(report.summary.observedTags, 1);
  assert.equal(report.summary.byUnknown, 0);
  assert.equal(report.summary.byAssumption, 1);
});

test('unchanged implicit conversions retain the existing oracle lower bound', () => {
  const report = runOracle({ fixtures: [fileURLToPath(new URL('../fixtures/value-flow/conversions/', import.meta.url))] });
  assert.equal(report.status, 'passed', JSON.stringify(report));
  assert.deepEqual(report.failures, []);
  assert.equal(report.summary.observedTags, 6);
  assert.equal(report.summary.byOrigin, 6);
  assert.equal(report.summary.byUnknown, 0);
});


test('ordinary external results retain uncertainty while independent aliases stay complete', () => {
  const report = runOracle({ fixtures: [fileURLToPath(new URL('../fixtures/value-flow/partial/', import.meta.url))] });
  assert.equal(report.status, 'passed', JSON.stringify(report));
  assert.deepEqual(report.failures, []);
  assert.equal(report.summary.observedTags, 2);
  assert.equal(report.summary.byOrigin, 1);
  assert.equal(report.summary.byUnknown, 1);
});


test('a replaced built-in iterator is credited to unmodified_builtins and a retained callback to its escape site', () => {
  const report = runOracle({ fixtures: [fileURLToPath(new URL('../fixtures/value-flow/scoped-implicit-entry/', import.meta.url))] });
  assert.equal(report.status, 'passed', JSON.stringify(report));
  assert.deepEqual(report.failures, []);
  assert.equal(report.summary.observedTags, 2);
  assert.equal(report.summary.byUnknown, 1);
  assert.equal(report.summary.byAssumption, 1);
});

// The ordinary oracle instruments ES modules. These review counterexamples
// require classic-script global environments and non-strict receiver binding.
// They are R4's premise: another script replaces a script's global bindings,
// so each has its own unknown at its declaration (the static side is
// `global_declaration_environments_include_function_and_class_names` in
// tests/value_flow_scoped_boundaries.rs).
test('pinned script emit preserves writable declaration environments and inherited receivers', async () => {
  const { mkdtempSync, writeFileSync, readFileSync, rmSync } = await import('node:fs');
  const { tmpdir } = await import('node:os');
  const path = await import('node:path');
  const { execFileSync } = await import('node:child_process');
  const vm = await import('node:vm');
  assert.ok(process.env.TYPE_SCRIPT_NATIVE, 'the registered wrapper must supply the pinned compiler');
  const directory = mkdtempSync(path.join(tmpdir(), 'c-v0l-review-'));
  try {
    writeFileSync(path.join(directory, 'tsconfig.json'), JSON.stringify({ compilerOptions: { target: 'ESNext', module: 'ESNext', moduleDetection: 'legacy', strict: false, outDir: 'out' }, files: ['main.ts'] }));
    writeFileSync(path.join(directory, 'main.ts'), `declare function outside(): void;
function target() { return 1; }
class Klass {}
outside();
const observed = target();
const classRead = Klass;
function obtainThis() { return this; }
function C() {}
C.prototype = obtainThis();
const instance = new C();
const key = 'item' + '';
const exactRead = instance.item;
const dynamicRead = instance[key];
`);
    execFileSync(process.env.TYPE_SCRIPT_NATIVE, ['-p', path.join(directory, 'tsconfig.json'), '--pretty', 'false'], { encoding: 'utf8' });
    const emitted = readFileSync(path.join(directory, 'out/main.js'), 'utf8');
    // TS 7.0.2 always emits strict code, even for a source script with
    // strict=false. Check that runtime, then explicitly exercise the review's
    // non-strict ECMAScript premise with only the generated directive removed.
    assert.ok(emitted.startsWith('"use strict";\n'));
    for (const strict of [true, false]) {
      const context = vm.createContext({ item: 42 });
      context.outside = () => vm.runInContext('globalThis.target = () => 2; Klass = class Replacement {};', context);
      vm.runInContext(strict ? emitted : emitted.slice('"use strict";\n'.length), context);
      assert.equal(vm.runInContext('observed', context), 2);
      assert.equal(vm.runInContext('classRead.name', context), 'Replacement');
      assert.equal(vm.runInContext('exactRead', context), strict ? undefined : 42);
      assert.equal(vm.runInContext('dynamicRead', context), strict ? undefined : 42);
    }
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
});
