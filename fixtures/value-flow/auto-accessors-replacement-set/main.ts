const p = {tag: "first"};
const q = {tag: "second"};
class Box { static accessor item = p; }
class Base { constructor() { return Box; } }
class Derived extends Base { item = q; }
new Derived();
const got = Box.item;
export {};
