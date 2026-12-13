const first = {tag: "first"};
const second = {tag: "second"};
const key = "item";
const box: any = {item: first};
const singleton = box[key];
let changing = "item";
changing = "other";
box[changing] = second;
const dynamic = box[changing];
const exact = box.other;
const numeric = 0;
const array: any = [first];
array[numeric] = second;
const element = array[numeric];
class Replacement {}
class Base { constructor() { return Replacement; } }
class Derived extends Base { name = first; }
const nameKey = "name";
const oldName = (Replacement as any).name;
new Derived();
const lateName = (Replacement as any)[nameKey];
function Constructor() {}
const ctor: any = Constructor;
ctor[("prototype")] = {item: first};
const constructedPrototype = new ctor().item;
class Child extends ctor { read() { return super.item; } }
const inheritedPrototype = new Child().item;
const superPrototype = new Child().read();
export {};
