export {};

// sort calls its comparator with two elements and returns the receiver;
// reverse returns the receiver.
const sa = {tag: "sa"};
const sb = {tag: "sb"};
const sortable = [sa, sb];
const sorted = sortable.sort((x, y) => {
  const sortLeft = x;
  const sortRight = y;
  return 0;
});
const fromSorted = sorted[0];
const ra = {tag: "ra"};
const fromReversed = [ra].reverse()[0];

// at, shift, pop and findLast return an element; findIndex and
// findLastIndex call their callbacks with elements.
const aa = {tag: "aa"};
const fromAt = [aa].at(0);
const sh = {tag: "sh"};
const fromShift = [sh].shift();
const po = {tag: "po"};
const fromPop = [po].pop();
const fl = {tag: "fl"};
const fromFindLast = [fl].findLast((x) => x === fl);
const fi = {tag: "fi"};
[fi].findIndex((x) => {
  const gotFindIndex = x;
  return true;
});
const fx = {tag: "fx"};
[fx].findLastIndex((x) => {
  const gotFindLastIndex = x;
  return true;
});

// unshift and splice store their items; splice returns the removed
// elements in a new array.
const un = {tag: "un"};
const unshifted: object[] = [];
unshifted.unshift(un);
const fromUnshift = unshifted[0];
const sp = {tag: "sp"};
const si = {tag: "si"};
const spliced: object[] = [sp];
const removed = spliced.splice(0, 1, si);
const fromRemoved = removed[0];
const fromSpliced = spliced[0];

// A removal can empty an index, so an array pattern's default applies.
const pd = {tag: "pd"};
const emptied = [{tag: "pp"}];
emptied.pop();
const [fromPopDefault = pd] = emptied;

// reduce: the accumulator starts at initialValue (or the first element)
// and takes each callback return; the callback receives the accumulator
// and an element.
const ri = {tag: "ri"};
const re = {tag: "re"};
const rw = {tag: "rw"};
const reduced = [re].reduce((acc, x) => {
  const gotAccumulator = acc;
  const gotReduceElement = x;
  return rw;
}, ri);
const fromReduce = reduced;
const rf = {tag: "rf"};
const fromReduceFirst = [rf].reduce((acc) => acc);

// entries yields pairs of an index and an element.
const en = {tag: "en"};
for (const [, value] of [en].entries()) {
  const gotEntry = value;
}

// Array.from of a Set, a Map, an array and an iterator, with and without
// mapFn (called with each value and an index, thisArg as its this).
const fs = {tag: "fs"};
const fromSet = Array.from(new Set([fs]))[0];
const mk = {tag: "mk"};
const mv = {tag: "mv"};
const pair = Array.from(new Map([[mk, mv]]))[0];
const fromMapKey = pair[0];
const fa = {tag: "fa"};
const fromArray = Array.from([fa])[0];
const fv = {tag: "fv"};
const fromValues = Array.from(new Map([["k", fv]]).values())[0];
// With mapFn the array holds only its returns, for a Map, an array and an
// iterator alike.
const mr = {tag: "mr"};
const fromMapMapped = Array.from(new Map([[mk, mv]]), () => mr)[0];
const ar = {tag: "ar"};
const fromArrayMapped = Array.from([fa], () => ar)[0];
const ir = {tag: "ir"};
const fromIteratorMapped = Array.from(new Map([["k", fv]]).values(), () => ir)[0];
const fm = {tag: "fm"};
const mapThis = {tag: "mapThis"};
const fromMapFn = Array.from(new Set([fm]), function (this: object, v: object, i: number) {
  const gotMapFnValue = v;
  const gotMapFnThis = this;
  return {tag: "mapped"};
}, mapThis)[0];
