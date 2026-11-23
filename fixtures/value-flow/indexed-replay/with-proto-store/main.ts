export {}; declare function outside(value: any): any;
const payload = {tag: 'payload'};
let receiver: any; let key: any; let target: any;
let captured: any;
function callback(input: any) { captured = input; return receiver; }
const result = target(receiver);
receiver[key] = payload;
outside(callback);
const observed = receiver.item;
receiver = {callback}; key = 'item'; target = outside;
receiver.__proto__ = {};
outside(receiver);
const read = receiver.other;
function local() { const independent = 7; return independent; } local();
