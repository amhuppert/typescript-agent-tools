export {};
const first = {tag: "first"};
const second = {tag: "second"};
class Box {
  constructor(value: any) { this.item = value; }
  read() { return this.item; }
  get pair() { return this.item; }
  set pair(value: any) { this.stored = value; }
  static read() { return this.item; }
  static get pair() { return this.item; }
  static set pair(value: any) { this.stored = value; }
}
const instance = new Box(first);
Box.item = second;
const viaField = instance.item;
const viaMethod = instance.read();
const viaGetter = instance.pair;
instance.pair = second;
const viaSetter = instance.stored;
const viaStaticMethod = Box.read();
const viaStaticGetter = Box.pair;
Box.pair = first;
const viaStaticSetter = Box.stored;
class Replacement { constructor() { return second; } }
const replaced = new Replacement();
