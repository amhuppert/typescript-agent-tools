import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {test} from 'node:test';
import {loadSemanticApi, lineStarts, position} from './semantic-oracle.mjs';
import {typeOracle} from './type-oracle.mjs';
import {scratchPath} from './harness-scratch.mjs';

const root=fileURLToPath(new URL('../fixtures/types/graph-inferred-constraint/',import.meta.url));
test('native inferred constraint consumes a getter after its parameter header',async()=>{
 const native=await loadSemanticApi();
 assert.equal(native.version,'7.0.2');
 const rows=[];
 for(const config of ['tsconfig.json','loose.json','exact.json']) {
  const file=path.join(root,config), api=new native.API({tsserverPath:native.binary,cwd:root});
  let snapshot;
  try {
   snapshot=api.updateSnapshot({openProject:file});
   const project=snapshot.getProject(file),checker=project.checker;
   const source=project.program.getSourceFile(path.join(root,'cases.ts'));
   const token=native.getTokenAtPosition(source,source.text.indexOf('/*#query*/')+'/*#query*/'.length);
   const describe=type=>({summary:checker.typeToString(type),errorType:type.isErrorType()});
   const type=checker.getDeclaredTypeOfSymbol(checker.getSymbolAtLocation(token));
   const before=describe(type),constraint=checker.getConstraintOfTypeParameter(type);
   assert.ok(constraint);
   rows.push({config,before,constraint:describe(constraint),after:describe(type)});
  } finally {try{snapshot?.dispose();}finally{api.close();}}
 }
 fs.writeFileSync(scratchPath('graph-inferred-constraint-native.json'),JSON.stringify(rows,null,2));
 for(const row of rows){
  assert.deepEqual(row.before,{summary:'U',errorType:false});
  assert.deepEqual(row.constraint,{summary:'string | 0',errorType:false});
  assert.deepEqual(row.after,row.before);
 }
});
// The getter's narrowed `external` read, each profile in its own session: the
// answer capability F's migration of tests/type_graph_inferred_constraint.rs cites.
test('native narrowed getter read behind the constraint',async()=>{
 const source=fs.readFileSync(path.join(root,'cases.ts'),'utf8');
 const at={file:'cases.ts',...position(lineStarts(source),source.indexOf('return external')+'return '.length)};
 for(const config of ['tsconfig.json','loose.json','exact.json']) {
  const answer=await typeOracle(path.join(root,config),{at,properties:false});
  assert.equal(answer.compiler,'7.0.2');
  assert.deepEqual([answer.kind,answer.summary,answer.errorType],['expression','string',false],config);
 }
});
