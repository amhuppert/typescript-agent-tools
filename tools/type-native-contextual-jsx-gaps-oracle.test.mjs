import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {test} from 'node:test';
import {compilerHookOracle, memberOracle, typeOracle, pinnedGoSource} from './type-oracle.mjs';
import {lineStarts, position} from './semantic-oracle.mjs';

const root = fileURLToPath(new URL('../fixtures/types/native-contextual-jsx-gaps/', import.meta.url));
const capture = '.cc/temp/c-n1b/native';
const read = name => JSON.parse(fs.readFileSync(path.join(root, name), 'utf8'));
function save(name, value) {
  fs.mkdirSync(capture, {recursive: true});
  fs.writeFileSync(`${capture}/${name}.json`, JSON.stringify(value, null, 2) + '\n');
}
function at(file, marker) {
  const text = fs.readFileSync(path.join(root, file), 'utf8');
  assert(text.includes(marker), file);
  return {file: path.basename(file), ...position(lineStarts(text), text.indexOf(marker) + marker.length)};
}

test('context parent families: ordinary pinned public type requests', async () => {
  save('identity', {source: pinnedGoSource(), commit: '2bd066d87f5bafd315be9f40889d0a60b9e58e0b'});
  const rows = [];
  for (const name of ['jsx-expression', 'forward', 'spread', 'yield', 'decorator', 'import',
    'attribute', 'attribute-string', 'opening', 'self-closing', 'no-demand', 'annotation', 'ordinary']) {
    const config = path.join(root, name, 'tsconfig.json');
    const request = {at: at(`${name}/cases.tsx`, '/*#query*/')};
    const native = await compilerHookOracle(config, request);
    const api = await typeOracle(config, {...request, properties: false});
    save(name, {native, api});
    assert.equal(native.compiler, '7.0.2');
    assert.equal(native.sourceCommit, '2bd066d87f5bafd315be9f40889d0a60b9e58e0b');
    assert.deepEqual([native.summary, native.errorType], [api.summary, api.errorType], name);
    rows.push({name, at: request.at, summary: native.summary, errorType: native.errorType,
      codes: native.beforeSummary.diagnosticCodes, demandFailures: native.beforeSummary.demandFailures});
  }
  save('expected-types', rows);
  assert.deepEqual(rows, read('expected-types.json'));
});

test('nested JSX callback and simple attributes retain native member relationships', async () => {
  const config = path.join(root, 'tsconfig.json');
  const request = {at: at('member.tsx', '/*@seed*/')};
  const native = await compilerHookOracle(config, {...request, operation: 'member', singleThreadBinding: true});
  const api = await memberOracle(config, request);
  save('member', {native, api});
  assert.equal(native.compiler, '7.0.2');
  assert.deepEqual(native.rawOrigins, api.rawOrigins);
  assert.deepEqual(native.candidateDemands, api.candidates.map(row => row.location));
  const expected = {at: request.at, groups: native.groups, candidates: native.candidateDemands,
    codes: native.diagnosticCodes, demandFailures: native.demandFailures};
  save('expected-members', expected);
  assert.deepEqual(expected, read('expected-members.json'));
});

test('construction contexts distinguish ordinary sites and excluded JSX dependencies', async () => {
  const config = path.join(root, 'constructs/tsconfig.json');
  const request = {operation: 'constructs', at: {file: 'cases.tsx', line: 3, column: 11}};
  const native = await compilerHookOracle(config, request);
  save('constructs', native);
  assert.equal(native.compiler, '7.0.2');
  save('expected-constructs', native.constructs);
  assert.deepEqual(native.constructs, read('expected-constructs.json'));
});
