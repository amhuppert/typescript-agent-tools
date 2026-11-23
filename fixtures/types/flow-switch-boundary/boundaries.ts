declare const other: any; declare const dead: never; declare const witness: string;
export function selfEmpty() {let arr=[]; arr.push(1); switch(arr) {} return /*#selfEmpty*/arr;}
export function selfDefault() {let arr=[]; arr.push(1); switch(arr) {default: break;} return /*#selfDefault*/arr;}
export function selfNumber() {let arr=[]; arr.push(1); switch(arr) {case 1: break;} return /*#selfNumber*/arr;}
export function selfAny() {let arr=[]; arr.push(1); switch(arr) {case other: break;} return /*#selfAny*/arr;}
export function selfNever() {let arr=[]; arr.push(1); switch(arr) {case dead: break;} return /*#selfNever*/arr;}
export function typeofEmpty() {let arr=[]; arr.push(1); switch(typeof arr) {} return /*#typeofEmpty*/arr;}
export function typeofDefault() {let arr=[]; arr.push(1); switch(typeof arr) {default: break;} return /*#typeofDefault*/arr;}
export function typeofNonliteral() {let arr=[]; arr.push(1); switch(typeof arr) {case witness: arr.push("s");} return /*#typeofNonliteral*/arr;}
export function typeofString() {let arr=[]; arr.push(1); switch(typeof arr) {case "string": break;} return /*#typeofString*/arr;}
export function typeofUnknown() {let arr=[]; arr.push(1); switch(typeof arr) {case "host": break;} return /*#typeofUnknown*/arr;}
export function typeofEmptyString() {let arr=[]; arr.push(1); switch(typeof arr) {case "": break;} return /*#typeofEmptyString*/arr;}
export function readLocations() {
    let /*#declaration*/arr = []; arr.push(1);
    switch (/*#discriminant*/arr) { case undefined: /*#branch*/arr; break; }
    return /*#post*/arr;
}
export function typeofLocations() {
    let /*#typeofDeclaration*/arr = []; arr.push(1);
    switch (typeof /*#typeofDiscriminant*/arr) { case "object": /*#typeofBranch*/arr; break; }
    return /*#typeofPost*/arr;
}
