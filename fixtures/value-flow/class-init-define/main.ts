export {};
const first = {tag: "first"};
const second = {tag: "second"};
class Box {
  item = first;
  set item(value: any) { this.seen = value; }
  quiet!;
  set quiet(value: any) { this.quietSeen = value; }
  constructor(public parameter = first) {}
  arrow = () => this.parameter;
  static value = second;
  static name;
  static { const owner = this; this.block = (() => owner.value)(); }
  declare erased: any;
}
const instance = new Box();
instance.quiet = second;
const fromField = instance.item;
const fromSetter = instance.seen;
const fromQuiet = instance.quiet;
const fromQuietSetter = instance.quietSeen;
const fromParameter = instance.parameter;
const fromArrow = instance.arrow();
const fromStatic = Box.value;
const fromBlock = Box.block;
const className = Box.name;
class Proto { __proto__ = first; set __proto__(value: any) { this.saved = value; } }
const proto = new Proto();
const protoStore = proto.saved;
