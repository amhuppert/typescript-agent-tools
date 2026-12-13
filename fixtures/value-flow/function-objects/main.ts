export {};
const first = {tag: "first"};
const second = {tag: "second"};
function f(value: any) { return value; }
const g = function other() {};
function read() {
  const receiverPayload = this.item;
  return receiverPayload;
}
const alias = f;
f.item = first;
g.item = second;
f.callback = read;
f[0] = first;
f[1] = second;
f.prototype.item = first;
const viaField = alias.item;
const viaReceiver = alias.callback();
const viaPrototype = f.prototype.item;
const zero = alias[0];
const one = f[1];
const called = alias(first);
const separate = g.item;
const prototype = f.prototype;
const otherPrototype = g.prototype;
const callable = alias;
