export {};
const first = {tag: "first"};
const second = {tag: "second"};
function C(value: any) { this.item = value; return 7; }
const proto = {
  inherited: second,
  read() { return this.item; },
  get pair() { return this.item; },
  set pair(value: any) { this.stored = value; }
};
C.prototype = proto;
const instance = new C(first);
const viaField = instance.item;
const viaMethod = instance.read();
const viaInherited = instance.inherited;
const viaGetter = instance.pair;
const assigned = (instance.pair = second);
const viaSetter = instance.stored;
const prototypeUnchanged = proto.inherited;
function R() { return second; }
const replaced = new R();
