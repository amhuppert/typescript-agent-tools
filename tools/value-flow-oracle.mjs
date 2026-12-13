// Value-flow dynamic oracle: executes the authored value-flow fixtures and
// checks that every runtime origin observed at a named slot is reported by
// `tsparse --value-flow`, and that each fixture's hand-reviewed projection
// holds (docs/flow-plan.md, V2, V3a, V3b, V3e, V3g, V3h and V3i).
//
//   [TSPARSE=/abs/tsparse] TYPE_SCRIPT_NATIVE=/abs/tsc \
//     node tools/value-flow-oracle.mjs [--report=PATH]
//
// Sources are the configuration's `files`, `.ts` or `.tsx`; runtime files sit
// beside the emit or in one package under `node_modules`, which Node resolves
// by a bare specifier (a JSX runtime).
// Only the finite authored set in FIXTURES runs; there is no project argument,
// and no corpus or user project is ever executed. tsparse defaults to
// target/debug/tsparse; TYPE_SCRIPT_NATIVE is the pinned TypeScript 7.0.2
// native compiler, which the registered harness wrapper supplies. For each
// fixture, in disposable copies:
//   - observations.json names slots and observation points by exact whole-line
//     anchors. Each authored `{tag: "NAME"}` literal is an origin: one source
//     site, whose tag is only its readable label; it must follow a token after
//     which it is an expression. The execution copy inserts `/*@slot NAME*/`
//     before each slot's binding, whole lines
//     `observe("NAME", identifier); // @observe`, around each origin literal
//     `__valueFlowAllocation("FILE:LINE:COLUMN", ` and `)`, and as line 1 the
//     recorder import of just the helpers the file uses (insertions); the
//     wrapper registers the object the literal allocates and returns it. The
//     analysis copy removes exactly the import, those lines and those
//     wrappers: every removed line must match the observation grammar (a bare
//     identifier, since a property read could run a getter), their number must
//     equal what was inserted, every use of the helper must be a wrapper of the
//     one form, the wrappers must be the inserted ones in order, each still
//     around its own origin's literal and canonical span, removing the slot
//     comments must give back the canonical bytes, and inserting the list
//     again must give back the execution copy exactly (analysisCopy). No
//     source may contain the helper's name.
//   - The native compiler emits the execution copy with the fixture's own
//     configuration and type checking. Its diagnostic codes must equal the
//     fixture's `emitDiagnostics` (TS2318 for the missing globals of `noLib`),
//     and every source must be emitted. Node runs the entry module with a
//     recorder that maps each registered object, by identity (a WeakMap), to
//     its origin's site and its ordinal there. An observed object or function
//     is that registration or unregistered; the recorder never reads its
//     properties. Primitives are reported as untagged, by type.
//   - `tsparse --value-flow --direct --json --limit all --sources` answers each slot of the
//     analysis copy, which holds no recorder, wrapper or emitted file. The
//     answer's root must be the slot's binding (or, with `--returns`, the
//     return of its declaration), and the observed origins and untagged kinds
//     must be exactly those the slot declares (by tag). An unregistered object
//     (a copy, or one made by other code, whatever its properties) is an
//     identity failure and is credited to nothing. Every observed origin needs
//     its literal among the results or, only where a partial fixture declares
//     one for that slot, the declared located unknown with exactly its witness
//     steps. An assumption control's slot instead names a coverage
//     assumption the answer states (a built-in object that external code
//     changes, excluded by `unmodified_builtins`), which credits what the
//     answer does not report. Repeated allocations at one site are that one
//     origin. A fixture
//     marked complete needs complete answers. Untagged values need nothing:
//     implicit undefined has no origin, and a computed primitive is not its
//     operands.
//   - Independently, expected.json's projection is compared with the answers
//     to its own requests (compareStatic).
// Observations are lower bounds on the executed paths: they prove neither
// completeness nor precision.
//
// The report (default `.cache/value-flow-oracle.json`) records the tools'
// identities, input/copy/output hashes, each origin's site and run-time
// allocation count, each slot's observations (each origin with the ordinals of
// the distinct objects seen, untagged kinds, unregistered kinds) and what
// satisfied them, each static case and whether a slot observed it with a tag,
// with unregistered objects, only untagged, or not at all, and every failure
// by kind: dependency, instrumentation, emit, execution, query, identity (an
// unregistered object), coverage, runtime, invariant (the assumptions and
// universe every answer shares) or static. Exit 0 when everything passed; 1
// on any failure; 2 when tsparse or the native compiler is absent (status
// `unavailable`, with the reason) or the arguments are invalid. A dependency
// that is present but wrong (pin, permissions, signal, timeout, output) is a
// failure, never an absence.
import crypto from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { isDeepStrictEqual } from 'node:util';
import { spawnSync } from 'node:child_process';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { lineStarts, position, semanticCompilerVersion } from './semantic-oracle.mjs';

export const FIXTURES = ['basics', 'calls', 'partial', 'allocations', 'heap-fields', 'array-elements', 'rest-parameters',
  'spread-arguments', 'tagged-templates', 'receivers', 'accessors', 'function-objects', 'construction', 'classes', 'class-init-native', 'class-init-define', 'class-init-set', 'class-inheritance']
  .map(name => fileURLToPath(new URL(`../fixtures/value-flow/${name}`, import.meta.url)));
const DEFAULT_TSPARSE = fileURLToPath(new URL('../target/debug/tsparse', import.meta.url));
export const TIMEOUTS = { native: 120_000, node: 30_000, tsparse: 120_000 };

class Failure extends Error {
  constructor(kind, message, detail = {}) {
    super(message);
    this.kind = kind;
    this.detail = detail;
  }
}

const sha256 = bytes => crypto.createHash('sha256').update(bytes).digest('hex');
const clip = text => text.trim().slice(0, 400);

// Runs a tool to completion. A spawn error, a timeout and a signal are
// failures of `kind`; the caller judges the exit status and output.
function run(kind, command, args, { timeout, ...options }) {
  const what = `${path.basename(command)} ${args.join(' ')}`;
  const result = spawnSync(command, args, { encoding: 'utf8', maxBuffer: 1 << 28, timeout, killSignal: 'SIGKILL', ...options });
  if (result.error?.code === 'ETIMEDOUT') throw new Failure(kind, `${what} timed out after ${timeout} ms`);
  if (result.error) throw new Failure(kind, `${what} did not run: ${result.error.message}`);
  if (result.signal) throw new Failure(kind, `${what} was killed by signal ${result.signal}`);
  return result;
}

// ---------------------------------------------------------------------------
// Dependencies

// Whether a path exists. Only NotFound and NotADirectory are absence; any
// other error is a failure of `kind`.
function exists(file, kind = 'dependency') {
  try {
    fs.statSync(file);
    return true;
  } catch (error) {
    if (error.code === 'ENOENT' || error.code === 'ENOTDIR') return false;
    throw new Failure(kind, `cannot inspect ${file}: ${error.message}`);
  }
}

// tsparse, the pinned native compiler and this Node, with their identities:
// `available`, `unavailable` with the absent ones' reason, or `failed` with
// a failure for each one that is present but wrong.
export function dependencies(env = process.env, timeouts = TIMEOUTS) {
  const absent = [], failures = [];
  const attempt = check => {
    try { return check(); } catch (error) {
      failures.push({ kind: 'dependency', message: error.message });
    }
  };
  const tsparse = path.resolve(env.TSPARSE ?? DEFAULT_TSPARSE);
  const tool = attempt(() => {
    if (!exists(tsparse)) return void absent.push(`no tsparse at ${tsparse}; build it or set TSPARSE`);
    const result = run('dependency', tsparse, ['--version'], { timeout: timeouts.tsparse, env });
    const version = result.stdout.trim();
    if (result.status !== 0 || !/^tsparse \S+ \(build [^)]+\)$/.test(version))
      throw new Failure('dependency', `${tsparse} is not a tsparse binary: exit ${result.status}: ${clip(result.stdout + result.stderr)}`);
    return { path: tsparse, version, sha256: sha256(fs.readFileSync(tsparse)) };
  });
  const native = attempt(() => {
    if (!env.TYPE_SCRIPT_NATIVE)
      return void absent.push('TYPE_SCRIPT_NATIVE is not set; the harness wrapper supplies the pinned native compiler');
    const binary = path.resolve(env.TYPE_SCRIPT_NATIVE);
    if (!exists(binary)) return void absent.push(`no native compiler at ${binary}`);
    return { path: binary, version: semanticCompilerVersion(binary), sha256: sha256(fs.readFileSync(binary)) };
  });
  if (failures.length) return { status: 'failed', failures };
  if (absent.length) return { status: 'unavailable', reason: absent.join('; ') };
  return { status: 'available', tsparse: tool, native, node: { path: process.execPath, version: process.version } };
}

// ---------------------------------------------------------------------------
// Authored fixtures and their copies

// The recorder's registration helper. No authored source may contain its
// name, so a wrapper can neither be shadowed nor confused with source text.
const ALLOCATION = '__valueFlowAllocation';
const MARKER = '// @observe';
const OBSERVATION = /^observe\("([A-Za-z_$][\w$.]*)", ([A-Za-z_$][\w$]*)\); \/\/ @observe$/;
// The one wrapper form, `__valueFlowAllocation("SITE", {tag: "NAME"})`.
const WRAPPER = new RegExp(`${ALLOCATION}\\("([^"\\\\]*)", (\\{tag: "[^"\\\\]*"\\})\\)`, 'g');
const SLOT_COMMENT = /\/\*@slot ([^*]*)\*\//g;
const SLOT_NAME = /^[A-Za-z_$][\w$.]*$/;
const IDENTIFIER = /^[A-Za-z_$][\w$]*$/;
// Primitive kinds. An object or function is identified by its registered
// allocation, or it is unregistered; it is never an untagged value.
const UNTAGGED = ['undefined', 'null', 'boolean', 'number', 'string', 'bigint', 'symbol'];
// Tagged origins are written `{tag: "NAME"}`; any other `tag:` is refused.
const TAG_PROPERTY = /(?<![\w$])tag\s*:/g;
const TAGGED_ORIGIN = /\{tag: "([^"\\]*)"\}/g;
// The token an origin literal must follow, where it can only be an object
// literal expression. After `=>` or at a statement start the same text is a
// block, and inside a comment or string it is not code; wrapping it there
// would change the executed program alone.
const EXPRESSION_BEFORE = /(?:[=(,[:?]|(?<![\w$])return)$/;
const decoder = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });

const refuse = message => { throw new Failure('instrumentation', message); };
// Refuses keys of an authored object that nothing reads, so a misspelled one
// cannot drop a requirement.
const known = (object, keys, what) => {
  const extra = Object.keys(object ?? {}).filter(key => !keys.includes(key));
  if (typeof object !== 'object' || object === null || extra.length) refuse(`${what}: unrecognized or missing fields [${extra}]`);
};
const occurrences = (text, part) => {
  let count = 0;
  for (let at = text.indexOf(part); at !== -1; at = text.indexOf(part, at + 1)) count++;
  return count;
};

// Each line of `text`: its start, the end of its content, and the start of
// the next line, with the line breaks of lineStarts.
function lines(text) {
  const starts = lineStarts(text);
  return starts.map((start, index) => {
    const next = index + 1 < starts.length ? starts[index + 1] : text.length;
    const end = index + 1 < starts.length ? next - (text.startsWith('\r\n', next - 2) ? 2 : 1) : next;
    return { start, end, next, content: text.slice(start, end) };
  });
}

function readText(directory, file) {
  let bytes;
  try { bytes = fs.readFileSync(path.join(directory, file)); } catch (error) { refuse(`${file}: ${error.message}`); }
  try { return decoder.decode(bytes); } catch { refuse(`${file} is not UTF-8`); }
}
function readJson(directory, file) {
  const text = readText(directory, file);
  try { return JSON.parse(text); } catch (error) { refuse(`${file}: ${error.message}`); }
}

// The fixture's authored inputs, checked: its sources (the configuration's
// `files`), slots with their anchors, origin tags, and expected projection.
function readFixture(directory) {
  const config = readJson(directory, 'tsconfig.json');
  const meta = readJson(directory, 'observations.json');
  const expected = readJson(directory, 'expected.json');
  if (!Array.isArray(config.files) || !config.files.length || config.include || config.extends)
    refuse('tsconfig.json must list its sources in `files` alone');
  const sources = new Map();
  for (const file of config.files) {
    if (typeof file !== 'string' || !/^[\w.-]+\.tsx?$/.test(file)) refuse(`tsconfig.json: unsupported source name ${JSON.stringify(file)}`);
    sources.set(file, readText(directory, file));
  }
  const program = file => sources.has(file) && !file.endsWith('.d.ts');
  known(meta, ['basis', 'entry', 'complete', 'emitDiagnostics', 'runtime', 'data', 'slots'], 'observations.json');
  if (typeof meta.complete !== 'boolean') refuse('observations.json: `complete` must be true or false');
  if (!program(meta.entry)) refuse(`observations.json: entry ${JSON.stringify(meta.entry)} is not a source`);
  if (!Array.isArray(meta.emitDiagnostics) || !meta.emitDiagnostics.every(code => /^TS\d+$/.test(code)))
    refuse('observations.json: `emitDiagnostics` must list TypeScript diagnostic codes');
  // Runtime files sit beside the emit, or in one package under node_modules
  // (a JSX runtime Node resolves by its bare specifier).
  if (!Array.isArray(meta.runtime) || !meta.runtime.every(file => (/^[\w.-]+\.js$/.test(file)
    || /^node_modules\/[\w.-]+\/[\w.-]+\.(?:js|json)$/.test(file)) && !sources.has(file)))
    refuse('observations.json: `runtime` must list JavaScript files outside the sources');
  const runtime = new Map(meta.runtime.map(file => [file, readText(directory, file)]));
  // JSON modules the sources import (resolveJsonModule): copied unchanged
  // beside the sources of both copies, and emitted with them.
  const data = meta.data ?? [];
  if (!Array.isArray(data) || !data.every(file => /^[\w.-]+\.json$/.test(file) && !sources.has(file)
    && !runtime.has(file) && file !== 'tsconfig.json' && file !== 'observations.json' && file !== 'expected.json'))
    refuse('observations.json: `data` must list JSON modules outside the sources');
  const json = new Map(data.map(file => [file, readText(directory, file)]));
  if (!Array.isArray(meta.slots) || !meta.slots.length) refuse('observations.json: no slots');

  // Origins: each authored `{tag: "NAME"}` literal is the one allocation site
  // labelled NAME, identified at run time by its canonical position (`site`).
  const origins = new Map();
  for (const [file, text] of sources) {
    if (text.includes(ALLOCATION)) refuse(`${file}: the source uses the recorder's reserved name ${ALLOCATION}`);
    const tagged = [...text.matchAll(TAGGED_ORIGIN)];
    if (tagged.length !== [...text.matchAll(TAG_PROPERTY)].length)
      refuse(`${file}: a tag property outside the authored form {tag: "NAME"}`);
    if (tagged.length && !program(file)) refuse(`${file}: a declaration file allocates nothing, so it cannot hold a tagged origin`);
    const starts = lineStarts(text);
    for (const match of tagged) {
      const tag = match[1];
      const count = [...sources.values()].reduce((sum, other) => sum + occurrences(other, match[0]), 0);
      if (count !== 1) refuse(`origin tag "${tag}" appears ${count} times`);
      const { line, column } = position(starts, match.index), site = `${file}:${line}:${column}`;
      if (!EXPRESSION_BEFORE.test(text.slice(0, match.index).trimEnd()))
        refuse(`${site}: ${match[0]} must follow =, (, a comma, [, :, ? or return, where it is an object literal expression`);
      origins.set(tag, { tag, site, file, start: match.index, end: match.index + match[0].length });
    }
  }

  // The one whole line of `file` equal to `content`.
  const anchor = (file, content) => {
    const found = lines(sources.get(file)).filter(line => line.content === content);
    if (found.length !== 1) refuse(`${file}: anchor line ${JSON.stringify(content)} appears ${found.length} times`);
    return found[0];
  };
  // The span of the one occurrence of `snippet` in `file`.
  const site = ([file, snippet], what) => {
    if (!sources.has(file) || typeof snippet !== 'string' || !snippet) refuse(`${what}: no snippet of a source`);
    const count = occurrences(sources.get(file), snippet);
    if (count !== 1) refuse(`${file}: ${what} ${JSON.stringify(snippet)} appears ${count} times`);
    const start = sources.get(file).indexOf(snippet);
    return { file, start, end: start + snippet.length };
  };

  const names = new Set(), bindings = new Set();
  const slots = meta.slots.map(slot => {
    known(slot, ['name', 'file', 'line', 'binding', 'returns', 'observe', 'tags', 'untagged', 'unknown', 'assumption'], 'observations.json slot');
    const { name, file, binding } = slot;
    if (typeof name !== 'string' || !SLOT_NAME.test(name) || names.has(name)) refuse(`slot ${JSON.stringify(name)}: missing or repeated name`);
    names.add(name);
    if (!program(file)) refuse(`slot ${name}: ${JSON.stringify(file)} is not a source`);
    if (typeof binding !== 'string' || !IDENTIFIER.test(binding)) refuse(`slot ${name}: binding must be an identifier`);
    const line = anchor(file, slot.line);
    const words = [...line.content.matchAll(new RegExp(`(?<![\\w$])${binding.replaceAll('$', '\\$')}(?![\\w$])`, 'g'))];
    if (words.length !== 1) refuse(`slot ${name}: ${binding} appears ${words.length} times on its line`);
    const offset = line.start + words[0].index;
    if (bindings.has(`${file}:${offset}`)) refuse(`slot ${name}: another slot selects the same binding`);
    bindings.add(`${file}:${offset}`);
    if (!Array.isArray(slot.observe) || !slot.observe.length) refuse(`slot ${name}: no observation point`);
    const points = slot.observe.map(point => {
      known(point, ['after', 'before', 'value'], `slot ${name} observation point`);
      if (('after' in point) === ('before' in point) || typeof point.value !== 'string')
        refuse(`slot ${name}: each observation point needs a value and one of after or before`);
      const at = anchor(file, point.after ?? point.before);
      if ('after' in point && at.next === at.end) refuse(`slot ${name}: ${file} has no line after ${JSON.stringify(point.after)}`);
      return { offset: 'after' in point ? at.next : at.start, value: point.value };
    });
    const tags = slot.tags ?? [], untagged = slot.untagged ?? [];
    if (!Array.isArray(tags) || !Array.isArray(untagged) || !tags.length && !untagged.length)
      refuse(`slot ${name}: declares no required observation`);
    for (const tag of tags) if (!origins.has(tag)) refuse(`slot ${name}: no authored origin carries tag "${tag}"`);
    for (const kind of untagged) if (!UNTAGGED.includes(kind)) refuse(`slot ${name}: unknown untagged kind ${JSON.stringify(kind)}`);
    let unknown;
    if (slot.unknown) {
      if (meta.complete) refuse(`slot ${name}: a fixture marked complete cannot declare an unknown`);
      unknown = declaredUnknown(slot.unknown, site, `slot ${name}`);
    }
    // An assumption control: what the slot observes happens only where a
    // stated coverage assumption fails (a changed built-in object), so the
    // observation is credited to that assumption, not to the answer.
    if ('assumption' in slot && !ASSUMPTIONS.includes(slot.assumption))
      refuse(`slot ${name}: unknown assumption ${JSON.stringify(slot.assumption)}`);
    return { name, file, offset, span: { file, start: offset, end: offset + binding.length }, returns: slot.returns === true, points, tags, untagged, unknown, assumption: slot.assumption };
  });
  if (!slots.some(slot => slot.tags.length)) refuse('observations.json: no slot requires a tagged observation');
  return { name: path.basename(directory), directory, config, sources, runtime, json, meta, expected, origins, slots, site };
}

// A declared located unknown: its reason, its site and its witness steps,
// each anchored at the one occurrence of a snippet.
function declaredUnknown(unknown, site, what) {
  known(unknown, ['reason', 'site', 'path'], `${what} unknown`);
  if (typeof unknown.reason !== 'string' || !Array.isArray(unknown.site) || !Array.isArray(unknown.path))
    refuse(`${what}: an unknown needs a reason, a site and a path`);
  return {
    reason: unknown.reason,
    site: site(unknown.site, `${what} unknown site`),
    path: unknown.path.map(([step, ...anchor]) => {
      if (typeof step !== 'string') refuse(`${what}: a witness step needs a name`);
      return { step, span: site(anchor, `${what} ${step} step`) };
    }),
  };
}

// The authored insertions in `file`, the one list instrument applies and
// analysisCopy must undo exactly: slot comments, observation lines, a wrapper
// `__valueFlowAllocation("SITE", {tag: "NAME"})` around each origin literal,
// and, as line 1, the recorder import of just the helpers those use. Each has
// its canonical offset; at one offset a wrapper closes first and opens last.
function insertions(fixture, file) {
  const slots = fixture.slots.filter(slot => slot.file === file);
  const origins = [...fixture.origins.values()].filter(origin => origin.file === file);
  const inserts = [];
  for (const slot of slots) {
    inserts.push({ offset: slot.offset, rank: 2, text: `/*@slot ${slot.name}*/` });
    for (const point of slot.points) inserts.push({ offset: point.offset, rank: 1, text: `observe("${slot.name}", ${point.value}); ${MARKER}\n` });
  }
  for (const origin of origins) {
    inserts.push({ offset: origin.start, rank: 3, text: `${ALLOCATION}("${origin.site}", ` });
    inserts.push({ offset: origin.end, rank: -1, text: ')' });
  }
  const helpers = [...(slots.length ? ['observe'] : []), ...(origins.length ? [ALLOCATION] : [])];
  const imported = helpers.length ? `import {${helpers.join(', ')}} from "./value-flow-recorder.js";` : undefined;
  if (imported) {
    const text = fixture.sources.get(file);
    if (text.startsWith('\uFEFF') || text.startsWith('#!')) refuse(`${file}: the recorder import would displace its byte order mark or #! line`);
    inserts.push({ offset: 0, rank: 0, text: `${imported}\n` });
  }
  inserts.forEach((insert, order) => { insert.order = order; });
  inserts.sort((a, b) => a.offset - b.offset || a.rank - b.rank || a.order - b.order);
  return {
    slots: slots.map(slot => slot.name),
    observations: slots.reduce((sum, slot) => sum + slot.points.length, 0),
    origins, imported, inserts,
  };
}

// `text` with `inserts` applied at their offsets.
function apply(text, inserts) {
  let at = 0, copy = '';
  for (const insert of inserts) {
    copy += text.slice(at, insert.offset) + insert.text;
    at = insert.offset;
  }
  return copy + text.slice(at);
}

// The execution copy of each source. The wrapper evaluates the literal once,
// where it stood, and returns it after registering it.
function instrument(fixture) {
  return new Map([...fixture.sources].map(([file, text]) => [file, apply(text, insertions(fixture, file).inserts)]));
}

// The analysis copy of one executed source: the executed text without the
// recorder import, the observation lines and the allocation wrappers. It is
// refused unless every removed line has the observation grammar and exactly
// the inserted lines are removed; every occurrence of the helper is a wrapper
// of the one form, the wrappers are exactly the inserted ones in source order,
// and each still wraps its own origin's literal at its canonical span;
// removing the slot comments then recovers `canonical`; and applying the
// inserted list to `canonical` again gives back `executed` exactly, so every
// removed line, comment and wrapper was the inserted one at its own place.
// Returns the analysis text, its slot comments, and each slot's offset there.
function analysisCopy(file, executed, canonical, inserted) {
  let kept = '', imports = 0, observations = 0;
  for (const [index, line] of lines(executed).entries()) {
    if (line.content === inserted.imported) imports++;
    else if (line.content.endsWith(MARKER)) {
      if (!OBSERVATION.test(line.content)) refuse(`${file}: removed line ${index + 1} is not a bare-identifier observation: ${line.content}`);
      observations++;
    } else {
      kept += executed.slice(line.start, line.next);
      continue;
    }
    if (line.next === line.end) refuse(`${file}: removed line ${index + 1} has no line break`);
  }
  const imported = inserted.imported ? 1 : 0;
  if (imports + observations !== inserted.observations + imported || imports !== imported)
    refuse(`${file}: the analysis copy removes ${imports + observations} lines; the instrumentation inserted ${inserted.observations + imported}`);

  let text = '', at = 0;
  const wrapped = [];
  for (const match of kept.matchAll(WRAPPER)) {
    text += kept.slice(at, match.index);
    wrapped.push({ site: match[1], literal: match[2], start: text.length });
    text += match[2];
    at = match.index + match[0].length;
  }
  text += kept.slice(at);
  const helpers = occurrences(kept, ALLOCATION);
  if (helpers !== wrapped.length)
    refuse(`${file}: ${helpers - wrapped.length} of ${helpers} uses of ${ALLOCATION} are not a wrapper ${ALLOCATION}("SITE", {tag: "NAME"})`);
  const sites = wrapped.map(wrapper => wrapper.site), declared = inserted.origins.map(origin => origin.site);
  if (!isDeepStrictEqual(sites, declared))
    refuse(`${file}: the analysis copy removes allocation wrappers [${sites}]; the instrumentation inserted [${declared}]`);

  const comments = [], slots = new Map();
  let canonicalText = '';
  at = 0;
  for (const match of text.matchAll(SLOT_COMMENT)) {
    canonicalText += text.slice(at, match.index);
    at = match.index + match[0].length;
    comments.push({ start: match.index, end: at, canonical: canonicalText.length });
    if (slots.has(match[1])) refuse(`${file}: slot comment ${match[0]} appears twice`);
    slots.set(match[1], at);
  }
  canonicalText += text.slice(at);
  const names = [...slots.keys()];
  if (!isDeepStrictEqual(names.sort(), [...inserted.slots].sort()))
    refuse(`${file}: the analysis copy holds slot comments [${names}]; the instrumentation inserted [${[...inserted.slots].sort()}]`);
  wrapped.forEach((wrapper, index) => {
    const origin = inserted.origins[index], start = toCanonical({ comments }, wrapper.start);
    if (start !== origin.start || wrapper.literal !== canonical.slice(origin.start, origin.end))
      refuse(`${file}: the allocation wrapper of ${origin.site} holds ${wrapper.literal} at canonical offset ${start}, not its origin ${canonical.slice(origin.start, origin.end)} at ${origin.start}`);
  });
  const differ = (a, b) => {
    let at = 0;
    while (a[at] === b[at]) at++;
    return at;
  };
  if (canonicalText !== canonical)
    refuse(`${file}: removing the slot comments does not recover the canonical source (first difference at offset ${differ(canonicalText, canonical)})`);
  const reinserted = apply(canonical, inserted.inserts);
  if (reinserted !== executed)
    refuse(`${file}: the execution copy is not the canonical source with exactly the inserted lines, comments and wrappers in place (first difference at offset ${differ(executed, reinserted)})`);
  return { text, comments, slots };
}

// Offsets between a source's analysis copy and its canonical text: an
// analysis offset inside a slot comment has no canonical offset.
function toCanonical(copy, offset) {
  let shift = 0;
  for (const comment of copy.comments) {
    if (offset <= comment.start) break;
    if (offset < comment.end) return undefined;
    shift += comment.end - comment.start;
  }
  return offset - shift;
}
function toAnalysis(copy, offset) {
  let shift = 0;
  for (const comment of copy.comments) if (comment.canonical <= offset) shift += comment.end - comment.start;
  return offset + shift;
}

// ---------------------------------------------------------------------------
// Emit and execution

const RECORDER = `// Written by tools/value-flow-oracle.mjs. Registers each object an authored
// literal allocates with its site and its ordinal there, by object identity.
// An observation reports an object's registration (or that it has none) and a
// primitive's type; it never reads a property, so it invokes no getter.
const allocations = new WeakMap(), counts = {}, records = [];
export function ${ALLOCATION}(site, value) {
  counts[site] = (counts[site] ?? 0) + 1;
  allocations.set(value, { site, allocation: counts[site] });
  return value;
}
export function observe(slot, value) {
  let seen;
  if ((typeof value === 'object' && value !== null) || typeof value === 'function')
    seen = allocations.get(value) ?? { unregistered: typeof value };
  else seen = { untagged: value === null ? 'null' : typeof value };
  records.push([slot, seen]);
}
export function observations() { return { counts, records }; }
`;
const RECORDER_TYPES = `export declare function observe(slot: string, value: unknown): void;
export declare function ${ALLOCATION}<T>(site: string, value: T): T;
`;
// The emitted modules keep the fixtures' extensionless relative specifiers,
// which their bundler resolution maps to sources; Node needs the .js file.
// A JSON module's specifier names its file.
const entry = module => `import { registerHooks } from 'node:module';
registerHooks({
  resolve(specifier, context, next) {
    return next(/^\\.\\.?\\//.test(specifier) && !/\\.(?:[cm]?js|json)$/.test(specifier) ? \`\${specifier}.js\` : specifier, context);
  },
});
const { observations } = await import('./value-flow-recorder.js');
await import(${JSON.stringify(`./${module}`)});
process.stdout.write(JSON.stringify(observations()));
`;
const emitted = file => file.replace(/\.tsx?$/, '.js');

// Emits the execution copy with the fixture's configuration and runs its
// entry under Node. Returns the emit record, each origin's allocation count,
// and the observations, with each registered site given its origin's tag.
function execute(tools, timeouts, env, fixture, texts, work) {
  const source = path.join(work, 'execution'), out = path.join(work, 'emitted');
  fs.mkdirSync(source);
  fs.writeFileSync(path.join(source, 'tsconfig.json'), fs.readFileSync(path.join(fixture.directory, 'tsconfig.json')));
  fs.writeFileSync(path.join(source, 'value-flow-recorder.d.ts'), RECORDER_TYPES);
  for (const [file, text] of texts) fs.writeFileSync(path.join(source, file), text);
  for (const [file, text] of fixture.json) fs.writeFileSync(path.join(source, file), text);

  const args = ['-p', path.join(source, 'tsconfig.json'), '--outDir', out, '--pretty', 'false'];
  const result = run('emit', tools.native.path, args, { timeout: timeouts.native, env });
  const output = result.stdout.split('\n').filter(Boolean);
  const diagnostics = [...new Set(output.map(line => /\berror (TS\d+): /.exec(line)?.[1]))].sort();
  const declared = [...new Set(fixture.meta.emitDiagnostics)].sort();
  if (result.status !== (declared.length ? 2 : 0) || result.stderr || !isDeepStrictEqual(diagnostics, declared))
    throw new Failure('emit', `tsc exit ${result.status} with diagnostics [${diagnostics}] where the fixture declares [${declared}]: ${clip(result.stdout + result.stderr)}`);
  const outputs = {};
  for (const file of fixture.sources.keys()) {
    if (file.endsWith('.d.ts')) continue;
    const js = path.join(out, emitted(file));
    if (!exists(js, 'emit')) throw new Failure('emit', `tsc emitted no ${emitted(file)}`);
    outputs[emitted(file)] = sha256(fs.readFileSync(js));
  }
  for (const file of fixture.json.keys()) {
    const js = path.join(out, file);
    if (!exists(js, 'emit')) throw new Failure('emit', `tsc emitted no ${file}`);
    outputs[file] = sha256(fs.readFileSync(js));
  }
  const support = { 'value-flow-recorder.js': RECORDER, 'value-flow-entry.mjs': entry(emitted(fixture.meta.entry)), 'package.json': '{"type":"module"}\n' };
  for (const [file, text] of fixture.runtime) support[file] = text;
  for (const [file, content] of Object.entries(support)) {
    if (exists(path.join(out, file), 'emit')) throw new Failure('emit', `${file} would replace an emitted file`);
    fs.mkdirSync(path.dirname(path.join(out, file)), { recursive: true });
    fs.writeFileSync(path.join(out, file), content);
  }

  const node = run('execution', tools.node.path, [path.join(out, 'value-flow-entry.mjs')], { cwd: out, timeout: timeouts.node, env: {} });
  if (node.status !== 0 || node.stderr) throw new Failure('execution', `node exit ${node.status}: ${clip(node.stderr || node.stdout)}`);
  let document;
  try { document = JSON.parse(node.stdout); } catch { document = undefined; }
  const sites = new Map([...fixture.origins.values()].map(origin => [origin.site, origin]));
  const { counts, records } = document ?? {};
  const registered = seen => sites.has(seen?.site) && Number.isInteger(seen.allocation) && seen.allocation >= 1 && seen.allocation <= counts[seen.site];
  const valid = typeof counts === 'object' && counts !== null && Object.entries(counts).every(([site, count]) => sites.has(site) && Number.isInteger(count))
    && Array.isArray(records) && records.every(([slot, seen, ...rest]) => typeof slot === 'string' && !rest.length
      && (registered(seen) || UNTAGGED.includes(seen?.untagged) || ['object', 'function'].includes(seen?.unregistered)));
  if (!valid) throw new Failure('execution', `the recorder printed no observation document: ${clip(node.stdout)}`);
  return {
    emit: { command: ['tsc', ...args.map(arg => arg.startsWith(work) ? path.relative(work, arg) : arg)], status: result.status, diagnostics, outputs },
    allocations: [...sites.values()].map(origin => ({ tag: origin.tag, site: origin.site, allocations: counts[origin.site] ?? 0 })),
    records: records.map(([slot, seen]) => [slot, 'site' in seen ? { tag: sites.get(seen.site).tag, allocation: seen.allocation } : seen]),
  };
}

// ---------------------------------------------------------------------------
// Queries and exact identity

// The analysis copy as the CLI sees it, with conversions between answer
// locations and canonical spans.
function analysisProject(fixture, copies, directory) {
  const files = new Map([...copies].map(([file, copy]) => [file, {
    ...copy, canonical: fixture.sources.get(file), starts: lineStarts(copy.text), canonicalStarts: lineStarts(fixture.sources.get(file)),
  }]));
  // A JSON module's value is located in its file, which both copies hold
  // unchanged.
  for (const [file, text] of fixture.json)
    files.set(file, { text, comments: [], slots: [], canonical: text, starts: lineStarts(text), canonicalStarts: lineStarts(text) });
  const offset = (starts, text, { line, column }) => {
    if (!Number.isInteger(line) || !Number.isInteger(column) || line < 1 || line > starts.length || column < 1) return undefined;
    const value = starts[line - 1] + column - 1;
    return value <= (starts[line] ?? text.length) ? value : undefined;
  };
  return {
    directory,
    config: path.join(directory, 'tsconfig.json'),
    // A canonical span for an answer's location, or undefined.
    span(location) {
      const file = files.get(location?.file);
      if (!file || !location.start || !location.end) return undefined;
      const [start, end] = [location.start, location.end].map(at => {
        const analysis = offset(file.starts, file.text, at);
        return analysis === undefined ? undefined : toCanonical(file, analysis);
      });
      return start === undefined || end === undefined || end < start ? undefined : { file: location.file, start, end };
    },
    // `--at` arguments for a canonical offset, or for a slot's binding.
    at(file, canonicalOffset, analysisOffset = toAnalysis(files.get(file), canonicalOffset)) {
      const { line, column } = position(files.get(file).starts, analysisOffset);
      return ['--at', `${line}:${column}`, path.join(directory, file)];
    },
    slot(slot) {
      return this.at(slot.file, undefined, files.get(slot.file).slots.get(slot.name));
    },
    canonicalOffset(file, at) {
      const copy = files.get(file);
      return copy && offset(copy.canonicalStarts, copy.canonical, at);
    },
    text: span => files.get(span.file).canonical.slice(span.start, span.end),
    // FILE:LINE:COLUMN and the span's text, or its first line and an ellipsis.
    describe(span) {
      const { line, column } = position(files.get(span.file).canonicalStarts, span.start);
      const [first, ...rest] = lines(this.text(span));
      return `${span.file}:${line}:${column} ${JSON.stringify(rest.length ? `${first.content}…` : first.content)}`;
    },
  };
}

const sameSpan = (a, b) => a.file === b.file && a.start === b.start && a.end === b.end;
// Whether an answer's unknown is the declared one: the same reason, at the
// declared site, with exactly the declared witness steps in order.
const sameUnknown = (unknown, declared) => unknown.reason === declared.reason && sameSpan(unknown.span, declared.site)
  && unknown.path.length === declared.path.length
  && unknown.path.every((step, index) => step.step === declared.path[index].step && sameSpan(step.span, declared.path[index].span));
const showOrigins = origins => origins.map(([file, kind, snippet]) => `${file} ${kind} ${snippet}`).join('; ') || 'none';

// One value-flow answer from the built CLI on the analysis copy, its
// locations converted to canonical spans. A tool or answer failure, an
// unselected answer and an exit status that contradicts the outcome are
// failures of the query.
function ask(tools, timeouts, env, project, args) {
  const what = `tsparse --value-flow ${args.map(arg => arg.startsWith(project.directory) ? path.relative(project.directory, arg) : arg).join(' ')}`;
  // `--limit all`: the comparison needs the whole answer, past the display caps.
  const result = run('query', tools.tsparse.path, ['--value-flow', '--direct', '--json', '--limit', 'all', '--project', project.config, ...args],
    { timeout: timeouts.tsparse, env, cwd: project.directory });
  const fail = problem => { throw new Failure('query', `${what}: exit ${result.status}: ${problem}`); };
  let answer;
  try { answer = JSON.parse(result.stdout); } catch { fail(`not a JSON document: ${clip(result.stdout || result.stderr)}`); }
  if (answer?.error) fail(`${answer.error.kind}: ${answer.error.message}`);
  if (answer?.outcome !== 'complete' && answer?.outcome !== 'partial') fail(`no selected answer (${answer?.outcome})`);
  if (result.status !== (answer.outcome === 'complete' ? 0 : 1)) fail(`the exit status contradicts a ${answer.outcome} answer`);
  // Gives `item` (a result, unknown, root or step) its canonical span.
  const locate = (item, what, field) => {
    if (typeof item?.[field] !== 'string') fail(`malformed answer: ${what} has no ${field}`);
    item.span = project.span(item.location);
    if (!item.span) fail(`malformed answer: ${what} has no location in the analysis copy`);
  };
  const witness = (item, what) => {
    if (!Array.isArray(item.path)) fail(`malformed answer: ${what} has no path`);
    for (const step of item.path) locate(step, `a step of ${what}`, 'step');
  };
  const { root, results, coverage } = answer;
  if (answer.display !== undefined) fail('a display cap cut the answer');
  if (answer.operation !== 'value-flow' || !Array.isArray(results) || !Array.isArray(coverage?.unknowns)
    || !Number.isInteger(coverage.universe?.files) || !Array.isArray(coverage.assumptions) || coverage.status !== answer.outcome
    || (answer.outcome === 'complete') !== !coverage.unknowns.length)
    fail('malformed answer: its operation, results or coverage');
  locate(root, 'the root', 'kind');
  for (const item of results) {
    locate(item, 'a result', 'kind');
    witness(item, 'a result');
  }
  for (const item of coverage.unknowns) {
    locate(item, 'an unknown', 'reason');
    witness(item, 'an unknown');
  }
  return answer;
}

// Checks every answer shares, whichever comparison asked: the fixture's
// assumptions, and a universe of exactly its sources, so no recorder or
// emitted file was examined.
function invariants(fixture, answer, label, failures) {
  const fail = message => failures.push({ kind: 'invariant', fixture: fixture.name, case: label, message });
  if (!isDeepStrictEqual(answer.coverage.assumptions, fixture.expected.assumptions))
    fail(`assumptions ${JSON.stringify(answer.coverage.assumptions)} where the projection states ${JSON.stringify(fixture.expected.assumptions)}`);
  if (answer.coverage.universe.files !== fixture.sources.size + fixture.json.size)
    fail(`a universe of ${answer.coverage.universe.files} files; the fixture has ${fixture.sources.size} sources and ${fixture.json.size} JSON modules`);
}

// What may precede a function declaration's name inside its own span.
const FUNCTION_HEADER = /^(?:export\s+(?:default\s+)?)?(?:async\s+)?function\s*(?:\*\s*)?$/;

// The runtime lower bound: each slot's observed origins against the answer
// to its own `--sources` request. An observed object is identified only by
// its registered allocation; one that no authored literal allocated is an
// `identity` failure and is credited to nothing.
function compareRuntime(fixture, project, records, ask, failures) {
  // Per slot: each observed origin's tag with the ordinals of its distinct
  // objects, and the untagged and unregistered kinds, in order of observation.
  const nothing = () => ({ tags: new Map(), untagged: [], unregistered: [] });
  const recorded = new Map();
  for (const [slot, seen] of records) {
    if (!recorded.has(slot)) recorded.set(slot, nothing());
    const into = recorded.get(slot);
    if ('tag' in seen) into.tags.set(seen.tag, (into.tags.get(seen.tag) ?? new Set()).add(seen.allocation));
    else {
      const [list, value] = 'untagged' in seen ? [into.untagged, seen.untagged] : [into.unregistered, seen.unregistered];
      if (!list.includes(value)) list.push(value);
    }
  }
  const fail = (failure) => failures.push({ kind: 'runtime', fixture: fixture.name, ...failure });
  for (const name of recorded.keys()) if (!fixture.slots.some(slot => slot.name === name))
    failures.push({ kind: 'coverage', fixture: fixture.name, slot: name, message: `observed slot ${name} is not declared` });
  return fixture.slots.map(slot => {
    const seen = recorded.get(slot.name) ?? nothing(), tags = [...seen.tags.keys()];
    if (seen.unregistered.length)
      failures.push({ kind: 'identity', fixture: fixture.name, slot: slot.name,
        message: `${slot.name}: observed ${seen.unregistered.map(kind => kind === 'object' ? 'an object' : 'a function').join(' and ')} that no authored {tag: "NAME"} literal allocated (a copy, or a value made by other code), so its origin cannot be identified` });
    if (!isDeepStrictEqual([...tags].sort(), [...slot.tags].sort()) || !isDeepStrictEqual([...seen.untagged].sort(), [...slot.untagged].sort()))
      failures.push({ kind: 'coverage', fixture: fixture.name, slot: slot.name,
        message: `observed tags [${tags}] and untagged [${seen.untagged}] where the slot requires tags [${slot.tags}] and untagged [${slot.untagged}]` });
    const answer = ask([...project.slot(slot), ...(slot.returns ? ['--returns'] : []), '--sources']);
    invariants(fixture, answer, `slot ${slot.name}`, failures);
    // The answer must be about this slot: its binding, or for `--returns` the
    // return of the declaration that holds the binding as its name. That
    // root spans the declaration, so only its header precedes the name; the
    // return of an enclosing function does not count.
    const { root } = answer;
    const own = slot.returns
      ? root.kind === 'return' && root.span.file === slot.file && root.span.start <= slot.span.start && slot.span.end <= root.span.end
        && FUNCTION_HEADER.test(project.text({ file: slot.file, start: root.span.start, end: slot.span.start }))
      : root.kind === 'variable' && sameSpan(root.span, slot.span);
    if (!own) fail({ slot: slot.name, message: `${slot.name}: the answer's root is the ${root.kind} at ${project.describe(root.span)}, not the slot's ${slot.returns ? 'return of' : 'binding'} ${project.describe(slot.span)}` });
    if (fixture.meta.complete && answer.outcome !== 'complete')
      fail({ slot: slot.name, message: `${slot.name}: the fixture is marked complete but the answer is partial with ${answer.coverage.unknowns.length} unknowns` });
    const origins = tags.map(tag => {
      const origin = fixture.origins.get(tag), allocations = [...seen.tags.get(tag)].sort((a, b) => a - b);
      let by = null;
      if (!own) return { tag, allocations, by };
      if (answer.results.some(result => result.kind === 'object_literal' && sameSpan(result.span, origin))) by = 'origin';
      else if (!fixture.meta.complete && slot.unknown && answer.coverage.unknowns.some(unknown => sameUnknown(unknown, slot.unknown))) by = 'unknown';
      else if (slot.assumption && answer.coverage.assumptions.includes(slot.assumption)) by = 'assumption';
      else fail({ slot: slot.name, tag, message: `${slot.name}: observed tag "${tag}" (${project.describe(origin)}) is not among the reported origins, and ${slot.unknown
        ? `the declared unknown ${slot.unknown.reason} at ${project.describe(slot.unknown.site)} with witness [${slot.unknown.path.map(step => `${step.step} ${project.describe(step.span)}`).join(', ')}] is absent`
        : 'no unknown is declared to excuse it'}` });
      return { tag, allocations, by };
    });
    return { name: slot.name, root: { kind: answer.root.kind, site: project.describe(answer.root.span), span: answer.root.span },
      outcome: answer.outcome, tags: origins, untagged: seen.untagged, unregistered: seen.unregistered };
  });
}

// The coverage assumptions an answer may state (charter items 2 and 3).
const ASSUMPTIONS = ['closed_project', 'unmodified_builtins', 'source_semantics'];
const EXPECTATION_KEYS = ['basis', 'assumptions', 'sources', 'wrapper_soundness', 'sinks_first_include', 'sinks_first_exclude', 'returns_identity_origins'];
const SOURCE_KEYS = ['name', 'at', 'returns', 'origins', 'outcome', 'unknowns'];

// The static comparison: expected.json's projection against the answers to
// its own requests. `sources` rows give exact origins and the outcome
// (complete unless stated) with any required unknowns; V1's basics keys keep
// their meaning in tests/value_flow_basics.rs: own-caller inclusion for the
// two-caller wrapper, sink inclusion and exclusion for `first`, and the exact
// return origins of `identity`.
function compareStatic(fixture, project, ask, failures) {
  const { expected } = fixture;
  const cases = [];
  const fail = (label, message) => failures.push({ kind: 'static', fixture: fixture.name, case: label, message });
  const unknownKeys = Object.keys(expected).filter(key => !EXPECTATION_KEYS.includes(key));
  if (unknownKeys.length || !Array.isArray(expected.assumptions)) {
    fail('expected.json', `unrecognized keys [${unknownKeys}] or no assumptions`);
    return cases;
  }
  const origins = answer => answer.results.map(result => [result.span.file, result.kind, project.text(result.span)]);
  const tagged = tag => {
    const origin = fixture.origins.get(tag);
    return origin && [origin.file, 'object_literal', project.text(origin)];
  };
  const request = (label, args, check) => {
    const answer = ask(args);
    cases.push({ case: label, root: answer.root, sources: args.at(-1) === '--sources' });
    invariants(fixture, answer, label, failures);
    check(answer, message => fail(label, message));
  };
  const complete = (answer, problem) => {
    if (answer.outcome !== 'complete') problem(`expected a complete answer; answered partial with ${answer.coverage.unknowns.length} unknowns`);
  };

  for (const row of expected.sources ?? []) {
    const label = `sources ${row.returns ? '--returns ' : ''}${row.name ?? (Array.isArray(row.at) ? row.at.join(':') : '?')}`;
    const extra = Object.keys(row).filter(key => !SOURCE_KEYS.includes(key));
    let select;
    if (typeof row.name === 'string' && !('at' in row)) select = ['--name', row.name];
    else if (Array.isArray(row.at) && !('name' in row)) {
      const [file, line, column] = row.at;
      const offset = project.canonicalOffset(file, { line, column });
      if (offset !== undefined) select = project.at(file, offset);
    }
    if (!select || extra.length || !Array.isArray(row.origins)) {
      fail(label, `a sources row needs a name or a position in a source, and origins${extra.length ? `; unrecognized [${extra}]` : ''}`);
      continue;
    }
    let declared;
    try {
      declared = (row.unknowns ?? []).map(unknown => declaredUnknown(unknown, fixture.site, label));
    } catch (error) {
      fail(label, error.message);
      continue;
    }
    request(label, [...select, ...(row.returns ? ['--returns'] : []), '--sources'], (answer, problem) => {
      const answered = origins(answer);
      if (!isDeepStrictEqual(answered, row.origins)) problem(`origins differ: expected ${showOrigins(row.origins)}; answered ${showOrigins(answered)}`);
      const outcome = row.outcome ?? 'complete';
      if (answer.outcome !== outcome) problem(`expected a ${outcome} answer; answered ${answer.outcome} with ${answer.coverage.unknowns.length} unknowns`);
      for (const unknown of declared) if (!answer.coverage.unknowns.some(found => sameUnknown(found, unknown)))
        problem(`the required unknown ${unknown.reason} at ${project.describe(unknown.site)} with witness [${unknown.path.map(step => `${step.step} ${project.describe(step.span)}`).join(', ')}] is absent`);
    });
  }
  for (const row of expected.wrapper_soundness ?? []) {
    request(`wrapper ${row.name}`, ['--name', row.name, '--sources'], (answer, problem) => {
      const own = tagged(row.own_tag);
      if (!own || !isDeepStrictEqual(origins(answer), [own])) problem(`expected only its own caller's origin ${own ? showOrigins([own]) : row.own_tag}`);
      complete(answer, problem);
      if (!answer.results.every(result => result.path.some(step => step.step === 'argument') && result.path.some(step => step.step === 'return')))
        problem('a result is not explained through an argument and a return');
    });
  }
  if (expected.sinks_first_include || expected.sinks_first_exclude) {
    request('sinks first', ['--name', 'first', '--sinks'], (answer, problem) => {
      const names = answer.results.map(result => result.name).filter(name => typeof name === 'string');
      for (const name of expected.sinks_first_include ?? []) if (!names.includes(name)) problem(`missing sink ${name}`);
      for (const name of expected.sinks_first_exclude ?? []) if (names.includes(name)) problem(`unexpected sink ${name}`);
      complete(answer, problem);
    });
  }
  if (expected.returns_identity_origins) {
    request('returns identity', ['--name', 'identity', '--returns', '--sources'], (answer, problem) => {
      const wanted = expected.returns_identity_origins.map(tagged);
      if (answer.root.kind !== 'return') problem(`the root is a ${answer.root.kind}, not a return`);
      if (!isDeepStrictEqual(origins(answer), wanted)) problem(`origins differ: expected ${showOrigins(wanted)}; answered ${showOrigins(origins(answer))}`);
      complete(answer, problem);
    });
  }
  return cases;
}

// ---------------------------------------------------------------------------
// The run

// How the slots sharing a static case's root observed it: with a tag (and so
// an origin or declared unknown to require), with only unregistered objects
// besides any untagged values (already an identity failure), only untagged
// values (which require nothing), or not at all.
const observedBy = slots => slots.some(slot => slot.tags.length) ? 'tagged'
  : slots.some(slot => slot.unregistered.length) ? 'unregistered' : slots.length ? 'untagged' : 'static-only';

function runFixture(tools, timeouts, env, directory, failures, tamper) {
  const record = { name: path.basename(directory) };
  const work = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'value-flow-oracle-')));
  try {
    let names;
    // Every file, a runtime package's under node_modules included.
    try {
      names = fs.readdirSync(directory, { recursive: true })
        .filter(file => fs.statSync(path.join(directory, file)).isFile()).sort();
    } catch (error) { refuse(`${directory}: ${error.message}`); }
    record.inputs = Object.fromEntries(names.map(file => [file, sha256(fs.readFileSync(path.join(directory, file)))]));
    const fixture = readFixture(directory);
    record.complete = fixture.meta.complete;
    const texts = instrument(fixture);
    if (tamper) for (const [file, text] of texts) texts.set(file, tamper(file, text));
    const analysis = path.join(work, 'analysis');
    fs.mkdirSync(analysis);
    fs.writeFileSync(path.join(analysis, 'tsconfig.json'), fs.readFileSync(path.join(directory, 'tsconfig.json')));
    const copies = new Map();
    for (const [file, text] of texts) {
      const copy = analysisCopy(file, text, fixture.sources.get(file), insertions(fixture, file));
      copies.set(file, copy);
      fs.writeFileSync(path.join(analysis, file), copy.text);
    }
    for (const [file, text] of fixture.json) fs.writeFileSync(path.join(analysis, file), text);
    record.copies = Object.fromEntries([...texts].map(([file, text]) => [file, { execution: sha256(text), analysis: sha256(copies.get(file).text) }]));
    const project = analysisProject(fixture, copies, analysis);

    const { emit, allocations, records } = execute(tools, timeouts, env, fixture, texts, work);
    record.emit = emit;
    record.origins = allocations;
    record.observations = records.length;
    const query = args => ask(tools, timeouts, env, project, args);
    const slots = compareRuntime(fixture, project, records, query, failures);
    record.slots = slots.map(({ root: { span, ...root }, ...slot }) => ({ ...slot, root }));
    record.static = compareStatic(fixture, project, query, failures).map(({ case: label, root, sources }) =>
      ({ case: label, observed: observedBy(sources ? slots.filter(slot => slot.root.kind === root.kind && sameSpan(slot.root.span, root.span)) : []) }));
  } catch (error) {
    if (!(error instanceof Failure)) throw error;
    failures.push({ kind: error.kind, fixture: record.name, message: error.message, ...error.detail });
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
  return record;
}

function summarize(fixtures) {
  const slots = fixtures.flatMap(fixture => fixture.slots ?? []);
  const tags = slots.flatMap(slot => slot.tags);
  const cases = fixtures.flatMap(fixture => (fixture.static ?? []).map(entry => ({ ...entry, fixture: fixture.name })));
  return {
    fixtures: fixtures.length, slots: slots.length, observedTags: tags.length,
    byOrigin: tags.filter(tag => tag.by === 'origin').length, byUnknown: tags.filter(tag => tag.by === 'unknown').length,
    byAssumption: tags.filter(tag => tag.by === 'assumption').length,
    untagged: slots.reduce((sum, slot) => sum + slot.untagged.length, 0),
    unregistered: slots.reduce((sum, slot) => sum + slot.unregistered.length, 0),
    allocations: fixtures.flatMap(fixture => fixture.origins ?? []).reduce((sum, origin) => sum + origin.allocations, 0),
    staticCases: cases.length, observedCases: cases.filter(entry => entry.observed === 'tagged').length,
    untaggedCases: cases.filter(entry => entry.observed === 'untagged').map(entry => `${entry.fixture}: ${entry.case}`),
    unregisteredCases: cases.filter(entry => entry.observed === 'unregistered').map(entry => `${entry.fixture}: ${entry.case}`),
    staticOnly: cases.filter(entry => entry.observed === 'static-only').map(entry => `${entry.fixture}: ${entry.case}`),
  };
}

// Runs the oracle over `fixtures` (the authored set by default) and returns
// its report; it never throws for a dependency, fixture or comparison failure.
// `tamper(file, text)`, for negative controls only, rewrites each execution
// copy before its analysis copy is derived and before it runs.
export function runOracle({ fixtures = FIXTURES, env = process.env, timeouts = {}, tamper } = {}) {
  const limits = { ...TIMEOUTS, ...timeouts };
  const found = dependencies(env, limits);
  if (found.status === 'unavailable') return { status: 'unavailable', reason: found.reason, fixtures: [], failures: [], summary: summarize([]) };
  if (found.status === 'failed') return { status: 'failed', fixtures: [], failures: found.failures, summary: summarize([]) };
  const tools = { tsparse: found.tsparse, native: found.native, node: found.node };
  const failures = [];
  const records = fixtures.map(directory => runFixture(tools, limits, env, directory, failures, tamper));
  const summary = summarize(records);
  if (!failures.length && !summary.observedTags)
    failures.push({ kind: 'coverage', message: 'no tagged observation was compared' });
  return { status: failures.length ? 'failed' : 'passed', tools, fixtures: records, failures, summary };
}

function main(argv) {
  let output = '.cache/value-flow-oracle.json';
  for (const arg of argv) {
    if (arg.startsWith('--report=') && arg.length > '--report='.length) output = arg.slice('--report='.length);
    else {
      process.stderr.write('Usage: node tools/value-flow-oracle.mjs [--report=PATH]\n');
      return 2;
    }
  }
  const report = runOracle();
  fs.mkdirSync(path.dirname(path.resolve(output)), { recursive: true });
  fs.writeFileSync(output, `${JSON.stringify(report, null, 1)}\n`);
  const { summary } = report;
  if (report.status === 'unavailable') {
    process.stderr.write(`value-flow oracle: unavailable: ${report.reason}\n`);
    return 2;
  }
  for (const failure of report.failures)
    process.stderr.write(`value-flow oracle: ${failure.kind}${failure.fixture ? `: ${failure.fixture}` : ''}: ${failure.message}\n`);
  process.stdout.write(`value-flow oracle: ${report.status}: ${summary.fixtures} fixtures, ${summary.allocations} registered allocations, `
    + `${summary.slots} slots, ${summary.observedTags} observed tags (${summary.byOrigin} by origin, ${summary.byUnknown} by declared unknown, ${summary.byAssumption} by a stated assumption), `
    + `${summary.untagged} untagged, ${summary.unregistered} unregistered, `
    + `${summary.staticCases} static cases (${summary.observedCases} observed with tags, ${summary.untaggedCases.length} only untagged, `
    + `${summary.unregisteredCases.length} with unregistered objects, `
    + `${summary.staticOnly.length} static-only); report ${output}\n`);
  return report.status === 'passed' ? 0 : 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exitCode = main(process.argv.slice(2));
