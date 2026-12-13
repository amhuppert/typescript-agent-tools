import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {test} from 'node:test';
import {compilerHookOracle, memberOracle, typeOracle} from './type-oracle.mjs';
import {lineStarts, position} from './semantic-oracle.mjs';

// Capability F, task N0 (docs/flow-plan.md): the pinned compiler's answers for
// every flow family and effective-option profile, frozen before any production
// change. Every read is its own fresh baseline session of the replayed 7.0.2
// checker (one checker, single-threaded binding), cross-checked against the
// semantic API. A row keeps the selected reference's getFlowTypeOfReferenceEx
// return identity (sameDeclared, sameInitial), the request's maximum flow
// depth, the demand's diagnostic codes, native recovery failures, the
// error-typed dependencies whose flow returns the demand acquired, and the
// count of every error-typed type, symbol or expression the demand acquired
// (including those that reach a narrowing operation without a flow return,
// such as an unresolved predicate type or an assertion callee typed through
// getTypeOfDottedName), and, when it resolved more than one error-typed type
// node, their text in acquisition order (errorTypeNodes). A row whose default
// display is elided also keeps the compiler's noTruncation display
// (untruncatedSummary), and a row listed in UNREDUCED its display without
// getReducedType (unreducedSummary). Read markers are `/*#name*/` before the
// queried token, `/*$name*/` precedes a dependency identifier, and
// `/*@name*/` marks member and construction targets. Goldens are
// expected-<profile>.json beside each project's configuration; actual answers
// are also written to .cc/temp.
const ROOT = fileURLToPath(new URL('../fixtures/types/flow-families/', import.meta.url));
// Inputs that differ from the main project: a library without Record, and a
// declaration that needs JSX typing (the only option it adds is jsx).
const SUBPROJECTS = [{label: 'no-record', directory: path.join(ROOT, 'no-record'), reads: 2, options: []},
  {label: 'jsx', directory: path.join(ROOT, 'jsx'), reads: 5, options: ['jsx']}];
const DEPTH = path.join(ROOT, 'depth');
const PROFILES = ['tsconfig', 'loose', 'exact', 'unchecked', 'nocheck', 'legacy',
  'implicit', 'nullable', 'uninitialized', 'catchany', 'unset'];
// Rows whose answer TypeScript displays through typeToTypeNode's
// getReducedType while the product's summary does not reduce (N3 evidence):
// they also keep the compiler's whole display without that reduction.
const UNREDUCED = new Set(['predicateKeyPropertyUnknownKey']);
const sha256 = text => createHash('sha256').update(text).digest('hex');
const span = ({file, start, end}) => `${file}:${start.line}:${start.column}-${end.line}:${end.column}`;

function sources(directory) {
  const config = JSON.parse(fs.readFileSync(path.join(directory, 'tsconfig.json'), 'utf8'));
  return config.files.filter(file => !file.endsWith('.d.ts')).map(file => {
    const text = fs.readFileSync(path.join(directory, file), 'utf8');
    // Hook reference spans are UTF-8 byte offsets; ASCII keeps them equal to
    // the API's UTF-16 offsets.
    assert.match(text, /^[\x00-\x7f]*$/, `${file} must be ASCII`);
    return {file, text};
  });
}

function markers(files, pattern) {
  const found = [];
  for (const {file, text} of files) for (const match of text.matchAll(pattern)) {
    const offset = match.index + match[0].length;
    found.push({name: match[1], file, text, offset, at: position(lineStarts(text), offset)});
  }
  assert.equal(new Set(found.map(marker => marker.name)).size, found.length, 'marker names are unique');
  return found;
}

const configOf = (directory, profile) => path.join(directory, `${profile}.json`);
const request = marker => ({file: marker.file, ...marker.at});

// Inputs under the project root, relative and hashed, plus the effective
// options without the configuration's absolute path.
function identity(directory, answer) {
  const base = fs.realpathSync(directory) + path.sep;
  const inputs = answer.inputHashes.filter(input => input.file.startsWith(base))
    .map(input => ({file: input.file.slice(base.length).split(path.sep).join('/'), sha256: input.sha256}));
  const {configFilePath, ...compilerOptions} = answer.compilerOptions;
  return {compiler: answer.compiler, sourceCommit: answer.sourceCommit, compilerOptions, inputs};
}

// Dependency markers of one file, each with the end offset of its identifier.
function dependencies(text) {
  return [...text.matchAll(/\/\*\$([A-Za-z0-9]+)\*\/([A-Za-z_$][A-Za-z0-9_$]*)/g)]
    .map(match => ({name: match[1], end: match.index + match[0].length}));
}

async function readRow(config, marker) {
  const at = request(marker);
  const native = await compilerHookOracle(config, {at, singleThreadBinding: true,
    inspectDiagnosticCache: true, inspectExpressionAcquisitions: true});
  const api = await typeOracle(config, {at, properties: false});
  assert.equal(native.compiler, '7.0.2');
  assert.equal(native.history, 'baseline');
  assert.equal(native.checkerCount, 1, marker.name);
  assert.deepEqual([native.kind, native.summary, native.errorType], [api.kind, api.summary, api.errorType], marker.name);
  // The default display elides long unions (`{ ...; }`); the product's summary
  // is the whole display, so an elided row also records the untruncated one.
  const untruncated = native.summary.includes('...')
    ? (await compilerHookOracle(config, {at, singleThreadBinding: true, noTruncation: true})).summary : native.summary;
  const unreduced = UNREDUCED.has(marker.name) ? (await compilerHookOracle(config,
    {at, singleThreadBinding: true, noTruncation: true, noTypeReduction: true})).summary : undefined;
  const starts = lineStarts(marker.text);
  const end = starts[api.location.end.line - 1] + api.location.end.column - 1;
  const returns = Object.entries(native.beforeSummary.observations)
    .filter(([key]) => key.startsWith('referenceFlow:')).map(([, flow]) => flow);
  const flows = returns.filter(flow => flow.referenceEnd === end);
  assert.ok(flows.length <= 1, `${marker.name}: one selected native flow return`);
  const flow = flows[0];
  const acquired = dependencies(marker.text)
    .filter(dependency => returns.some(flow => flow.referenceEnd === dependency.end && flow.errorType)).map(dependency => dependency.name);
  const errorAcquisitions = new Set((native.beforeSummary.displayAcquisitions ?? [])
    .filter(event => event.event === 'exit' && event.errorType)
    .map(event => JSON.stringify([event.operation, event.kind, event.pos, event.end, event.name]))).size;
  // The error-typed type nodes (in the read's file) the demand resolved, in
  // the order the compiler first completed each: the order in which their
  // recoveries enter one failure. Recorded only when there is more than one.
  const typeNodes = [];
  for (const event of native.beforeSummary.displayAcquisitions ?? [])
    if (event.event === 'exit' && event.errorType && event.operation === 'getTypeFromTypeNode'
      && !typeNodes.some(node => node.pos === event.pos && node.end === event.end)) typeNodes.push(event);
  const errorTypeNodes = typeNodes.map(node => marker.text.slice(node.pos, node.end).trim());
  return {native, row: {name: marker.name, file: marker.file, at: marker.at, kind: native.kind,
    summary: native.summary, ...(untruncated === native.summary ? {} : {untruncatedSummary: untruncated}),
    ...(unreduced === undefined ? {} : {unreducedSummary: unreduced}),
    errorType: native.errorType,
    flow: flow ? {sameDeclared: flow.sameDeclared, sameInitial: flow.sameInitial, errorType: flow.errorType} : null,
    flowDepth: native.beforeSummary.counters.flowDepth ?? 0, acquired, errorAcquisitions,
    ...(errorTypeNodes.length > 1 ? {errorTypeNodes} : {}),
    codes: native.beforeSummary.diagnosticCodes, demandFailures: native.beforeSummary.demandFailures}};
}

async function readRows(directory, profile, reads) {
  const rows = [], observations = new Map();
  let header;
  for (const marker of reads) {
    const {native, row} = await readRow(configOf(directory, profile), marker);
    const current = identity(directory, native);
    if (header) assert.deepEqual(current, header, `${marker.name}: one input identity per profile`);
    header = current;
    rows.push(row);
    observations.set(marker.name, native.beforeSummary.observations);
  }
  return {header, rows, observations};
}

// Actual answers are written before any comparison, so a failed run still
// leaves the compiler's output to review.
function record(label, profile, document) {
  fs.mkdirSync('.cc/temp/flow-families', {recursive: true});
  fs.writeFileSync(`.cc/temp/flow-families/${label}-${profile}.json`, JSON.stringify(document, null, 2) + '\n');
}
const golden = (directory, profile) => JSON.parse(fs.readFileSync(path.join(directory, `expected-${profile}.json`), 'utf8'));

const occurs = (groups, marker) => groups.some(group => group.occurrences.some(location =>
  location.file === marker.file && location.start.line === marker.at.line && location.start.column === marker.at.column));

const mainSources = sources(ROOT);
const mainReads = markers(mainSources, /\/\*#([A-Za-z0-9]+)\*\//g);
const targets = markers(mainSources, /\/\*@([A-Za-z0-9]+)\*\//g);
const target = name => targets.find(marker => marker.name === name);
const read = name => mainReads.find(marker => marker.name === name);

for (const profile of PROFILES) {
  test(`flow families: reads and consumers (${profile})`, async () => {
    const config = configOf(ROOT, profile);
    const {header, rows, observations} = await readRows(ROOT, profile, mainReads);
    assert.equal(rows.length, mainReads.length);

    // N8 member consumers: the use sites whose receivers are narrowed by
    // instanceof, a declared predicate and a discriminant.
    const members = [];
    for (const marker of [target('drawCircle')]) {
      const native = await compilerHookOracle(config, {operation: 'member', at: request(marker), singleThreadBinding: true});
      const api = await memberOracle(config, {at: request(marker)});
      assert.equal(native.compiler, '7.0.2');
      assert.equal(native.checkerCount, 1);
      assert.deepEqual(native.rawOrigins, api.rawOrigins);
      assert.deepEqual(native.candidateDemands, api.candidates.map(candidate => candidate.location));
      members.push({name: marker.name, at: marker.at, groups: native.groups, nativeRangeGroups: native.nativeRangeGroups,
        candidates: native.candidateObservations.map(row => ({location: row.location, validRaw: row.validRaw,
          relatedOrigins: row.relatedOrigins, ...(row.blocker ? {blocker: row.blocker} : {})})),
        apiGroups: api.rawReferenceGroups, demandFailures: native.demandFailures, codes: native.diagnosticCodes});
    }

    // N8 construction consumers: literals whose context is a narrowed callee
    // or receiver.
    const constructs = [];
    for (const marker of [target('ConsumerOptions')]) {
      const native = await compilerHookOracle(config, {operation: 'constructs', at: request(marker), singleThreadBinding: true});
      assert.equal(native.compiler, '7.0.2');
      const {literals, ...facts} = native.constructs;
      const compact = (literals ?? []).map(({location, ...row}) => ({at: span(location), ...row}));
      constructs.push({name: marker.name, at: marker.at, ...facts, literals: compact,
        demandFailures: native.demandFailures, codes: native.diagnosticCodes});
    }
    const document = {profile, ...header, reads: rows, members, constructs};
    record('main', profile, document);

    // Floors from the compiler rules and the fixture's construction, checked
    // after recording. Each narrowed drawCircle use is a native occurrence,
    // and each narrowed call's literal is a construction.
    for (const use of ['drawViaInstanceof', 'drawViaPredicate', 'drawViaDiscriminant'])
      assert.ok(occurs(members[0].groups, read(use)), `${profile}: ${use} is a native occurrence`);
    const consumers = mainSources.find(file => file.file === 'cases/consumers.ts').text;
    for (const site of ['{ mode: "callee" }', '{ mode: "receiver" }', '{ mode: "predicate", retries: 1 }']) {
      const start = position(lineStarts(consumers), consumers.indexOf(site));
      const literal = constructs[0].literals.find(row => row.at.startsWith(`cases/consumers.ts:${start.line}:${start.column}-`));
      assert.ok(literal?.constructed?.length, `${profile}: ${site} is a construction site`);
    }
    // The ten-constituent cases reach getKeyPropertyName's key map.
    for (const name of ['predicateKeyProperty', 'predicateKeyPropertyUnknownKey', 'instanceofKeyProperty'])
      assert.ok(Object.entries(observations.get(name)).some(([key, map]) => key.startsWith('unionKey:')
        && map.constituents >= 10 && map.hasMap), `${profile}: ${name} computes a key-property map`);
    // Each listed row's display does depend on the reduction.
    for (const name of UNREDUCED) {
      const row = rows.find(row => row.name === name);
      assert.notEqual(row.unreducedSummary, row.untruncatedSummary ?? row.summary, `${profile}: ${name} reduces`);
    }
    // A recovery read acquires an error type exactly when its demand resolves
    // the unresolved name (TS2304); under strict checking every one does.
    for (const row of rows.filter(row => row.file === 'cases/recovery.ts')) {
      assert.equal(row.errorAcquisitions > 0, row.codes.includes(2304), `${profile}: ${row.name} acquisition and TS2304 agree`);
      if (profile === 'tsconfig') assert.ok(row.errorAcquisitions > 0, `${row.name} acquires an error type`);
    }
    assert.deepEqual(document, golden(ROOT, profile), `main ${profile} golden`);
  });

  for (const {label, directory, reads: count, options} of SUBPROJECTS) {
    test(`flow families: ${label} project (${profile})`, async () => {
      const reads = markers(sources(directory), /\/\*#([A-Za-z0-9]+)\*\//g);
      const {header, rows} = await readRows(directory, profile, reads);
      assert.equal(rows.length, count);
      const document = {profile, ...header, reads: rows};
      record(label, profile, document);
      const without = value => Object.fromEntries(Object.entries(value).filter(([key]) => !options.includes(key)));
      assert.ok(options.every(key => key in header.compilerOptions), `${label} sets ${options}`);
      assert.deepEqual(without(header.compilerOptions), golden(ROOT, profile).compilerOptions, 'otherwise the main project\'s effective options');
      assert.deepEqual(document, golden(directory, profile), `${label} ${profile} golden`);
    });
  }

  test(`flow families: native flow depth on a narrowing chain (${profile})`, async t => {
    const recipe = JSON.parse(fs.readFileSync(path.join(DEPTH, 'cases.json'), 'utf8'));
    assert.equal(fs.readFileSync(path.join(DEPTH, 'globals.d.ts'), 'utf8'), fs.readFileSync(path.join(ROOT, 'globals.d.ts'), 'utf8'),
      'the depth project uses the main library');
    const rows = [];
    let header;
    for (const depthCase of recipe.cases) {
      const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'tsparse-flow-families-depth-'));
      t.after(() => fs.rmSync(directory, {recursive: true, force: true}));
      for (const name of ['tsconfig.json', `${profile}.json`, 'globals.d.ts']) fs.copyFileSync(path.join(DEPTH, name), path.join(directory, name));
      // A case may replace the recipe's prefix and suffix.
      const text = (depthCase.prefix ?? recipe.prefix) + depthCase.line.repeat(depthCase.count)
        + (depthCase.suffix ?? recipe.suffix);
      fs.writeFileSync(path.join(directory, 'cases.ts'), text);
      const [marker] = markers([{file: 'cases.ts', text}], /\/\*#([A-Za-z0-9]+)\*\//g);
      const {native, row} = await readRow(configOf(directory, profile), marker);
      const {inputs, ...current} = identity(directory, native);
      if (header) assert.deepEqual(current, header, `${depthCase.name}: one compiler identity per profile`);
      header = current;
      assert.equal(inputs.find(input => input.file === 'cases.ts').sha256, sha256(text));
      const {name, file, ...facts} = row;
      rows.push({name: depthCase.name, sha256: sha256(text), ...facts});
    }
    const document = {profile, ...header, rows};
    record('depth', profile, document);
    // The recursion bound of getTypeAtFlowNode: one level per guard up to
    // 2000, which yields the error type. A matching flat chain stops at its
    // last assignment; an unrelated one is walked iteratively to the start.
    for (const row of rows.filter(row => row.name.startsWith('depthGuards'))) {
      const count = Number(row.name.slice('depthGuards'.length));
      assert.equal(row.flowDepth, Math.min(count, 2000), row.name);
      assert.equal(row.errorType, count >= 2000, row.name);
      assert.deepEqual(row.demandFailures, count >= 2000 ? ['error_type'] : [], row.name);
    }
    for (const flat of rows.filter(row => row.name.startsWith('depthFlat')))
      assert.ok(flat.flowDepth < 10 && !flat.errorType && flat.demandFailures.length === 0, `${flat.name} stays shallow`);
    // getTypeAtFlowAssignment's expando continuation past a const function
    // declaration is one more recursive invocation after the guards.
    for (const row of rows.filter(row => row.name.startsWith('depthContinuation'))) {
      const levels = Number(row.name.slice('depthContinuation'.length)) + 1;
      assert.equal(row.flowDepth, Math.min(levels, 2000), row.name);
      assert.equal(row.errorType, levels >= 2000, row.name);
    }
    assert.deepEqual(header.compilerOptions, golden(ROOT, profile).compilerOptions, 'same effective options as the main project');
    assert.deepEqual(document, golden(DEPTH, profile), `depth ${profile} golden`);
  });
}
