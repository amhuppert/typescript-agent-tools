import {install} from "./outside";
const payload = {tag: "payload"};
let captured = {tag: "initial"};
function callback(value: any) { captured = value; }
const box = {callback, payload};
install();
const trigger = box.trigger;
const observed = captured;
