import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {test} from 'node:test';
import {compilerHookOracle, typeOracle} from './type-oracle.mjs';
import {lineStarts, position} from './semantic-oracle.mjs';

const root = path.resolve('fixtures/types/property-summary-continuation');
const output = path.resolve('.cc/temp/property-summary-continuation');
const names = ['plain-failed', 'plain-first-repaired', 'plain-repaired',
  'accessor-failed', 'accessor-write-repaired', 'accessor-repaired'];

test('public property summary continues from recovered reads and mode selection', async () => {
  fs.mkdirSync(output, {recursive: true});
  for (const name of names) {
    const file = `${name}.ts`, config = path.join(root, `${name}.json`);
    const source = fs.readFileSync(path.join(root, file), 'utf8');
    const at = {file, ...position(lineStarts(source), source.indexOf('/*#query*/') + '/*#query*/'.length)};
    const request = {at, singleThreadBinding: true, inspectDiagnosticCache: true,
      inspectExpressionAcquisitions: true, inspectPresentationReduction: true,
      inspectDiagnosticContinuation: true};
    const native = await compilerHookOracle(config, request);
    const apiRequest = {at, properties: false, diagnostics: true};
    const api = await typeOracle(config, apiRequest);
    fs.writeFileSync(path.join(output, `${name}.json`), JSON.stringify({name, source,
      config, configSource: fs.readFileSync(config, 'utf8'), request, apiRequest, native, api}, null, 2)+'\n');
    assert.equal(native.compiler, '7.0.2');
    assert.equal(native.sourceCommit, '2bd066d87f5bafd315be9f40889d0a60b9e58e0b');
    assert.equal(native.history, 'baseline');
    assert.equal(native.checkerCount, 1);
    assert.deepEqual(native.demandFailures, []);
    assert.equal(native.errorType, false);
    assert.deepEqual([native.summary, native.errorType], [api.summary, api.errorType], name);
    assert.equal(native.inputHashes.find(row => row.file === path.join(root, file)).sha256,
      createHash('sha256').update(source).digest('hex'));
    const before = native.beforeSummary.displayAcquisitions;
    assert.deepEqual(native.displayAcquisitions.slice(0, before.length), before);
    assert.ok(!before.some(row => row.event === 'exit' && row.errorType), `${name}: clean initial acquisition`);
    const later = native.displayAcquisitions.slice(before.length);
    assert.ok(later.some(row => row.event === 'exit' && row.operation === 'getTypeOfSymbol' && row.name === 'tail'),
      `${name}: full summary acquires later sibling`);
    const missing = [...source.matchAll(/Missing\w+/g)];
    for (const match of missing) assert.ok(later.some(row => row.operation === 'getTypeFromTypeNode'
      && row.event === 'exit' && row.errorType && row.end === match.index + match[0].length),
    `${name}: full summary acquires ${match[0]}`);
    // The existing boundary observer isolates the one external full summary.
    // No internal diagnostic string rendering or later property API is involved.
    const boundaries = Object.entries(native.observations)
      .filter(([key]) => key.startsWith('diagnosticContinuation:'))
      .sort(([a], [b]) => Number(a.split(':')[1]) - Number(b.split(':')[1]))
      .map(([, event]) => event);
    assert.equal(native.beforeSummary.counters.diagnosticContinuation ?? 0, 0);
    const strings = boundaries.filter(event => event.operation === 'string');
    assert.deepEqual(strings.map(event => [event.event, event.acquisitions]),
      [['enter', before.length], ['exit', native.displayAcquisitions.length]]);
    const stack = [], intervals = [];
    for (const event of boundaries) {
      if (event.event === 'enter') stack.push(event);
      else {
        const enter = stack.pop();
        assert.ok(enter);
        assert.deepEqual([event.operation, event.level], [enter.operation, enter.level]);
        intervals.push({enter, exit: event});
      }
    }
    assert.deepEqual(stack, []);
    const expectedErrors = name === 'plain-failed' ? ['MissingFirst', 'MissingTail']
      : name === 'plain-first-repaired' ? ['MissingTail']
      : name === 'accessor-failed' ? ['MissingWrite', 'MissingChild', 'MissingTail']
      : name === 'accessor-write-repaired' ? ['MissingChild', 'MissingTail'] : [];
    const errors = later.filter(event => event.operation === 'getTypeFromTypeNode'
      && event.event === 'exit' && event.errorType);
    assert.deepEqual(errors.map(event => missing.find(match => match.index + match[0].length === event.end)?.[0]),
      expectedErrors, `${name}: ordered annotation acquisitions`);
    const symbols = later.filter(event => event.operation === 'getTypeOfSymbol' && event.event === 'exit');
    assert.deepEqual(symbols.map(event => event.name), name.startsWith('plain-')
      ? ['first', 'first', 'tail', 'tail'] : name === 'accessor-failed'
        ? ['first', 'child', 'child', 'tail', 'tail'] : ['first', 'child', 'child', 'value', 'tail', 'tail']);
    assert.equal(symbols[0].errorType, name === 'plain-failed');
    if (name === 'accessor-failed') {
      const acquisitions = native.displayAcquisitions;
      const write = acquisitions.findIndex(event => event.operation === 'getTypeFromTypeNode'
        && event.event === 'exit' && event.end === source.indexOf('MissingWrite') + 'MissingWrite'.length);
      const child = acquisitions.findIndex(event => event.operation === 'getTypeOfSymbol'
        && event.event === 'enter' && event.name === 'child');
      const tail = acquisitions.findIndex(event => event.operation === 'getTypeOfSymbol'
        && event.event === 'enter' && event.name === 'tail');
      assert.ok(write < child && child < tail);
      assert.ok(intervals.some(({enter, exit}) => enter.operation === 'node'
        && enter.acquisitions > write && enter.acquisitions <= child
        && exit.acquisitions > child && exit.acquisitions <= tail),
      'nested read belongs to first property serialization, before the sibling');
      assert.equal(native.summary, '{ first: { child: MissingChild; }; tail: MissingTail; }',
        'error write selects plain property rendering of the retained read');
    }
    assert.deepEqual(api.properties, [], 'no independent property traversal');
    assert.deepEqual(native.beforeSummary.diagnosticCodes, []);
    assert.deepEqual(native.diagnosticCodes, missing.map(() => 2304));
  }
});

test('nominal graph root stays clean while its entered child display acquires ordered recovery', async () => {
  fs.mkdirSync(output, {recursive: true});
  for (const name of ['graph-failed', 'graph-repaired']) {
    const file = `${name}.ts`, config = path.join(root, `${name}.json`);
    const source = fs.readFileSync(path.join(root, file), 'utf8');
    for (const selected of ['query', 'child']) {
      const marker = `/*#${selected}*/`;
      const at = {file, ...position(lineStarts(source), source.indexOf(marker) + marker.length)};
      const request = {at, singleThreadBinding: true, inspectDiagnosticCache: true,
        inspectExpressionAcquisitions: true, inspectPresentationReduction: true,
        inspectDiagnosticContinuation: true};
      const native = await compilerHookOracle(config, request);
      const apiRequest = {at, properties: false, diagnostics: true};
      const api = await typeOracle(config, apiRequest);
      fs.writeFileSync(path.join(output, `${name}-${selected}.json`), JSON.stringify({name,
        selected, source, config, configSource: fs.readFileSync(config, 'utf8'),
        request, apiRequest, native, api}, null, 2)+'\n');
      assert.equal(native.compiler, '7.0.2');
      assert.equal(native.sourceCommit, '2bd066d87f5bafd315be9f40889d0a60b9e58e0b');
      assert.equal(native.history, 'baseline');
      assert.equal(native.checkerCount, 1);
      assert.deepEqual(native.demandFailures, []);
      assert.equal(native.errorType, false);
      assert.deepEqual([native.summary, native.errorType], [api.summary, api.errorType]);
      assert.equal(native.inputHashes.find(row => row.file === path.join(root, file)).sha256,
        createHash('sha256').update(source).digest('hex'));
      const before = native.beforeSummary.displayAcquisitions;
      assert.deepEqual(native.displayAcquisitions.slice(0, before.length), before);
      assert.ok(!before.some(event => event.event === 'exit' && event.errorType));
      assert.deepEqual(native.beforeSummary.diagnosticCodes, []);
      const later = native.displayAcquisitions.slice(before.length);
      const symbols = later.filter(event => event.operation === 'getTypeOfSymbol' && event.event === 'exit');
      assert.deepEqual(symbols.map(event => event.name), selected === 'child'
        ? ['first', 'first', 'tail', 'tail'] : []);
      const missing = [...source.matchAll(/Missing\w+/g)];
      const errors = later.filter(event => event.operation === 'getTypeFromTypeNode'
        && event.event === 'exit' && event.errorType);
      assert.deepEqual(errors.map(event => missing.find(match => match.index + match[0].length === event.end)?.[0]),
        selected === 'child' && name === 'graph-failed' ? ['MissingFirst', 'MissingTail'] : []);
      assert.equal(native.summary, selected === 'query' ? 'Box' : name === 'graph-failed'
        ? '{ first: MissingFirst; tail: MissingTail; }' : '{ first: number; tail: boolean; }');
      const strings = Object.entries(native.observations)
        .filter(([key]) => key.startsWith('diagnosticContinuation:'))
        .sort(([a], [b]) => Number(a.split(':')[1]) - Number(b.split(':')[1]))
        .map(([, event]) => event).filter(event => event.operation === 'string');
      assert.equal(native.beforeSummary.counters.diagnosticContinuation ?? 0, 0);
      assert.deepEqual(strings.map(event => [event.event, event.acquisitions]),
        [['enter', before.length], ['exit', native.displayAcquisitions.length]]);
      assert.deepEqual(api.properties, []);
      assert.deepEqual(native.diagnosticCodes, errors.map(() => 2304));
    }
  }
});
