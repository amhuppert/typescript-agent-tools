export {};
const payload = {tag: "payload"};
let baseGot; let keyGot; let converted; let nestedGot;
const box = {item: payload};
function base(value) {baseGot = value; return box;}
const key = {payload, toString() {converted = this.payload; return 'item';}};
function keyValue(value) {keyGot = value; return key;}
const result = delete base(payload)[keyValue(payload)];
const nested = {payload, get item() {nestedGot = this.payload; return {deep: this.payload};}};
const nestedResult = delete nested.item.deep;
