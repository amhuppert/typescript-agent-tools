import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';
import { typeOracle } from './type-oracle.mjs';
import { lineStarts, position } from './semantic-oracle.mjs';

const assets = fileURLToPath(new URL('../fixtures/types/flow-cli/', import.meta.url));
const expected = JSON.parse(fs.readFileSync(path.join(assets, 'expected.json'), 'utf8'));
const read = name => fs.readFileSync(path.join(assets, name), 'utf8');

for (const profile of ['tsconfig', 'loose']) {
  test(`native flow CLI lifecycle inputs (${profile})`, async () => {
    const root = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'tsparse-flow-cli-')));
    try {
      fs.copyFileSync(path.join(assets, `${profile}.json`), path.join(root, 'tsconfig.json'));
      fs.copyFileSync(new URL('../fixtures/types/native-operators/globals.d.ts', import.meta.url),
        path.join(root, 'globals.d.ts'));
      const guarded = read('guarded.ts'), unguarded = read('unguarded.ts');
      const guard = 'if (typeof value === "string")';
      assert.equal(unguarded, guarded.replace(guard, ' '.repeat(guard.length)));
      for (const source of [guarded, unguarded]) {
        const marker = '/*#read*/';
        assert.equal(source.split(marker).length, 2);
        assert.deepEqual({ file: 'cases.ts', ...position(lineStarts(source),
          source.indexOf(marker) + marker.length) }, expected.at);
      }
      const unrelated = read('unrelated-before.ts'), changed = read('unrelated-after.ts');
      assert.notEqual(unrelated, changed);
      for (const [source, other, summary] of [
        [guarded, unrelated, expected.guarded],
        [unguarded, unrelated, expected.unguarded],
        [unguarded, changed, expected.unguarded],
      ]) {
        fs.writeFileSync(path.join(root, 'cases.ts'), source);
        fs.writeFileSync(path.join(root, 'unrelated.ts'), other);
        // typeOracle creates and closes a fresh compiler request at every state.
        const answer = await typeOracle(path.join(root, 'tsconfig.json'), {
          at: expected.at, properties: false, diagnostics: true,
        });
        assert.equal(answer.compiler, '7.0.2');
        assert.equal(answer.compiler, expected.compiler);
        assert.equal(answer.history, 'baseline');
        assert.equal(answer.kind, expected.kind);
        assert.equal(answer.kind, 'expression');
        assert.deepEqual(answer.location, expected.location);
        assert.equal(answer.summary, summary);
        assert.equal(answer.errorType, false);
        assert.deepEqual(answer.diagnostics, []);
      }
    } finally {
      fs.rmSync(root, { recursive: true, force: true });
    }
  });
}
