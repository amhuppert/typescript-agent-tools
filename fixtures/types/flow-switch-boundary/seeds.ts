export function switchTrue(x: number) {
    let arr = [];
    switch (true) {
        case x > 0: arr.push(1); break;
        default: arr.push("s");
    }
    return /*#switchTrue*/arr;
}

export function switchTypeof() {
    let arr = [];
    arr.push(1);
    switch (typeof arr) { case "object": arr.push("s"); }
    return /*#switchTypeof*/arr;
}

export function switchSelf() {
    let arr = [];
    arr.push(1);
    switch (arr) { case undefined: break; }
    return /*#switchSelf*/arr;
}

