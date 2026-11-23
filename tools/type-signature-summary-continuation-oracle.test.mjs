import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {test} from 'node:test';
import {compilerHookOracle, typeOracle} from './type-oracle.mjs';
import {lineStarts, position} from './semantic-oracle.mjs';

const root = path.resolve('fixtures/types/signature-summary-continuation');
const output = path.resolve('.cc/temp/signature-summary-continuation');
const names = ['raw-failed', 'raw-rest-repaired', 'raw-parameters-repaired', 'raw-repaired',
  'tuple-failed', 'tuple-argument-repaired', 'tuple-repaired', 'raw-return-tail'];

test('signature summary acquisition phases have fresh ordinary compiler results', async () => {
  fs.mkdirSync(output, {recursive: true});
  for (const name of names) {
    const file = `${name}.ts`, config = path.join(root, `${name}.json`);
    const source = fs.readFileSync(path.join(root, file), 'utf8');
    const at = {file, ...position(lineStarts(source), source.indexOf('/*#query*/') + '/*#query*/'.length)};
    const request = {at, singleThreadBinding: true, inspectDiagnosticCache: true,
      inspectExpressionAcquisitions: true, inspectPresentationReduction: true,
      inspectDiagnosticContinuation: true, inspectSignatureContinuation: true};
    const native = await compilerHookOracle(config, request);
    const plainRequest = {...request, inspectSignatureContinuation: false};
    const plain = await compilerHookOracle(config, plainRequest);
    const apiRequest = {at, properties: false, diagnostics: true};
    const api = await typeOracle(config, apiRequest);
    fs.writeFileSync(path.join(output, `${name}.json`), JSON.stringify({name, source,
      config, configSource: fs.readFileSync(config, 'utf8'), request, plainRequest, apiRequest, native, plain, api}, null, 2)+'\n');
    assert.equal(native.compiler, '7.0.2');
    assert.equal(native.sourceCommit, '2bd066d87f5bafd315be9f40889d0a60b9e58e0b');
    assert.equal(native.history, 'baseline');
    assert.equal(native.checkerCount, 1);
    assert.deepEqual(native.demandFailures, []);
    assert.equal(native.errorType, false);
    assert.deepEqual([native.summary, native.errorType], [api.summary, api.errorType], name);
    assert.equal(native.inputHashes.find(row => row.file === path.join(root, file)).sha256,
      createHash('sha256').update(source).digest('hex'));
    assert.deepEqual(api.properties, []);
    assert.equal(native.summary, {
      'raw-failed': '(p: P, ...s: S) => R',
      'raw-rest-repaired': '(p: P, ...s: number[]) => R',
      'raw-parameters-repaired': '(p: string, ...s: number[]) => R',
      'raw-repaired': '(p: string, ...s: number[]) => boolean',
      'tuple-failed': '(p: P, a: A, b: number) => R',
      'tuple-argument-repaired': '(p: P, a: string, b: number) => R',
      'tuple-repaired': '(p: string, a: string, b: number) => boolean',
      'raw-return-tail': '{ (...s: number[]): R; (q: Q): boolean; }',
    }[name]);
    // Only the new boundary stream/counter differs. Preserve full preexisting
    // acquisition, display, reduction, diagnostic and result observations.
    const withoutBoundaries = value => {
      if (Array.isArray(value)) return value.map(withoutBoundaries);
      if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value)
        .filter(([key]) => key !== 'diagnosticContinuation' && !key.startsWith('diagnosticContinuation:'))
        .map(([key, child]) => [key, withoutBoundaries(child)]));
      return value;
    };
    assert.deepEqual(withoutBoundaries(native), withoutBoundaries(plain), `${name}: plain/observed equivalence`);
    const before = native.beforeSummary.displayAcquisitions;
    assert.equal(before.length, 4);
    assert.ok(!before.some(event => event.event === 'exit' && event.errorType));
    assert.deepEqual(native.beforeSummary.diagnosticCodes, []);
    assert.deepEqual(native.displayAcquisitions.slice(0, before.length), before);
    const events = Object.entries(native.observations)
      .filter(([key]) => key.startsWith('diagnosticContinuation:'))
      .sort(([a], [b]) => Number(a.split(':')[1]) - Number(b.split(':')[1]))
      .map(([, event]) => event);
    const plainBoundaries = Object.entries(plain.observations)
      .filter(([key]) => key.startsWith('diagnosticContinuation:'))
      .sort(([a], [b]) => Number(a.split(':')[1]) - Number(b.split(':')[1]))
      .map(([, event]) => event);
    assert.deepEqual(events.filter(event => ['string', 'node'].includes(event.operation)), plainBoundaries,
      `${name}: existing diagnostic boundaries unchanged`);
    const selected = events.filter(event => ['string', 'expandedParameters', 'parameterDeclaration', 'signatureReturn'].includes(event.operation));
    if (name === 'raw-return-tail') {
      assert.equal(native.summary, '{ (...s: number[]): R; (q: Q): boolean; }');
      assert.deepEqual(selected.map(event => [event.operation, event.event, event.acquisitions]), [
        ['string', 'enter', 4], ['expandedParameters', 'enter', 4], ['expandedParameters', 'exit', 10],
        ['parameterDeclaration', 'enter', 10], ['parameterDeclaration', 'exit', 12],
        ['signatureReturn', 'enter', 12], ['signatureReturn', 'exit', 14],
        ['expandedParameters', 'enter', 14], ['expandedParameters', 'exit', 14],
        ['parameterDeclaration', 'enter', 14], ['parameterDeclaration', 'exit', 18],
        ['signatureReturn', 'enter', 18], ['signatureReturn', 'exit', 20], ['string', 'exit', 20],
      ]);
      const errors = native.displayAcquisitions.filter(event => event.event === 'exit'
        && event.operation === 'getTypeFromTypeNode' && event.errorType);
      assert.deepEqual(errors.map(event => source.slice(event.pos, event.end).trim()), ['R', 'Q']);
      assert.deepEqual(native.diagnosticCodes, [2304, 2304]);
      continue;
    }
    const tuple = name.startsWith('tuple-');
    const restEnd = tuple ? 16 : name === 'raw-failed' ? 8 : 10;
    const parameterEnd = restEnd + (tuple ? 8 : 6);
    assert.deepEqual(selected.map(event => [event.operation, event.event, event.acquisitions]), [
      ['string', 'enter', 4], ['expandedParameters', 'enter', 4], ['expandedParameters', 'exit', restEnd],
      ['parameterDeclaration', 'enter', restEnd], ['parameterDeclaration', 'exit', restEnd + 4],
      ['parameterDeclaration', 'enter', restEnd + 4], ['parameterDeclaration', 'exit', restEnd + 6],
      ...(tuple ? [['parameterDeclaration', 'enter', restEnd + 6], ['parameterDeclaration', 'exit', restEnd + 8]] : []),
      ['signatureReturn', 'enter', parameterEnd], ['signatureReturn', 'exit', parameterEnd + 2],
      ['string', 'exit', parameterEnd + 2],
    ], `${name}: expansion before retained parameter and return display`);
    const symbols = native.displayAcquisitions.slice(4)
      .filter(event => event.event === 'exit' && event.operation === 'getTypeOfSymbol');
    assert.deepEqual(symbols.map(event => event.name), tuple ? ['s', 'p', 'a', 'b'] : ['s', 'p', 's']);
    if (name === 'raw-failed') {
      assert.equal(symbols[0].errorType, true);
      assert.equal(symbols[2].type, symbols[0].type, 'actual cached rest read, not another missing name');
    }
    if (name === 'tuple-failed') {
      assert.equal(symbols[0].errorType, false, 'tuple identity survives failed argument');
      assert.equal(symbols[2].errorType, true, 'synthetic parameter stores computed argument type');
      assert.equal(symbols[2].declarationPos, undefined, 'fresh synthetic symbol');
    }
    const errors = native.displayAcquisitions.filter(event => event.event === 'exit'
      && event.operation === 'getTypeFromTypeNode' && event.errorType && event.kind === 184);
    const expected = {
      'raw-failed': ['S', 'P', 'R'], 'raw-rest-repaired': ['P', 'R'],
      'raw-parameters-repaired': ['R'], 'raw-repaired': [],
      'tuple-failed': ['A', 'P', 'R'], 'tuple-argument-repaired': ['P', 'R'], 'tuple-repaired': [],
    }[name];
    assert.deepEqual(errors.map(event => source.slice(event.pos, event.end).trim()), expected);
    assert.deepEqual(native.diagnosticCodes, expected.map(() => 2304));
  }
});

// Bounded P4b additions: these ordinary acquisitions establish new public
// expectations, not goldens derived from the Rust answer. Original rows above
// and the opt-in observer are unchanged.
test('signature option, shared-clause, order and graph-child controls retain native phases', async () => {
  const rows = JSON.parse(fs.readFileSync(path.join(root, 'bounded-controls.json'), 'utf8'));
  const stripBoundaries = value => {
    if (Array.isArray(value)) return value.map(stripBoundaries);
    if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value)
      .filter(([key]) => key !== 'diagnosticContinuation' && !key.startsWith('diagnosticContinuation:'))
      .map(([key, child]) => [key, stripBoundaries(child)]));
    return value;
  };
  const boundaries = native => Object.entries(native.observations)
    .filter(([key]) => key.startsWith('diagnosticContinuation:'))
    .sort(([a], [b]) => Number(a.split(':')[1]) - Number(b.split(':')[1])).map(([, event]) => event);
  fs.mkdirSync(output, {recursive: true});
  for (const row of rows) {
    const source = fs.readFileSync(path.join(root, row.file), 'utf8');
    const config = path.join(root, row.config);
    const request = {at: row.at, singleThreadBinding: true, inspectDiagnosticCache: true,
      inspectExpressionAcquisitions: true, inspectPresentationReduction: true,
      inspectDiagnosticContinuation: true, inspectSignatureContinuation: true};
    const plainRequest = {...request, inspectSignatureContinuation: false};
    const apiRequest = {at: row.at, properties: false, diagnostics: true};
    const native = await compilerHookOracle(config, request);
    const plain = await compilerHookOracle(config, plainRequest);
    const api = await typeOracle(config, apiRequest);
    fs.writeFileSync(path.join(output, `${row.name}.json`), JSON.stringify({source,
      config, configSource: fs.readFileSync(config, 'utf8'), request, plainRequest, apiRequest,
      native, plain, api}, null, 2)+'\n');
    assert.equal(native.compiler, '7.0.2');
    assert.equal(native.sourceCommit, '2bd066d87f5bafd315be9f40889d0a60b9e58e0b');
    assert.equal(native.history, 'baseline');
    assert.equal(native.checkerCount, 1);
    assert.deepEqual(native.demandFailures, []);
    assert.equal(native.errorType, false);
    assert.equal(native.summary, row.summary, row.name);
    assert.deepEqual([api.summary, api.errorType], [row.summary, false], row.name);
    assert.deepEqual(api.properties, []);
    assert.equal(native.inputHashes.find(entry => entry.file === path.join(root, row.file)).sha256,
      createHash('sha256').update(source).digest('hex'));
    assert.deepEqual(stripBoundaries(native), stripBoundaries(plain), `${row.name}: observer equivalence`);
    assert.deepEqual(boundaries(native).filter(event => ['string', 'node'].includes(event.operation)),
      boundaries(plain), `${row.name}: original boundaries`);
    const before = native.beforeSummary.displayAcquisitions;
    assert.equal(before.length, row.beforeCount, row.name);
    assert.ok(!before.some(event => event.event === 'exit' && event.errorType), row.name);
    assert.deepEqual(native.beforeSummary.diagnosticCodes, [], row.name);
    assert.deepEqual(native.displayAcquisitions.slice(0, before.length), before);
    assert.deepEqual(boundaries(native)
      .filter(event => ['string', 'expandedParameters', 'parameterDeclaration', 'signatureReturn'].includes(event.operation))
      .map(event => [event.operation, event.event, event.acquisitions]), row.phases, row.name);
    assert.deepEqual(native.displayAcquisitions.filter(event => event.event === 'exit'
      && event.operation === 'getTypeFromTypeNode' && event.errorType && event.kind === 184)
      .map(event => [event.pos, event.end, source.slice(event.pos, event.end).trim()]), row.annotationErrors, row.name);
    assert.deepEqual(native.displayAcquisitions.slice(before.length)
      .filter(event => event.event === 'exit' && event.operation === 'getTypeOfSymbol')
      .map(event => [event.name, event.errorType]), row.symbols, row.name);
    const acquired = native.displayAcquisitions;
    if (row.name === 'required-initialized-strict') {
      const raw = acquired.find(event => event.event === 'exit'
        && event.operation === 'getTypeOfSymbol' && event.name === 'p');
      const annotations = acquired.filter(event => event.event === 'exit'
        && event.operation === 'getTypeFromTypeNode' && source.slice(event.pos, event.end).trim() === 'P');
      assert.equal(annotations.length, 2, 'native raw read then annotation/undefined eligibility check');
      assert.ok(annotations.every(event => event.type === raw.type));
    }
    if (row.name === 'accessor') {
      for (const text of ['[X]', '[Y]']) {
        const reads = acquired.filter(event => event.event === 'exit'
          && event.operation === 'getTypeFromTypeNode' && source.slice(event.pos, event.end).trim() === text);
        assert.equal(reads.length, 2, `${text}: mode then signature operand`);
        assert.equal(reads[0].type, reads[1].type, 'cached tuple identity');
        assert.ok(reads.every(event => !event.errorType), 'non-error outer types retain accessor mode');
      }
    }
  }
});
