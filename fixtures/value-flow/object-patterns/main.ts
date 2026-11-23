import {give, store} from "./outside";

// Object patterns read each key on the matched value: shorthand, renamed,
// nested, computed and getter keys.
const short = {tag: "short"};
const renamed = {tag: "renamed"};
const nested = {tag: "nested"};
const keyed = {tag: "keyed"};
const gotten = {tag: "gotten"};
const key = "k";
const source = {s: short, r: renamed, n: {inner: nested}, k: keyed, get g() { return gotten; }};
const {s, r: renamedName, n: {inner}, [key]: viaKey, g} = source;
const fromShort = s;
const fromRenamed = renamedName;
const fromNested = inner;
const fromKey = viaKey;
const fromGetter = g;

// A parameter pattern, and an assignment pattern with a member target.
const pv = {tag: "pv"};
const rv = {tag: "rv"};
function take({p, q: {r}}: any) {
  const gotP = p;
  const gotR = r;
}
take({p: pv, q: {r: rv}});
let assigned: any;
const holder: any = {};
const av = {tag: "av"};
const mv = {tag: "mv"};
({assigned, member: holder.slot} = {assigned: av, member: mv});
const fromAssigned = assigned;
const fromMember = holder.slot;

// A default applies only where the read gives undefined.
const fallback = {tag: "fallback"};
const unused = {tag: "unused"};
const {missing = fallback} = source as any;
const fromMissing = missing;
const {present = unused} = {present: {tag: "kept"}};
const fromPresent = present;

// Object rest: the own properties the pattern does not name, getters invoked.
const restKept = {tag: "restKept"};
const restSecret = {tag: "restSecret"};
const lazy = {tag: "lazy"};
const {secret, ...rest} = {secret: restSecret, kept: restKept, get lazy() { return lazy; }};
const viaRest = rest.kept;
const viaRestLazy = rest.lazy;
const noSecret = (rest as any).secret;
const fromSecret = secret;

// Object spread defines own data: an own "__proto__" key stays a field.
const own = {tag: "own"};
const inheritedPayload = {tag: "inheritedPayload"};
const proto = {inherited: inheritedPayload};
const spreadSource = {own, ["__proto__"]: proto};
const copy = {...spreadSource};
const viaOwn = copy.own;
const viaInherited = (copy as any).inherited;
const spreadLazy = {tag: "spreadLazy"};
const lazySource = {get late() { return spreadLazy; }};
const lazyCopy = {...lazySource};
const viaLate = lazyCopy.late;

// P39: external code stores a value it holds into an escaped object.
const held = {tag: "held"};
const escaped: any = {};
give(held);
store(escaped);
const escapedCopy = {...escaped};
const viaEscaped = escapedCopy.added;
const {...restOfEscaped} = escaped;
const viaRestOfEscaped = restOfEscaped.added;
export {};
