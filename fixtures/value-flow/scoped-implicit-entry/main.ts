import {install, retain, invoke} from "./outside";
const payload = {tag: "payload"};
let captured: any;
function callback(input: any) { captured = input; }
const list = [callback, payload];
install();
function take(...values: any[]) { const received = values[0]; }
take(...list);
const observed = captured;
const membership = 'probe' in list;
const savedPayload = {tag: "saved"};
let saved: any;
function savedCallback(input: any) { saved = input; }
retain({savedCallback, savedPayload});
invoke();
const savedObserved = saved;
