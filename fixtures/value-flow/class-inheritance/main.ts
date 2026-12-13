export {};
const first = {tag: "first"};
const second = {tag: "second"};
class Base {
  constructor(public item: any) {}
  read() { return this.item; }
  get value() { return this.item; }
  set value(v: any) { this.saved = v; }
  static item = second;
  static read() { return this.item; }
  static get value() { return this.item; }
  static set value(v: any) { this.saved = v; }
}
class Middle extends Base {}
class Derived extends Middle {
  constructor(item: any) { super(item); }
  own = second;
  read() { return (() => super.read())(); }
  get() { return super.value; }
  put(v: any) { super.value = v; super.ownStore = v; }
  static item = first;
  static field = super.read();
  static { super.value = this.item; this.block = (() => super.value)(); }
}
const instance = new Derived(first);
instance.put(second);
const method = instance.read();
const getter = instance.get();
const setter = instance.saved;
const stored = instance.ownStore;
const ownField = instance.own;
const staticField = Derived.field;
const staticBlock = Derived.block;
const staticSetter = Derived.saved;
const replacement = {};
class Replacing { base = first; constructor() { return replacement; } }
class Replaced extends Replacing { initialized = second; }
const made = new Replaced();
const fromReplacement = replacement.initialized;
const absent = replacement.base;
