// The value-flow dynamic oracle (tools/value-flow-oracle.mjs) on the authored
// fixtures, through the pinned native emitter, Node and a built tsparse. When
// tsparse or the native compiler is absent these tests skip with the runner's
// reason; one that is present but wrong fails them. Negative controls run the
// real runner on altered copies of the authored fixtures, or through a stand-in
// tsparse that rewrites the built one's answers.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';
import { dependencies, runOracle } from './value-flow-oracle.mjs';

const runner = fileURLToPath(new URL('./value-flow-oracle.mjs', import.meta.url));
const fixtures = fileURLToPath(new URL('../fixtures/value-flow/', import.meta.url));
const found = dependencies();
const unavailable = found.status === 'unavailable' && found.reason;

function scratch(t) {
  const dir = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'value-flow-oracle-test-')));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  return dir;
}

// A copy of an authored fixture with each named file's text changed.
function variant(t, name, changes) {
  const dir = path.join(scratch(t), name);
  fs.cpSync(path.join(fixtures, name), dir, { recursive: true });
  for (const [file, change] of Object.entries(changes)) {
    const at = path.join(dir, file);
    fs.writeFileSync(at, change(fs.readFileSync(at, 'utf8')));
  }
  return dir;
}
const json = change => text => `${JSON.stringify(change(JSON.parse(text)))}\n`;
// Replaces the one occurrence of `from`, so a stale edit cannot pass unchanged.
const replace = (from, to) => text => {
  assert.equal(text.split(from).length, 2, `one ${JSON.stringify(from)}`);
  return text.replace(from, to);
};
// partial with another runtime-only echo body: the analysed program is fixed.
const echoing = (t, body) => variant(t, 'partial', { 'outside.js': replace('  return value;\n', body) });

function executable(t, text, mode = 0o755) {
  const file = path.join(scratch(t), 'tool');
  fs.writeFileSync(file, `#!/bin/sh\n${text}\n`, { mode });
  return file;
}
const fakeNative = t => executable(t, 'echo "Version 7.0.2"');

// A tsparse that asks the built one and rewrites each value-flow document
// whose direction is `--sources` with `edit`, a function's source text.
function rewriting(t, edit) {
  const filter = path.join(scratch(t), 'rewrite.mjs');
  fs.writeFileSync(filter, `import { spawnSync } from 'node:child_process';
const argv = process.argv.slice(2);
const real = spawnSync(${JSON.stringify(found.tsparse?.path)}, argv, { encoding: 'utf8' });
if (!argv.includes('--value-flow')) { process.stdout.write(real.stdout); process.exit(real.status); }
let answer = JSON.parse(real.stdout);
if (answer.selection?.direction === 'sources') answer = (${edit})(answer);
process.stdout.write(JSON.stringify(answer));
process.exit(answer.outcome === 'complete' ? 0 : 1);
`);
  return executable(t, `exec ${JSON.stringify(process.execPath)} ${JSON.stringify(filter)} "$@"`);
}

const failures = (report, kind) => report.failures.filter(failure => failure.kind === kind);
const observed = report => report.failures.filter(failure => failure.kind === 'runtime' && failure.tag)
  .map(failure => `${failure.slot}:${failure.tag}`);

test('authored fixtures: every observed origin is reported or excused, and the frozen projections hold', { skip: unavailable }, t => {
  const file = path.join(scratch(t), 'report.json');
  const result = spawnSync(process.execPath, [runner, `--report=${file}`], { encoding: 'utf8', timeout: 600_000 });
  const report = JSON.parse(fs.readFileSync(file, 'utf8'));
  assert.deepEqual(report.failures, []);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.equal(report.status, 'passed');
  assert.equal(report.tools.native.version, 'Version 7.0.2');
  assert.equal(report.tools.node.version, process.version);
  assert.match(report.tools.tsparse.version, /^tsparse \S+ \(build [^)]+\)$/);
  assert.deepEqual(report.fixtures.map(fixture => [fixture.name, fixture.emit.diagnostics]),
    [['basics', ['TS2318']], ['calls', ['TS2318']], ['partial', ['TS2318']], ['allocations', ['TS2318']], ['heap-fields', ['TS2318']],
      ['array-elements', ['TS2318']], ['rest-parameters', ['TS2318']], ['spread-arguments', ['TS2318']],
      ['tagged-templates', ['TS2318']], ['receivers', ['TS2318']], ['accessors', ['TS2318']], ['function-objects', ['TS2318']], ['construction', ['TS2318']], ['classes', ['TS2318']], ['class-init-native', ['TS2318']], ['class-init-define', ['TS2318']], ['class-init-set', ['TS2318']], ['class-inheritance', ['TS2318']]]);

  // Each origin's site and how many objects its literal allocated at run
  // time: basics' other.ts is a source that main.ts never imports.
  assert.deepEqual(report.fixtures.map(fixture => fixture.origins.map(origin => `${origin.tag}@${origin.site}×${origin.allocations}`)), [
    ['A@main.ts:2:15×1', 'B@main.ts:3:16×1', 'live-first@live.ts:1:19×1', 'live-second@live.ts:2:8×1', 'other@other.ts:1:26×0'],
    ['request@main.ts:1:17×1', 'backup@main.ts:2:16×1'],
    ['sent@main.ts:2:14×1', 'kept@main.ts:3:14×1'],
    ['made@main.ts:2:10×2'],
    // heap-fields: each tagged payload, never a container, once.
    ['payload@main.ts:4:17×1', 'left@main.ts:10:14×1', 'right@main.ts:11:15×1', 'early@main.ts:18:15×1', 'later@main.ts:19:15×1',
      'initial@main.ts:29:17×1', 'stored@main.ts:30:16×1', 'first@main.ts:39:15×1', 'second@main.ts:40:16×1', 'kept@main.ts:51:14×1',
      'shared@main.ts:52:16×1', 'deep@main.ts:61:14×1', 'ring@main.ts:68:21×1', 'fallback@main.ts:77:18×1', 'original@main.ts:78:18×1',
      'replacement@main.ts:79:21×1', 'short@main.ts:89:22×1', 'quoted@main.ts:94:16×1', 'escaped@main.ts:95:17×1', 'numeric@main.ts:96:17×1',
      'hex@main.ts:97:13×1', 'computed@main.ts:98:18×1', 'negative@main.ts:99:18×1', 'zero@main.ts:100:14×1', 'upper@main.ts:101:15×1',
      'lower@main.ts:102:15×1', 'argument@main.ts:120:18×1', 'madeA@main.ts:129:15×1', 'madeB@main.ts:130:15×1'],
    // array-elements: each tagged payload, never an array, once.
    ['first@main.ts:4:15×1', 'second@main.ts:5:16×1', 'left@main.ts:13:14×1', 'right@main.ts:14:15×1', 'holed@main.ts:21:15×1',
      'stored@main.ts:24:16×1', 'deep@main.ts:30:14×1', 'boxed@main.ts:31:15×1', 'param@main.ts:38:15×1', 'argument@main.ts:47:18×1',
      'named@main.ts:56:15×1', 'indexed@main.ts:57:17×1', 'zeroth@main.ts:66:16×1', 'oneth@main.ts:67:15×1'],
    // rest-parameters: each tagged payload, never a rest array, once.
    ['head@main.ts:5:14×1', 'second@main.ts:6:16×1', 'third@main.ts:7:15×1', 'one@main.ts:18:13×1', 'two@main.ts:19:13×1',
      'other@main.ts:20:15×1', 'given@main.ts:33:15×1', 'spare@main.ts:34:15×1', 'fallback@main.ts:35:18×1', 'arrowed@main.ts:49:17×1',
      'expressed@main.ts:50:19×1', 'original@main.ts:58:18×1', 'replaced@main.ts:59:18×1', 'nested@main.ts:65:16×1',
      'argument@main.ts:70:18×1'],
    // spread-arguments: each tagged payload, never an array, once.
    ['head@main.ts:6:14×1', 'first@main.ts:7:15×1', 'middle@main.ts:8:16×1', 'last@main.ts:9:14×1', 'after@main.ts:21:15×1',
      'leading@main.ts:31:17×1', 'spreadOne@main.ts:32:19×1', 'spreadTwo@main.ts:33:19×1', 'trailing@main.ts:34:18×1',
      'aliased@main.ts:47:17×1', 'returned@main.ts:54:18×1', 'forwarded@main.ts:62:19×1', 'late@main.ts:70:14×1',
      'chosen@main.ts:83:16×1', 'called@main.ts:84:16×1'],
    // tagged-templates: each tagged payload, never a template array, once.
    ['first@main.ts:5:15×1', 'second@main.ts:6:16×1', 'extraOne@main.ts:15:18×1', 'extraTwo@main.ts:16:18×1',
      'shared@main.ts:24:16×1'],
    // receivers: only the independently registered payload allocations.
    ['left@main.ts:2:14×1', 'right@main.ts:3:15×1', 'third@main.ts:4:15×1'],
    ['first@main.ts:2:15×1', 'second@main.ts:3:16×1'],
    ['first@main.ts:2:15×1', 'second@main.ts:3:16×1'],
    ['first@main.ts:2:15×1', 'second@main.ts:3:16×1'],
    ['first@main.ts:2:15×1', 'second@main.ts:3:16×1'],
    ['first@main.ts:2:15×1', 'second@main.ts:3:16×1'],
    ['first@main.ts:2:15×1', 'second@main.ts:3:16×1'],
    ['first@main.ts:2:15×1', 'second@main.ts:3:16×1'],
    ['first@main.ts:2:15×1', 'second@main.ts:3:16×1'],
  ]);
  // Each observed origin, as TAG#ORDINALS of the distinct objects seen from
  // its site, with what satisfied it: its own origin among the results, or
  // the partial fixture's declared unknown and witness. `alias` holds
  // `first`'s object; `latest` holds both objects of the one `made` site.
  const slots = report.fixtures.flatMap(fixture => fixture.slots.map(slot => `${fixture.name}/${slot.name}: ${[
    ...slot.tags.map(tag => `${tag.tag}#${tag.allocations}@${tag.by}`), ...slot.untagged, ...slot.unregistered].join(' ')}`));
  assert.deepEqual(slots, [
    'basics/constant: A#1@origin', 'basics/changing: A#1@origin B#1@origin', 'basics/fromImport: live-second#1@origin',
    'basics/resultA: A#1@origin', 'basics/resultB: B#1@origin', 'basics/wrapped: A#1@origin', 'basics/chosen: A#1@origin',
    'basics/exportedResult: A#1@origin',
    'calls/input: request#1@origin', 'calls/spare: backup#1@origin', 'calls/absent: undefined', 'calls/kept: request#1@origin',
    'calls/same: boolean', 'calls/relay.returns: request#1@origin', 'calls/relayed: request#1@origin',
    'partial/returned: sent#1@unknown', 'partial/local: kept#1@origin',
    'allocations/first: made#1@origin', 'allocations/second: made#2@origin', 'allocations/alias: made#1@origin',
    'allocations/latest: made#1,2@origin',
    // Field reads observe the payload stored under the key they read; got
    // sees both receivers' payloads, and quiet the implicit undefined.
    'heap-fields/read: payload#1@origin', 'heap-fields/fromLeft: left#1@origin', 'heap-fields/fromRight: right#1@origin',
    'heap-fields/lateRead: later#1@origin', 'heap-fields/lateResult: later#1@origin', 'heap-fields/fromPut: stored#1@origin',
    'heap-fields/got: first#1@origin second#1@origin', 'heap-fields/itemOf.returns: first#1@origin second#1@origin',
    'heap-fields/viaFirst: first#1@origin', 'heap-fields/viaSecond: second#1@origin', 'heap-fields/fromChosen: shared#1@origin',
    'heap-fields/fromOther: kept#1@origin', 'heap-fields/deepRead: deep#1@origin', 'heap-fields/looped: ring#1@origin',
    'heap-fields/cursorPayload: ring#1@origin', 'heap-fields/maybeRead: fallback#1@origin', 'heap-fields/eitherRead: original#1@origin',
    'heap-fields/bothRead: replacement#1@origin', 'heap-fields/fromShorthand: short#1@origin', 'heap-fields/readQuoted: quoted#1@origin',
    'heap-fields/readEscaped: escaped#1@origin', 'heap-fields/readNumeric: numeric#1@origin', 'heap-fields/readNumericText: numeric#1@origin',
    'heap-fields/readHex: hex#1@origin', 'heap-fields/readComputed: computed#1@origin', 'heap-fields/readNegative: negative#1@origin',
    'heap-fields/readZero: zero#1@origin', 'heap-fields/readUpper: upper#1@origin', 'heap-fields/readLower: lower#1@origin',
    'heap-fields/quiet: undefined', 'heap-fields/handled: argument#1@origin', 'heap-fields/handledResult: argument#1@origin',
    'heap-fields/unwrapA: madeA#1@origin',
    // Element reads observe the one payload at the index they read; the
    // static answers' other elements are what index insensitivity permits.
    'array-elements/readFirst: first#1@origin', 'array-elements/readSecond: second#1@origin', 'array-elements/fromLeft: left#1@origin',
    'array-elements/fromRight: right#1@origin', 'array-elements/fromHole: holed#1@origin', 'array-elements/fromEmpty: stored#1@origin',
    'array-elements/nestedRead: deep#1@origin', 'array-elements/boxedRead: boxed#1@origin', 'array-elements/fromPut: param#1@origin',
    'array-elements/handled: argument#1@origin', 'array-elements/handledResult: argument#1@origin',
    'array-elements/fromNamed: named#1@origin', 'array-elements/fromLeading: named#1@origin', 'array-elements/fromIndex: indexed#1@origin',
    'array-elements/atZero: zeroth#1@origin', 'array-elements/atOne: oneth#1@origin', 'array-elements/size: number',
    // Rest reads observe the payload each call passed at the index read, or
    // undefined where a call passed none; the static answers' other payloads
    // are what the shared, index-insensitive rest origin permits.
    'rest-parameters/fixed: head#1@origin', 'rest-parameters/extra: third#1@origin undefined', 'rest-parameters/fromAll: second#1@origin',
    'rest-parameters/fromOne: one#1@origin', 'rest-parameters/fromTwo: two#1@origin', 'rest-parameters/fromOther: other#1@origin',
    'rest-parameters/thisValue: given#1@origin', 'rest-parameters/thisExtra: spare#1@origin',
    'rest-parameters/chosen: fallback#1@origin given#1@origin', 'rest-parameters/defaultExtra: spare#1@origin undefined',
    'rest-parameters/viaArrow: arrowed#1@origin', 'rest-parameters/viaExpression: expressed#1@origin',
    'rest-parameters/swapped: replaced#1@origin', 'rest-parameters/deep: nested#1@origin', 'rest-parameters/handled: argument#1@origin',
    'rest-parameters/invoked: argument#1@origin',
    // Spread reads observe the payload at each runtime position, in call
    // order, or undefined past an empty spread; the static answers' other
    // payloads are what lower-bound positions and shared functions permit.
    'spread-arguments/atZero: head#1@origin', 'spread-arguments/atOne: first#1@origin',
    'spread-arguments/atTwo: middle#1@origin', 'spread-arguments/atThree: last#1@origin',
    'spread-arguments/leftValue: after#1@origin', 'spread-arguments/rightValue: undefined',
    'spread-arguments/fixed: spreadOne#1@origin leading#1@origin', 'spread-arguments/extra: spreadTwo#1@origin',
    'spread-arguments/fromSpreads: spreadTwo#1@origin', 'spread-arguments/fromLeading: trailing#1@origin',
    'spread-arguments/aliasValue: aliased#1@origin', 'spread-arguments/returnValue: returned#1@origin',
    'spread-arguments/forwardValue: forwarded#1@origin', 'spread-arguments/lateValue: late#1@origin',
    'spread-arguments/leftSeen: chosen#1@origin', 'spread-arguments/rightSeen: chosen#1@origin',
    'spread-arguments/callbackSeen: called#1@origin', 'spread-arguments/echoed: called#1@origin',
    // Tags observe each substitution object unchanged at its argument, and
    // what each tag returns; template pieces are strings, or undefined for
    // the invalid escape's cooked piece, and the arrays are never observed.
    'tagged-templates/leftValue: first#1@origin', 'tagged-templates/rightValue: second#1@origin',
    'tagged-templates/returned: second#1@origin', 'tagged-templates/collected: extraTwo#1@origin',
    'tagged-templates/gathered: extraOne#1@origin', 'tagged-templates/leftSeen: shared#1@origin',
    'tagged-templates/rightSeen: shared#1@origin', 'tagged-templates/handled: shared#1@origin',
    'tagged-templates/cooked: undefined string', 'tagged-templates/rawPiece: string', 'tagged-templates/spreadPiece: string',
    'receivers/first: left#1@origin', 'receivers/rebound: right#1@origin',
    'receivers/captured: left#1@origin', 'receivers/distinct: third#1@origin',
    'receivers/tagArgument: third#1@origin', 'receivers/tagged: left#1@origin',
    'receivers/fromField: right#1@origin', 'receivers/fromInner: third#1@origin',
    'accessors/written: second#1@origin',
    'accessors/called: first#1@origin',
    'accessors/before: first#1@origin',
    'accessors/assigned: second#1@origin',
    'accessors/after: second#1@origin',
    'accessors/captured: second#1@origin',
    'accessors/returned: first#1@origin',
    'accessors/onlyWritten: first#1@origin',
    'accessors/absent: undefined',
    'accessors/distinct: first#1@origin',
    'function-objects/receiverPayload: first#1@origin',
    'function-objects/viaField: first#1@origin',
    'function-objects/viaReceiver: first#1@origin',
    'function-objects/viaPrototype: first#1@origin',
    'function-objects/zero: first#1@origin',
    'function-objects/one: second#1@origin',
    'function-objects/called: first#1@origin',
    'function-objects/separate: second#1@origin',
    'construction/viaField: first#1@origin',
    'construction/viaMethod: first#1@origin',
    'construction/viaInherited: second#1@origin',
    'construction/viaGetter: first#1@origin',
    'construction/assigned: second#1@origin',
    'construction/viaSetter: second#1@origin',
    'construction/prototypeUnchanged: second#1@origin',
    'construction/replaced: second#1@origin',
    'classes/viaField: first#1@origin',
    'classes/viaMethod: first#1@origin',
    'classes/viaGetter: first#1@origin',
    'classes/viaSetter: second#1@origin',
    'classes/viaStaticMethod: second#1@origin',
    'classes/viaStaticGetter: second#1@origin',
    'classes/viaStaticSetter: first#1@origin',
    'classes/replaced: second#1@origin',
    'class-init-native/fromField: first#1@origin',
    'class-init-native/fromSetter: undefined',
    'class-init-native/fromQuiet: second#1@origin',
    'class-init-native/fromQuietSetter: undefined',
    'class-init-native/fromParameter: first#1@origin',
    'class-init-native/fromArrow: first#1@origin',
    'class-init-native/fromStatic: second#1@origin',
    'class-init-native/fromBlock: second#1@origin',
    'class-init-native/className: undefined',
    'class-init-native/protoStore: undefined',
    'class-init-define/fromField: first#1@origin',
    'class-init-define/fromSetter: undefined',
    'class-init-define/fromQuiet: second#1@origin',
    'class-init-define/fromQuietSetter: undefined',
    'class-init-define/fromParameter: first#1@origin',
    'class-init-define/fromArrow: first#1@origin',
    'class-init-define/fromStatic: second#1@origin',
    'class-init-define/fromBlock: second#1@origin',
    'class-init-define/className: string',
    'class-init-define/protoStore: undefined',
    'class-init-set/fromField: undefined',
    'class-init-set/fromSetter: first#1@origin',
    'class-init-set/fromQuiet: undefined',
    'class-init-set/fromQuietSetter: second#1@origin',
    'class-init-set/fromParameter: first#1@origin',
    'class-init-set/fromArrow: first#1@origin',
    'class-init-set/fromStatic: second#1@origin',
    'class-init-set/fromBlock: second#1@origin',
    'class-init-set/className: string',
    'class-init-set/protoStore: first#1@origin',

    'class-inheritance/method: first#1@origin',
    'class-inheritance/getter: first#1@origin',
    'class-inheritance/setter: second#1@origin',
    'class-inheritance/stored: second#1@origin',
    'class-inheritance/ownField: second#1@origin',
    'class-inheritance/staticField: first#1@origin',
    'class-inheritance/staticBlock: first#1@origin',
    'class-inheritance/staticSetter: first#1@origin',
    'class-inheritance/fromReplacement: second#1@origin',
    'class-inheritance/absent: undefined',
  ]);
  assert.deepEqual(report.summary, {
    fixtures: 18, slots: 198, observedTags: 182, byOrigin: 181, byUnknown: 1, byAssumption: 0, untagged: 24, unregistered: 0, allocations: 107,
    staticCases: 228, observedCases: 177,
    // Observed only as untagged values, which require no origin.
    untaggedCases: ['calls: sources main.ts:6:3', 'calls: sources main.ts:9:9', 'heap-fields: sources quiet', 'array-elements: sources size',
      'spread-arguments: sources rightValue', 'tagged-templates: sources cooked', 'tagged-templates: sources rawPiece',
      'tagged-templates: sources spreadPiece', 'accessors: sources absent', 'class-init-native: sources fromSetter', 'class-init-native: sources fromQuietSetter', 'class-init-native: sources className', 'class-init-native: sources protoStore', 'class-init-define: sources fromSetter', 'class-init-define: sources fromQuietSetter', 'class-init-define: sources className', 'class-init-define: sources protoStore', 'class-init-set: sources fromField', 'class-init-set: sources fromQuiet', 'class-init-set: sources className', 'class-inheritance: sources absent'],
    unregisteredCases: [],
    staticOnly: ['basics: sources main.ts:8:19', 'basics: sources computed', 'basics: sources empty',
      'basics: sources absentReturn', 'basics: sinks first', 'basics: returns identity', 'allocations: sources --returns make',
      'rest-parameters: sources all', 'tagged-templates: sources stringsArray', 'tagged-templates: sources rawArray',
      'tagged-templates: sources rendered', 'tagged-templates: sources renderedAgain', 'tagged-templates: sources valid',
      'accessors: sources box.item', 'accessors: sources main.ts:7:7', 'accessors: sources setterOnly.item', 'function-objects: sources prototype',
      'function-objects: sources otherPrototype', 'function-objects: sources callable', 'construction: sources instance', 'classes: sources instance', 'class-init-native: sources Box.parameter', 'class-init-native: sources Box.erased', 'class-init-native: sources instance', 'class-init-define: sources Box.parameter', 'class-init-define: sources Box.erased', 'class-init-define: sources instance', 'class-init-set: sources Box.parameter', 'class-init-set: sources Box.erased', 'class-init-set: sources instance'],
  });
  assert.match(result.stdout, /^value-flow oracle: passed: 18 fixtures, 107 registered allocations, 198 slots, 182 observed tags \(181 by origin, 1 by declared unknown, 0 by a stated assumption\), 24 untagged, 0 unregistered, 228 static cases \(177 observed with tags, 21 only untagged, 0 with unregistered objects, 30 static-only\); /);
});

test('the static comparison rejects a wrong or a missing expected origin', { skip: unavailable }, t => {
  const basics = variant(t, 'basics', { 'expected.json': json(expected => {
    expected.sources.find(row => row.name === 'constant').origins = [['main.ts', 'object_literal', '{tag: "B"}']];
    expected.sources.find(row => row.name === 'changing').origins.pop();
    return expected;
  }) });
  const report = runOracle({ fixtures: [basics] });
  assert.equal(report.status, 'failed');
  assert.deepEqual(failures(report, 'static').map(failure => failure.case), ['sources constant', 'sources changing']);
  assert.match(failures(report, 'static')[0].message, /\{tag: "B"\}.*\{tag: "A"\}/s);
  // The runtime lower bound compares the observations with the answers, not
  // with the expectations, so it still holds.
  assert.equal(report.failures.length, 2, JSON.stringify(report.failures));
  assert.equal(report.summary.byOrigin, 9);
});

test('the runtime comparison rejects an answer missing an observed origin, even when it is partial', { skip: unavailable }, t => {
  // Drop the {tag: "A"} literal (main.ts line 2) and make every answer partial
  // with an unknown at its root; basics declares no unknown to excuse it.
  const tsparse = rewriting(t, `answer => {
    answer.results = answer.results.filter(r => !(r.location.file === 'main.ts' && r.location.start.line === 2));
    answer.outcome = answer.coverage.status = 'partial';
    answer.coverage.unknowns.push({ reason: 'external_code', location: answer.root.location, message: 'stand-in', path: [] });
    return answer;
  }`);
  const report = runOracle({ fixtures: [path.join(fixtures, 'basics')], env: { ...process.env, TSPARSE: tsparse } });
  assert.equal(report.status, 'failed');
  assert.deepEqual(observed(report),
    ['constant:A', 'changing:A', 'resultA:A', 'wrapped:A', 'chosen:A', 'exportedResult:A']);
  const partial = failures(report, 'runtime').filter(failure => !failure.tag);
  assert.deepEqual(partial.map(failure => failure.slot),
    ['constant', 'changing', 'fromImport', 'resultA', 'resultB', 'wrapped', 'chosen', 'exportedResult']);
  assert.match(partial[0].message, /marked complete/);

  // An answer about another root does not count for the slot, even with the
  // slot's origins among its results.
  const shifted = rewriting(t, 'answer => { answer.root.location.start.column += 1; return answer; }');
  const elsewhere = runOracle({ fixtures: [path.join(fixtures, 'basics')], env: { ...process.env, TSPARSE: shifted } });
  assert.deepEqual(elsewhere.failures.map(failure => `${failure.kind}:${failure.slot}`),
    ['constant', 'changing', 'fromImport', 'resultA', 'resultB', 'wrapped', 'chosen', 'exportedResult'].map(slot => `runtime:${slot}`));
  assert.match(elsewhere.failures[0].message, /constant: the answer's root is the variable at main\.ts:4:8 "onstant", not the slot's binding main\.ts:4:7 "constant"/);
  assert.equal(elsewhere.summary.byOrigin, 0);

  // A return root that encloses the declaration, as an outer function's
  // would, is not the slot's own `--returns` root.
  const enclosing = rewriting(t, 'answer => { if (answer.root.kind === "return") answer.root.location.start = { line: 1, column: 1 }; return answer; }');
  const outer = runOracle({ fixtures: [path.join(fixtures, 'calls')], env: { ...process.env, TSPARSE: enclosing } });
  assert.deepEqual(outer.failures.map(failure => `${failure.kind}:${failure.slot}`), ['runtime:relay.returns']);
  assert.match(outer.failures[0].message,
    /^relay\.returns: the answer's root is the return at main\.ts:1:1 "const request = \{tag: \\"request\\"\};…", not the slot's return of main\.ts:3:10 "relay"$/);
  assert.equal(outer.summary.byOrigin, 4);
});

test('observations that differ from the declared ones, or a fixture program that fails, fail the run', { skip: unavailable }, t => {
  for (const [name, changes, kind, message] of [
    ['basics', { 'observations.json': json(meta => { meta.slots[0].tags = ['B']; return meta; }) },
      'coverage', /^observed tags \[A\] and untagged \[\] where the slot requires tags \[B\]/],
    // An observation point in a function nobody calls never runs.
    ['calls', {
      'main.ts': text => `${text}function idle(\n  unused: object,\n): object {\n  return unused;\n}\n`,
      'observations.json': json(meta => {
        meta.slots.push({ name: 'unused', file: 'main.ts', line: '  unused: object,', binding: 'unused',
          observe: [{ after: '): object {', value: 'unused' }], tags: ['request'] });
        return meta;
      }),
    }, 'coverage', /^observed tags \[\] and untagged \[\] where the slot requires tags \[request\]/],
    ['calls', { 'main.ts': text => `${text}throw request;\n` }, 'execution', /^node exit 1: .*\{ tag: 'request' \}/s],
  ]) {
    const report = runOracle({ fixtures: [variant(t, name, changes)] });
    assert.equal(report.status, 'failed');
    assert.equal(report.failures.length, 1, JSON.stringify(report.failures));
    assert.equal(report.failures[0].kind, kind);
    assert.match(report.failures[0].message, message);
  }
});

test('a partial answer whose declared unknown witness is missing or altered does not excuse an observed origin', { skip: unavailable }, t => {
  for (const [what, edit] of [
    // An unrelated unknown keeps the answer partial: the list is not empty, but
    // the declared unknown is missing.
    ['missing', 'answer => { answer.coverage.unknowns = [{ reason: "external_code", location: answer.root.location, message: "stand-in", path: [] }]; return answer; }'],
    ['reason', 'answer => { for (const u of answer.coverage.unknowns) u.reason = "unsupported_semantic_form"; return answer; }'],
    ['site', 'answer => { for (const u of answer.coverage.unknowns) u.location.start.column += 1; return answer; }'],
    ['path step', 'answer => { for (const u of answer.coverage.unknowns) for (const s of u.path) s.step = "assign"; return answer; }'],
    ['path length', 'answer => { for (const u of answer.coverage.unknowns) u.path = []; return answer; }'],
  ]) {
    const report = runOracle({ fixtures: [path.join(fixtures, 'partial')], env: { ...process.env, TSPARSE: rewriting(t, edit) } });
    assert.equal(report.status, 'failed', what);
    // `local` holds the kept literal, which is still reported.
    assert.deepEqual(observed(report), ['returned:sent'], what);
    assert.match(failures(report, 'runtime')[0].message, /declared unknown external_code at main\.ts:4:18 "echo\(sent\)"/, what);
  }
  // A partial answer without any unknown contradicts its own outcome.
  const emptied = rewriting(t, 'answer => { answer.coverage.unknowns = []; return answer; }');
  const report = runOracle({ fixtures: [path.join(fixtures, 'partial')], env: { ...process.env, TSPARSE: emptied } });
  assert.deepEqual(report.failures.map(failure => failure.kind), ['query']);
  assert.match(report.failures[0].message, /malformed answer/);
});

test('an observed object that no authored literal allocated is an identity failure, never a credited tag', { skip: unavailable }, t => {
  for (const [what, body] of [
    ['spread copy', '  return {...value};\n'],
    ['object made by other code with a known tag', '  return {tag: "sent"};\n'],
  ]) {
    const report = runOracle({ fixtures: [echoing(t, body)] });
    assert.equal(report.status, 'failed', what);
    assert.deepEqual(report.failures.map(failure => `${failure.kind}:${failure.slot}`), ['identity:returned', 'coverage:returned'], what);
    assert.match(failures(report, 'identity')[0].message,
      /^returned: observed an object that no authored \{tag: "NAME"\} literal allocated/, what);
    // Nothing is credited: not the copied tag, an untagged object or the declared unknown.
    const [returned, local] = report.fixtures[0].slots;
    assert.deepEqual([returned.tags, returned.untagged, returned.unregistered], [[], [], ['object']], what);
    assert.deepEqual(local.tags.map(tag => `${tag.tag}@${tag.by}`), ['kept@origin'], what);
    assert.equal(report.summary.byUnknown, 0, what);
    // Its static case is labelled by the unregistered object, not as untagged.
    assert.deepEqual(report.fixtures[0].static, [{ case: 'sources returned', observed: 'unregistered' }, { case: 'sources local', observed: 'tagged' }], what);
    assert.deepEqual([report.summary.untaggedCases, report.summary.unregisteredCases], [[], ['partial: sources returned']], what);
  }
});

test('an alias keeps its allocation, and a changed, deleted or accessor tag does not change it or run', { skip: unavailable }, t => {
  const getter = '  Object.defineProperty(value, "tag", { get() { process.stderr.write("the tag getter ran\\n"); throw new Error("the tag getter ran"); } });\n';
  for (const [what, body] of [
    ['alias', '  const alias = value;\n  return alias;\n'],
    ['tag changed to another origin\'s', '  value.tag = "kept";\n  return value;\n'],
    ['tag deleted', '  delete value.tag;\n  return value;\n'],
    // The recorder never reads `tag`, so this getter must never run. Its
    // stderr write fails the run however a reader handles the exception.
    ['throwing tag getter', `${getter}  return value;\n`],
  ]) {
    const report = runOracle({ fixtures: [echoing(t, body)] });
    assert.deepEqual(report.failures, [], what);
    assert.equal(report.status, 'passed', what);
    assert.deepEqual(report.fixtures[0].slots.map(slot => [slot.name, slot.tags, slot.untagged, slot.unregistered]), [
      ['returned', [{ tag: 'sent', allocations: [1], by: 'unknown' }], [], []],
      ['local', [{ tag: 'kept', allocations: [1], by: 'origin' }], [], []],
    ], what);
  }
  // The same getter is live: a read that swallows its exception still fails
  // the run through the getter's stderr write.
  const read = runOracle({ fixtures: [echoing(t, `${getter}  try { value.tag; } catch {}\n  return value;\n`)] });
  assert.deepEqual(read.failures.map(failure => failure.kind), ['execution']);
  assert.match(read.failures[0].message, /^node exit 0: the tag getter ran$/);
});

test('removal refuses a missing, malformed, extra or altered wrapper, a changed byte, a foreign observation line and unsafe authored inputs before running', { skip: unavailable }, t => {
  const basics = path.join(fixtures, 'basics');
  const A = '__valueFlowAllocation("main.ts:2:15", {tag: "A"})';
  for (const [what, edit, message] of [
    ['missing', replace(A, '{tag: "A"}'),
      /^main\.ts: the analysis copy removes allocation wrappers \[main\.ts:3:16\]; the instrumentation inserted \[main\.ts:2:15,main\.ts:3:16\]$/],
    ['malformed', replace(A, '__valueFlowAllocation("main.ts:2:15",{tag: "A"})'),
      /^main\.ts: 1 of 2 uses of __valueFlowAllocation are not a wrapper __valueFlowAllocation\("SITE", \{tag: "NAME"\}\)$/],
    ['extra', text => `${text}${A};\n`,
      /^main\.ts: the analysis copy removes allocation wrappers \[main\.ts:2:15,main\.ts:3:16,main\.ts:2:15\]; the instrumentation inserted \[main\.ts:2:15,main\.ts:3:16\]$/],
    ['another site', replace(A, '__valueFlowAllocation("main.ts:3:16", {tag: "A"})'),
      /^main\.ts: the analysis copy removes allocation wrappers \[main\.ts:3:16,main\.ts:3:16\]; the instrumentation inserted \[main\.ts:2:15,main\.ts:3:16\]$/],
    ['another literal', replace(A, '__valueFlowAllocation("main.ts:2:15", {tag: "Z"})'),
      /^main\.ts: the allocation wrapper of main\.ts:2:15 holds \{tag: "Z"\} at canonical offset 55, not its origin \{tag: "A"\} at 55$/],
    ['changed byte', replace('first === second', 'first !== second'),
      /^main\.ts: removing the slot comments does not recover the canonical source \(first difference at offset 330\)$/],
    // Well-formed observation lines that are not the inserted ones, or not at
    // their own place, leave the canonical source intact.
    ['observation value', replace('observe("constant", constant); // @observe', 'observe("constant", first); // @observe'),
      /^main\.ts: the execution copy is not the canonical source with exactly the inserted lines, comments and wrappers in place \(first difference at offset 307\)$/],
    ['observation moved', replace('observe("constant", constant); // @observe\nlet /*@slot changing*/changing = first;\n',
      'let /*@slot changing*/changing = first;\nobserve("constant", constant); // @observe\n'),
      /^main\.ts: the execution copy is not the canonical source with exactly the inserted lines, comments and wrappers in place \(first difference at offset 287\)$/],
  ]) {
    const report = runOracle({ fixtures: [basics], tamper: (file, text) => file === 'main.ts' ? edit(text) : text });
    assert.deepEqual(report.failures.map(failure => failure.kind), ['instrumentation'], what);
    assert.match(report.failures[0].message, message, what);
    assert.equal(report.fixtures[0].emit, undefined, what);
    assert.equal(report.summary.observedTags, 0, what);
  }
  // Authored inputs that would make a wrapper ambiguous or impossible.
  for (const [name, changes, message] of [
    ['basics', { 'main.ts': text => `${text}// __valueFlowAllocation\n` }, /^main\.ts: the source uses the recorder's reserved name __valueFlowAllocation$/],
    ['partial', { 'outside.d.ts': text => `${text}export declare const shape: {tag: "declared"};\n` },
      /^outside\.d\.ts: a declaration file allocates nothing, so it cannot hold a tagged origin$/],
    ['calls', { 'observations.json': json(meta => { meta.slots[2].untagged = ['object']; return meta; }) },
      /^slot absent: unknown untagged kind "object"$/],
    // Where the literal's text would be a block or not code at all.
    ['calls', { 'main.ts': text => `${text}const make = () => {tag: "body"};\n` },
      /^main\.ts:14:20: \{tag: "body"\} must follow =, \(, a comma, \[, :, \? or return, where it is an object literal expression$/],
    ['calls', { 'main.ts': text => `${text}{tag: "statement"}\n` },
      /^main\.ts:14:1: \{tag: "statement"\} must follow =, \(, a comma, \[, :, \? or return/],
    ['calls', { 'main.ts': text => `${text}// see {tag: "comment"}\n` },
      /^main\.ts:14:8: \{tag: "comment"\} must follow =, \(, a comma, \[, :, \? or return/],
  ]) {
    const report = runOracle({ fixtures: [variant(t, name, changes)] });
    assert.deepEqual(report.failures.map(failure => failure.kind), ['instrumentation'], name);
    assert.match(report.failures[0].message, message, name);
    assert.equal(report.fixtures[0].emit, undefined, name);
  }
  // A source without slots imports only the registration helper, so its own
  // `observe` does not collide with the recorder's, even where the
  // configuration keeps every import as written.
  const own = runOracle({ fixtures: [variant(t, 'basics', {
    'tsconfig.json': json(config => { config.compilerOptions.verbatimModuleSyntax = true; return config; }),
    'live.ts': text => `${text}function observe() {}\n`,
  })] });
  assert.deepEqual(own.failures, []);
  assert.equal(own.status, 'passed');
});

test('instrumentation refuses a non-bare observation, an extra removed line, a duplicate tag and an ambiguous anchor before running', { skip: unavailable }, t => {
  for (const [changes, message] of [
    [{ 'observations.json': json(meta => { meta.slots[0].observe[0].value = 'first.tag'; return meta; }) },
      /main\.ts: removed line 6 is not a bare-identifier observation: observe\("constant", first\.tag\); \/\/ @observe/],
    [{ 'main.ts': text => `${text}observe("constant", first); // @observe\n` },
      /main\.ts: the analysis copy removes 11 lines; the instrumentation inserted 10/],
    [{ 'other.ts': text => text.replace('"other"', '"A"') }, /origin tag "A" appears 2 times/],
    [{ 'main.ts': text => `${text}const constant = first;\n` }, /main\.ts: anchor line "const constant = first;" appears 2 times/],
  ]) {
    const report = runOracle({ fixtures: [variant(t, 'basics', changes)] });
    assert.equal(report.status, 'failed');
    assert.equal(report.failures.length, 1, JSON.stringify(report.failures));
    assert.equal(report.failures[0].kind, 'instrumentation');
    assert.match(report.failures[0].message, message);
    assert.equal(report.fixtures[0].emit, undefined);
    assert.equal(report.summary.observedTags, 0);
  }
});

test('a wrong pin, a refused or failed binary, malformed output or a failed query is a failure, never a skip or a pass', { skip: unavailable }, t => {
  const real = JSON.stringify(found.tsparse?.path);
  const unreadable = path.join(scratch(t), 'tsparse');
  fs.writeFileSync(unreadable, '#!/bin/sh\n', { mode: 0o644 });
  for (const [env, kind, message, timeouts] of [
    [{ TYPE_SCRIPT_NATIVE: executable(t, 'echo "Version 7.0.1"') }, 'dependency', /TypeScript 7\.0\.2 native compiler: Version 7\.0\.1/],
    [{ TSPARSE: unreadable }, 'dependency', /EACCES/],
    [{ TSPARSE: executable(t, 'kill -KILL $$') }, 'dependency', /signal SIGKILL/],
    [{ TSPARSE: executable(t, 'sleep 5') }, 'dependency', /timed out after 300 ms/, { tsparse: 300 }],
    [{ TSPARSE: executable(t, `case "$1" in --version) exec ${real} "$@";; esac\necho 'not json'`) }, 'query', /not a JSON document: not json/],
    [{ TSPARSE: executable(t, `case "$1" in --version) exec ${real} "$@";; esac\necho '{"operation":"value-flow","outcome":"error","error":{"kind":"Internal","message":"boom"}}'\nexit 2`) },
      'query', /exit 2: Internal: boom/],
  ]) {
    const report = runOracle({ fixtures: [path.join(fixtures, 'calls')], env: { ...process.env, ...env }, timeouts });
    assert.equal(report.status, 'failed', JSON.stringify(report));
    assert.equal(report.failures.length, 1, JSON.stringify(report.failures));
    assert.equal(report.failures[0].kind, kind);
    assert.match(report.failures[0].message, message);
    assert.equal(report.summary.observedTags, 0);
  }
});

// The child run below executes this file; it must not start another.
if (!process.env.VALUE_FLOW_ORACLE_CHILD) {
  test('a missing tsparse or native compiler is unavailable with its reason, never a comparison', t => {
    const missing = path.join(scratch(t), 'absent', 'tsparse');
    const missingNative = path.join(scratch(t), 'absent', 'tsc');
    const native = fakeNative(t);
    const tsparse = executable(t, 'echo "tsparse 0.0.0 (build stand-in)"');
    const { TYPE_SCRIPT_NATIVE: _, ...withoutNative } = process.env;
    for (const [env, reason] of [
      [{ ...process.env, TSPARSE: missing, TYPE_SCRIPT_NATIVE: native }, `no tsparse at ${missing}; build it or set TSPARSE`],
      [{ ...withoutNative, TSPARSE: tsparse }, 'TYPE_SCRIPT_NATIVE is not set; the harness wrapper supplies the pinned native compiler'],
      [{ ...process.env, TSPARSE: tsparse, TYPE_SCRIPT_NATIVE: missingNative }, `no native compiler at ${missingNative}`],
    ]) {
      const report = runOracle({ env });
      assert.deepEqual({ status: report.status, reason: report.reason, failures: report.failures, fixtures: report.fixtures },
        { status: 'unavailable', reason, failures: [], fixtures: [] });
    }

    const file = path.join(scratch(t), 'report.json');
    const env = { ...process.env, TSPARSE: missing, TYPE_SCRIPT_NATIVE: native };
    const cli = spawnSync(process.execPath, [runner, `--report=${file}`], { env, encoding: 'utf8', timeout: 60_000 });
    assert.equal(cli.status, 2, cli.stdout + cli.stderr);
    assert.match(cli.stderr, /unavailable: no tsparse at .*; build it or set TSPARSE/);
    assert.equal(JSON.parse(fs.readFileSync(file, 'utf8')).status, 'unavailable');

    // In test mode the same absence skips every test that needs the
    // binaries, with the runner's reason, in a child run whose skips are not
    // this run's. Without NODE_TEST_CONTEXT, which an outer `node --test`
    // sets, the child reports in TAP rather than to that runner.
    const { NODE_TEST_CONTEXT: _context, ...outer } = env;
    const child = spawnSync(process.execPath, ['--test', '--test-reporter=tap', fileURLToPath(import.meta.url)],
      { env: { ...outer, VALUE_FLOW_ORACLE_CHILD: '1' }, encoding: 'utf8', timeout: 120_000 });
    assert.equal(child.status, 0, child.stdout + child.stderr);
    const skips = child.stdout.match(/^ok \d+ - .* # SKIP .*$/gm) ?? [];
    assert.equal(skips.length, 36, child.stdout);
    for (const skip of skips) assert.ok(skip.endsWith(`# SKIP no tsparse at ${missing}; build it or set TSPARSE`), skip);
    assert.match(child.stdout, /^# pass 0$/m);
    assert.match(child.stdout, /^# fail 0$/m);
  });
}

test('auto-accessors retain separate backing fields and lexical static redirectors in executable emitter modes', { skip: unavailable }, t => {
  const names = ['auto-accessors-define', 'auto-accessors-set', 'auto-accessors-native-fields', 'auto-accessors-native-set'];
  const report = runOracle({ fixtures: names.map(name => path.join(fixtures, name)) });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.deepEqual(report.fixtures.map(f => [f.name, f.emit.diagnostics]), names.map(name => [name, ['TS2318']]));
  assert.equal(report.summary.observedTags, 24);
  assert.equal(report.summary.byOrigin, 24);
  assert.equal(report.summary.untagged, 8);
  // V4p-1 removed `auto-accessors-replacement-define`: a data definition
  // that replaces an accessor, made after the read ran, is not seen
  // (adopted simplifying assumption 2).
  const corrections = runOracle({ fixtures: ['auto-accessors-late-backing', 'auto-accessors-replacement-set', 'auto-accessors-normalized-collisions', 'auto-accessors-owner-define', 'auto-accessors-owner-set'].map(name => path.join(fixtures, name)) });
  assert.deepEqual(corrections.failures, []);
  assert.equal(corrections.status, 'passed');
  assert.equal(corrections.summary.observedTags, 13);
  // V4b (row 28) keeps every colliding candidate of the normalized keys, so
  // their accessor and setter payloads are origins.
  assert.equal(corrections.summary.byOrigin, 13);
  assert.equal(corrections.summary.byUnknown, 0);

  // ESNext may retain syntax Node cannot execute. Verify emission only for
  // those cases; no runtime observation is attributed to this static proof.
  for (const define of [false, true]) {
    for (const hoist of [false, true]) {
      for (const named of [false, true]) {
        const dir = scratch(t);
        const source = `const Box = class ${named ? 'Named' : ''} { ${hoist ? 'ordinary = 1;' : ''} static accessor item = 1; };`;
        fs.writeFileSync(path.join(dir, 'main.ts'), source);
        fs.writeFileSync(path.join(dir, 'tsconfig.json'), JSON.stringify({ compilerOptions: { target: 'ESNext', noLib: true, useDefineForClassFields: define, outDir: './out' }, files: ['main.ts'] }));
        const emitted = spawnSync(found.native.path, ['--project', path.join(dir, 'tsconfig.json')], { encoding: 'utf8', timeout: 120_000 });
        assert.equal(emitted.signal, null, emitted.stderr);
        assert.equal(emitted.error, undefined);
        assert.equal(emitted.status, 2, emitted.stdout + emitted.stderr);
        assert.deepEqual([...new Set((emitted.stdout + emitted.stderr).match(/TS\d+/g))], ['TS2318']);
        const js = fs.readFileSync(path.join(dir, 'out/main.js'), 'utf8');
        if (!define && hoist) {
          assert.match(js, /static get item\(\)/);
          assert.match(js, named ? /return Named\.#item_accessor_storage/ : /return this\.#item_accessor_storage/);
        } else {
          assert.match(js, /static accessor item/);
        }
      }
    }
  }
  for (const erased of ['declare ordinary = 1;', 'abstract ordinary = 1;']) {
    const dir = scratch(t);
    fs.writeFileSync(path.join(dir, 'main.ts'), `abstract class Base { ${erased} static accessor item = 1; }`);
    fs.writeFileSync(path.join(dir, 'tsconfig.json'), JSON.stringify({ compilerOptions: { target: 'ESNext', noLib: true, useDefineForClassFields: false, outDir: './out' }, files: ['main.ts'] }));
    const emitted = spawnSync(found.native.path, ['--project', path.join(dir, 'tsconfig.json')], { encoding: 'utf8', timeout: 120_000 });
    assert.equal(emitted.signal, null, emitted.stderr);
    assert.equal(emitted.error, undefined);
    assert.equal(emitted.status, 2, emitted.stdout + emitted.stderr);
    const js = fs.readFileSync(path.join(dir, 'out/main.js'), 'utf8');
    assert.match(js, /static accessor item/);
    assert.doesNotMatch(js, /ordinary/);
  }

});

test('each JSX element is the call the pinned emitter writes for its transform state', { skip: unavailable }, () => {
  // V4b-3, row 1: classic factory, reactNamespace with @jsx and
  // @jsxImportSource pragmas, a project automatic runtime with its
  // createElement fallback and a @jsxRuntime classic file, a jsxImportSource
  // option under react, react-jsxdev, and an external runtime. Without the
  // transform the emit keeps JSX, which Node cannot run. jsx-factory-heads:
  // this.h, super.h, bare super, new.target.h and import.meta heads, a
  // __proto__ attribute, a bare @ and a Unicode-cased pragma name.
  const names = ['jsx-classic-factory', 'jsx-classic-namespace', 'jsx-automatic', 'jsx-import-source-option', 'jsx-dev', 'jsx-external', 'jsx-factory-heads'];
  const report = runOracle({ fixtures: names.map(name => path.join(fixtures, name)) });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.deepEqual(report.fixtures.map(fixture => [fixture.name, fixture.emit.diagnostics]),
    names.map(name => [name, name === 'jsx-import-source-option' ? ['TS2318', 'TS5089'] : ['TS2318']]));
  assert.equal(report.summary.observedTags, 39);
  assert.equal(report.summary.byOrigin, 38);
  assert.equal(report.summary.byUnknown, 1);
});

test('await is PromiseResolve and an async return thenable resolution, as execution distinguishes them', { skip: unavailable }, () => {
  // V4c, rows 2 and 3. async-await: `await p` of a promise with an own `then`
  // and the built-in constructor takes the promise's resolution (original),
  // and standard promises resolve through `return g()` and `await h()`.
  // async-return: `return p` of the same kind of promise runs its own `then`
  // (replacement, P19), an awaited thenable runs its `then`, a project
  // constructor's species getter receives it (P31), and external code that
  // defines `then` on an escaped object supplies the resolution (P39), as do
  // a promise whose prototype was replaced and an object spread copy of a
  // thenable; each observation is credited to the deferral at its `return`
  // or `await`. A `then` getter returning undefined receives the awaited
  // object, which resolves to itself.
  const names = ['async-await', 'async-return'];
  const report = runOracle({ fixtures: names.map(name => path.join(fixtures, name)) });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.deepEqual(report.fixtures.map(fixture => [fixture.name, fixture.emit.diagnostics]),
    names.map(name => [name, []]));
  assert.equal(report.summary.observedTags, 14);
  assert.equal(report.summary.byOrigin, 7);
  assert.equal(report.summary.byUnknown, 7);
});

test('modules, JSON modules, enums and namespaces reach what execution observes', { skip: unavailable }, () => {
  // V4d, rows 11, 25 and 40 and the namespace and enum rows. modules-import:
  // a namespace import, a re-exported namespace and a held literal import()
  // reach f, and an import of a module exporting then resolves by calling
  // it (P20), credited to the deferral at the import. json-modules: stores
  // into d.json's value come back through a default import, a namespace
  // import's default and a dynamic import's default (with `data` files
  // copied beside the sources), and outside.js extends the escaped e.json
  // value (P39), credited to the unknown at its escape. enums-namespaces:
  // namespace exports as fields, an exported variable rewritten to its
  // field, merges with a function, a class and an enum, a dotted namespace,
  // import x = N.y, and an enum's reverse mapping. Review round one: an
  // alias of a namespace function a store replaced, an exported import =
  // alias read inside its namespace, and a JSON value whose __proto__ store
  // links a prototype. Review round two: an exported alias of an enum
  // member read as its namespace field, two same-named aliases in two
  // namespaces, and the inherited __proto__ setter on an object whose
  // prototype is a JSON value. Review round three: an alias read inside
  // another enum's initializer, and a merged namespace declaration that
  // does not see another's exported alias of an enum member. Owner ruling
  // 1 (review round four): an enclosing enum's member read from a nested
  // enum, an enum-member alias imported from a module whose only module
  // indicator is `export import`, a namespace merged with an enum that does
  // not see its members, an export read in another declaration of its
  // namespace, and an exported alias of a JSON value that leaves another
  // declaration reading the outer binding. Review round five: `import b =
  // N.a` reads N's field, which a store replaced, for an enum member and a
  // JSON value, and a namespace import reads an `export import` alias.
  // Review round six: two re-exports of one `export import` alias joined by
  // two `export *` are one binding.
  const names = ['modules-import', 'json-modules', 'enums-namespaces'];
  const report = runOracle({ fixtures: names.map(name => path.join(fixtures, name)) });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.deepEqual(report.fixtures.map(fixture => [fixture.name, fixture.emit.diagnostics]),
    names.map(name => [name, []]));
  assert.equal(report.summary.observedTags, 33);
  assert.equal(report.summary.byOrigin, 31);
  assert.equal(report.summary.byUnknown, 2);
});

test('object patterns, object rest and object spread reach what execution observes', { skip: unavailable }, () => {
  // V4e-1, rows 4 and 6. Pattern elements read their keys on the matched
  // value, getters invoked (shorthand, renamed, nested, computed and getter
  // keys; a parameter pattern; an assignment pattern with a member target); a
  // default runs only where the read gives undefined; object rest holds the
  // other own properties, never the named key; object spread defines own
  // data, so an own "__proto__" key stays a field (P42); outside.js stores a
  // held object into an escaped object that a spread and a rest then copy
  // (P39), credited to the unknown at the escape.
  const report = runOracle({ fixtures: [path.join(fixtures, 'object-patterns')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.deepEqual(report.fixtures[0].emit.diagnostics, []);
  assert.equal(report.summary.observedTags, 18);
  assert.equal(report.summary.byOrigin, 16);
  assert.equal(report.summary.byUnknown, 2);
  assert.equal(report.summary.staticCases, 20);
});

test('array patterns, array rest and spread, and for…of reach what execution observes', { skip: unavailable }, () => {
  // V4e-2, rows 4, 6 and 8. Array patterns (a hole, a default that runs and
  // one that cannot, nested array and object patterns, an array pattern in
  // an object pattern, a parameter, an assignment with a member target), an
  // array rest, an array spread and for…of with a plain, an object-pattern,
  // an array-pattern and an assignment head read their operand through the
  // iteration rule, index-insensitive; a tuple a function returns is
  // destructured by its caller; the iteration of an external value is a
  // located unknown, which credits the object outside.js returns.
  const report = runOracle({ fixtures: [path.join(fixtures, 'array-patterns')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.deepEqual(report.fixtures[0].emit.diagnostics, []);
  assert.equal(report.summary.observedTags, 22);
  assert.equal(report.summary.byOrigin, 21);
  assert.equal(report.summary.byUnknown, 1);
  assert.equal(report.summary.staticCases, 22);
});

test('object patterns follow the array patterns\' rule for member targets and undefined keys', { skip: unavailable }, () => {
  // O1 (V4e-2 obligation 4), rows 4 and 6. A member target of an object
  // destructuring assignment (a property, an element access, a setter) is
  // written only and its selection holds what is assigned; a key whose
  // value is `undefined` binds only its default in a declaration, a
  // parameter, an assignment, a shorthand and a nested pattern, and a key
  // that may hold an object as well binds both.
  const report = runOracle({ fixtures: [path.join(fixtures, 'object-pattern-rule')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.deepEqual(report.fixtures[0].emit.diagnostics, []);
  assert.equal(report.summary.observedTags, 10);
  assert.equal(report.summary.byOrigin, 10);
  assert.equal(report.summary.byUnknown, 0);
  assert.equal(report.summary.staticCases, 10);
});

test('built-in array method summaries reach what execution observes', { skip: unavailable }, () => {
  // V4h-1. push (an ordinary and a spread argument, and in a loop), map
  // with an arrow, a function reference reading its element and receiver,
  // and a method reference with thisArg, filter, find, forEach, some,
  // every, flatMap, slice, flat and a filter-map chain on arrays the
  // project created carry their values; includes, indexOf and join let
  // nothing escape; an external callback is a call to external code, whose
  // unknown credits the element outside.js returns.
  const report = runOracle({ fixtures: [path.join(fixtures, 'array-methods')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.deepEqual(report.fixtures[0].emit.diagnostics, []);
  assert.equal(report.summary.observedTags, 19);
  assert.equal(report.summary.byOrigin, 18);
  assert.equal(report.summary.byUnknown, 1);
  assert.equal(report.summary.staticCases, 19);
});

test('the V4h-3 array method summaries and Array.from reach what execution observes', { skip: unavailable }, () => {
  // V4h-3. sort (its comparator receives two elements) and reverse return
  // the receiver; at, shift, pop and findLast return an element; findIndex
  // and findLastIndex call their callbacks; unshift and splice store their
  // items and splice returns the removed elements; a pop that empties an
  // array lets an array pattern's default apply; reduce with and without
  // initialValue; entries yields index-element pairs; Array.from of a Set,
  // a Map, an array and an iterator, and with mapFn (holding only its returns
  // for a Map, an array and an iterator) and thisArg.
  const report = runOracle({ fixtures: [path.join(fixtures, 'array-summaries')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.deepEqual(report.fixtures[0].emit.diagnostics, []);
  assert.equal(report.summary.observedTags, 29);
  assert.equal(report.summary.byOrigin, 29);
  assert.equal(report.summary.byUnknown, 0);
  assert.equal(report.summary.staticCases, 29);
});

test('Map and Set values reach the places observed during construction and iteration', { skip: unavailable }, () => {
  const report = runOracle({ fixtures: [path.join(fixtures, 'collections')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.equal(report.summary.byOrigin, 23);
  assert.equal(report.summary.staticCases, 23);
});

test('runtime string/number keys and widened stores retain authored payloads', { skip: unavailable }, () => {
  const report = runOracle({ fixtures: [path.join(fixtures, 'dynamic-keys')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.deepEqual(report.fixtures[0].emit.diagnostics, ['TS2318']);
  assert.equal(report.summary.observedTags, 8);
  assert.equal(report.summary.byOrigin, 8);
  assert.equal(report.summary.byUnknown, 0);
});

test('computed public definitions explain authored runtime payloads by origins', { skip: unavailable }, () => {
  // V4p-1 removed the slot of an auto-accessor under a computed key known
  // only while solving (removed under the charter's removal rule).
  const report = runOracle({ fixtures: [path.join(fixtures, 'computed-members')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.equal(report.summary.observedTags, 11);
  assert.equal(report.summary.byOrigin, 11);
  assert.equal(report.summary.byUnknown, 0);
});


test('standard symbol keys explain executable authored payloads by origins', { skip: unavailable }, () => {
  // No optional host-symbol skip: these standard symbols must exist.
  for (const name of ['match', 'iterator', 'toStringTag']) assert.equal(typeof Symbol[name], 'symbol');
  const report = runOracle({ fixtures: [path.join(fixtures, 'symbols')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.equal(report.summary.observedTags, 8);
  assert.equal(report.summary.byOrigin, 8);
  assert.equal(report.summary.byUnknown, 0);
});

test('implicit instanceof credits hook arguments and receivers to actual payload origins', { skip: unavailable }, () => {
  const report = runOracle({ fixtures: [path.join(fixtures, 'instanceof')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.equal(report.summary.observedTags, 4);
  assert.equal(report.summary.byOrigin, 4);
  assert.equal(report.summary.byUnknown, 0);
});

test('implicit conversions credit authored payloads to origins through the pinned emitter', { skip: unavailable }, () => {
  const report = runOracle({ fixtures: [path.join(fixtures, 'conversions')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.equal(report.summary.observedTags, 6);
  assert.equal(report.summary.byOrigin, 6);
  assert.equal(report.summary.byUnknown, 0);
});

test('compound and update write-back preserves payload effects and runtime numeric outcomes', { skip: unavailable }, () => {
  const report = runOracle({ fixtures: [path.join(fixtures, 'updates')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.equal(report.tools.native.version, 'Version 7.0.2');
  assert.equal(report.summary.observedTags, 3);
  assert.equal(report.summary.byOrigin, 3);
  assert.equal(report.summary.byUnknown, 0);
});

// Authored observations of StringGetOwnProperty, not a wrapper inventory or
// exact-origin claim for external built-in results. Product code runs no input.
test('primitive string own reads use canonical keys and UTF-16 indices through pinned emit', { skip: unavailable }, t => {
  const dir = scratch(t);
  fs.writeFileSync(path.join(dir, 'main.ts'), String.raw`
const s = '😀';
const lone = '\uD800';
const rows = [
  s.length, s[0].charCodeAt(0), s[1].charCodeAt(0), s[2] === undefined,
  s[-0] === s[0], s[0x1] === s[1], s[1e0] === s[1],
  s['-0'] === undefined, s['01'] === undefined, s['1.0'] === undefined,
  s['1e0'] === undefined, s['-1'] === undefined, s['1.5'] === undefined,
  s['NaN'] === undefined, s['Infinity'] === undefined,
  s['4294967295'] === undefined, ''[0] === undefined,
  lone.length, lone[0].charCodeAt(0), 'a\n'.length,
  '\uD83D\uDE00'.length, 'a\nb'.length,
  typeof s[Symbol.iterator], s['Symbol.iterator'] === undefined
];
console.log(JSON.stringify(rows));
`);
  fs.writeFileSync(path.join(dir, 'tsconfig.json'), JSON.stringify({ compilerOptions: { target: 'ES2022', noCheck: true, noLib: true, outDir: './out' }, files: ['main.ts'] }));
  const emitted = spawnSync(found.native.path, ['--project', path.join(dir, 'tsconfig.json')], { encoding: 'utf8', timeout: 120_000 });
  assert.equal(emitted.error, undefined);
  assert.equal(emitted.signal, null);
  assert.equal(emitted.status, 2, emitted.stdout + emitted.stderr);
  assert.deepEqual([...new Set((emitted.stdout + emitted.stderr).match(/TS\d+/g))], ['TS2318']);
  const runtime = spawnSync(process.execPath, [path.join(dir, 'out/main.js')], { encoding: 'utf8', timeout: 10_000 });
  assert.equal(runtime.error, undefined);
  assert.equal(runtime.signal, null);
  assert.equal(runtime.status, 0, runtime.stderr);
  assert.deepEqual(JSON.parse(runtime.stdout), [2, 0xD83D, 0xDE00, true, true, true, true, true, true, true, true, true, true, true, true, true, true, 1, 0xD800, 2, 2, 3, 'function', true]);
});

test('mixed interface dispatch credits both bodies and receiver stores to the original payload', { skip: unavailable }, () => {
  const report = runOracle({ fixtures: [path.join(fixtures, 'mixed-dispatch')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.equal(report.tools.native.version, 'Version 7.0.2');
  assert.equal(report.summary.observedTags, 4);
  assert.equal(report.summary.byOrigin, 4);
  assert.equal(report.summary.byUnknown, 0);
});

test('private members credit lexical payloads and stamped receivers through native and downlevel emission', { skip: unavailable }, t => {
  for (const target of ['ES2021', 'ES2022']) {
    for (const useDefineForClassFields of [false, true]) {
      const dir = variant(t, 'private-members', { 'tsconfig.json': json(config => ({ ...config, compilerOptions: { ...config.compilerOptions, target, useDefineForClassFields } })) });
      const report = runOracle({ fixtures: [dir] });
      assert.deepEqual(report.failures, [], `${target}/${useDefineForClassFields}`);
      assert.equal(report.status, 'passed');
      assert.equal(report.tools.native.version, 'Version 7.0.2');
      assert.equal(report.summary.observedTags, 7);
      assert.equal(report.summary.byOrigin, 7);
      assert.equal(report.summary.byUnknown, 0);
    }
  }
  // Executable brand tests evaluate the operand; a setter-only PrivateGet
  // throws, independently of the side-effect-free declaration projection.
  for (const target of ['ES2021', 'ES2022']) {
    const dir = scratch(t);
    fs.writeFileSync(path.join(dir, 'main.ts'), `class C { set #x(v: any) {} read() { return this.#x; } static has(o: any) { return #x in o; } }
const c = new C(); let touched = 0; let threw = false;
try { c.read(); } catch (e) { threw = e instanceof TypeError; }
console.log(JSON.stringify([C.has(c), C.has({}), threw, C.has((touched++, c)), touched]));`);
    fs.writeFileSync(path.join(dir, 'tsconfig.json'), JSON.stringify({ compilerOptions: { target, noCheck: true, noLib: true, outDir: './out' }, files: ['main.ts'] }));
    const emitted = spawnSync(found.native.path, ['--project', path.join(dir, 'tsconfig.json')], { encoding: 'utf8', timeout: 120_000 });
    assert.equal(emitted.error, undefined);
    assert.equal(emitted.signal, null);
    assert.equal(emitted.status, 2, emitted.stdout + emitted.stderr);
    assert.deepEqual([...new Set((emitted.stdout + emitted.stderr).match(/TS\d+/g))], ['TS2318']);
    const runtime = spawnSync(process.execPath, [path.join(dir, 'out/main.js')], { encoding: 'utf8', timeout: 10_000 });
    assert.equal(runtime.error, undefined);
    assert.equal(runtime.signal, null);
    assert.equal(runtime.status, 0, runtime.stderr);
    assert.deepEqual(JSON.parse(runtime.stdout), [true, false, true, true, 1]);
  }
  // Class-definition expressions execute without constructing the class or
  // calling the member whose computed name they supply.
  const definitionCases = [];
  for (const constructor of ['', 'constructor() {}']) {
    for (const member of [
      'static value = missing!.#x;',
      'static value; static { this.value = missing!.#x; }',
      'static accessor value = missing!.#x;',
    ]) definitionCases.push(`let missing: C; class C { #x = {}; ${constructor} ${member} }`);
    for (const member of [
      '[missing!.#x]() {}', '[missing!.#x] = 1;',
      'get [missing!.#x]() { return 1; }', 'set [missing!.#x](v: any) {}',
      'accessor [missing!.#x] = 1;',
    ]) definitionCases.push(`let missing: Outer; class Outer { #x = 'key'; static value = class C { ${constructor} ${member} }; }`);
  }
  for (const target of ['ES2021', 'ES2022']) {
    for (const useDefineForClassFields of [false, true]) {
      const dir = scratch(t);
      const cases = definitionCases.map(body => `(() => { try { ${body}; return false; } catch (e) { return e instanceof TypeError; } })()`);
      fs.writeFileSync(path.join(dir, 'main.ts'), `console.log(JSON.stringify([${cases.join(',')} ]));`);
      fs.writeFileSync(path.join(dir, 'tsconfig.json'), JSON.stringify({ compilerOptions: { target, useDefineForClassFields, noCheck: true, noLib: true, outDir: './out' }, files: ['main.ts'] }));
      const emitted = spawnSync(found.native.path, ['--project', path.join(dir, 'tsconfig.json')], { encoding: 'utf8', timeout: 120_000 });
      assert.equal(emitted.error, undefined);
      assert.equal(emitted.signal, null);
      assert.equal(emitted.status, 2, emitted.stdout + emitted.stderr);
      assert.deepEqual([...new Set((emitted.stdout + emitted.stderr).match(/TS\d+/g))], ['TS2318']);
      const runtime = spawnSync(process.execPath, [path.join(dir, 'out/main.js')], { encoding: 'utf8', timeout: 10_000 });
      assert.equal(runtime.error, undefined);
      assert.equal(runtime.signal, null);
      assert.equal(runtime.status, 0, runtime.stderr);
      assert.deepEqual(JSON.parse(runtime.stdout), definitionCases.map(() => true), `${target}/${useDefineForClassFields}`);
    }
  }

});

test('ESNext private initializers preserve native auto-accessors unless a public set initializer forces hoisting', { skip: unavailable }, t => {
  for (const define of [false, true]) {
    for (const publicField of [false, true]) {
      const dir = scratch(t);
      fs.writeFileSync(path.join(dir, 'main.ts'), `class C { #field = 1; ${publicField ? 'publicField = 2;' : ''} static accessor item = 3; accessor #privateAuto = 4; }`);
      fs.writeFileSync(path.join(dir, 'tsconfig.json'), JSON.stringify({ compilerOptions: { target: 'ESNext', noLib: true, useDefineForClassFields: define, outDir: './out' }, files: ['main.ts'] }));
      const emitted = spawnSync(found.native.path, ['--project', path.join(dir, 'tsconfig.json')], { encoding: 'utf8', timeout: 120_000 });
      assert.equal(emitted.error, undefined);
      assert.equal(emitted.signal, null);
      assert.equal(emitted.status, 2, emitted.stdout + emitted.stderr);
      assert.deepEqual([...new Set((emitted.stdout + emitted.stderr).match(/TS\d+/g))], ['TS2318']);
      const js = fs.readFileSync(path.join(dir, 'out/main.js'), 'utf8');
      if (!define && publicField) {
        assert.match(js, /static get item\(\)/);
        assert.match(js, /return C\.#item_accessor_storage/);
      } else {
        assert.match(js, /static accessor item/);
        assert.match(js, /accessor #privateAuto/);
      }
    }
  }
});

test('delete reference results, effects and getter avoidance follow pinned emit', { skip: unavailable }, t => {
  const report = runOracle({ fixtures: [path.join(fixtures, 'delete')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.equal(report.tools.native.version, 'Version 7.0.2');
  assert.equal(report.summary.observedTags, 4);
  assert.equal(report.summary.byOrigin, 4);
  assert.equal(report.summary.byUnknown, 0);
  // Omitting the inner read must lose nestedGot's real origin, even though
  // the existing conversion uncertainty still supplies the broad envelope.
  const omitted = variant(t, 'delete', {
    'main.ts': replace('delete nested.item.deep', 'delete nested.item'),
    'observations.json': replace('const nestedResult = delete nested.item.deep;', 'const nestedResult = delete nested.item;'),
    'expected.json': replace('delete nested.item.deep', 'delete nested.item'),
  });
  const missing = runOracle({ fixtures: [omitted] });
  assert.ok(missing.failures.some(failure => failure.kind === 'coverage' && failure.slot === 'nestedGot'), JSON.stringify(missing.failures));
  assert.ok(missing.failures.some(failure => failure.kind === 'static' && failure.case === 'sources nestedGot' && failure.message.includes('origins differ')), JSON.stringify(missing.failures));
  const dir = scratch(t);
  fs.writeFileSync(path.join(dir, 'main.ts'), `
let gets = 0, sets = 0, bases = 0, keys = 0, conversions = 0;
function box() { bases++; return {get p() {gets++; return {q: 1};}, set p(v) {sets++;}}; }
const key = {toString() {conversions++; return 'p';}};
function k() {keys++; return key;}
const a = delete (box()[k()] as any);
const b = delete (box().p!);
const instantiation = delete (box().p<any>);
const c = delete (0, box().p);
const d = delete box().p.q;
const absent: any = null;
const e = delete absent?.[k()];
let f, g;
try {f = delete [].length;} catch (e) {f = e instanceof TypeError ? 'TypeError' : 'other';}
try {g = delete 'abc'.length;} catch (e) {g = e instanceof TypeError ? 'TypeError' : 'other';}
let nullThrew = false, superThrew = false;
try { delete absent.p; } catch (e) {nullThrew = e instanceof TypeError;}
class B {} class C extends B { run() {return delete super.p;} }
try {new C().run();} catch (e) {superThrew = e instanceof ReferenceError;}
const sloppy = Function("return [delete [].length, delete 'abc'.length]")();
const continuations = [
  () => {const obj = {p:null}; return delete obj?.p.q;},
  () => {const obj = {p:null}; return delete obj?.p['q'];},
  () => {const obj = {p:null}; return delete (obj?.p.q as any);},
  () => {const obj = {p:void 0}; return delete obj?.p!.q;},
  () => {const obj = null; return delete obj?.p.q;},
  () => {const obj = {p:null}; return delete obj?.p?.q;},
  () => {const obj = {}; return delete obj?.p?.q.r;},
  () => {const obj = null; return delete obj?.().q;},
  () => {const obj = void 0; return delete obj?.()?.q;},
  () => {const obj = {}; return delete obj?.p.q?.r;},
  () => {const obj = {}; return delete obj?.p['q']?.r;},
  () => {const obj = {}; return delete (obj?.p.q?.r as any);},
  () => {const obj = {}; return delete obj?.p!.q?.r;},
  () => {const obj = {}; return delete (obj?.p as any).q?.r;},
  () => {const obj = {}; return delete obj?.p?.['q'].r;},
  () => {const obj = {}; return delete (obj?.p?.q.r as any);},
  () => {const obj = {}; return delete obj?.p!?.q.r;},
  () => {const key = 'q'; const obj = {}; return delete obj?.p[key]?.r;},
  () => {const key = 'q'; const obj = {}; return delete obj?.p?.[key].r;}
].map(run => {try {return run();} catch (e) {return e instanceof TypeError ? 'TypeError' : 'other';}});
console.log(JSON.stringify([a,b,c,d,e,f,g,gets,sets,bases,keys,conversions,nullThrew,superThrew,instantiation,sloppy,continuations]));`);
  fs.writeFileSync(path.join(dir, 'tsconfig.json'), JSON.stringify({compilerOptions: {target: 'ES2022', noCheck: true, noLib: true, outDir: './out'}, files: ['main.ts']}));
  const emitted = spawnSync(found.native.path, ['--project', path.join(dir, 'tsconfig.json')], {encoding: 'utf8', timeout: 120_000});
  assert.equal(emitted.error, undefined);
  assert.equal(emitted.signal, null);
  assert.equal(emitted.status, 2, emitted.stdout + emitted.stderr);
  assert.deepEqual([...new Set((emitted.stdout + emitted.stderr).match(/TS\d+/g))], ['TS2318']);
  const runtime = spawnSync(process.execPath, [path.join(dir, 'out/main.js')], {encoding: 'utf8', timeout: 10_000});
  assert.equal(runtime.error, undefined);
  assert.equal(runtime.signal, null);
  assert.equal(runtime.status, 0, runtime.stderr);
  assert.deepEqual(JSON.parse(runtime.stdout), [true,true,true,true,true,'TypeError','TypeError',2,0,5,1,1,true,true,true,[false,false],['TypeError','TypeError','TypeError','TypeError',true,true,true,true,true,'TypeError','TypeError','TypeError','TypeError','TypeError',true,true,true,'TypeError',true]]);
});

test('object super retains its home terminus and actual invocation receiver', { skip: unavailable }, t => {
  const report = runOracle({ fixtures: [path.join(fixtures, 'object-super')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.equal(report.tools.native.version, 'Version 7.0.2');
  assert.equal(report.summary.observedTags, 4);
  assert.equal(report.summary.byOrigin, 4);
  assert.equal(report.summary.byUnknown, 0);
  const omitted = variant(t, 'object-super', {
    'main.ts': replace('super.item = value;', 'super.other = value;'),
  });
  const missing = runOracle({ fixtures: [omitted] });
  assert.ok(missing.failures.length > 0, 'removing the actual receiver store must lose the payload');
  const dir = scratch(t);
  fs.writeFileSync(path.join(dir, 'main.ts'), `
const payload = {};
let keys = 0, conversions = 0, sets = 0;
const key = {toString() {conversions++; return 'item';}};
function k() {keys++; return key;}
const home = {item: payload, put(v) {super[k()] = v;}, read() {return super.item;}, builtin() {return super.toString();}, arrow() {return () => super.item;}, update() {return ++super.count;}};
const receiver = {put: home.put, item: 17, read: home.read, builtin: home.builtin, update: home.update};
receiver.put(payload);
const moved = receiver.item === payload;
const ownExcluded = receiver.read() === undefined;
const originalKept = home.item === payload;
const builtin = receiver.builtin();
const updated = receiver.update();
const arrow = home.arrow();
const nested = {make() {return {read() {return super.item;}};}}.make();
const blocked = {put: home.put, set item(v) {sets++;}};
let rejected = false;
try {blocked.put(payload);} catch (e) {rejected = e instanceof TypeError;}
const protoHome = {put(v) {super.__proto__ = v;}};
const protoReceiver = {put: protoHome.put};
protoReceiver.put(payload);
// A moved method retains the original home's prototype. Mutation is a
// runtime-only control; analysed user prototype mutation stays external.
Object.setPrototypeOf(home, {item: 42});
const retainedHome = receiver.read() === 42 && arrow() === 42;
console.log(JSON.stringify([moved,ownExcluded,originalKept,builtin,Number.isNaN(updated),Number.isNaN(receiver.count),nested.read() === undefined,keys,conversions,sets,rejected,Object.getPrototypeOf(protoReceiver) === payload,retainedHome]));
`);
  fs.writeFileSync(path.join(dir, 'tsconfig.json'), JSON.stringify({compilerOptions: {target: 'ES2022', noCheck: true, noLib: true, outDir: './out', alwaysStrict: true}, files: ['main.ts']}));
  const emitted = spawnSync(found.native.path, ['--project', path.join(dir, 'tsconfig.json')], {encoding: 'utf8', timeout: 120_000});
  assert.equal(emitted.error, undefined);
  assert.equal(emitted.signal, null);
  assert.equal(emitted.status, 2, emitted.stdout + emitted.stderr);
  assert.deepEqual([...new Set((emitted.stdout + emitted.stderr).match(/TS\d+/g))], ['TS2318']);
  const runtime = spawnSync(process.execPath, [path.join(dir, 'out/main.js')], {encoding: 'utf8', timeout: 10_000});
  assert.equal(runtime.error, undefined);
  assert.equal(runtime.signal, null);
  assert.equal(runtime.status, 0, runtime.stderr);
  assert.deepEqual(JSON.parse(runtime.stdout), [true,true,true,'[object Object]',true,true,true,2,2,0,true,true,true]);
});


test('RegExp literal fields retain actual payload origins and descriptor controls', { skip: unavailable }, t => {
  const report = runOracle({ fixtures: [path.join(fixtures, 'regexp')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.equal(report.tools.native.version, 'Version 7.0.2');
  assert.equal(report.summary.observedTags, 8);
  assert.equal(report.summary.byOrigin, 8);
  assert.equal(report.summary.byUnknown, 0);
  const omitted = variant(t, 'regexp', {'main.ts': replace('re.item = payload;', 're.other = payload;')});
  assert.ok(runOracle({fixtures: [omitted]}).failures.length > 0);
  for (const [store, other] of [
    ['super.source = value;', 'super.other = value;'],
    ['super.flags = value;', 'super.other = value;'],
    ['box.ready.item = continuation;', 'box.ready.other = continuation;'],
  ]) {
    const missing = variant(t, 'regexp', {'main.ts': replace(store, other)});
    assert.ok(runOracle({fixtures: [missing]}).failures.length > 0);
  }
  const dir = scratch(t);
  fs.writeFileSync(path.join(dir, 'main.ts'), `
const re = /x/g, payload = {};
let conversions = 0;
const value = {valueOf() { conversions++; return 0; }};
const descriptor = Object.getOwnPropertyDescriptor(re, 'lastIndex');
const initial = re.lastIndex;
re.lastIndex = value;
const unchanged = re.lastIndex === value && conversions === 0;
let rejected = false;
try { re.source = payload; } catch (e) { rejected = e instanceof TypeError; }
const inherited = !Object.hasOwn(re, 'source');
Object.defineProperty(re, 'source', {value: payload, writable: true, configurable: true});
const own = re.source === payload;
let redefine = false, deleted = false;
try { Object.defineProperty(re, 'lastIndex', {configurable: true}); } catch (e) { redefine = e instanceof TypeError; }
try { delete re.lastIndex; } catch (e) { deleted = e instanceof TypeError; }
re.item = payload;
const ordinaryDelete = delete re.item && !Object.hasOwn(re, 'item');
const functionWrites = [];
for (const key of ['name', 'length']) {
  function target() {}
  let readonly = false;
  try { target[key] = payload; } catch (e) { readonly = e instanceof TypeError; }
  class FunctionBase { constructor() { return target; } }
  class FunctionDerived extends FunctionBase { [key] = value; }
  new FunctionDerived();
  const ownDescriptor = Object.getOwnPropertyDescriptor(target, key);
  target[key] = payload;
  functionWrites.push(readonly && ownDescriptor.writable && target[key] === payload);
}
console.log(JSON.stringify([initial, descriptor.writable, descriptor.enumerable, descriptor.configurable, unchanged, rejected, inherited, own, redefine, deleted, re.lastIndex === value, ordinaryDelete, conversions, ...functionWrites]));
`);
  fs.writeFileSync(path.join(dir, 'tsconfig.json'), JSON.stringify({compilerOptions: {target: 'ES2022', noCheck: true, noLib: true, outDir: './out', alwaysStrict: true}, files: ['main.ts']}));
  const emitted = spawnSync(found.native.path, ['--project', path.join(dir, 'tsconfig.json')], {encoding: 'utf8', timeout: 120_000});
  assert.equal(emitted.error, undefined);
  assert.equal(emitted.signal, null);
  assert.equal(emitted.status, 2, emitted.stdout + emitted.stderr);
  assert.deepEqual([...new Set((emitted.stdout + emitted.stderr).match(/TS\d+/g))], ['TS2318']);
  const runtime = spawnSync(process.execPath, [path.join(dir, 'out/main.js')], {encoding: 'utf8', timeout: 10_000});
  assert.equal(runtime.error, undefined);
  assert.equal(runtime.signal, null);
  assert.equal(runtime.status, 0, runtime.stderr);
  assert.deepEqual(JSON.parse(runtime.stdout), [0,true,false,false,true,true,true,true,true,true,true,true,0,true,true]);
});

test('ArraySetLength converts authored operands and preserves plain-field controls', { skip: unavailable }, t => {
  const report = runOracle({ fixtures: [path.join(fixtures, 'array-length')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.equal(report.tools.native.version, 'Version 7.0.2');
  assert.equal(report.summary.observedTags, 5);
  assert.equal(report.summary.byOrigin, 5);
  assert.equal(report.summary.byUnknown, 0);
  for (const [from, to] of [
    ['holder.numeric = this.payload;', 'holder.other = this.payload;'],
    ['holder.string = this.payload;', 'holder.other = this.payload;'],
    ['holder.symbol = this.payload;', 'holder.other = this.payload;'],
    ['super.length = value;', 'super.other = value;'],
    ['length = definedOperand;', 'other = definedOperand;'],
    ['plain.length = idleOperand;', 'arr.length = idleOperand;'],
  ]) {
    const missing = variant(t, 'array-length', {'main.ts': replace(from, to)});
    assert.ok(runOracle({fixtures: [missing]}).failures.length > 0, from);
  }
  const dir = scratch(t);
  fs.writeFileSync(path.join(dir, 'main.ts'), `
const payload = {}, unused = {}, arr = [payload];
let count = 0, got, seenThis, hint, idle = 0;
const operand = {payload, [Symbol.toPrimitive](h) { count++; got = this.payload; seenThis = this; hint = h; return 0; }};
const assigned = arr.length = operand;
const plain = {};
plain.length = {valueOf() { idle++; return 0; }};
arr.length = 0;
const values = [count, got === payload, seenThis === operand, hint, assigned === operand, arr.length, arr[0] === undefined, idle];
let valueCalls = 0, stringCalls = 0;
arr.length = {valueOf() { valueCalls++; return {}; }, toString() { stringCalls++; return '0'; }};
values.push(valueCalls, stringCalls);
let definedCalls = 0, rejected = false;
const definedOperand = {valueOf() { definedCalls++; return 0; }};
class Base { constructor() { return arr; } }
class Child extends Base { length = definedOperand; }
try { new Child(); } catch (error) { rejected = error instanceof TypeError; }
values.push(definedCalls, rejected);
let setter = 0;
const home = {put(v) {super.length = v;}};
const blocked = {put: home.put, set length(v) {setter++;}};
try { blocked.put(operand); } catch (error) { values.push(error instanceof TypeError); }
values.push(count, setter);
console.log(JSON.stringify(values));
`);
  fs.writeFileSync(path.join(dir, 'tsconfig.json'), JSON.stringify({compilerOptions: {target: 'ES2021', useDefineForClassFields: true, noCheck: true, noLib: true, outDir: './out', alwaysStrict: true}, files: ['main.ts']}));
  const emitted = spawnSync(found.native.path, ['--project', path.join(dir, 'tsconfig.json')], {encoding: 'utf8', timeout: 120_000});
  assert.equal(emitted.error, undefined);
  assert.equal(emitted.signal, null);
  assert.equal(emitted.status, 2, emitted.stdout + emitted.stderr);
  assert.deepEqual([...new Set((emitted.stdout + emitted.stderr).match(/TS\d+/g))], ['TS2318']);
  const js = fs.readFileSync(path.join(dir, 'out/main.js'), 'utf8');
  assert.match(js, /Object\.defineProperty\(this, "length"/);
  const runtime = spawnSync(process.execPath, [path.join(dir, 'out/main.js')], {encoding: 'utf8', timeout: 10_000});
  assert.equal(runtime.error, undefined);
  assert.equal(runtime.signal, null);
  assert.equal(runtime.status, 0, runtime.stderr);
  assert.deepEqual(JSON.parse(runtime.stdout), [2,true,true,'number',true,0,true,0,2,2,2,true,true,2,0]);
});

test('throws reach the catch values observed by the runtime', { skip: unavailable }, () => {
  const report = runOracle({ fixtures: [path.join(fixtures, 'exceptions')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.status, 'passed');
  assert.equal(report.summary.byOrigin, 24);
  assert.equal(report.summary.staticCases, 24);
});

test('ordinary, nested, method and map calls return their own argument', { skip: unavailable }, () => {
  const report = runOracle({ fixtures: [path.join(fixtures, 'matching')] });
  assert.deepEqual(report.failures, []);
  assert.equal(report.summary.observedTags, 8);
  assert.equal(report.summary.byOrigin, 8);
});
