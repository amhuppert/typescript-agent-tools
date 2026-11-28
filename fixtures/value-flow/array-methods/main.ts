import {ident} from "./outside";

// push: each argument, a spread's elements included, joins the receiver's
// elements, index-insensitive.
const pa = {tag: "pa"};
const pb = {tag: "pb"};
const extra = [pb];
const pushed: object[] = [];
pushed.push(pa, ...extra);
const fromPushed = pushed[1];
const lp = {tag: "lp"};
const looped: object[] = [];
for (const each of [lp]) {
  looped.push(each);
}
const fromLooped = looped[0];

// map with an arrow, a function reference and a method reference with
// thisArg: the callback is called with an element, its index and the
// receiver, and thisArg as its this.
const ma = {tag: "ma"};
const mapped = [ma].map((x) => (x === ma ? {tag: "wrapped"} : x));
const fromMapped = mapped[0];
const fa = {tag: "fa"};
function seeAll(v: object, i: number, all: object[]) {
  const gotElement = v;
  const gotReceiverItem = all[0];
  return v;
}
const fromReference = [fa].map(seeAll)[0];
const ta = {tag: "ta"};
const owner = {tag: "owner"};
const methods = {
  pick(this: object, v: object) {
    const self = this;
    return v;
  },
};
const fromThis = [ta].map(methods.pick, owner)[0];

// The other callback methods.
const fl = {tag: "fl"};
const fromFilter = [fl].filter((x) => x === fl)[0];
const fd = {tag: "fd"};
const fromFind = [fd].find((x) => x === fd);
const fe = {tag: "fe"};
[fe].forEach((x) => {
  const gotEach = x;
});
const so = {tag: "so"};
[so].some((x) => {
  const gotSome = x;
  return true;
});
const ev = {tag: "ev"};
[ev].every((x) => {
  const gotEvery = x;
  return true;
});
const fm = {tag: "fm"};
const fromFlatMap = [fm].flatMap((x) => [x])[0];

// slice and flat return a new array of the receiver's elements, flat one
// level flatter; a chain follows each new array.
const sl = {tag: "sl"};
const fromSlice = [sl].slice(0)[0];
const ft = {tag: "ft"};
const fromFlat = [[ft]].flat()[0];
const ch = {tag: "ch"};
const fromChain = [ch].filter((x) => x === ch).map((x) => x)[0];

// Value-free methods carry nothing and let nothing escape.
const inc = {tag: "inc"};
const incs = [inc];
incs.includes(inc);
incs.indexOf(inc);
incs.join(",");
const fromIncs = incs[0];

// A callback that is not a project function is a call to external code.
const oa = {tag: "oa"};
const fromOutside = [oa].map(ident)[0];
export {};
