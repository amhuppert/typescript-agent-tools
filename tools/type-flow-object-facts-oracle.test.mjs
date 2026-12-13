import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {test} from 'node:test';
import {frozenFixture} from './type-oracle.mjs';
import {lineStarts, position} from './semantic-oracle.mjs';

// N8c-facts: only the frozen 91 positive requests. No discovery scan, failure
// transport, diagnostic sweep or golden-update mode. Each API/hook call owns
// a fresh baseline checker; actual data is saved before golden comparison.
const ROOT = fileURLToPath(new URL('../fixtures/types/flow-switch-boundary/', import.meta.url));
const {compilerHookOracle, typeOracle} = frozenFixture(ROOT, path.resolve(ROOT, '../flow-families'));
const DATA = fileURLToPath(new URL('../fixtures/types/flow-object-facts/', import.meta.url));
const RECEIPTS = fileURLToPath(new URL('../.cc/temp/n8c-facts/', import.meta.url));
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
const REQUEST_HASH = 'a363ad703e6ef0656b3a633165d8f3c9ad7816e19f3fbd65d4cc748f0716c444';
const SOURCE_COMMIT = '2bd066d87f5bafd315be9f40889d0a60b9e58e0b';
const read = file => fs.readFileSync(file, 'utf8');
const relative = file => path.relative(ROOT, file).split(path.sep).join('/');

function options(answer) {
  const {configFilePath, ...effective} = answer.compilerOptions;
  assert.ok(configFilePath);
  return {...effective, configFilePath: relative(configFilePath)};
}

function acquisitions(observation) {
  assert.ok(Array.isArray(observation.displayAcquisitions), 'instrumentation must be present');
  const exits = observation.displayAcquisitions.filter(event => event.event === 'exit');
  assert.ok(exits.length > 0, 'observe actual acquisitions, not only the printed type');
  const errors = exits.filter(event => event.errorType);
  const errorFlows = Object.entries(observation.observations)
    .filter(([key, value]) => key.startsWith('referenceFlow:') && value.errorType);
  assert.deepEqual(errors, [], 'no consumed error type');
  assert.deepEqual(errorFlows, [], 'no consumed error-typed reference flow');
  assert.deepEqual(observation.demandFailures, [], 'no native recovery');
  return {completed: exits.length, errors, errorFlows,
    demandFailures: observation.demandFailures, diagnosticCodes: observation.diagnosticCodes};
}

test('91 frozen object-facts requests match fresh pinned successful acquisitions', async () => {
  const bytes = fs.readFileSync(path.join(DATA, 'requests.json'));
  assert.equal(sha256(bytes), REQUEST_HASH, 'the request inventory is frozen');
  const requests = JSON.parse(bytes);
  assert.equal(requests.length, 91);
  assert.equal(new Set(requests.map(row => `${row.profile}/${row.name}`)).size, 91);
  const rows = [];
  fs.mkdirSync(path.join(RECEIPTS, 'native'), {recursive: true});
  for (const {profile, name, at} of requests) {
    const context = `${profile}/${name}`;
    const source = read(path.join(ROOT, at.file));
    const marker = `/*#${name}*/`;
    const offset = source.indexOf(marker) + marker.length;
    assert.ok(offset >= marker.length, context);
    assert.deepEqual(position(lineStarts(source), offset), {line: at.line, column: at.column}, context);
    const config = path.join(ROOT, `${profile}.json`);
    const native = await compilerHookOracle(config, {at, singleThreadBinding: true,
      inspectDiagnosticCache: true, inspectExpressionAcquisitions: true});
    const api = await typeOracle(config, {at, properties: false});
    fs.writeFileSync(path.join(RECEIPTS, 'native', `${profile}-${name}.json`), JSON.stringify({native, api}, null, 2)+'\n');
    assert.equal(native.compiler, '7.0.2', context);
    assert.equal(api.compiler, '7.0.2', context);
    assert.equal(native.sourceCommit, SOURCE_COMMIT, context);
    assert.equal(native.status, 'observed', context);
    assert.equal(native.history, 'baseline', context);
    assert.equal(api.history, 'baseline', context);
    assert.equal(native.checkerCount, 1, context);
    assert.deepEqual([native.kind, native.summary, native.errorType], [api.kind, api.summary, false], context);
    assert.equal(api.errorType, false, context);
    assert.equal(api.sourceHash, sha256(source), context);
    assert.deepEqual(api.location, {file: at.file, start: {line: at.line, column: at.column},
      end: {line: at.line, column: at.column + 3}}, context); // Every frozen token is `arr`.
    assert.deepEqual(options(native), options(api), context);
    const inputs = native.inputHashes.map(({file, sha256: hash}) => {
      assert.equal(sha256(fs.readFileSync(file)), hash, `${context}: ${file}`);
      return {file: relative(file), sha256: hash};
    });
    assert.ok(inputs.some(input => input.file === `${profile}.json`), context);
    assert.ok(inputs.some(input => input.file === at.file && input.sha256 === api.sourceHash), context);
    rows.push({profile, name, at, kind: api.kind, location: api.location,
      summary: native.summary, errorType: native.errorType, sourceHash: api.sourceHash,
      compilerOptions: options(native), inputs,
      beforeSummary: acquisitions(native.beforeSummary), afterSummary: acquisitions(native)});
  }
  const actual = {compiler: '7.0.2', sourceCommit: SOURCE_COMMIT, requestSha256: REQUEST_HASH, rows};
  fs.writeFileSync(path.join(RECEIPTS, 'positive-actual.json'), JSON.stringify(actual, null, 2)+'\n');
  assert.deepEqual(actual, JSON.parse(read(path.join(DATA, 'expected.json'))));
});
