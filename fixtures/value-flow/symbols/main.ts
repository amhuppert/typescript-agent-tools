const payload = {tag: "payload"};
const other = {tag: "other"};
const key: typeof Symbol.match = Symbol.match;
const box = {[key]: payload, "Symbol.match": other, [Symbol.iterator]: other};
const data = box[Symbol.match];
const text = box["Symbol.match"];
const methods = {[key]() {return this.value;}, value: payload};
const method = methods[key]();
const descriptors = {get [key]() {return this.value;}, value: payload};
const getter = descriptors[key];
class Base {value = payload; [key]() {return this.value;}}
class Box extends Base {value = payload; static [Symbol.match] = payload; accessor [Symbol.toStringTag] = payload;}
const instance = new Box();
const inherited = instance[key]();
const staticField = Box[key];
const automatic = instance[Symbol.toStringTag];
let dynamicKey: any = Symbol.match; dynamicKey = Symbol.iterator;
const unknownBox: any = {[dynamicKey]: payload};
const unknownStore = unknownBox[Symbol.iterator];
export {};
