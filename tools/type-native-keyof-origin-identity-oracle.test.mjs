import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {test} from 'node:test';
import {compilerHookOracle, typeOracle} from './type-oracle.mjs';
import {lineStarts, position} from './semantic-oracle.mjs';

const root = path.resolve('fixtures/types/native-keyof-origin-identity');
const source = fs.readFileSync(path.join(root, 'cases.ts'), 'utf8');
const expected = JSON.parse(fs.readFileSync(path.join(root, 'expected.json'), 'utf8'));
test('keyof origins remain distinct from equal key sets and plain literal unions', async () => {
  const rows = [];
  fs.mkdirSync('.cc/temp', {recursive: true});
  for (const profile of ['strict', 'loose', 'nocheck']) for (const [marker, summary] of Object.entries(expected)) {
    const answer = await compilerHookOracle(path.join(root, profile + '.json'), {
      history: 'cold',
      at: {file: 'cases.ts', ...position(lineStarts(source), source.indexOf(`const ${marker}Chosen`) + 6)},
    });
    rows.push({profile, marker, summary: answer.summary, errorType: answer.errorType,
      diagnosticCodes: answer.beforeSummary.diagnosticCodes,
      compiler: answer.compiler, sourceCommit: answer.sourceCommit, inputHashes: answer.inputHashes});
    fs.writeFileSync('.cc/temp/native-keyof-origin-identity.json', JSON.stringify(rows, null, 2) + '\n');
    assert.equal(answer.compiler, '7.0.2');
    assert.equal(answer.checkerCount, 1);
    assert.equal(answer.summary, summary);
    assert.equal(answer.errorType, false);
    assert.deepEqual(answer.demandFailures, []);
    assert.deepEqual(answer.beforeSummary.diagnosticCodes, [2695]);
  }
});

const inputs = JSON.parse(fs.readFileSync(path.join(root, 'instantiation.json'), 'utf8'));
for (const [name, {source, summary}] of Object.entries(inputs.cases)) {
  test(`generic instantiation and keyof origins (${name})`, async t => {
    fs.mkdirSync('.cc/temp', {recursive: true});
    const dir = fs.mkdtempSync(path.resolve('.cc/temp/keyof-instantiation-'));
    t.after(() => fs.rmSync(dir, {recursive: true, force: true}));
    const config = path.join(dir, 'tsconfig.json');
    fs.writeFileSync(config, JSON.stringify(inputs.config));
    fs.copyFileSync(path.resolve(root, '../flow-families/globals.d.ts'), path.join(dir, 'globals.d.ts'));
    fs.writeFileSync(path.join(dir, 'case.ts'), source);

    const offset = source.lastIndexOf('query');
    const starts = lineStarts(source);
    const start = position(starts, offset);
    const at = {file: 'case.ts', ...start};
    const hook = await compilerHookOracle(config, {at, singleThreadBinding: true});
    const api = await typeOracle(config, {at, properties: false, diagnostics: true});
    for (const answer of [hook, api]) {
      assert.equal(answer.compiler, '7.0.2');
      assert.equal(answer.kind, 'value');
      assert.equal(answer.summary, summary);
      assert.equal(answer.errorType, false);
    }
    assert.deepEqual(api.location, {file: at.file, start, end: position(starts, offset + 'query'.length)});
    assert.equal(hook.checkerCount, 1);
    assert.deepEqual(hook.demandFailures, []);
    assert.deepEqual(hook.beforeSummary.diagnosticCodes, []);
    // The generic template index fails the program grammar check separately from the query.
    assert.deepEqual(api.diagnostics.map(({code, location}) => [code, location.file, location.start]),
      name === 'ainvalid' ? [[1337, 'case.ts', {line: 1, column: 43}]] : []);
  });
}
