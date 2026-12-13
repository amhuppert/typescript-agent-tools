export {};

// Fixed arguments bind their parameters; extra arguments enter the rest
// array's elements, and the binding holds the array.
const head = {tag: "head"};
const second = {tag: "second"};
const third = {tag: "third"};
function split(first: object, ...tail: any[]) {
  const fixed = first;
  const extra = tail[1];
  return tail;
}
const all = split(head, second, third);
const fromAll = all[0];
split(head);

// Calls share one rest array per function; two functions never share one.
const one = {tag: "one"};
const two = {tag: "two"};
const other = {tag: "other"};
function gather(...items: any[]) {
  return items;
}
function collect(...items: any[]) {
  return items;
}
const fromOne = gather(one)[0];
const fromTwo = gather(two)[0];
const fromOther = collect(other)[0];

// An erased this parameter takes no argument; a default keeps its fixed
// parameter.
const given = {tag: "given"};
const spare = {tag: "spare"};
const fallback = {tag: "fallback"};
function withThis(this: unknown, value: object, ...more: any[]) {
  const thisValue = value;
  const thisExtra = more[0];
}
withThis(given, spare);
function withDefault(value: object = fallback, ...more: any[]) {
  const chosen = value;
  const defaultExtra = more[0];
}
withDefault();
withDefault(given, spare);

// Arrows and function expressions allocate their own rest arrays.
const arrowed = {tag: "arrowed"};
const expressed = {tag: "expressed"};
const viaArrow = ((...arrowItems: any[]) => arrowItems)(arrowed)[0];
const viaExpression = (function (...expressionItems: any[]) {
  return expressionItems[0];
})(expressed);

// Reassignment, a rest array passed as an extra argument, and a callback
// held in a rest array.
const original = {tag: "original"};
const replaced = {tag: "replaced"};
function swap(...swapItems: any[]) {
  swapItems = [replaced];
  return swapItems[0];
}
const swapped = swap(original);
const nested = {tag: "nested"};
function wrap(...wrapItems: any[]) {
  return wrapItems;
}
const deep = wrap(wrap(nested))[0][0];
const argument = {tag: "argument"};
function handle(input: object) {
  const handled = input;
  return handled;
}
function invoke(...handlers: any[]) {
  return handlers[0](argument);
}
const invoked = invoke(handle);
