const p = {tag: "first"};
const q = {tag: "second"};
let seen0: any;
class C0 { accessor [+1] = (p); set [1](value: any) { seen0 = value; } }
const box0 = new C0();
box0[1] = q;
const got0 = box0[1];
const written0 = seen0;
let seen1: any;
class C1 { static accessor [+1] = p; static set [1](value: any) { seen1 = value; } }
const box1 = new C1();
C1[1] = q;
const got1 = C1[1];
const written1 = seen1;
let seen2: any;
class C2 { accessor [-0] = (p); set [0](value: any) { seen2 = value; } }
const box2 = new C2();
box2[0] = q;
const got2 = box2[0];
const written2 = seen2;
let seen3: any;
class C3 { static accessor [-0] = p; static set [0](value: any) { seen3 = value; } }
const box3 = new C3();
C3[0] = q;
const got3 = C3[0];
const written3 = seen3;
export {};
