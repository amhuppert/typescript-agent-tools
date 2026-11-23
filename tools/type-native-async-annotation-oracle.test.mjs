import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {test} from 'node:test';
import {compilerHookOracle, memberOracle, typeOracle, pinnedGoSource} from './type-oracle.mjs';
import {lineStarts, position} from './semantic-oracle.mjs';

const root = fileURLToPath(new URL('../fixtures/types/native-async-annotation/', import.meta.url));
const capture = '.cc/temp/c-n1a/native';
const read = file => JSON.parse(fs.readFileSync(path.join(root, file), 'utf8'));
const at = (file, marker) => {
  const source = fs.readFileSync(path.join(root, file), 'utf8');
  return {file, ...position(lineStarts(source), source.indexOf(marker) + marker.length)};
};
const save = (name, value) => {
  fs.mkdirSync(capture, {recursive: true});
  fs.writeFileSync(`${capture}/${name}.json`, JSON.stringify(value, null, 2) + '\n');
};

test('ordinary async annotation branches through fresh public compiler requests', async () => {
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
    const acquisitions = native.beforeSummary.displayAcquisitions ?? [];
    const promiseFallbacks = Object.values(native.beforeSummary.observations).filter(event =>
      event.operation === 'getGlobalType' && event.event === 'fallback' && event.name === 'Promise' && event.reportErrors);
    const consumesGlobalRecovery = ['scalar', 'global-then'].includes(row.name) && ['missing', 'kind', 'arity'].includes(row.profile);
    assert.equal(promiseFallbacks.length, Number(consumesGlobalRecovery), `${label}: actual checked global fallback`);
    const phases = Object.entries(native.beforeSummary.observations)
      .filter(([key]) => key.startsWith('presentation:'))
      .sort(([a], [b]) => Number(a.split(':')[1]) - Number(b.split(':')[1]))
      .map(([, event]) => event);
    for (let i = 0; i < phases.length; i++) {
      if (phases[i].operation === 'getGlobalType' && phases[i].event === 'fallback' && phases[i].name === 'Promise') {
        assert.equal(phases[i + 1].event, 'exit');
        assert.equal(phases[i + 1].emptyGeneric, true, `${label}: actual global recovery sentinel`);
      }
    }
    if (['error', 'ordinary', 'unannotated'].includes(row.name) && row.profile === 'missing')
      assert(!phases.some(event => event.operation === 'getGlobalType' && event.name === 'Promise'), `${label}: no global demand`);
    if (row.name === 'display') {
      const reads = acquisitions.filter(event => event.operation === 'getTypeOfSymbol' && event.event === 'exit' && event.name === 'tail');
      assert.deepEqual(reads.map(event => event.errorType), [true, true], 'display preserves both native property acquisitions');
    }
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

test('both minimized corpus shapes demand signatures outside the selected member group', async () => {
  const rows = [];
  for (const shape of ['method', 'arrow']) {
    const file = `${shape}-member.ts`;
    const config = path.join(root, `${shape}-member.json`);
    const request = {at: at(file, '/*@seed*/')};
    const native = await compilerHookOracle(config, {...request, operation: 'member', singleThreadBinding: true});
    const api = await memberOracle(config, request);
    save(`${shape}-member`, {native, api});
    assert.equal(native.compiler, '7.0.2');
    assert.equal(native.checkerCount, 1);
    assert.deepEqual(native.rawOrigins, api.rawOrigins);
    assert.deepEqual(native.candidateDemands, api.candidates.map(candidate => candidate.location));
    const candidate = at(file, '/*@candidate*/');
    assert(native.candidateDemands.some(location => location.file === file &&
      location.start.line === candidate.line && location.start.column === candidate.column));
    assert(!native.groups.some(group => group.occurrences.some(location => location.file === file &&
      location.start.line === candidate.line && location.start.column === candidate.column)));
    rows.push({shape, file, at: request.at, groups: native.groups, candidates: native.candidateDemands,
      demandFailures: native.demandFailures, codes: native.diagnosticCodes});
  }
  save('expected-members', rows);
  assert.deepEqual(rows, read('expected-members.json'));
});
