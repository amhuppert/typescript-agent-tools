export {};
const x = {tag: "A"};
const y = {tag: "B"};
function wrap<T>(v: T) { return v; }
function nested<T>(v: T) { return wrap(v); }
const methods = { wrap<T>(v: T) { return v; } };
const directA = wrap(x);
const directB = wrap(y);
const nestedA = nested(x);
const nestedB = nested(y);
const methodA = methods.wrap(x);
const methodB = methods.wrap(y);
const mappedA = [x].map(wrap)[0];
const mappedB = [y].map(wrap)[0];
