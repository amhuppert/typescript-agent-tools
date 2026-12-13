import {live as imported} from "./live";
const first = {tag: "A"};
const second = {tag: "B"};
const constant = first;
let changing = first;
changing = second;
const fromImport = imported;
function identity(value: unknown) { return value; }
const resultA = identity(first);
const resultB = identity(second);
const computed = first === second;
const wrapped = (first as unknown)! satisfies unknown;
const chosen = true ? first : second;
let empty: unknown;
function noReturn() {}
const absentReturn = noReturn();
function local() { const duplicate = first; return duplicate; }
const duplicate = second;
export function usedExport(input: unknown) { return input; }
const exportedResult = usedExport(first);
type OnlyType = {member: unknown};
interface OnlyInterface { member: unknown }
