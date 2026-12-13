// One rule for object and array patterns (O1). A member target of an object
// destructuring assignment is written only: its selection holds what is
// assigned, and its setter runs.
const pv = {tag: "pv"};
const holder: {p?: object; q?: object} = {};
({k: holder.p} = {k: pv});
const fromP = holder.p;
const ev = {tag: "ev"};
({k: holder["q"]} = {k: ev});
const fromQ = holder.q;
const gv = {tag: "gv"};
const watched = {
  set w(value: object) {
    const setTo = value;
  },
};
({k: watched.w} = {k: gv});

// A key whose value is undefined binds its default, never the undefined, in a
// declaration, a parameter, an assignment, a shorthand and a nested pattern.
const nothing = void 0;
const od = {tag: "od"};
const {only = od} = {only: nothing};
const fromOnly = only;
const pd = {tag: "pd"};
function param({given = pd}: {given?: object}) {
  const fromGiven = given;
}
param({given: nothing});
const ad = {tag: "ad"};
let assigned: object;
({a: assigned = ad} = {a: nothing});
const fromAssigned = assigned;
const sd = {tag: "sd"};
let short: object;
({short = sd} = {short: nothing});
const fromShort = short;
const nd = {tag: "nd"};
const {outer: {inner = nd}} = {outer: {inner: nothing}};
const fromInner = inner;

// A key that may hold a defined value as well binds it beside the default.
const mv = {tag: "mv"};
const md = {tag: "md"};
function pick({m = md}: {m?: object}) {
  const fromM = m;
}
pick({m: nothing});
pick({m: mv});
export {};
