import assert from 'node:assert/strict';
import fs from 'node:fs';
import {fileURLToPath} from 'node:url';
import {test} from 'node:test';
import {compilerHookOracle} from './type-oracle.mjs';
import {lineStarts, position} from './semantic-oracle.mjs';
const root = fileURLToPath(new URL('../fixtures/types/flow-switch-boundary/', import.meta.url));
const source = fs.readFileSync(`${root}/seeds.ts`, 'utf8');
const marker = '/*#switchSelf*/';
const at = {file: 'seeds.ts', ...position(lineStarts(source), source.indexOf(marker) + marker.length)};
test('switch panic preserves process failure facts and original native stack', async () => {
  await assert.rejects(compilerHookOracle(`${root}/tsconfig.json`, {at, singleThreadBinding: true}), error => {
    assert.ok(error.cause, 'failed replay exposes process termination facts');
    assert.equal(error.cause.status, 2);
    assert.equal(error.cause.signal, null);
    assert.equal(error.cause.errorCode, null);
    assert.match(error.cause.stderr, /^panic: Unhandled case in resolveStructuredTypeMembers/m);
    assert.doesNotMatch(error.cause.stderr, /invalid memory address/);
    assert.equal(error.replay.compiler, '7.0.2');
    assert.equal(error.replay.sourceCommit, '2bd066d87f5bafd315be9f40889d0a60b9e58e0b');
    assert.deepEqual(error.replay.request.at, at);
    return true;
  });
});
