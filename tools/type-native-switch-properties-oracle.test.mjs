import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {test} from 'node:test';
import {compilerHookOracle, typeOracle} from './type-oracle.mjs';
import {lineStarts, position} from './semantic-oracle.mjs';

const root = fileURLToPath(new URL('../fixtures/types/native-switch-properties/', import.meta.url));
const source = fs.readFileSync(path.join(root, 'cases.ts'), 'utf8');
const dependencies = [...source.matchAll(/\/\*@([^*]+)\*\//g)]
  .map(marker => ({name: marker[1], end: marker.index + marker[0].length + 1}));

for (const profile of ['tsconfig', 'loose', 'exact']) {
  test(`native switch property discrimination (${profile})`, async t => {
    const config = path.join(root, `${profile}.json`);
    const rows = [];
    for (const marker of source.matchAll(/\/\*#([^*]+)\*\//g)) {
      const offset = marker.index + marker[0].length;
      const at = {file: 'cases.ts', ...position(lineStarts(source), offset)};
      const native = await compilerHookOracle(config, {at});
      const api = await typeOracle(config, {at, properties: false});
      assert.equal(native.compiler, '7.0.2');
      assert.deepEqual([native.summary, native.errorType], [api.summary, api.errorType], marker[1]);
      const flows = Object.entries(native.beforeSummary.observations)
        .filter(([key]) => key.startsWith('referenceFlow:')).map(([, flow]) => flow);
      const selected = flows.find(flow => flow.referenceEnd === offset + 1);
      assert.ok(selected, `${marker[1]} must expose the selected native reference flow`);
      // Existing observations overwrite by source range. This records observed
      // dependency presence, not an acquisition order or number of cache hits.
      const acquired = dependencies.flatMap(dependency => {
        const flow = flows.find(flow => flow.referenceEnd === dependency.end);
        return flow ? [{name: dependency.name, errorType: flow.errorType}] : [];
      });
      // The default display elides long unions (`{ ...; }`); the product's
      // summary is the whole display, so such rows also record it.
      const untruncated = (await compilerHookOracle(config, {at, noTruncation: true})).summary;
      rows.push({name: marker[1], summary: native.summary,
        ...(untruncated === native.summary ? {} : {untruncatedSummary: untruncated}),
        errorType: native.errorType,
        sameDeclared: selected.sameDeclared, sameInitial: selected.sameInitial,
        acquired, codes: native.beforeSummary.diagnosticCodes,
        demandFailures: native.beforeSummary.demandFailures});
    }
    assert.equal(rows.length, 40);
    fs.mkdirSync('.cc/temp', {recursive: true});
    fs.writeFileSync(`.cc/temp/native-switch-properties-${profile}.json`, JSON.stringify(rows, null, 2) + '\n');
    assert.deepEqual(rows, JSON.parse(fs.readFileSync(path.join(root, `expected-${profile}.json`), 'utf8')));
    t.diagnostic(`${rows.length} property-switch queries matched ordinary native API and maintained baselines.`);
  });
}
