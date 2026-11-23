export {};

// Aliases share one allocated object's field.
const payload = {tag: "payload"};
const box = {item: payload};
const alias = box;
const read = alias.item;

// Two objects with the same key keep separate fields.
const left = {tag: "left"};
const right = {tag: "right"};
const leftBox = {item: left};
const rightBox = {item: right};
const fromLeft = leftBox.item;
const fromRight = rightBox.item;

// A read written before a store still sees the stored value.
const early = {tag: "early"};
const later = {tag: "later"};
const lateBox = {item: early};
function readLate() {
  const lateRead = lateBox.item;
  return lateRead;
}
lateBox.item = later;
const lateResult = readLate();

// A store through a parameter reaches the argument's object.
const initial = {tag: "initial"};
const stored = {tag: "stored"};
const target = {item: initial};
function put(receiver: {item: object}, value: object) {
  receiver.item = value;
}
put(target, stored);
const fromPut = target.item;

// One read with alternative receivers.
const first = {tag: "first"};
const second = {tag: "second"};
const firstBox = {item: first};
const secondBox = {item: second};
function itemOf(container: {item: object}) {
  const got = container.item;
  return got;
}
const viaFirst = itemOf(firstBox);
const viaSecond = itemOf(secondBox);

// A store through a conditional receiver.
const kept = {tag: "kept"};
const shared = {tag: "shared"};
const chosenBox = {item: kept};
const otherBox = {item: kept};
const either = true ? chosenBox : otherBox;
either.item = shared;
const fromChosen = chosenBox.item;
const fromOther = otherBox.item;

// A nested object written after it was nested.
const deep = {tag: "deep"};
const inner: {deep?: object} = {};
const outer = {inner: inner};
inner.deep = deep;
const deepRead = outer.inner.deep;

// A recursive link.
const ringPayload = {tag: "ring"};
const ring: any = {payload: ringPayload, next: ringPayload};
ring.next = ring;
const looped = ring.next.next.payload;
let cursor: any = ring;
cursor = cursor.next;
const cursorPayload = cursor.payload;

// Logical assignments keep the old value and may store the new one.
const fallback = {tag: "fallback"};
const original = {tag: "original"};
const replacement = {tag: "replacement"};
const logical: {maybe: object | null; either: object; both: object} = {maybe: null, either: original, both: original};
logical.maybe ??= fallback;
logical.either ||= replacement;
logical.both &&= replacement;
const maybeRead = logical.maybe;
const eitherRead = logical.either;
const bothRead = logical.both;

// A shorthand property.
const shortPayload = {tag: "short"};
const shorthand = {shortPayload};
const fromShorthand = shorthand.shortPayload;

// Exact property names.
const quoted = {tag: "quoted"};
const escaped = {tag: "escaped"};
const numeric = {tag: "numeric"};
const hex = {tag: "hex"};
const computed = {tag: "computed"};
const negative = {tag: "negative"};
const zero = {tag: "zero"};
const upper = {tag: "upper"};
const lower = {tag: "lower"};
const names = {"quoted key": quoted, "\u0065scaped": escaped, 1.50: numeric, 0x10: hex, ["computed"]: computed, [-1]: negative, [-0]: zero, Case: upper, case: lower};
const readQuoted = names["quoted key"];
const readEscaped = names.\u0065scaped;
const readNumeric = names[1.5];
const readNumericText = names["1.5"];
const readHex = names[16];
const readComputed = names.computed;
const readNegative = names["-1"];
const readZero = names[0];
const readUpper = names.Case;
const readLower = names.case;

// An absent key is implicitly undefined.
const optional: {item: object; extra?: object} = {item: payload};
const quiet = optional.extra;

// A function stored in a field and called through it.
const argument = {tag: "argument"};
function handle(input: object) {
  const handled = input;
  return handled;
}
const handlers = {run: handle};
const handledResult = handlers.run(argument);

// One allocation site, two calls: one field.
const madeA = {tag: "madeA"};
const madeB = {tag: "madeB"};
function wrap(value: object) {
  return {wrapped: value};
}
const wrapA = wrap(madeA);
const wrapB = wrap(madeB);
const unwrapA = wrapA.wrapped;
