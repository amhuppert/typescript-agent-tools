// checkIdentifier's definite-assignment branch for captured and uncaptured
// let, and declared types that option profiles change (catch variables and
// unchecked element access).
export {};

export function letUncaptured() {
    let x: number;
    return /*#letUncaptured*/x;
}

export function letOneBranch(c: boolean) {
    let x: number;
    if (c) x = 1;
    return /*#letOneBranch*/x;
}

export function letAssigned() {
    let x: number;
    x = 1;
    return /*#letAssigned*/x;
}

export function letCapturedAssignedLater() {
    let x: number;
    const read = () => /*#letCapturedAssignedLater*/x;
    x = 1;
    return read;
}

export function letCapturedNeverAssigned() {
    let x: number;
    const read = () => /*#letCapturedNeverAssigned*/x;
    return read;
}

export function letCapturedPast() {
    let x: string | number;
    x = "s";
    const read = () => /*#letCapturedPast*/x;
    return read;
}

export function letDefinite() {
    let x!: number;
    return /*#letDefinite*/x;
}

export function letUnionUndefined() {
    let x: number | undefined;
    return /*#letUnionUndefined*/x;
}

export function letAny() {
    let x: any;
    return /*#letAny*/x;
}

export function catchTruthy() {
    try {
    } catch (e) {
        if (e) return /*#catchTruthy*/e;
    }
}

export function catchTypeof() {
    try {
    } catch (e) {
        if (typeof e === "string") return /*#catchTypeof*/e;
    }
}

export function catchAssigned() {
    try {
    } catch (e) {
        e = 1;
        return /*#catchAssigned*/e;
    }
}

export function uncheckedElement(record: { [key: string]: number }) {
    if (record["a"] !== undefined) return record["a"/*#uncheckedElement*/];
}

export function uncheckedUnguarded(record: { [key: string]: number }) {
    return record["a"/*#uncheckedUnguarded*/];
}

export function uncheckedAssigned(record: { [key: string]: number }) {
    record["a"] = 1;
    return record["a"/*#uncheckedAssigned*/];
}

export function uncheckedArray(values: number[]) {
    if (values[0] !== undefined) return values[0/*#uncheckedArray*/];
}

export function uncheckedProperty(record: { [key: string]: number }) {
    if (record.a) return record./*#uncheckedProperty*/a;
}
