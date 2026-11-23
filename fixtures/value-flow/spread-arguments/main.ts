export {};

// Arguments before the first spread keep their positions; a spread's
// elements and every later argument may reach each parameter from the count
// of ordinary arguments before them.
const head = {tag: "head"};
const first = {tag: "first"};
const middle = {tag: "middle"};
const last = {tag: "last"};
const items: [any] = [first];
function four(p0: any, p1: any, p2: any, p3: any) {
  const atZero = p0;
  const atOne = p1;
  const atTwo = p2;
  const atThree = p3;
}
four(head, ...items, middle, last);

// An empty spread yields nothing, and the argument after it may be at any
// position.
const after = {tag: "after"};
const none: [] = [];
function pair(left: any, right: any) {
  const leftValue = left;
  const rightValue = right;
}
pair(...none, after);

// Spreads reach fixed parameters and the rest array's elements; the rest
// binding holds only its own array.
const leading = {tag: "leading"};
const spreadOne = {tag: "spreadOne"};
const spreadTwo = {tag: "spreadTwo"};
const trailing = {tag: "trailing"};
const ones: any[] = [spreadOne];
const twos: any[] = [spreadTwo];
function split(start: any, ...others: any[]) {
  const fixed = start;
  const extra = others[0];
  return others;
}
const fromSpreads = split(...ones, ...twos)[0];
const fromLeading = split(leading, ...twos, trailing)[1];

// Aliases, returned arrays and forwarded rest arrays pass their elements, as
// does an element stored after the call's text but before it runs.
const aliased = {tag: "aliased"};
const original = [aliased];
const alias = original;
function viaAlias(value: any) {
  const aliasValue = value;
}
viaAlias(...alias);
const returned = {tag: "returned"};
function makeList() {
  return [returned];
}
function viaReturn(value: any) {
  const returnValue = value;
}
viaReturn(...makeList());
const forwarded = {tag: "forwarded"};
function target(value: any) {
  const forwardValue = value;
}
function forward(...args: any[]) {
  target(...args);
}
forward(forwarded);
const late = {tag: "late"};
const pending: any[] = [];
function later(value: any) {
  const lateValue = value;
}
function runLater() {
  later(...pending);
}
pending[0] = late;
runLater();

// Every function the callee may hold receives the elements, through an
// alias, an array element or an optional call; the call returns its value.
const chosen = {tag: "chosen"};
const called = {tag: "called"};
function onLeft(value: any) {
  const leftSeen = value;
}
function onRight(value: any) {
  const rightSeen = value;
}
let handler = onLeft;
handler(...[chosen]);
handler = onRight;
handler(...[chosen]);
function onCallback(value: any) {
  const callbackSeen = value;
  return callbackSeen;
}
const callbacks = [onCallback];
const echoed = callbacks[0]?.(...[called]);
