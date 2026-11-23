export {};
const payload = {tag: "payload"};
const re = /x/g;
re.item = payload;
re[1] = payload;
re.lastIndex = payload;
const named = re.item;
const numeric = re[1];
const index = re.lastIndex;
class Base { constructor() { return re; } }
class Derived extends Base { #value = payload; source = payload; static read(v) { return v.#value; } }
const made = new Derived();
const privateValue = Derived.read(re);
const ownSource = re.source;
const movedRe = /m/;
const home = { put(value) { super.source = value; } };
movedRe.put = home.put;
movedRe.put(payload);
const movedSource = movedRe.source;
const classRe = /c/;
class ReplacementBase { constructor() { return classRe; } }
class ReplacementDerived extends ReplacementBase { constructor(value) { super(); super.flags = value; } }
const replacement = new ReplacementDerived(payload);
const classFlags = classRe.flags;
const continuation = {tag: "continuation"};
movedRe.source = continuation;
const movedContinuation = movedRe.source;
classRe.flags = continuation;
const classContinuation = classRe.flags;
const first = {tag: "first"};
const box: any = {};
const proto = { set item(value) { box.ready = this; box.seen = value; } };
function C() {}
C.prototype = proto;
const receiver = new C();
receiver.item = first;
box.ready.item = continuation;
const setterContinuation = box.seen;
