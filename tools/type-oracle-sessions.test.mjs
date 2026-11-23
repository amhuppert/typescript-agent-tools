import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {test} from 'node:test';
import {typeOracle} from './type-oracle.mjs';
import {lineStarts, position} from './semantic-oracle.mjs';

// Each fresh request closes its compiler process, but the synchronous API
// keeps the event loop from turning, so an exited process is reaped only when
// the request yields. A long oracle run that never yields keeps one zombie per
// request until process creation fails with EAGAIN.
const root = fileURLToPath(new URL('../fixtures/types/native-flow-continuation/', import.meta.url));
const source = fs.readFileSync(path.join(root, 'cases.ts'), 'utf8');
const unreaped = () => execFileSync('ps', ['-A', '-o', 'ppid=,stat=']).toString().split('\n')
  .map(line => line.trim().split(/\s+/)).filter(([ppid, stat]) => Number(ppid) === process.pid && stat?.startsWith('Z'));

test('consecutive fresh requests leave no unreaped compiler processes', async () => {
  const at = {file: 'cases.ts', ...position(lineStarts(source), source.indexOf('/*#andTrue*/') + '/*#andTrue*/'.length)};
  for (let request = 0; request < 8; request++) {
    const answer = await typeOracle(path.join(root, 'tsconfig.json'), {at, properties: false});
    assert.equal(answer.summary, 'number');
  }
  // The most recent process may still be exiting.
  assert.ok(unreaped().length <= 1, `unreaped compiler processes: ${unreaped().length}`);
});
