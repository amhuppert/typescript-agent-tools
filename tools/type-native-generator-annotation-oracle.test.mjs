import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {test} from 'node:test';
import {compilerHookOracle, typeOracle, pinnedGoSource} from './type-oracle.mjs';
import {lineStarts, position} from './semantic-oracle.mjs';

const root = fileURLToPath(new URL('../fixtures/types/native-generator-annotation/', import.meta.url));
const capture = '.cc/temp/n-gen/native';
const checkedFallbackRows = new Set(['fallback-sync-none', 'fallback-async-none', 'nolib-local-nolib']);
const read = file => JSON.parse(fs.readFileSync(path.join(root, file), 'utf8'));
const at = (file, marker) => {
  const source = fs.readFileSync(path.join(root, file), 'utf8');
  return {file, ...position(lineStarts(source), source.indexOf(marker) + marker.length)};
};
const save = (name, value) => {
  fs.mkdirSync(capture, {recursive: true});
  fs.writeFileSync(`${capture}/${name}.json`, JSON.stringify(value, null, 2) + '\n');
};

test('annotated generator signatures through fresh public compiler requests', async () => {
  // This verifies HEAD, release tag, tracked cleanliness and extra build inputs.
  const source = pinnedGoSource();
  save('source-identity', {source, commit: '2bd066d87f5bafd315be9f40889d0a60b9e58e0b'});
  const rows = [];
  for (const row of read('matrix.json')) {
    const label = `${row.name}-${row.profile}`;
    const config = path.join(root, `${label}.json`);
    const request = {at: at(row.file, '/*#query*/')};
    const plain = await compilerHookOracle(config, {...request, singleThreadBinding: true});
    const native = await compilerHookOracle(config, {...request, singleThreadBinding: true,
      inspectDiagnosticCache: true, inspectExpressionAcquisitions: true,
      inspectPresentationReduction: true, inspectDiagnosticContinuation: true});
    assert.deepEqual([native.summary, native.errorType, native.beforeSummary.diagnosticCodes,
      native.beforeSummary.demandFailures], [plain.summary, plain.errorType,
      plain.beforeSummary.diagnosticCodes, plain.beforeSummary.demandFailures], `${label}: observer equivalence`);
    // createGeneratorType reaches the checked IterableIterator getter only
    // when both the Generator and IterableIterator globals are absent. The
    // void rows under noLib stop before createGeneratorType.
    const checkedFallbacks = Object.values(native.beforeSummary.observations).filter(event =>
      event.operation === 'getGlobalType' && event.event === 'fallback' && event.reportErrors &&
      ['IterableIterator', 'AsyncIterableIterator'].includes(event.name));
    assert.equal(checkedFallbacks.length, Number(checkedFallbackRows.has(label)), `${label}: checked fallback`);
    const api = await typeOracle(config, {...request, properties: false});
    save(label, {native, plain, api});
    assert.equal(native.compiler, '7.0.2');
    assert.equal(native.sourceCommit, '2bd066d87f5bafd315be9f40889d0a60b9e58e0b');
    assert.deepEqual([native.summary, native.errorType], [api.summary, api.errorType], label);
    rows.push({...row, at: request.at, summary: native.summary, errorType: native.errorType,
      codes: native.beforeSummary.diagnosticCodes, demandFailures: native.beforeSummary.demandFailures});
  }
  save('expected-types', rows);
  assert.deepEqual(rows, read('expected-types.json'));
});
