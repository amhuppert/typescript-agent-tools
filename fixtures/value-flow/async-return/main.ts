import {give, tamper} from "./outside";
const original = {tag: "original"};
const replacement = {tag: "replacement"};
const value = {tag: "value"};
const ctor: any = {tag: "ctor"};
const secret = {tag: "secret"};
const swapped = {tag: "swapped"};
let seen: unknown;
async function make() { return original; }
const p: any = make();
p.then = (resolve: any) => resolve(replacement);
async function viaReturn() { return p; }
const thenable = { then(resolve: (x: unknown) => void) { resolve(value); } };
async function makeSpecies() { return 1; }
const species: any = makeSpecies();
ctor.__proto__ = { get [Symbol.species]() { seen = this; return Promise; } };
species.constructor = ctor;
async function relay() { return species; }
give(secret);
const o: any = {};
tamper(o);
async function get() { return o; }
async function makeReplaced() { return original; }
const replaced: any = makeReplaced();
replaced.__proto__ = { then(resolve: any) { resolve(swapped); } };
const copy: any = { ...thenable };
async function main() {
  const fromReturn = await viaReturn();
  const fromThenable = await thenable;
  await relay();
  const observedThis = seen;
  const viaReturnEscaped = await get();
  const viaAwaitEscaped = await o;
  const fromReplaced = await replaced;
  const fromCopy = await copy;
}
await main();
export {};
