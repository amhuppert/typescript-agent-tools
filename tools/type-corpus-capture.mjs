// Finalize a compiler capture only after checking every consumed replay input.
// This does not make before/after disk verification transactional capture.
import fs from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { isDeepStrictEqual } from 'node:util';
import { REPOSITORY, sources } from './vendor-typescript-libs.mjs';

export function completeCapture(file) {
  const document = JSON.parse(fs.readFileSync(file, 'utf8'));
  if (document.schema !== 2) throw Error('Capture schema must be 2');
  if (document.captureComplete !== false) throw Error('Only an unfinished capture can be finalized');
  if (!Array.isArray(document.requests) || !document.requests.length)
    throw Error('A capture must list its expected requests');
  const requests = new Map();
  for (const row of document.requests) {
    if (typeof row?.id !== 'string' || !row.id.length || !row.request
        || typeof row.request !== 'object' || Array.isArray(row.request) || requests.has(row.id))
      throw Error('Expected requests must have unique IDs and exact demands');
    requests.set(row.id, row.request);
  }
  if (!Array.isArray(document.observations) || !document.observations.length)
    throw Error('A capture must contain requested observations');
  if (document.observations.length !== requests.size)
    throw Error('Capture observations do not match all expected requests');
  const baseline = document.programBaseline;
  let expectedProgram;
  if (baseline !== undefined) {
    if (!Array.isArray(baseline?.files) || !baseline.files.length || !baseline.compilerOptions
        || typeof baseline.compilerOptions !== 'object' || Array.isArray(baseline.compilerOptions))
      throw Error('Program baseline requires ordered source identities and compiler options');
    const seen = new Set();
    expectedProgram = baseline.files.map(row => {
      if (typeof row?.file !== 'string' || !path.isAbsolute(row.file) || seen.has(row.file)
          || !/^[0-9a-f]{64}$/.test(row.sha256) || typeof row.defaultLibrary !== 'boolean'
          || typeof row.externalLibrary !== 'boolean')
        throw Error('Program baseline source identity is invalid or duplicated');
      seen.add(row.file);
      return { file: row.file, defaultLibrary: row.defaultLibrary, externalLibrary: row.externalLibrary };
    });
  }
  const inputs = new Map();
  const observed = new Set();
  for (const { id, request, answer } of document.observations) {
    if (!requests.has(id) || observed.has(id) || !isDeepStrictEqual(request, requests.get(id)))
      throw Error('Capture observation does not match a unique expected request');
    observed.add(id);
    if (answer?.status !== 'observed') throw Error('Every requested answer must be observed');
    if (!Array.isArray(answer?.inputFiles) || !Array.isArray(answer.inputHashes)
        || !answer.inputFiles.length || answer.inputFiles.length !== answer.inputHashes.length)
      throw Error('Consumed input hashes are missing or incomplete');
    const requestInputs = new Map();
    for (const [index, row] of answer.inputHashes.entries()) {
      if (typeof row?.file !== 'string' || row.file !== answer.inputFiles[index] || !path.isAbsolute(row.file)
          || !/^[0-9a-f]{64}$/.test(row.sha256))
        throw Error('Consumed input hashes do not match exact disk input identities');
      if (requestInputs.has(row.file)) throw Error('Capture contains a duplicate input identity');
      requestInputs.set(row.file, row.sha256);
      const previous = inputs.get(row.file);
      if (previous !== undefined && previous !== row.sha256)
        throw Error('Capture has an inconsistent replay input: ' + row.file);
      inputs.set(row.file, row.sha256);
    }
    if (baseline !== undefined) {
      if (!isDeepStrictEqual(answer.programFiles, expectedProgram))
        throw Error('Captured program source order or provenance differs from baseline');
      if (!isDeepStrictEqual(answer.compilerOptions, baseline.compilerOptions))
        throw Error('Captured program compiler options differ from baseline');
      for (const row of baseline.files)
        if (requestInputs.get(row.file) !== row.sha256)
          throw Error('Captured program source bytes differ from baseline: ' + row.file);
    }
  }
  verifyExactInputs(inputs);
  document.inputHashes = [...inputs].map(([file, sha256]) => ({ file, sha256 }))
    .sort((a, b) => a.file < b.file ? -1 : a.file > b.file ? 1 : 0);
  document.captureComplete = true;
  fs.writeFileSync(file, JSON.stringify(document, null, 2) + '\n');
  return document;
}

/** Publication: recheck the exact bytes at the exact paths the capture read,
 * including metadata and library files. Bracketing a run is change detection,
 * not a transactional filesystem snapshot. */
function verifyExactInputs(inputs) {
  for (const [input, expected] of inputs) {
    const actual = createHash('sha256').update(fs.readFileSync(input)).digest('hex');
    if (actual !== expected) throw Error('Consumed input changed: ' + input);
  }
}

/** The corpus copy every replay loads and verifies. */
export const REPLAY_CORPUS = path.join(REPOSITORY, '.cc/temp/command-center-aa484f4-corpus');

/** The recorded roots of the completed single-threaded capture and where this
 * checkout finds them. The capture recorded the absolute paths of the machine
 * that took it: the corpus snapshot's `physicalRoot` and the package directory
 * of `compiler.binary` (`<package>/lib/tsc`), both in its `input-manifest.json`.
 * Here they are the corpus copy the replay runners load and the native package
 * `sources().packageDir` locates (the canonical checkout's `.cache`, which a
 * linked worktree lacks, or `TYPE_SCRIPT_NATIVE`). */
export function replayInputRoots() {
  const manifest = JSON.parse(fs.readFileSync(path.join(REPOSITORY,
    'fixtures/types/command-center/aa484f4-2026-10-12/single-threaded-native/input-manifest.json'), 'utf8'));
  const binary = manifest.compiler?.binary;
  if (typeof manifest.physicalRoot !== 'string' || typeof binary !== 'string' || !binary.endsWith('/lib/tsc'))
    throw Error('Capture manifest lacks its corpus root or compiler package');
  return [
    { recorded: manifest.physicalRoot, local: REPLAY_CORPUS },
    { recorded: binary.slice(0, -'/lib/tsc'.length), local: sources().packageDir },
  ];
}

/** Replay: recheck every input a completed native capture consumed, at the
 * local path its recorded root maps to. Each recorded path must lie under
 * exactly one recorded root at a `/` boundary, and the rest must name a file
 * inside that root: no empty, `.` or `..` segment, which the filesystem would
 * resolve elsewhere. The rest is kept byte for byte (no normalization or case
 * folding). A name that is not well-formed UTF-16 is unsupported: the
 * filesystem call would encode a lone surrogate as U+FFFD and read a different
 * name. The local file must exist and hash to the recorded sha256. An
 * unmapped or escaping path, an unsupported name, a read failure or a
 * different hash fails, naming the recorded and the local path. Capture
 * publication keeps the exact paths (`verifyExactInputs`). */
export function verifyCapturedInputs(inputs, roots = replayInputRoots()) {
  for (const { recorded, local } of roots)
    if (!recorded.isWellFormed() || !local.isWellFormed())
      throw Error(`Unsupported replay root name (ill-formed UTF-16): ${JSON.stringify(recorded)} -> ${JSON.stringify(local)}`);
  for (const [input, expected] of inputs) {
    if (!input.isWellFormed())
      throw Error(`Unsupported consumed input name (ill-formed UTF-16): ${JSON.stringify(input)}`);
    const matches = roots.filter(({ recorded }) => input.startsWith(recorded + '/'));
    if (matches.length !== 1)
      throw Error(`Consumed input is under ${matches.length ? 'more than one' : 'no'} recorded root: ${input}`);
    const rest = input.slice(matches[0].recorded.length + 1);
    if (rest.split('/').some(segment => segment === '' || segment === '.' || segment === '..'))
      throw Error(`Consumed input does not name a file inside its recorded root: ${input}`);
    const local = matches[0].local + '/' + rest;
    let bytes;
    try {
      bytes = fs.readFileSync(local);
    } catch (error) {
      throw Error(`Consumed input unreadable (${error.code ?? error.message}): ${input} at ${local}`, { cause: error });
    }
    if (createHash('sha256').update(bytes).digest('hex') !== expected)
      throw Error(`Consumed input changed: ${input} at ${local}`);
  }
}
