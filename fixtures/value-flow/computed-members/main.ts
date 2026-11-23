const payload = {tag: "payload"};
const later = {tag: "later"};
const key = "item";
const object = {[key]: payload};
const data = object.item;
const methods = {[key]() { return this.value; }, value: payload};
const method = methods.item();
const accessors = {get [key]() { return this.value; }, set [key](v: any) { this.value = v; }, value: payload};
accessors.item = later;
const getter = accessors.item;
class Base { [key]() { return this.value; } }
const autoKey = "auto";
class Box extends Base { value = payload; static [key] = payload; accessor [autoKey] = payload; }
const instance = new Box();
const inherited = instance.item();
const staticField = Box.item;
instance.auto = later;
const automatic = instance.auto;
let dynamicKey = "item";
dynamicKey = "other";
const dynamicObject = {[dynamicKey]: payload};
const dynamic = dynamicObject.other;
const replacement = {};
class Replacing { constructor() { return replacement; } }
class Derived extends Replacing { [key] = payload; }
new Derived();
const replaced = replacement.item;
const dynamicDescriptor = {get [dynamicKey]() { return payload; }};
const dynamicGetter = dynamicDescriptor.other;
class DynamicAuto { accessor [dynamicKey] = payload; }
const dynamicAuto = new DynamicAuto().other;
const protoObject = {["__proto__"]: payload};
const computedProto = protoObject.__proto__;
const arrayReplacement: any = [];
class ArrayBase { constructor() { return arrayReplacement; } }
const numericKey = 0x10;
class ArrayDerived extends ArrayBase { [numericKey] = payload; }
new ArrayDerived();
const arrayField = arrayReplacement[16];
export {};
