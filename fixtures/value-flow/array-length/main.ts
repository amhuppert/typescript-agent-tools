// @ts-nocheck
export {};
const payload = {tag: "payload"};
const unused = {tag: "unused"};
const holder: any = {};
const operand = {payload, valueOf() { holder.numeric = this.payload; return 0; }};
const stringOperand = {payload, valueOf() { return {}; }, toString() { holder.string = this.payload; return '0'; }};
const symbolOperand = {payload, [Symbol.toPrimitive](hint) { holder.symbol = this.payload; holder.hint = hint; return 0; }};
const idleOperand = {payload: unused, valueOf() { holder.idle = this.payload; return 0; }};
const arr: any = [payload];
const assigned = arr.length = operand;
arr.length = stringOperand;
arr.length = symbolOperand;
const plain: any = {};
plain.length = idleOperand;
arr.length = 0;
const gotNumeric = holder.numeric;
const gotString = holder.string;
const gotSymbol = holder.symbol;
const gotIdle = holder.idle;
const gotHint = holder.hint;
const lengthRead = arr.length;
const moved: any = [];
const home = { put(value) { super.length = value; } };
moved.put = home.put;
const movedOperand = {payload, valueOf() { holder.moved = this.payload; return 0; }};
moved.put(movedOperand);
const movedPayload = holder.moved;
const defined: any = [];
const definedOperand = {payload, valueOf() { holder.defined = this.payload; return 0; }};
class Base { constructor() { return defined; } }
class Child extends Base { length = definedOperand; }
try { new Child(); } catch (error) {}
const definedPayload = holder.defined;
