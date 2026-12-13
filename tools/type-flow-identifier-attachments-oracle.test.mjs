import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {test} from 'node:test';
import {compilerHookOracle, typeOracle} from './type-oracle.mjs';
import {lineStarts, position} from './semantic-oracle.mjs';

const cases = JSON.parse(fs.readFileSync(new URL('../fixtures/types/flow-identifier-attachments/cases.json', import.meta.url), 'utf8'));

test('resolved identifier attachments preserve absence, type queries and aliases', async () => {
  assert.equal(cases.length, 8);
  const root = path.resolve('.cc/temp/type-flow-identifier-attachments');
  for (const strict of [true, false]) for (const row of cases) {
    const source = row.source.replace('/*guards*/', 'if (other) throw 0;\n'.repeat(row.guards ?? 0));
    const directory = path.join(root, `${strict ? 'strict' : 'loose'}-${row.name}`);
    fs.mkdirSync(directory, {recursive: true});
    fs.writeFileSync(path.join(directory, 'flow.ts'), source);
    fs.writeFileSync(path.join(directory, 'values.ts'), 'export let value: string | number = 1;\n');
    const config = path.join(directory, 'tsconfig.json');
    fs.writeFileSync(config, JSON.stringify({compilerOptions: {strict, noLib: true}, files: ['flow.ts', 'values.ts']}));
    const offset = source.indexOf('/*#query*/') + '/*#query*/'.length;
    const at = {file: 'flow.ts', ...position(lineStarts(source), offset)};
    // Ordinary fresh requests; no attachment instrumentation or checker priming.
    const native = await compilerHookOracle(config, {at, properties: false, inspectDiagnosticCache: true, inspectExpressionAcquisitions: true});
    const api = await typeOracle(config, {at, properties: false});
    fs.writeFileSync(path.join(directory, 'evidence.json'), JSON.stringify({at, native, api}, null, 2) + '\n');
    assert.equal(native.compiler, '7.0.2');
    assert.equal(native.checkerCount, 1);
    assert.equal(native.summary, row.summary, row.name);
    assert.equal(native.errorType, row.name === 'disabledAbsentTarget', row.name);
    assert.deepEqual([api.summary, api.errorType], [native.summary, native.errorType], row.name);
    assert.deepEqual(native.beforeSummary.diagnosticCodes, [...Array(strict ? 10 : 8).fill(2318), ...row.diagnostics], row.name);
    if (row.name === 'absentTargetRecovery' || row.name === 'disabledAbsentTarget') {
      const start = source.indexOf('[', offset) + 1;
      const end = source.indexOf(']', start);
      assert.ok(native.beforeSummary.displayAcquisitions.some(event => event.operation === 'checkExpressionEx'
        && event.event === 'exit' && event.end === end && event.errorType), `${row.name}: index recovery acquired`);
    }
  }
});
