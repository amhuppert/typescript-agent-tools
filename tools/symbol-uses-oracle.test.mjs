// What the pinned compiler says of `fixtures/symbol-uses.json`, which
// `tests/symbol_uses.rs` holds this tool to:
// - a `^` stands before each name that the language server finds from the
//   positions `at` of a row, and before no other;
// - `«…»` stands around what a deletion of the symbol removes, and `breaks`
//   lists the files that have an error after it. So `no uses` is wrong for a
//   row that breaks any, unless `unseen` names the documented reason
//   (`docs/references.md`, "Counts").
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { test } from 'node:test';
import { languageId, withServer } from './navigation-oracle.mjs';

const unavailable = !process.env.TYPE_SCRIPT_NATIVE && 'TYPE_SCRIPT_NATIVE is not set';
const { config, rows } = JSON.parse(fs.readFileSync(new URL('../fixtures/symbol-uses.json', import.meta.url), 'utf8'));

// The compiler options of a row, which may have some of its own.
const configured = options => ({ ...config, compilerOptions: { ...config.compilerOptions, ...options } });

// The project of a row, removed after the test `t`, and how to write into it.
function project(t, options) {
  const root = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'tsparse-symbol-uses-')));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const write = (file, text) => {
    fs.mkdirSync(path.dirname(path.join(root, file)), { recursive: true });
    fs.writeFileSync(path.join(root, file), text);
  };
  write('tsconfig.json', JSON.stringify(configured(options)));
  return { root, write };
}

const language = file => file.endsWith('.js') ? 'javascript' : languageId(file);

// The text without its marks, and where they stand.
function unmarked(file, marked) {
  const text = marked.replace(/[«»]/g, '');
  const marks = [];
  const lines = text.split('\n').map((line, index) => {
    const parts = line.split('^');
    let column = 1;
    for (const part of parts.slice(0, -1)) {
      column += part.length;
      marks.push(`${file}:${index + 1}:${column}`);
    }
    return parts.join('');
  });
  return { text: `${lines.join('\n')}\n`, marks };
}

for (const { kind, at, options, files } of rows) {
  test(`the marks of "${kind}" are the references of the language server`, { skip: unavailable }, async t => {
    const { root, write } = project(t, options);
    const marked = [];
    const texts = Object.entries(files).map(([file, source]) => {
      const { text, marks } = unmarked(file, source);
      marked.push(...marks);
      write(file, text);
      return [file, text];
    });
    const uri = file => pathToFileURL(path.join(root, file)).href;
    const found = await withServer({ root }, async server => {
      for (const [file, text] of texts.filter(([file]) => !file.startsWith('node_modules/'))) {
        server.notify('textDocument/didOpen', { textDocument: { uri: uri(file), languageId: language(file), version: 1, text } });
      }
      const found = new Set();
      for (const position of at) {
        const [, file, line, column] = /^(.*):(\d+):(\d+)$/.exec(position);
        const references = await server.request('textDocument/references', {
          textDocument: { uri: uri(file) },
          position: { line: line - 1, character: column - 1 },
          context: { includeDeclaration: true },
        });
        for (const { uri: at, range: { start } } of references ?? []) {
          found.add(`${path.relative(root, fileURLToPath(at))}:${start.line + 1}:${start.character + 1}`);
        }
      }
      return [...found];
    });
    assert.deepEqual(found.sort(), marked.sort());
  });
}

// The errors of the compiler in the project at `root`, by file.
function errors(root) {
  const { stdout, error } = spawnSync(process.env.TYPE_SCRIPT_NATIVE, ['-p', root, '--noEmit', '--pretty', 'false'], { cwd: root, encoding: 'utf8' });
  assert.ifError(error);
  const located = stdout.split('\n').filter(line => / error TS\d+: /.test(line)).map(line => line.split('(')[0]);
  return [...new Set(located)].sort();
}

for (const { kind, options, files, breaks, unseen } of rows.filter(row => row.breaks)) {
  test(`a deletion of "${kind}" breaks ${breaks.join(', ') || 'nothing'}`, { skip: unavailable }, t => {
    const { root, write } = project(t, options);
    for (const [file, text] of Object.entries(files)) write(file, unmarked(file, text).text);
    assert.deepEqual(errors(root), [], 'the project has no error before');
    for (const [file, text] of Object.entries(files)) write(file, unmarked(file, text.replace(/«[^»]*»/g, '')).text);
    assert.deepEqual(errors(root), breaks);
    assert.ok(!unseen || breaks.length > 0, 'a row with a reason fails without it');
  });
}
