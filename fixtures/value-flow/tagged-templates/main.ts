export {};

// A tag receives the strings array first, then its substitutions unchanged;
// the call's value is what the tag returns.
const first = {tag: "first"};
const second = {tag: "second"};
function pair(strings: any, left: any, right: any) {
  const leftValue = left;
  const rightValue = right;
  return right;
}
const returned = pair`a${first}b${second}c`;

// Substitutions past the fixed parameters are the rest array's elements.
const extraOne = {tag: "extraOne"};
const extraTwo = {tag: "extraTwo"};
function collect(strings: any, ...values: any[]) {
  const collected = values[1];
  return values;
}
const gathered = collect`${extraOne}${extraTwo}`[0];

// An alias and every function a binding may hold are ordinary tags.
const shared = {tag: "shared"};
function onLeft(strings: any, value: any) {
  const leftSeen = value;
  return value;
}
function onRight(strings: any, value: any) {
  const rightSeen = value;
  return value;
}
const alias = onLeft;
let handler = onLeft;
alias`${shared}`;
handler = onRight;
const handled = handler`x${shared}`;

// One strings array and one raw array per site, shared by every execution
// of the site; an invalid escape's cooked piece is undefined.
function pieces(strings: any) {
  const stringsArray = strings;
  const rawArray = strings.raw;
  const cooked = strings[0];
  const rawPiece = strings.raw[0];
  return strings;
}
function render() {
  return pieces`one\unicode`;
}
const rendered = render();
const renderedAgain = render();
const valid = pieces`two`;

// Spreading the raw array passes its pieces.
function receive(piece: any) {
  const spreadPiece = piece;
}
function spreadRaw(strings: any) {
  receive(...strings.raw);
}
spreadRaw`s${0}t`;
