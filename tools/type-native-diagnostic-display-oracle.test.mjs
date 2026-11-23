import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {test} from 'node:test';
import {compilerHookOracle,typeOracle} from './type-oracle.mjs';
import {lineStarts,position} from './semantic-oracle.mjs';
const root=fileURLToPath(new URL('../fixtures/types/native-diagnostic-display/',import.meta.url));
const source=fs.readFileSync(path.join(root,'cases.ts'),'utf8');
const expected=JSON.parse(fs.readFileSync(path.join(root,'expected-diagnostics.json'),'utf8'));
const markers=[...source.matchAll(/\/\*#([^*]+)\*\//g)].map(match=>({name:match[1],offset:match.index+match[0].length}));
test('native diagnostic display length and inherited noErrorTruncation govern hidden type dependencies',async t=>{
 const rows=[];
 for(const config of ['tsconfig','true','false','inherited','override','reset']) for(const {name,offset} of markers){
  const at={file:'cases.ts',...position(lineStarts(source),offset)};
  const answer=await typeOracle(path.join(root,config+'.json'),{at,properties:false});
  const hook=await compilerHookOracle(path.join(root,config+'.json'),{operation:'type',at});
  assert.equal(answer.compiler,'7.0.2');assert.equal(answer.summary,hook.summary);
  rows.push({config,name,summary:answer.summary,error:answer.errorType,codes:hook.beforeSummary.diagnosticCodes,failures:hook.beforeSummary.demandFailures});
 }
 fs.mkdirSync('.cc/temp',{recursive:true});fs.writeFileSync('.cc/temp/types-diagnostic-display-native.json',JSON.stringify(rows,null,2));
 t.diagnostic(JSON.stringify(rows));
 for(const row of rows){assert.deepEqual(row.codes,expected[`${row.config}/${row.name}`],`${row.config}/${row.name}/diagnostic dependencies`);assert.equal(row.summary,'number');assert.equal(row.error,false);assert.deepEqual(row.failures,[]);}
});

test('diagnostic Index origins keep their target visit and its child demands', async () => {
 const originSource=fs.readFileSync(path.join(root,'origins.ts'),'utf8');
 const spellings={interface:'keyof KeyInterface',class:'keyof KeyClass',alias:'keyof KeyAlias',
  child:'keyof KeyGeneric<never>',recovery:'keyof KeyGeneric<{ hidden: Missing_originChild; }>'};
 const rows=[];
 for(const marker of originSource.matchAll(/\/\*#([^*]+)\*\//g)) {
  const name=marker[1];
  const at={file:'origins.ts',...position(lineStarts(originSource),marker.index+marker[0].length)};
  const config=path.join(root,'origins.json');
  const api=await typeOracle(config,{at,properties:false,diagnostics:true});
  const native=await compilerHookOracle(config,{at,inspectDiagnosticCache:true});
  assert.equal(native.compiler,'7.0.2');assert.equal(api.compiler,'7.0.2');
  assert.deepEqual([native.summary,native.errorType,api.summary,api.errorType],['number',false,'number',false]);
  assert.deepEqual(native.beforeSummary.diagnosticCodes,name==='recovery'?[2304,2411]:[2411]);
  assert.deepEqual(native.demandFailures,[]);
  // Public API diagnostic text is a separate checker observation. The hook's
  // selected prelude below proves that the child acquisition is diagnostic work.
  const diagnostic=api.diagnostics.find(d=>d.code===2411 && d.location.start.line===at.line);
  assert.equal(diagnostic?.message,`Property 'value' of type '${spellings[name]}' is not assignable to 'string' index type 'number'.`);
  const events=native.beforeSummary.displayEvents ?? [];
  assert.ok(events.some(e=>e.event==='track' && e.name===({interface:'KeyInterface',class:'KeyClass',alias:'KeyAlias'}[name] ?? 'KeyGeneric')));
  const errors=(native.beforeSummary.displayAcquisitions ?? []).filter(e=>e.errorType);
  if(name==='recovery') {
   assert.ok(errors.some(e=>e.operation==='getTypeOfSymbol' && e.name==='hidden'));
   assert.ok(errors.every(e=>e.cacheEvents>0),'recovery begins after diagnostic serialization starts');
  } else assert.deepEqual(errors,[]);
  rows.push({name,at,diagnostic,native});
 }
 assert.equal(rows.length,5);
 fs.mkdirSync('.cc/temp',{recursive:true});
 fs.writeFileSync('.cc/temp/types-diagnostic-origin-native.json',JSON.stringify(rows,null,2)+'\n');
});
