const p = {tag: "first"};
const q = {tag: "second"};
const identity = (x: any) => x;
class Base { constructor() { return D.prototype; } }
class D extends identity(Base) { accessor item = p; }
new D();
const before = D.prototype.item;
D.prototype.item = q;
const after = D.prototype.item;
export {};
