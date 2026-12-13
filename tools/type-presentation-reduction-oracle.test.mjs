import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {createHash} from 'node:crypto';
import {test} from 'node:test';
import {compilerHookOracle, typeOracle} from './type-oracle.mjs';
import {lineStarts, position} from './semantic-oracle.mjs';

const root = fileURLToPath(new URL('../fixtures/types/native-algebra/', import.meta.url));
function at(directory, file, marker) {
  const source = fs.readFileSync(path.join(directory, file), 'utf8');
  const tag = `/*#${marker}*/`;
  const offset = source.indexOf(tag);
  assert.notEqual(offset, -1, marker);
  assert.equal(source.indexOf(tag, offset + tag.length), -1);
  return {file, ...position(lineStarts(source), offset + tag.length)};
}
const controls = fileURLToPath(new URL('../fixtures/types/type-presentation-reduction/', import.meta.url));
const flow = fileURLToPath(new URL('../fixtures/types/flow-families/', import.meta.url));
// Explicit capture opt-in for a proof run. The receipt driver creates this
// anchored marker only while the registered check runs, then removes it.
// Ordinary focused/full harness runs never create persistent observations.
const captureRequest = fileURLToPath(new URL('../.cc/temp/p0/capture-observations', import.meta.url));
let receipts;
function saveReceipt(name, value) {
  if (!fs.existsSync(captureRequest)) return;
  if (!receipts) {
    const base = fileURLToPath(new URL('../.cc/temp/p0/receipts/observations/', import.meta.url));
    fs.mkdirSync(base, {recursive: true});
    receipts = fs.mkdtempSync(path.join(base, `${new Date().toISOString().replaceAll(':', '-')}-`));
  }
  fs.writeFileSync(path.join(receipts, name), JSON.stringify(value, null, 2)+'\n');
}

function events(answer, stage) {
  const cutoff = answer.beforeSummary.counters.presentation ?? 0;
  return Object.entries(answer.observations).filter(([key]) => key.startsWith('presentation:'))
    .map(([key, row]) => ({sequence: Number(key.slice('presentation:'.length)), ...row}))
    .filter(row => stage === 'before' ? row.sequence <= cutoff : row.sequence > cutoff)
    .sort((a, b) => a.sequence - b.sequence);
}
// Native checker/types.go TypeFlags (not the TypeScript JS enum values).
function apparentGlobals(rows) {
  return rows.filter(row => row.operation === 'getApparentType' && row.event === 'exit')
    .flatMap(row => {
      const name = row.inputFlags & (32 | 1024 | 4194304 | 8388608) ? 'String'
        : row.inputFlags & (64 | 2048 | 65536) ? 'Number' : row.inputFlags & (128 | 4096) ? 'BigInt' : null;
      return name ? [{name, fallback: row.emptyObject, sequence: row.sequence}] : [];
    });
}
// A claimed found answer must be clean in both phases. Initialization lookup
// failures alone are not consumers; actual apparent/augmentation reads are.
function assertFound(answer) {
  assert.deepEqual(apparentGlobals([...answer.before, ...answer.display]).filter(row => row.fallback), [],
    'found answer must not consume failed apparent globals before or during display');
  assert.deepEqual([...answer.before, ...answer.display].filter(row => row.operation === 'globalPropertyAugment' && row.emptyObject), [],
    'found answer must not consume failed initialized globals');
  assert.deepEqual(answer.display.filter(row => row.operation === 'getGlobalType' && row.event === 'fallback'), [],
    'found display must not acquire a lazy global fallback');
  assert.deepEqual(answer.displayAcquisitions.filter(row => row.event === 'exit' && row.errorType), [],
    'found answer must not acquire error recovery before or during display');
}
async function pair(directory, config, file, marker, normal, unreduced, admission = 'found') {
  const request = {at: at(directory, file, marker), singleThreadBinding: true,
    inspectDiagnosticCache: true, inspectExpressionAcquisitions: true};
  const answers = [];
  for (const noTypeReduction of [false, true]) {
    const answer = await compilerHookOracle(path.join(directory, config), {
      ...request, noTypeReduction, inspectPresentationReduction: true,
    });
    const output = {request: {...request, noTypeReduction, inspectPresentationReduction: true}, ...answer,
      before: events(answer, 'before'), display: events(answer, 'display')};
    saveReceipt(`${path.basename(directory)}-${config}-${marker}-${noTypeReduction ? 'unreduced' : 'normal'}.json`, output);
    assert.equal(answer.compiler, '7.0.2');
    assert.equal(answer.sourceCommit, '2bd066d87f5bafd315be9f40889d0a60b9e58e0b');
    assert.equal(answer.history, 'baseline');
    assert.equal(answer.checkerCount, 1);
    assert.deepEqual(answer.demandFailures, []);
    assert.equal(answer.errorType, false);
    assert.equal(answer.summary, noTypeReduction ? unreduced : normal, `${config}/${marker}/${noTypeReduction}`);
    assert.ok(Object.keys(answer.observations).some(key => key.startsWith('presentation:')));
    answers.push(output);
  }
  assert.deepEqual(answers[0].inputHashes, answers[1].inputHashes, 'fresh modes replay identical input bytes');
  assert.deepEqual(answers[0].compilerOptions, answers[1].compilerOptions);
  for (const answer of answers) {
    if (admission === 'found') assertFound(answer);
    const pre = answer.beforeSummary.displayAcquisitions ?? [];
    assert.deepEqual(answer.displayAcquisitions.slice(0, pre.length), pre, 'immutable pre-display acquisition prefix');
    const stack = [];
    for (const event of answer.display) {
      if (event.event === 'enter') stack.push(event.operation);
      else if (event.event === 'exit') assert.equal(stack.pop(), event.operation, 'balanced native operation trace');
    }
    assert.deepEqual(stack, []);
    const source = answer.inputHashes.find(input => input.file === path.join(directory, file));
    assert.equal(source.sha256, createHash('sha256').update(fs.readFileSync(path.join(directory, file))).digest('hex'));
  }
  const api = await typeOracle(path.join(directory, config), {at: request.at, properties: false});
  assert.equal(api.summary, normal, `public API ${config}/${marker}`);
  assert.equal(api.errorType, false);
  return answers;
}

const objects = [
  ['intersectionConflict', 'never', '{ kind: "a"; a: number; } & { kind: "b"; b: string; }'],
  ['intersectionProductConflict', 'never', '({ kind: "a"; a: number; } | { kind: "b"; b: string; }) & { kind: "c"; c: boolean; }'],
  ['intersectionProductPartial', '{ kind: "c"; d: string; } & { kind: "c"; c: boolean; }', '({ kind: "a"; a: number; } | { kind: "c"; d: string; }) & { kind: "c"; c: boolean; }'],
  ['intersectionConflictElement', 'never[]', '({ kind: "a"; } & { kind: "b"; })[]'],
  ['intersectionConflictMember', 'string', 'string | ({ kind: "a"; } & { kind: "b"; })'],
  ['intersectionConflictProperty', '{ value: never; }', '{ value: { kind: "a"; } & { kind: "b"; }; }'],
];
const primitives = [
  ['intersectionConstrainedNarrow', 'U & "ready"', 'String'],
  ['intersectionLiteralEmptyString', '{} & string', 'String'],
  ['intersectionLiteralEmptyNumber', 'number & {}', 'Number'],
  ['intersectionLiteralEmptyBigint', '{} & bigint', 'BigInt'],
];

test('N3 object rows retain fresh reduced and reduction-disabled displays in both profiles', async () => {
  for (const config of ['tsconfig.json', 'loose.json']) {
    const optional = config === 'tsconfig.json' ? '{ kind?: "a" | undefined; } & { kind?: "b" | undefined; }'
      : '{ kind?: "a"; } & { kind?: "b"; }';
    for (const [marker, normal, unreduced] of [...objects, ['intersectionOptionalConflict', optional, optional]]) {
      const answers = await pair(root, config, 'cases.ts', marker, normal, unreduced);
      for (const answer of answers) {
        assert.deepEqual(apparentGlobals([...answer.before, ...answer.display]).filter(row => row.fallback), []);
        assert.deepEqual(answer.display.filter(row => row.operation === 'globalPropertyAugment'), [],
          'object-literal constituents and intersection combined lookup avoid augmentation');
      }
    }
  }
});

test('N3 primitive intersections consume missing apparent globals specifically during normal display', async () => {
  for (const config of ['tsconfig.json', 'loose.json']) for (const [marker, summary, global] of primitives) {
    const [normal, unreduced] = await pair(root, config, 'cases.ts', marker, summary, summary, 'invalid');
    assert.ok(apparentGlobals(normal.display).some(row => row.name === global && row.fallback), `${config}/${marker} display dependency`);
    assert.deepEqual(apparentGlobals(normal.before), [], 'no primitive apparent consumption before display');
    assert.deepEqual(apparentGlobals(unreduced.display), []);
  }
});

test('predicateKeyPropertyUnknownKey is never in eleven fresh existing profiles without changing family goldens', async () => {
  for (const profile of ['tsconfig', 'loose', 'exact', 'unchecked', 'nocheck', 'legacy', 'implicit', 'nullable', 'uninitialized', 'catchany', 'unset']) {
    const answers = await pair(flow, `${profile}.json`, 'cases/predicates.ts', 'predicateKeyPropertyUnknownKey',
      'never', 'Keyed & { kind: "zz"; extra: string; }');
    for (const answer of answers) assert.deepEqual(apparentGlobals([...answer.before, ...answer.display]).filter(row => row.fallback), []);
  }
});

test('isolated missing, compatible and wrong-shape globals distinguish recovery consumption from ordinary lookup and diagnostics', async () => {
  for (const config of ['tsconfig.json', 'supplied.json', 'wrong.json']) {
    for (const [marker, summary, global] of [
      ['string', '{} & string', 'String'], ['number', 'number & {}', 'Number'],
      ['bigint', '{} & bigint', 'BigInt'], ['constrained', 'U & "ready"', 'String'],
    ]) {
      const [normal, unreduced] = await pair(controls, config, 'cases.ts', marker, summary, summary, config === 'supplied.json' ? 'found' : 'invalid');
      const display = apparentGlobals(normal.display).filter(row => row.name === global);
      assert.ok(display.length > 0, `${config}/${marker} actual consumer`);
      assert.ok(display.every(row => row.fallback === (config !== 'supplied.json')));
      assert.deepEqual(apparentGlobals(unreduced.display), []);
      const lookups = [...normal.before, ...normal.display].filter(row => row.operation === 'getGlobalType' && row.name === global);
      const fallback = lookups.filter(row => row.event === 'fallback');
      assert.equal(fallback.length, config === 'supplied.json' ? 0 : 1);
      if (fallback.length) assert.equal(fallback[0].missingSymbol, config === 'tsconfig.json');
      assert.equal(normal.before.some(row => row.operation === 'getGlobalType' && row.name === global), global !== 'BigInt');
    }
    const diagnostics = await pair(controls, config, 'cases.ts', 'diagnostic', '1', '1',
      config === 'supplied.json' ? 'found' : 'invalid');
    for (const diagnostic of diagnostics) {
      assert.ok(diagnostic.beforeSummary.diagnosticCodes.includes(1360));
      assert.deepEqual(apparentGlobals(diagnostic.display), []);
      const numberReads = diagnostic.before.filter(row => row.operation === 'getApparentType'
        && row.event === 'exit' && row.inputFlags === 2048);
      assert.equal(numberReads.length, 2, 'construct and call suggestions both consume apparent Number before display');
      assert.ok(numberReads.every(row => row.emptyObject === (config !== 'supplied.json')));
      const source = fs.readFileSync(path.join(controls, 'cases.ts'), 'utf8');
      const start = source.indexOf('1 satisfies string');
      assert.ok(numberReads.every(row => row.pos === start && row.end === start + '1 satisfies string'.length),
        'consumption belongs to checking the satisfies expression');
      const fallback = diagnostic.before.filter(row => row.operation === 'getGlobalType'
        && row.event === 'fallback' && row.name === 'Number');
      assert.equal(fallback.length, config === 'supplied.json' ? 0 : 1);
      if (fallback.length) assert.equal(fallback[0].missingSymbol, config === 'tsconfig.json');
    }
  }
});

test('nonliteral never, private conflict and retained union origin cover the remaining display decisions', async () => {
  for (const [marker, normal, unreduced] of [
    ['nonliteral', '{ value: string; } & { value: number; }', '{ value: string; } & { value: number; }'],
    ['private', 'never', 'Left & Right'],
    ['substitution', 'NoInfer<never>', 'NoInfer<{ kind: "a"; } & { kind: "b"; }>'],
    ['origin', '(A | { c: boolean; }) & (B | { d: bigint; })', '(A | { c: boolean; }) & (B | { d: bigint; })'],
  ]) await pair(controls, 'supplied.json', 'cases.ts', marker, normal, unreduced);
});

// Existing observation consumers must see exactly the same stream when the
// opt-in trace is erased. This checks actual APIs, not a fabricated hook unit.
function withoutPresentation(answer) {
  const copy = structuredClone(answer);
  for (const stage of [copy, copy.beforeSummary]) {
    delete stage.counters.presentation;
    for (const key of Object.keys(stage.observations)) if (key.startsWith('presentation:')) delete stage.observations[key];
  }
  return copy;
}
test('optional reduction trace preserves default hook results and existing acquisition observations', async () => {
  for (const [marker, noTypeReduction] of [['string', false], ['string', true], ['diagnostic', false]]) {
    const request = {at: at(controls, 'cases.ts', marker), noTypeReduction, singleThreadBinding: true,
      inspectDiagnosticCache: true, inspectExpressionAcquisitions: true};
    const config = path.join(controls, 'tsconfig.json');
    const ordinary = await compilerHookOracle(config, request);
    const traced = await compilerHookOracle(config, {...request, inspectPresentationReduction: true});
    assert.deepEqual(withoutPresentation(traced), ordinary);
    saveReceipt(`compatibility-${marker}-${noTypeReduction}.json`, {request, ordinary, traced});
  }
});

test('display keeps independent recovery producers and reduces before alias dispatch', async () => {
  for (const config of ['tsconfig.json', 'supplied.json']) {
    const [normal, unreduced] = await pair(controls, config, 'cases.ts', 'independent',
      '{ first: {} & string; second: MissingDisplay; }', '{ first: {} & string; second: MissingDisplay; }', 'invalid');
    const globals = apparentGlobals(normal.display);
    assert.ok(globals.some(row => row.name === 'String' && row.fallback === (config === 'tsconfig.json')));
    for (const answer of [normal, unreduced]) {
      const pre = answer.beforeSummary.displayAcquisitions ?? [];
      assert.equal(pre.some(event => event.event === 'exit' && event.errorType), false);
      const failures = answer.displayAcquisitions.slice(pre.length).filter(event => event.event === 'exit' && event.errorType);
      assert.ok(failures.some(event => event.operation === 'getTypeFromTypeNode'), 'independent annotation recovery is acquired during display');
      assert.ok(answer.diagnosticCodes.includes(2304));
    }
    const first = normal.display.find(event => event.operation === 'getApparentType' && event.event === 'exit' && event.inputFlags === 32);
    const later = normal.displayAcquisitions.findIndex((event, index) => index >= first.acquisitions && event.event === 'exit' && event.errorType);
    assert.ok(later >= first.acquisitions, 'String consumer precedes independent error acquisition');
    const [alias] = await pair(controls, config, 'cases.ts', 'alias', 'Named', 'Named', config === 'supplied.json' ? 'found' : 'invalid');
    assert.ok(apparentGlobals(alias.display).some(row => row.name === 'String' && row.fallback === (config === 'tsconfig.json')));
  }
});

test('display property augmentation consumes initialized Object even when every primitive apparent global is healthy', async () => {
  for (const config of ['augmentation-missing.json', 'augmentation-supplied.json']) {
    const [normal, unreduced] = await pair(controls, config, 'cases.ts', 'constrained', 'U & "ready"', 'U & "ready"',
      config === 'augmentation-supplied.json' ? 'found' : 'invalid');
    const missing = config === 'augmentation-missing.json';
    const fallback = normal.before.filter(row => row.operation === 'getGlobalType' && row.event === 'fallback' && row.name === 'Object');
    assert.equal(fallback.length, missing ? 1 : 0);
    if (missing) assert.equal(fallback[0].missingSymbol, true);
    assert.deepEqual(apparentGlobals([...normal.before, ...normal.display]).filter(row => row.fallback), [],
      'healthy String/Number alone cannot establish admission');
    const consumes = normal.display.filter(row => row.operation === 'globalPropertyAugment' && row.name === 'Object');
    assert.ok(consumes.length > 0, 'the actual initialized Object field consumer must be visible');
    assert.ok(consumes.every(row => row.property === 'length' && row.emptyObject === missing));
    assert.deepEqual(normal.before.filter(row => row.operation === 'globalPropertyAugment'), []);
    assert.deepEqual(unreduced.display.filter(row => row.operation === 'globalPropertyAugment'), []);
  }
});


test('existing noLib intersectionProduct keeps its retained origin without consumed recovery', async () => {
  const summary = '(A | { gamma: boolean; }) & (B | { delta: bigint; })';
  for (const config of ['tsconfig.json', 'loose.json']) {
    await pair(root, config, 'cases.ts', 'intersectionProduct', summary, summary);
  }
});

test('Q5 contextual instances display reduced arguments while retaining the generic construction target', async () => {
  for (const marker of ['emptyCarrier', 'filledCarrier']) {
    await pair(controls, 'constructs.json', 'constructs.ts', marker,
      'Carrier<never>', 'Carrier<{ kind: "a"; } & { kind: "b"; }>');
  }
});

test('Q5 construction identity, presence and enumeration have native compiler proof', async () => {
  const answer = await compilerHookOracle(path.join(controls, 'constructs.json'), {
    operation: 'constructs', at: {file: 'constructs.ts', line: 1, column: 18},
  });
  assert.equal(answer.compiler, '7.0.2');
  const {target, generic, alternatives, universe, literals} = answer.constructs;
  assert.equal(target, 'Carrier<T>');
  assert.equal(generic, true);
  assert.deepEqual(alternatives, ['Carrier<T>']);
  assert.equal(universe, 'target_keys');
  assert.equal(literals.length, 3);
  assert.deepEqual(literals.map(row => row.examinedByDefault), [true, true, false]);
  assert.deepEqual(literals.map(row => row.location.start.line), [3, 4, 5]);
  for (const [index, row] of literals.slice(0, 2).entries()) {
    assert.equal(row.context, 'Carrier<never>');
    // The oracle's independent exact-identity/alias floor excludes generic
    // interface instances; construction matches their shared reference target.
    assert.equal(row.contextIsTarget, false);
    assert.equal(row.contextError, false);
    assert.equal(row.literalError, false);
    assert.equal(row.constructed.length, 1);
    assert.equal(row.constructed[0].alternative, 0);
    assert.equal(row.constructed[0].summary, 'Carrier<never>');
    assert.deepEqual(row.constructed[0].lacks ?? [], index === 0
      ? [{key: 'value', optional: true, presence: 'absent'}] : []);
  }
  assert.deepEqual(literals[2].constructed ?? [], []);
});

test('bounded product clauses separate skipped children from encountered alias reduction recovery', async () => {
  for (const config of ['bounds-missing.json', 'bounds-supplied.json']) {
    for (const size of [500, 501, 504, 505, 512]) {
      for (const noTypeReduction of [false, true]) {
        const answer = await compilerHookOracle(path.join(controls, config), {
          at: at(controls, 'bounds.ts', `boundary${size}`), singleThreadBinding: true,
          noTruncation: true, noTypeReduction, inspectPresentationReduction: true,
          inspectExpressionAcquisitions: true,
        });
        assert.equal(answer.compiler, '7.0.2');
        assert.equal(answer.summary, `{ ${'p'.repeat(size)}: Named; }`);
        assert.equal(answer.errorType, false);
        assert.deepEqual(answer.demandFailures, []);
        const reads = apparentGlobals(events(answer, 'display'));
        assert.equal(reads.some(row => row.name === 'String' && row.fallback),
          config === 'bounds-missing.json' && !noTypeReduction);
        if (noTypeReduction) assert.deepEqual(reads, []);
      }
    }
  }
});
