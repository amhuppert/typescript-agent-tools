import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {test} from 'node:test';
import {compilerHookOracle, typeOracle} from './type-oracle.mjs';
import {lineStarts, position} from './semantic-oracle.mjs';

const root = path.resolve('fixtures/types/enum-summary-continuation');
const expected = JSON.parse(fs.readFileSync(path.join(root, 'expected.json'), 'utf8'));
// Routine reruns must not replace the certified P5a receipt archive.
const output = path.resolve('.cc/temp/enum-summary-continuation');
const names = ['union-failed', 'union-enum-repaired', 'union-repaired',
  'spelling-failed', 'spelling-enum-repaired', 'spelling-repaired', 'union-coalescing'];
const boundaries = value => Object.entries(value.observations ?? {})
  .filter(([key]) => key.startsWith('diagnosticContinuation:'))
  .sort(([a], [b]) => Number(a.split(':')[1]) - Number(b.split(':')[1])).map(([, row]) => row);
const stripBoundaries = value => {
  if (Array.isArray(value)) return value.map(stripBoundaries);
  if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value)
    .filter(([key]) => key !== 'diagnosticContinuation' && !key.startsWith('diagnosticContinuation:'))
    .map(([key, child]) => [key, stripBoundaries(child)]));
  return value;
};

test('enum summary phases use fresh ordinary compilers and a nonsemantic observer', async () => {
  fs.mkdirSync(output, {recursive: true});
  for (const name of names) {
    const file = `${name}.ts`, config = path.join(root, `${name}.json`);
    const source = fs.readFileSync(path.join(root, file), 'utf8');
    const at = {file, ...position(lineStarts(source), source.indexOf('/*#query*/') + '/*#query*/'.length)};
    const request = {at, singleThreadBinding: true, inspectDiagnosticCache: true,
      inspectExpressionAcquisitions: true, inspectPresentationReduction: true,
      inspectDiagnosticContinuation: true, inspectEnumContinuation: true};
    const plainRequest = {...request, inspectEnumContinuation: false};
    const apiRequest = {at, properties: false, diagnostics: true};
    const startUtc = new Date().toISOString();
    const native = await compilerHookOracle(config, request);
    const plain = await compilerHookOracle(config, plainRequest);
    const api = await typeOracle(config, apiRequest);
    fs.writeFileSync(path.join(output, `${name}.json`), JSON.stringify({name, source,
      config, configSource: fs.readFileSync(config, 'utf8'), request, plainRequest, apiRequest,
      startUtc, endUtc: new Date().toISOString(), native, plain, api}, null, 2) + '\n');
    assert.equal(native.compiler, '7.0.2');
    assert.equal(native.sourceCommit, '2bd066d87f5bafd315be9f40889d0a60b9e58e0b');
    assert.equal(native.history, 'baseline');
    assert.equal(native.checkerCount, 1);
    assert.deepEqual(native.demandFailures, []);
    assert.equal(native.errorType, false);
    assert.deepEqual([native.summary, native.errorType], [api.summary, api.errorType], name);
    assert.deepEqual(api.properties, []);
    assert.equal(native.inputHashes.find(row => row.file === path.join(root, file)).sha256,
      createHash('sha256').update(source).digest('hex'));
    assert.deepEqual(stripBoundaries(native), stripBoundaries(plain), `${name}: all previous fields unchanged`);
    for (const key of [null, 'beforeSummary']) {
      assert.deepEqual(boundaries(key ? native[key] : native).filter(row => !row.operation.startsWith('enum')),
        boundaries(key ? plain[key] : plain), `${name}/${key}: previous boundary observations unchanged`);
    }
    const row = expected.find(row => row.name === name);
    assert.deepEqual(at, row.at);
    assert.equal(native.summary, row.summary, name);
    assert.equal(native.beforeSummary.displayAcquisitions.length, row.beforeCount, name);
    assert.deepEqual(boundaries(native).filter(event => event.operation.startsWith('enum'))
      .map(event => [event.operation, event.event, event.acquisitions, event.flags]), row.phases, name);
    assert.deepEqual(native.displayAcquisitions.filter(event => event.event === 'exit'
      && event.operation === 'getTypeFromTypeNode' && event.errorType)
      .map(event => [event.pos, event.end, source.slice(event.pos, event.end).trim()]), row.annotationErrors, name);
    // Membership only: phase offsets and actual cache flags establish order.
    assert.deepEqual(native.diagnosticCodes, row.codes, name);
    assert.deepEqual(native.beforeSummary.diagnosticCodes, []);
    assert.ok(!native.beforeSummary.displayAcquisitions.some(row => row.event === 'exit' && row.errorType));
    assert.deepEqual(native.displayAcquisitions.slice(0, native.beforeSummary.displayAcquisitions.length),
      native.beforeSummary.displayAcquisitions);
  }
});

test('nominal root leaves enum child cold; entered child summary completes both parent reads', async () => {
  fs.mkdirSync(output, {recursive: true});
  for (const name of ['graph-failed', 'graph-repaired']) {
    const file = `${name}.ts`, config = path.join(root, `${name}.json`);
    const source = fs.readFileSync(path.join(root, file), 'utf8');
    for (const selected of ['query', 'child']) {
      const marker = `/*#${selected}*/`;
      const at = {file, ...position(lineStarts(source), source.indexOf(marker) + marker.length)};
      const request = {at, singleThreadBinding: true, inspectDiagnosticCache: true,
        inspectExpressionAcquisitions: true, inspectPresentationReduction: true,
        inspectDiagnosticContinuation: true, inspectEnumContinuation: true};
      const plainRequest = {...request, inspectEnumContinuation: false};
      const apiRequest = {at, properties: false, diagnostics: true};
      const startUtc = new Date().toISOString();
      const native = await compilerHookOracle(config, request);
      const plain = await compilerHookOracle(config, plainRequest);
      const api = await typeOracle(config, apiRequest);
      fs.writeFileSync(path.join(output, `${name}-${selected}.json`), JSON.stringify({name,
        selected, source, config, configSource: fs.readFileSync(config, 'utf8'), request,
        plainRequest, apiRequest, startUtc, endUtc: new Date().toISOString(), native, plain, api}, null, 2) + '\n');
      assert.equal(native.compiler, '7.0.2');
      assert.equal(native.sourceCommit, '2bd066d87f5bafd315be9f40889d0a60b9e58e0b');
      assert.equal(native.history, 'baseline');
      assert.equal(native.checkerCount, 1);
      assert.deepEqual(native.demandFailures, []);
      assert.equal(native.errorType, false);
      assert.deepEqual([native.summary, native.errorType], [api.summary, api.errorType]);
      assert.deepEqual(api.properties, []);
      assert.equal(native.inputHashes.find(row => row.file === path.join(root, file)).sha256,
        createHash('sha256').update(source).digest('hex'));
      assert.deepEqual(stripBoundaries(native), stripBoundaries(plain));
      for (const key of [null, 'beforeSummary']) {
        assert.deepEqual(boundaries(key ? native[key] : native).filter(row => !row.operation.startsWith('enum')),
          boundaries(key ? plain[key] : plain));
      }
      const before = native.beforeSummary.displayAcquisitions;
      assert.deepEqual(native.displayAcquisitions.slice(0, before.length), before);
      assert.ok(!before.some(row => row.event === 'exit' && row.errorType));
      assert.deepEqual(native.beforeSummary.diagnosticCodes, []);
      assert.deepEqual(boundaries(native.beforeSummary).filter(row => row.operation.startsWith('enum')), []);
      const later = native.displayAcquisitions.slice(before.length);
      const missing = [...source.matchAll(/Missing\w+/g)];
      const errors = later.filter(row => row.operation === 'getTypeFromTypeNode' && row.event === 'exit' && row.errorType);
      assert.deepEqual(errors.map(row => missing.find(match => match.index + match[0].length === row.end)?.[0]),
        selected === 'child' && name === 'graph-failed' ? ['MissingEnum', 'MissingChild', 'MissingTail'] : []);
      assert.equal(native.summary, selected === 'query' ? 'Box' : name === 'graph-failed'
        ? '{ first: E.A | { child: MissingChild; }; tail: MissingTail; }'
        : '{ first: E.A | { child: string; }; tail: boolean; }');
      const phases = boundaries(native).filter(row => row.operation.startsWith('enum'));
      // This child has exactly the original union's native questions and cache
      // states. Initial child selection adds only a clean prefix acquisition.
      const original = expected.find(row => row.name === 'union-failed');
      assert.deepEqual(phases.map(row => [row.operation, row.event, row.acquisitions - before.length, row.flags]),
        selected === 'query' ? [] : original.phases.map(([operation, event, acquisitions, flags]) =>
          [operation, event, acquisitions - original.beforeCount, flags]));
      assert.deepEqual(native.diagnosticCodes, errors.map(() => 2304));
    }
  }
});
