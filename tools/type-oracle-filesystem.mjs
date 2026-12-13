import fs from 'node:fs';
import path from 'node:path';
import {compilerText} from './navigation-oracle.mjs';

const absent = error => error.code === 'ENOENT' || error.code === 'ENOTDIR';
const compareBytes = (a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b));

function checkPath(file) {
  if (!file.isWellFormed() || file.includes('\\') || path.resolve(file) !== file)
    throw new Error(`Expected a normalized absolute fixture path: ${file}`);
}

function rejectLink(info, file) {
  if (info.isSymbolicLink()) throw new Error(`Symlink in frozen fixture: ${file}`);
}

// Check each component before following any of them, including missing targets
// under linked directories. Frozen checkouts are stable during a request.
function checkComponents(file) {
  let current = '';
  for (const name of file.split('/').slice(1)) {
    current += '/' + name;
    try { rejectLink(fs.lstatSync(current), current); }
    catch (error) { if (absent(error)) return; throw error; }
  }
}

function checkPhysical(file) {
  checkComponents(file);
  if (fs.realpathSync.native(file) !== file)
    throw new Error(`Expected physical spelling for frozen fixture: ${file}`);
}

const contains = (root, file) => root === file || file.startsWith(root === '/' ? '/' : root + '/');
const outside = (operation, file) => new Error(`Outside frozen fixture: ${operation} ${file}`);

/** Bound callbackFS before GetPackageScopeForPath and
 * loadModuleFromImmediateNodeModulesDirectory can acquire ambient packages.
 * Only for fixtures known to have no dependencies on either discovery probe.
 */
export function fixtureScope(directories) {
  if (!directories.length) throw new Error('Frozen fixture needs a root');
  const roots = directories.map(directory => {
    const root = directory.replace(/\/$/, '');
    checkPath(root);
    checkPhysical(root);
    if (!fs.statSync(root).isDirectory()) throw new Error(`Expected a fixture directory: ${root}`);
    return root;
  });
  // The compiler probes the case sensitivity of its executable's volume.
  // Only exact physical components authorize access on the fixture volume.
  const inside = file => roots.some(root => contains(root, file));
  const rootsBelow = directory => roots.filter(root => contains(directory, root));
  return {
    // Project entry paths precede API initialization. Require physical spelling.
    resolve(file) {
      checkPath(file);
      if (!inside(file)) throw outside('project', file);
      checkPhysical(file);
      return file;
    },
    observe(host, canonical, operation, file) {
      checkPath(file);
      if (inside(file)) {
        checkComponents(file);
        const value = host[operation](file);
        if (operation === 'realpath' && !inside(value)) throw outside(operation, value);
        return value;
      }
      const below = rootsBelow(file);
      if (below.length) {
        switch (operation) {
          case 'directoryExists': return true;
          case 'fileExists': return false;
          case 'realpath': return file;
          case 'readFile': throw Object.assign(new Error(`EISDIR: read ${file}`), { code: 'EISDIR' });
          case 'getAccessibleEntries': {
            const index = file === '/' ? 1 : file.split('/').length;
            const names = below.map(root => root.split('/')[index]);
            return { files: [], directories: [...new Set(names)].sort(compareBytes) };
          }
        }
      }
      // Callbacks reveal no intent. An explicit lookup of the same pair
      // (including a bare import looking for a parent package) also misses.
      const name = path.basename(canonical(file));
      if (rootsBelow(path.dirname(file)).length &&
          ((operation === 'fileExists' && name === 'package.json') ||
           (operation === 'directoryExists' && name === 'node_modules'))) return false;
      throw outside(operation, file);
    },
  };
}

// Capture the five callbackFS operations, not an inferred directory tree: a
// positive FileExists can affect resolution without ever causing a ReadFile.
// One capture survives fresh checker restarts when the hook demands more facts.
// Reobservations must agree with frozen answers; only absence is a normal miss.
export function captureFileSystem(scope, canonical) {
  const files = Object.create(null);
  const decoder = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });
  const stat = file => {
    try { return fs.statSync(file); }
    catch (error) { if (absent(error)) return undefined; throw error; }
  };
  // These are the OS observations behind vfs.Common and osvfs.Realpath. The
  // API's Entries callback deliberately does not carry symlink metadata.
  const host = {
    readFile: file => {
      try { return decoder.decode(fs.readFileSync(file)); }
      catch (error) { if (absent(error)) return null; throw error; }
    },
    fileExists: file => { const info = stat(file); return info !== undefined && !info.isDirectory(); },
    directoryExists: file => stat(file)?.isDirectory() ?? false,
    getAccessibleEntries: directory => {
      const result = { files: [], directories: [] };
      let entries;
      try { entries = fs.readdirSync(directory, { withFileTypes: true, encoding: 'buffer' }); }
      catch (error) { if (absent(error)) return result; throw error; }
      for (const entry of entries) {
        const name = decoder.decode(entry.name);
        if (scope) rejectLink(entry, path.join(directory, name));
        const info = entry.isSymbolicLink() ? stat(path.join(directory, name)) : entry;
        if (info?.isDirectory()) result.directories.push(name);
        else if (info?.isFile()) result.files.push(name);
      }
      result.files.sort(compareBytes); result.directories.sort(compareBytes);
      return result;
    },
    realpath: file => {
      try { return decoder.decode(fs.realpathSync(file, { encoding: 'buffer' })); }
      catch (error) { if (absent(error)) return file; throw error; }
    },
  };
  const observe = scope ? Object.fromEntries(Object.keys(host).map(operation =>
    [operation, file => scope.observe(host, canonical, operation, file)])) : host;
  const answers = Object.fromEntries(Object.keys(observe).map(operation => [operation, Object.create(null)]));
  const check = (operation, file, value) => {
    if (JSON.stringify(answers[operation][file]) !== JSON.stringify(value))
      throw new Error(`Oracle filesystem changed during capture: ${operation} ${file}`);
  };
  const verifyPath = file => {
    for (const operation of Object.keys(observe)) if (Object.hasOwn(answers[operation], file))
      check(operation, file, observe[operation](file));
  };
  const capture = (operation, file) => {
    if (!Object.hasOwn(observe, operation) || typeof file !== 'string')
      throw new Error(`Compiler hook filesystem protocol: invalid operation ${operation}`);
    verifyPath(file);
    const value = observe[operation](file);
    if (Object.hasOwn(answers[operation], file)) check(operation, file, value);
    else answers[operation][file] = value;
    if (operation === 'readFile' && value !== null) files[file] = value;
    return operation === 'readFile' && value !== null ? compilerText(value) : value;
  };
  let callbackError;
  return { files, answers,
    get callbackError() { return callbackError; },
    callbacks: Object.fromEntries(Object.keys(observe).map(operation => [operation, file => {
      try { return capture(operation, file); }
      catch (error) {
        if (scope) callbackError ??= error;
        throw error;
      }
    }])),
    complete({ operation, path: file }) {
      if (!Object.hasOwn(answers, operation) || typeof file !== 'string')
        throw new Error('Compiler hook filesystem protocol: invalid missing-operation request');
      if (Object.hasOwn(answers[operation], file))
        throw new Error(`Compiler hook filesystem protocol: requested an already captured answer: ${operation} ${file}`);
      capture(operation, file);
    },
    verify() {
      for (const [operation, entries] of Object.entries(answers))
        for (const file of Object.keys(entries)) check(operation, file, observe[operation](file));
    },
  };
}

