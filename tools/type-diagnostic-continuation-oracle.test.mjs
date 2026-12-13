import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {test} from 'node:test';
import {compilerHookOracle, typeOracle} from './type-oracle.mjs';
import {lineStarts, position} from './semantic-oracle.mjs';

const root = path.resolve('fixtures/types/diagnostic-continuation');
const output = path.resolve('.cc/temp/diagnostic-continuation');
function eraseBoundaries(answer) {
  const copy = structuredClone(answer);
  for (const stage of [copy, copy.beforeSummary]) {
    delete stage.counters.diagnosticContinuation;
    for (const key of Object.keys(stage.observations))
      if (key.startsWith('diagnosticContinuation:')) delete stage.observations[key];
  }
  return copy;
}

test('diagnostic reduction continues to later typed acquisitions in ordinary native queries', async () => {
  fs.mkdirSync(output, {recursive: true});
  for (const family of ['index', 'missing-member']) for (const repaired of [false, true]) {
    const file = `${family}-${repaired ? 'repaired' : 'failed'}.ts`;
    const source = fs.readFileSync(path.join(root, file), 'utf8');
    const at = {file, ...position(lineStarts(source), source.indexOf('/*#query*/') + '/*#query*/'.length)};
    for (const supplied of [false, true]) {
      const name = `${path.basename(file, '.ts')}-${supplied ? 'supplied' : 'missing'}`;
      const config = path.join(root, `${name}.json`);
      const request = {at, singleThreadBinding: true, inspectPresentationReduction: true,
        inspectDiagnosticCache: true, inspectExpressionAcquisitions: true};
      const native = await compilerHookOracle(config, {...request, inspectDiagnosticContinuation: true});
      const plain = await compilerHookOracle(config, request);
      const api = await typeOracle(config, {at, properties: false, diagnostics: true});
      fs.writeFileSync(path.join(output, `${name}.json`), JSON.stringify({name, source, config,
        request, observedRequest: {...request, inspectDiagnosticContinuation: true}, native, plain, api}, null, 2)+'\n');
      assert.equal(native.compiler, '7.0.2');
      assert.equal(native.sourceCommit, '2bd066d87f5bafd315be9f40889d0a60b9e58e0b');
      assert.equal(native.history, 'baseline');
      assert.equal(native.checkerCount, 1);
      assert.deepEqual(eraseBoundaries(native), plain, name);
      assert.deepEqual([native.summary, native.errorType], [api.summary, api.errorType], name);
      assert.deepEqual(native.demandFailures, [], name);
      assert.deepEqual([native.summary, native.errorType], family === 'index' ? ['number', false] : ['any', true]);
      const before = native.beforeSummary;
      const ordered = (stage, prefix) => Object.entries(stage.observations)
        .filter(([key]) => key.startsWith(prefix))
        .map(([key, row]) => ({sequence: Number(key.slice(prefix.length)), ...row}))
        .sort((a, b) => a.sequence - b.sequence);
      const presentation = ordered(native, 'presentation:');
      const boundaries = ordered(native, 'diagnosticContinuation:');
      const cutoff = before.counters.diagnosticContinuation;
      const stack = [], intervals = [];
      for (const event of boundaries) {
        if (event.event === 'enter') stack.push(event);
        else {
          const enter = stack.pop();
          assert.ok(enter, name);
          // Flags are captured once at entry by the observer, so comparing
          // them cannot prove restoration. Level is read again on exit.
          assert.deepEqual([event.operation, event.level], [enter.operation, enter.level]);
          intervals.push({enter, exit: event});
        }
      }
      assert.deepEqual(stack, []);
      const internal = intervals.filter(row => row.enter.operation === 'string' && row.exit.sequence <= cutoff)
        .sort((a, b) => a.enter.sequence - b.enter.sequence);
      assert.equal(internal.length, family === 'index' ? 3 : 1);
      const diagnostic = internal[0];
      const acquisitionStack = [], acquisitionIntervals = [];
      for (const [index, event] of before.displayAcquisitions.entries()) {
        if (event.event === 'enter') acquisitionStack.push({index, event});
        else {
          const enter = acquisitionStack.pop();
          assert.ok(enter, name);
          for (const key of ['operation', 'depth', 'name', 'pos', 'end'])
            assert.equal(event[key], enter.event[key], `${name}: paired acquisition ${key}`);
          acquisitionIntervals.push({enterIndex: enter.index, exitIndex: index, enter: enter.event, exit: event});
        }
      }
      assert.deepEqual(acquisitionStack, []);
      const query = acquisitionIntervals.find(row => row.enter.operation === 'getTypeOfSymbol'
        && row.enter.name === 'answer' && row.enter.depth === 0);
      const enclosesDiagnostic = row => row && row.enterIndex < diagnostic.enter.acquisitions
        && diagnostic.exit.acquisitions <= row.exitIndex;
      assert.ok(enclosesDiagnostic(query), `${name}: internal diagnostic is inside the selected query`);
      let expression;
      if (family === 'missing-member') {
        const start = source.lastIndexOf('receiver.absent');
        expression = acquisitionIntervals.find(row => row.enter.operation === 'checkExpressionEx'
          && row.enter.pos <= start && row.enter.end === start + 'receiver.absent'.length);
        assert.ok(enclosesDiagnostic(expression), `${name}: internal diagnostic is inside receiver.absent checking`);
        assert.ok(query.enterIndex < expression.enterIndex && expression.exitIndex < query.exitIndex,
          `${name}: expression checking is inside getTypeOfSymbol(answer)`);
      }
      const read = presentation.filter(row => row.operation === 'getApparentType' && row.event === 'exit' && row.inputFlags === 32);
      assert.equal(read.length, 1, `${name}: one actual String consumer`);
      const string = read[0];
      assert.equal(string.emptyObject, !supplied);
      assert.ok(diagnostic.enter.presentation < string.sequence && string.sequence <= diagnostic.exit.presentation);
      assert.equal(string.end, source.indexOf(family === 'index' ? '>();' : '.absent;') + (family === 'index' ? 0 : '.absent'.length));
      const initialization = presentation.filter(row => row.operation === 'getGlobalType' && row.name === 'String');
      assert.ok(initialization.every(row => row.sequence < diagnostic.enter.presentation && row.pos === undefined));
      assert.equal(initialization.filter(row => row.event === 'fallback' && row.missingSymbol).length, supplied ? 0 : 1);
      // The intersection entry really calls reduction before its child visits.
      const intersection = presentation.find(row => row.operation === 'getReducedType' && row.event === 'enter'
        && row.inputFlags === 268435456 && row.sequence < string.sequence && row.sequence > diagnostic.enter.presentation);
      assert.ok(intersection, name);
      const reduced = presentation.find(row => row.operation === 'getReducedType' && row.event === 'exit'
        && row.input === intersection.input && row.sequence > string.sequence);
      assert.ok(reduced && !reduced.errorType);
      const node = intervals.find(row => row.enter.operation === 'node' && row.enter.presentation + 1 === intersection.sequence);
      assert.ok(node && node.exit.presentation > reduced.sequence, 'serialization continues after recovered preparation');
      const later = before.displayAcquisitions.slice(string.acquisitions, diagnostic.exit.acquisitions);
      const second = later.filter(row => row.operation === 'getTypeOfSymbol' && row.name === 'second' && row.event === 'exit');
      assert.equal(second.length, 2, `${name}: two native property type reads`);
      assert.ok(second.every(row => row.errorType === !repaired));
      const missingOffset = source.indexOf('MissingLater');
      if (!repaired) {
        const firstMissing = before.displayAcquisitions.findIndex(row => row.operation === 'getTypeFromTypeNode'
          && row.event === 'exit' && row.errorType && row.end === missingOffset + 'MissingLater'.length);
        assert.ok(firstMissing >= 0);
        assert.equal(firstMissing >= string.acquisitions, family === 'missing-member',
          'direct index annotations are checked earlier; lazy receiver annotation is acquired inside diagnostic');
      }
      const summary = intervals.filter(row => row.enter.operation === 'string' && row.enter.sequence > cutoff);
      assert.equal(summary.length, 1);
      assert.equal(summary[0].enter.acquisitions, before.displayAcquisitions.length);
      assert.equal(summary[0].exit.acquisitions, before.displayAcquisitions.length);
      assert.deepEqual(native.displayAcquisitions, before.displayAcquisitions, 'final summary acquires no dependency');
      const codes = [...(supplied ? [] : [2318]), ...(family === 'index' ? [2411] : []),
        ...(repaired ? [] : [2304]), ...(family === 'missing-member' ? [2339] : [])];
      assert.deepEqual(before.diagnosticCodes, codes);
      assert.deepEqual(native.diagnosticCodes, codes);
      const report = api.diagnostics.find(row => row.code === (family === 'index' ? 2411 : 2339));
      assert.ok(report && report.message.includes(`second: ${repaired ? 'boolean' : 'MissingLater'}`));
      const expectedProductAdmission = family === 'index' && repaired && supplied
        ? {outcome: 'found', summary: 'number'}
        : {outcome: 'whole InvalidSemantic failure', primaryReason: family === 'index' && !repaired ? 'UnresolvedSymbol' : 'ErrorType',
          ...(family === 'missing-member' ? {primaryMessage: 'native getTypeOfSymbol consumed a non-value symbol',
            primaryPosition: {line: 2, column: 26}, orderedCauses: [
              ...(supplied ? [] : [
                {reason: 'ErrorType', message: "global type 'String' dependency consumed compiler recovery", start: {line: 2, column: 35}, end: {line: 2, column: 41}},
                {reason: 'UnresolvedSymbol', message: "Cannot find global type 'String'.", location: null},
              ]),
              ...(repaired ? [] : Array.from({length: 2}, () => ({reason: 'UnresolvedSymbol', message: 'cannot find `MissingLater`', start: {line: 1, column: 55}, end: {line: 1, column: 67}}))),
              {reason: 'ErrorType', message: 'property and applicable index signature are absent', start: {line: 2, column: 35}, end: {line: 2, column: 41}},
            ], omittedCauses: null} : {}),
          ...(family === 'index' && !repaired ? {
            primaryMessage: 'cannot find `MissingLater`', primaryFile: file,
            primaryPosition: {line: 2, column: 73}, primaryEnd: {line: 2, column: 85},
            orderedCauses: [
              {reason: 'UnresolvedSymbol', message: 'cannot find `MissingLater`', start: {line: 2, column: 73}, end: {line: 2, column: 85}},
              ...(supplied ? [] : [
                {reason: 'ErrorType', message: "global type 'String' dependency consumed compiler recovery", start: {line: 2, column: 34}, end: {line: 2, column: 112}},
                {reason: 'UnresolvedSymbol', message: "Cannot find global type 'String'.", location: null},
              ]),
              ...Array.from({length: 2}, () => ({reason: 'UnresolvedSymbol', message: 'cannot find `MissingLater`', start: {line: 2, column: 73}, end: {line: 2, column: 85}})),
            ], omittedCauses: null,
          } : {}),
        };
      fs.writeFileSync(path.join(output, `${name}.json`), JSON.stringify({name, source, config,
        request, observedRequest: {...request, inspectDiagnosticContinuation: true}, native, plain, api,
        phaseEvidence: {initialization, diagnostic, intersection, reduced, string, laterAcquisitions: later,
          queryNesting: {query, expression},
          finalSummary: summary[0], finalSummaryAcquisitions: 0}, expectedProductAdmission}, null, 2)+'\n');
    }
  }
});
