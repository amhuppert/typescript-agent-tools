// Branches the admission gate masks (getTypeAtFlowAssignment and the end of
// getFlowTypeOfReferenceEx). One read per function.
export {};
type Callable = { (): void; x?: string | number; [Symbol.dispose](): void; [Symbol.asyncDispose](): PromiseLike<void> };

export function containsref(holder: { y: string | undefined }) {
    if (holder.y) {
        holder = { y: undefined };
        return holder./*#containsref*/y;
    }
}

export function containsrefControl(holder: { y: string | undefined }, other: { y: string | undefined }) {
    if (holder.y) {
        other = { y: undefined };
        return holder./*#containsrefControl*/y;
    }
}

// containsMatchingReference continues past an isVarConstLike declaration
// initialized by a function or arrow expression; var and let return the
// declared type.
export function continueConst() {
    f.x = "a";
    const f: Callable = function () {};
    return f./*#continueConst*/x;
}

export function continueConstArrow() {
    f.x = "a";
    const f: Callable = () => {};
    return f./*#continueConstArrow*/x;
}

export function continueConstObject(o: Callable) {
    f.x = "a";
    const f: Callable = o;
    return f./*#continueConstObject*/x;
}

export function continueUsing() {
    f.x = "a";
    using f: Callable = function () {};
    return f./*#continueUsing*/x;
}

export async function continueAwaitUsing() {
    f.x = "a";
    await using f: Callable = function () {};
    return f./*#continueAwaitUsing*/x;
}

export function continueVar() {
    f.x = "a";
    var f: Callable = function () {};
    return f./*#continueVar*/x;
}

export function continueLet() {
    f.x = "a";
    let f: Callable = function () {};
    return f./*#continueLet*/x;
}

export function nonnull(n: string | null) {
    if (n === null) {
        return /*#nonnull*/n!;
    }
}

export function nonnullUndefined(n: string | undefined) {
    if (n === undefined) {
        return /*#nonnullUndefined*/n!;
    }
}

export function nonnullControl(n: string | null) {
    if (n !== null) {
        return /*#nonnullControl*/n!;
    }
}

export function nonnullParenthesized(n: string | null) {
    if (n === null) {
        return (/*#nonnullParenthesized*/n)!;
    }
}

export function forin(maybe: { a: 1 } | undefined) {
    for (const k in maybe) {
        return /*#forin*/maybe;
    }
}

export function forinOptionalChain(maybe: { inner: { a: 1 } } | undefined) {
    for (const k in maybe?.inner) {
        return /*#forinOptionalChain*/maybe;
    }
}

export function forinExisting(maybe: { a: 1 } | undefined) {
    let k: string;
    for (k in maybe) {
        return /*#forinExisting*/maybe;
    }
}

export function forinAfter(maybe: { a: 1 } | undefined) {
    for (const k in maybe) {
    }
    return /*#forinAfter*/maybe;
}

export function switchOptionalChain(holder: { kind: "a" | "b" } | undefined) {
    switch (holder?.kind) {
        case "a":
            return /*#switchOptionalChain*/holder;
    }
}

export function widenedlet() {
    let lit = false;
    return /*#widenedlet*/lit;
}

// N1 variants of the same two rules. containsMatchingReference: element and
// nested access references, an unreachable containing assignment (its result
// is the unreachable sentinel, not the declared type), and a parenthesized
// function initializer, which IsFunctionExpressionOrArrowFunction rejects.
declare function fail(): never;

export function containsrefElement(holder: { y: string | undefined }) {
    if (holder["y"]) {
        holder = { y: undefined };
        return holder["y"/*#containsrefElement*/];
    }
}

export function containsrefDeep(holder: { inner: { y: string | undefined } }) {
    if (holder.inner.y) {
        holder.inner = { y: undefined };
        return holder.inner./*#containsrefDeep*/y;
    }
}

export function containsrefUnreachable(holder: { y: string | undefined }, flag: boolean) {
    if (holder.y) {
        if (flag) {
            fail();
            holder = { y: undefined };
        }
        return holder./*#containsrefUnreachable*/y;
    }
}

export function continueConstParenthesized() {
    f.x = "a";
    const f: Callable = (function () {});
    return f./*#continueConstParenthesized*/x;
}

// The non-null parent rule for access and this references, and its
// non-never condition: a never result stays never.
export function nonnullProperty(o: { p: string | null }) {
    if (o.p === null) {
        return o./*#nonnullProperty*/p!;
    }
}

export function nonnullThis(this: string | null) {
    if (this === null) {
        return /*#nonnullThis*/this!;
    }
}

export function nonnullNever(n: string | null) {
    if (typeof n === "number") {
        return /*#nonnullNever*/n!;
    }
}

// N1 audit: narrowTypeByCallExpression's hasOwnProperty branch filters a
// missing-type read with EQUndefined on its false branch, which keeps a type
// parameter and void (exactOptionalPropertyTypes is the only profile with a
// missing type).
export function hasOwnFalseGeneric<T>(value: { p?: T }) {
    if (!value.hasOwnProperty("p")) return value./*#hasOwnFalseGeneric*/p;
}

export function hasOwnFalseVoid(value: { p?: void | string }) {
    if (!value.hasOwnProperty("p")) return value./*#hasOwnFalseVoid*/p;
}

// N1 audit: narrowTypeBySwitchOptionalChainContainment asks for the case types
// only when the clause range is nonempty, so the bypass clause of a switch on
// an optional chain never checks the case expressions.
export function switchOptionalBypass(holder: { kind: string } | undefined) {
    switch (holder?.kind) {
        case MissingCase:
            return 1;
    }
    return /*#switchOptionalBypass*/holder;
}

export function switchTypeofOptionalBypass(holder: { kind: string } | undefined) {
    switch (typeof holder?.kind) {
        case MissingTypeofCase:
            return 1;
    }
    return /*#switchTypeofOptionalBypass*/holder;
}

// N1 review: the non-null parent rule over a for-in head. getTypeAtFlowAssignment
// makes `maybe` non-null there, so the read is never; it is not the declared
// type of a nullable antecedent. And a result that is only null and undefined.
export function nonnullForin(maybe: { a: 1 } | undefined) {
    if (maybe === undefined) {
        for (const k in maybe) {
            return /*#nonnullForin*/maybe!;
        }
    }
}

export function nonnullBoth(n: string | null | undefined) {
    if (n == null) {
        return /*#nonnullBoth*/n!;
    }
}
