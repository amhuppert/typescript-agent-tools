// V4f. Compare the strict runner's kept pairs and each aligned token sample.
// node tools/value-flow-exceptions-differential.mjs TYPESCRIPT OUT STRICT_RECORDS STRICT_REPORT [SAMPLE PRE CAND]...
import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";

const [typescript, out, strictRecords, strictReport, ...samples] = process.argv.slice(2);
const ts = createRequire(import.meta.url)(path.resolve(typescript));
const json = file => JSON.parse(fs.readFileSync(file, "utf8"));
const lines = file => fs.readFileSync(file, "utf8").split("\n").filter(line => line.trim()).map(JSON.parse);
const programs = new Map();

// Read the configured program and its imports. Declaration files have no
// runtime statements. SyntaxKind distinguishes a catch clause from p.catch,
// and a throw statement from a string, comment or method named throw.
function exceptionSites(config) {
  if (programs.has(config)) return programs.get(config);
  const options = ts.getParsedCommandLineOfConfigFile(config, {}, {
    ...ts.sys, onUnRecoverableConfigFileDiagnostic(diagnostic) {
      throw Error(ts.flattenDiagnosticMessageText(diagnostic.messageText, "\n"));
    }
  });
  const program = ts.createProgram(options.fileNames, options.options);
  const sites = [];
  for (const source of program.getSourceFiles()) {
    if (source.isDeclarationFile || program.isSourceFileFromExternalLibrary(source)) continue;
    function visit(node) {
      if (ts.isThrowStatement(node) || ts.isCatchClause(node)) {
        const { line, character } = source.getLineAndCharacterOfPosition(node.getStart(source));
        sites.push([path.relative(path.dirname(config), source.fileName), line + 1, character + 1]);
      }
      ts.forEachChild(node, visit);
    }
    visit(source);
  }
  programs.set(config, sites);
  return sites;
}

const results = [];
function group(name) {
  const counts = { name, requests: 0, outside: 0, identical: 0, internal: 0, differences: [] };
  results.push(counts);
  return counts;
}

// Six selectors in the runtime fixture have neither an exception step in
// their shortest witness nor an unknown located on the throw or catch token.
// Compare their actual selected roots and deltas before assigning a cause.
function reviewedDifference(dir, before, after) {
  if (dir !== path.resolve("fixtures/value-flow/exceptions")) return "review";
  const root = after.root;
  if (root?.location.file !== "main.ts") return "review";
  const line = root.location.start.line;
  if (!before.results?.length && after.results?.length &&
      ((root.kind === "field" && root.key === "detail" && line === 10) ||
       (line === 94 && after.results.some(result => result.kind === "instance")))) {
    return "correction"; // The library Error base can return the constructed receiver.
  }
  if ((line === 95 || line === 96) && before.outcome === "complete" &&
      after.coverage?.unknowns?.some(u => u.reason === "external_code" &&
        u.location.file === "main.ts" && u.location.start.line === 96)) {
    return "routed"; // Reading e.detail now observes the routed instance's external base.
  }
  return "review";
}

function compare(counts, config, request, pair) {
  counts.requests++;
  const sites = exceptionSites(config);
  const dir = path.dirname(config);
  if (!sites.length) counts.outside++;
  if (!pair || (pair.pre.status === pair.candidate.status &&
      pair.pre.stdout === pair.candidate.stdout && pair.pre.stderr === pair.candidate.stderr)) {
    counts.identical++;
    return;
  }
  if (!sites.length) throw Error(`Changed answer outside the family in ${dir} for ${request}`);
  const before = JSON.parse(pair.pre.stdout);
  const after = JSON.parse(pair.candidate.stdout);
  const unknowns = answer => (answer.coverage?.unknowns ?? []).map(u => [u.reason, u.location]);
  const old = unknowns(before);
  const addedFull = unknowns(after).filter(([reason, location]) => reason === "too_many_values" &&
    !old.some(([r, l]) => r === reason && JSON.stringify(l) === JSON.stringify(location)));
  const touchesSite = u => sites.some(([file, line, column]) =>
    file === u.location.file && line === u.location.start.line && column === u.location.start.column);
  const hasExceptionWitness = answer =>
    (answer.results ?? []).some(r => r.path?.some(s => ["throw", "catch"].includes(s.step)));
  const routed = answer => hasExceptionWitness(answer) || (answer.coverage?.unknowns ?? []).some(touchesSite);
  // Removing a deferral can make a dead end look complete. The old
  // unknown alone cannot prove the value reached a handler.
  const needsSinkReview = request.includes("--sinks") && before.outcome !== "complete" &&
    after.outcome === "complete" && !hasExceptionWitness(after);
  const category = needsSinkReview ? "review" : addedFull.length ? "full"
    : routed(before) || routed(after) ? "routed" : reviewedDifference(dir, before, after);
  counts.differences.push({ dir, request, category, addedFull, before: before.outcome, after: after.outcome });
}

const strict = group("strict");
const records = lines(strictRecords);
const report = json(strictReport);
const kept = new Map(lines(strictReport.replace(/\.json$/, ".jsonl")).map(row => [row.i, row]));
records.forEach((row, i) => {
  const config = row.argv[row.argv.indexOf("--project") + 1];
  compare(strict, path.resolve(row.cwd, config), row.argv, kept.get(i));
});
strict.internal = report.internal + report.internalBefore;
if (records.length !== 3144 || strict.identical !== report.identicalBytes) throw Error("Incomplete strict set");

while (samples.length) {
  const [sampleFile, preFile, candidateFile] = samples.splice(0, 3);
  const counts = group(path.basename(sampleFile));
  const sample = json(sampleFile);
  const pre = lines(preFile), candidate = lines(candidateFile);
  if (pre.length !== 2 * sample.length || candidate.length !== pre.length) throw Error("Incomplete token set");
  for (let i = 0; i < pre.length; i++) {
    const a = pre[i], b = candidate[i];
    const token = sample[Math.floor(i / 2)];
    const direction = i % 2 ? "--sinks" : "--sources";
    if (a.i !== Math.floor(i / 2) || a.i !== b.i || a.direction !== direction || b.direction !== direction)
      throw Error("Token alignment");
    for (const side of [a,b]) {
      if (side.status === null || /"kind"\s*:\s*"Internal"/.test(side.stdout)) counts.internal++;
    }
    compare(counts, path.resolve(token.dir, "tsconfig.json"), [token.file, token.line, token.column, direction], { pre: a, candidate: b });
  }
}
fs.writeFileSync(out, JSON.stringify(results, null, 1));
for (const { differences, ...counts } of results) console.log({ ...counts, differing: differences.length });
if (results.some(r => r.internal || r.differences.some(d => d.category === "review"))) process.exitCode = 1;
