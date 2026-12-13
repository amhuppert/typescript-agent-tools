import {give, list} from "./outside";

// Array patterns receive the iterated array's elements, index-insensitive:
// every element of the pattern may hold every element of the array.
const first = {tag: "first"};
const second = {tag: "second"};
const pair = [first, second];
const [a, b] = pair;
const fromA = a;
const fromB = b;
const holed = {tag: "holed"};
const [, afterHole] = [first, holed];
const fromHole = afterHole;

// A default runs only where the position gives undefined.
const fallback = {tag: "fallback"};
const [missing = fallback] = [] as object[];
const fromMissing = missing;
const unused = {tag: "unused"};
const [present = unused] = [{tag: "present"}];
const fromPresent = present;

// Nested array and object patterns, and an array pattern in an object one.
const inner = {tag: "inner"};
const [[nested]] = [[inner]];
const fromNested = nested;
const idValue = {tag: "idValue"};
const [{id}] = [{id: idValue}];
const fromId = id;
const {list: [listed]} = {list: [{tag: "listed"}]};
const fromListed = listed;

// A parameter pattern, and an assignment pattern with a member target.
const pv = {tag: "pv"};
function take([p]: object[]) {
  const gotP = p;
}
take([pv]);
let assigned: any;
const holder: any = {};
const av = {tag: "av"};
[assigned, holder.slot] = [av, av];
const fromAssigned = assigned;
const fromMember = holder.slot;

// An array rest is a new array of the remaining elements.
const h = {tag: "h"};
const t = {tag: "t"};
const [head, ...tail] = [h, t];
const fromHead = head;
const fromTail = tail[0];

// An array spread adds the operand's elements to the literal.
const sa = {tag: "sa"};
const sy = {tag: "sy"};
const xs = [sa];
const merged = [...xs, sy];
const fromMerged = merged[0];

// for…of over an array, with a plain, an object-pattern, an array-pattern
// and an assignment head.
const iv = {tag: "iv"};
const items = [iv];
for (const item of items) {
  const gotItem = item;
}
const rowId = {tag: "rowId"};
const rows = [{id: rowId}];
for (const {id: rid} of rows) {
  const gotRow = rid;
}
const kv = {tag: "kv"};
const vv = {tag: "vv"};
for (const [key, value] of [[kv, vv]]) {
  const gotKey = key;
  const gotValue = value;
}
let target: any;
for (target of items) {
}
const fromTarget = target;

// A tuple a function returns, destructured by its caller.
const lo = {tag: "lo"};
const hi = {tag: "hi"};
function split() {
  return [lo, hi];
}
const [low, high] = split();
const fromLow = low;
const fromHigh = high;

// An external iterable: the iteration is a located unknown.
const held = {tag: "held"};
give(held);
const [gotOutside] = list();
export {};
