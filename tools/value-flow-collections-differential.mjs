// V4h-2. Compare the strict runner's kept pairs and each aligned token sample.
// node tools/value-flow-collections-differential.mjs TYPESCRIPT OUT STRICT_RECORDS STRICT_REPORT [SAMPLE PRE CAND]...
import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";

const [typescript, out, strictRecords, strictReport, ...samples] = process.argv.slice(2);
const ts = createRequire(import.meta.url)(path.resolve(typescript));
const json = file => JSON.parse(fs.readFileSync(file, "utf8"));
const lines = file => fs.readFileSync(file, "utf8").split("\n").filter(Boolean).map(JSON.parse);
const programs = new Map();

function constructors(dir) {
  if (programs.has(dir)) return programs.get(dir);
  const found = [];
  function scan(folder) {
    for (const item of fs.readdirSync(folder, { withFileTypes: true })) {
      if (item.name === "node_modules" || item.name.startsWith(".")) continue;
      const file = path.join(folder, item.name);
      if (item.isDirectory()) scan(file);
      else if (/\.[cm]?[jt]sx?$/.test(file) && !/\.d\.[cm]?ts$/.test(file)) {
        const source = ts.createSourceFile(file, fs.readFileSync(file, "utf8"), ts.ScriptTarget.Latest);
        function visit(node) {
          if (ts.isNewExpression(node) && ts.isIdentifier(node.expression) &&
              ["Map", "Set"].includes(node.expression.text)) {
            const start = source.getLineAndCharacterOfPosition(node.getStart(source));
            found.push([path.relative(dir, file), start.line + 1, start.character + 1, node.expression.text]);
          }
          ts.forEachChild(node, visit);
        }
        visit(source);
      }
    }
  }
  scan(dir);
  programs.set(dir, found);
  return found;
}

const results = [];
function group(name) {
  const counts = { name, requests: 0, outside: 0, identical: 0, internal: 0, differences: [] };
  results.push(counts);
  return counts;
}
function compare(counts, dir, request, pair) {
  counts.requests++;
  const sites = constructors(dir);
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
  const newKinds = ["map", "set", "map_iterator", "entry_pair", "map_keys", "map_values", "set_elements"];
  const observed = (after.results ?? []).some(r => newKinds.includes(r.kind) || newKinds.includes(r.owner?.kind));
  const removed = old.filter(([reason, location]) => reason === "external_code" &&
    sites.some(([file, line, column]) =>
      file === location.file && line === location.start.line && column === location.start.column) &&
    !unknowns(after).some(([r, l]) => r === reason && JSON.stringify(l) === JSON.stringify(location)));
  const category = addedFull.length ? "full" : observed || removed.length ? "modeled" : "review";
  counts.differences.push({ dir, request, category, addedFull, before: before.outcome, after: after.outcome });
}

const strict = group("strict");
const records = lines(strictRecords);
const report = json(strictReport);
const kept = new Map(lines(strictReport.replace(/\.json$/, ".jsonl")).map(row => [row.i, row]));
records.forEach((row, i) => {
  const config = row.argv[row.argv.indexOf("--project") + 1];
  compare(strict, path.dirname(path.resolve(row.cwd, config)), row.argv, kept.get(i));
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
    compare(counts, token.dir, [token.file, token.line, token.column, direction], { pre: a, candidate: b });
  }
}
fs.writeFileSync(out, JSON.stringify(results, null, 1));
for (const { differences, ...counts } of results) console.log({ ...counts, differing: differences.length });
if (results.some(r => r.internal)) process.exitCode = 1;
