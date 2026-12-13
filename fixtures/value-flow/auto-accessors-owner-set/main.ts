const p = {tag: "first"};
const q = {tag: "second"};
class C { accessor [+1] = p; [1] = q; }
const box = new C();
const got = box[1];
export {};
