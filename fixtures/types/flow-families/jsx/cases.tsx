// A narrowed read whose declared type depends on JSX typing, a narrowed read
// beside it that does not, and a switch whose exhaustiveness depends on it.
export {};
const element = <div />;

export function jsxNarrowed(c: boolean) {
    const value = c ? element : undefined;
    if (value) return /*#jsxNarrowed*/value;
}

export function jsxIndependent(value: string | undefined) {
    if (value) return /*#jsxIndependent*/value;
}

// N1 audit: an exhaustiveness computation that a product refusal interrupts
// (here the JSX-typed condition of the switch expression) stays a failure for
// every later question in the same request. TypeScript answers string for both
// reads and both Host properties; the bypass branch is exhaustive.
export function exhaustiveAfterInterruption() {
    let z: string | number = 0, w: string | number = 0;
    switch (element ? "a" : "b") {
        case "a": z = "x"; w = "x"; break;
        case "b": z = "y"; w = "y"; break;
    }
    const first = z;
    const second = w;
    interface Host { first: typeof first; second: typeof second }
    const host = {} as Host;
    /*#exhaustiveFirst*/first;
    /*#exhaustiveSecond*/second;
    return /*#exhaustiveHost*/host;
}
