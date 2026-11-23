import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {test} from 'node:test';
import {compilerHookOracle, typeOracle} from './type-oracle.mjs';
import {lineStarts, position} from './semantic-oracle.mjs';

const descriptor = JSON.parse(fs.readFileSync(new URL('../fixtures/types/flow-identifier-tail/cases.json', import.meta.url), 'utf8'));
const depth = JSON.parse(fs.readFileSync(new URL('../fixtures/types/flow-families/depth/cases.json', import.meta.url), 'utf8'));
const matrix = [
  ...depth.cases.slice(0, 4).map(row => ({name: row.name, source: depth.prefix + row.line.repeat(row.count) + depth.suffix, failed: row.count >= 2000 && row.count < 4000, depth: row.count === 4000 ? 0 : Math.min(row.count, 2000)})),
  ...descriptor.families.flatMap(family => [1999, 2000, 2001, 4000].map(count => ({
    name: `${family.name}${count}`, family: family.name, count,
    source: descriptor.prefix + (count === 4000 ? descriptor.assignment : descriptor.guard).repeat(count) + descriptor.receiver + family.suffix,
    failed: count >= 2000 && count < 4000, depth: count === 4000 ? 0 : Math.min(count, 2000),
  }))),
];
const phaseRows = native => Object.entries(native.beforeSummary.observations)
  .filter(([key]) => key.startsWith('identifierTail:'))
  .sort(([a], [b]) => Number(a.split(':')[1]) - Number(b.split(':')[1]))
  .map(([, row]) => row);

test('identifier tail after the ordinary native analysis limit', async () => {
  const root = path.resolve('.cc/temp/type-flow-identifier-tail/native-matrix');
  fs.mkdirSync(root, {recursive: true});
  const rows = [];
  for (const strict of [true, false]) for (const row of matrix) {
    const directory = path.join(root, `${strict ? 'strict' : 'loose'}-${row.name}`);
    fs.mkdirSync(directory, {recursive: true});
    fs.writeFileSync(path.join(directory, 'flow.ts'), row.source);
    const config = path.join(directory, 'tsconfig.json');
    const options = {compilerOptions: {strict, noLib: true}, files: ['flow.ts']};
    fs.writeFileSync(config, JSON.stringify(options));
    const offset = row.source.indexOf('/*#query*/') + '/*#query*/'.length;
    const at = {file: 'flow.ts', ...position(lineStarts(row.source), offset)};
    const request = {at, properties: false, inspectIdentifierTail: true, inspectDiagnosticCache: true, inspectExpressionAcquisitions: true};
    // Every call starts its own fresh checker. Later-read proof is exclusively
    // within native.beforeSummary, never composed across these three calls.
    const native = await compilerHookOracle(config, request);
    const plain = await compilerHookOracle(config, {...request, inspectIdentifierTail: false});
    const api = await typeOracle(config, {at, properties: false});
    const phases = phaseRows(native);
    fs.writeFileSync(path.join(directory, 'evidence.json'), JSON.stringify({at, offset, options, request, freshness: 'one new checker per oracle call', native, plain, api}, null, 2)+'\n');
    rows.push({name: row.name, strict, at, summary: native.summary, errorType: native.errorType,
      codes: native.beforeSummary.diagnosticCodes, failures: native.beforeSummary.demandFailures,
      depth: native.beforeSummary.counters.flowDepth, phases});
    fs.writeFileSync(path.join(root, 'rows.json'), JSON.stringify(rows, null, 2)+'\n');
    assert.equal(native.compiler, '7.0.2');
    assert.equal(native.checkerCount, 1);
    assert.deepEqual([api.summary, api.errorType], [native.summary, native.errorType]);
    assert.deepEqual([plain.summary, plain.errorType], [native.summary, native.errorType]);
    for (const key of ['diagnosticCodes', 'demandFailures', 'displayAcquisitions'])
      assert.deepEqual(native.beforeSummary[key], plain.beforeSummary[key], `${row.name}: phase markers must not alter ${key}`);
    assert.equal(native.errorType, row.failed, row.name);
    assert.equal(native.beforeSummary.counters.flowDepth, row.depth, row.name);
    assert.deepEqual(native.beforeSummary.diagnosticCodes, [...Array(strict ? 10 : 8).fill(2318), ...(row.failed ? [2563] : [])], row.name);
    assert.equal(native.summary, row.failed ? 'any' : row.family ? 'number' : row.name === 'depthFlat4000' ? 'string' : 'string | number', row.name);
    assert.deepEqual(native.beforeSummary.demandFailures, row.failed ? ['error_type'] : [], row.name);
    if (!row.family) continue;
    const seedEnd = row.source.lastIndexOf('seed;') + 4;
    const receiverEnd = offset + 'receiver'.length;
    const flows = phases.filter(p => p.event === 'flowEnter');
    assert.equal(flows.find(p => p.end === seedEnd)?.disabled, false, row.name);
    assert.equal(flows.find(p => p.end === receiverEnd)?.disabled, row.failed, row.name);
    const expectedFlowEnds = [seedEnd, receiverEnd];
    if (row.family === 'dependent') expectedFlowEnds.push(row.source.indexOf(']', offset));
    assert.deepEqual(flows.map(p => p.end), expectedFlowEnds, `${row.name}: acquisition order`);
    const receiverTail = phases.find(p => p.event === 'identifierTail' && p.end === receiverEnd);
    assert.equal(receiverTail?.errorType, row.failed, row.name);
    const target = phases.find(p => p.event === 'targetEnter' && p.end === receiverEnd);
    assert.ok(target, row.name);
    const afterTarget = native.beforeSummary.displayAcquisitions.slice(target.acquisitions);
    if (row.family === 'nonnull') {
      assert.equal(afterTarget.filter(p => p.event === 'enter').length, 0, row.name);
    } else {
      const indexStart = row.source.indexOf('[', offset) + 1;
      const indexEnd = row.source.indexOf(']', indexStart);
      assert.equal(afterTarget[0].operation, 'checkExpressionEx');
      assert.equal(afterTarget[0].event, 'enter');
      assert.equal(afterTarget[0].pos, indexStart);
      assert.equal(afterTarget[0].end, indexEnd);
      if (row.family === 'dependent') {
        assert.equal(flows.find(p => p.end === indexEnd)?.disabled, row.failed, row.name);
        assert.ok(afterTarget.some(p => p.operation === 'getTypeOfSymbol' && p.name === 'index' && p.event === 'enter'));
        assert.equal(afterTarget.find(p => p.event === 'exit' && p.end === indexEnd)?.errorType, row.failed, row.name);
      }
    }
  }
  assert.equal(rows.length, 32);
});
