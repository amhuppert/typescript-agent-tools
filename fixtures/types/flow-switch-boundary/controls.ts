// Neighboring controls: same switch operations, no evolving incoming value.
export function annotatedSelf() {
    let arr: number[] = []; arr.push(1);
    switch (arr) { case undefined: break; }
    return /*#annotatedSelf*/arr;
}
export function annotatedTypeof() {
    let arr: (number | string)[] = []; arr.push(1);
    switch (typeof arr) { case "object": arr.push("s"); }
    return /*#annotatedTypeof*/arr;
}
export function finalizedSelf() {
    let arr = [1];
    switch (arr) { case undefined: break; }
    return /*#finalizedSelf*/arr;
}
export function finalizedTypeof() {
    let arr = [1];
    switch (typeof arr) { case "object": arr.push(2); }
    return /*#finalizedTypeof*/arr;
}
