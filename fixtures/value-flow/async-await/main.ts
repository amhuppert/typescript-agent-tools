const original = {tag: "original"};
const replacement = {tag: "replacement"};
const inner = {tag: "inner"};
const plain = {tag: "plain"};
const gt = {tag: "gt"};
function empty() {}
let seenThen: unknown;
(gt as any).__proto__ = { get then() { seenThen = this; return empty(); } };
async function make() { return original; }
const p: any = make();
p.then = (resolve: any) => resolve(replacement);
async function viaAwait() {
  const awaited = await p;
  return awaited;
}
async function g() { return inner; }
async function f() { return g(); }
function h() { return g(); }
async function main() {
  const fromAwait = await viaAwait();
  const viaAsync = await f();
  const viaPlain = await h();
  const gotPlain = await plain;
  const gotGetter = await gt;
  const observedGetter = seenThen;
}
await main();
export {};
