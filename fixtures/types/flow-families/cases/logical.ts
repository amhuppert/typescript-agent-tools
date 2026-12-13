// Reads inside logical expressions whose parent isTopLevelLogicalExpression
// excludes (statement and conditional conditions, a logical parent, an
// optional chain receiver), plain, parenthesized and negated.
export {};

export function logicalIf(x: string | number, other: unknown) {
    if (typeof x === "string" && /*#logicalIf*/x) {}
}

export function logicalIfParen(x: string | number, other: unknown) {
    if (((typeof x === "string" && /*#logicalIfParen*/x))) {}
}

export function logicalIfNot(x: string | number, other: unknown) {
    if (!(typeof x === "string" && /*#logicalIfNot*/x)) {}
}

export function logicalWhile(x: string | number, other: unknown) {
    while (typeof x === "string" && /*#logicalWhile*/x) { break; }
}

export function logicalWhileParen(x: string | number, other: unknown) {
    while (((typeof x === "string" && /*#logicalWhileParen*/x))) { break; }
}

export function logicalWhileNot(x: string | number, other: unknown) {
    while (!(typeof x === "string" && /*#logicalWhileNot*/x)) { break; }
}

export function logicalDo(x: string | number, other: unknown) {
    do {} while (typeof x === "string" && /*#logicalDo*/x);
}

export function logicalDoParen(x: string | number, other: unknown) {
    do {} while (((typeof x === "string" && /*#logicalDoParen*/x)));
}

export function logicalDoNot(x: string | number, other: unknown) {
    do {} while (!(typeof x === "string" && /*#logicalDoNot*/x));
}

export function logicalFor(x: string | number, other: unknown) {
    for (; typeof x === "string" && /*#logicalFor*/x;) { break; }
}

export function logicalForParen(x: string | number, other: unknown) {
    for (; ((typeof x === "string" && /*#logicalForParen*/x));) { break; }
}

export function logicalForNot(x: string | number, other: unknown) {
    for (; !(typeof x === "string" && /*#logicalForNot*/x);) { break; }
}

export function logicalConditional(x: string | number, other: unknown) {
    const result = typeof x === "string" && /*#logicalConditional*/x ? 1 : 2;
}

export function logicalConditionalParen(x: string | number, other: unknown) {
    const result = ((typeof x === "string" && /*#logicalConditionalParen*/x)) ? 1 : 2;
}

export function logicalConditionalNot(x: string | number, other: unknown) {
    const result = !(typeof x === "string" && /*#logicalConditionalNot*/x) ? 1 : 2;
}

export function logicalLogicalParent(x: string | number, other: unknown) {
    const result = (typeof x === "string" && /*#logicalLogicalParent*/x) || other;
}

export function logicalLogicalParentParen(x: string | number, other: unknown) {
    const result = ((typeof x === "string" && /*#logicalLogicalParentParen*/x)) || other;
}

export function logicalLogicalParentNot(x: string | number, other: unknown) {
    const result = !(typeof x === "string" && /*#logicalLogicalParentNot*/x) || other;
}

export function logicalOptionalReceiver(x: string | number, other: unknown) {
    const result = (typeof x === "string" && /*#logicalOptionalReceiver*/x)?.hasOwnProperty("p");
}

export function logicalOptionalReceiverParen(x: string | number, other: unknown) {
    const result = ((typeof x === "string" && /*#logicalOptionalReceiverParen*/x))?.hasOwnProperty("p");
}

export function logicalOptionalReceiverNot(x: string | number, other: unknown) {
    const result = (!(typeof x === "string" && /*#logicalOptionalReceiverNot*/x))?.hasOwnProperty("p");
}

declare function consume(value: unknown): void;

export function logicalIfOr(x: string | number, other: unknown, maybe: string | undefined) {
    if (typeof x !== "string" || /*#logicalIfOr*/x) {}
}

export function logicalIfCoalesce(x: string | number, other: unknown, maybe: string | undefined) {
    if (maybe ?? /*#logicalIfCoalesce*/maybe) {}
}

export function logicalNestedRight(x: string | number, other: unknown, maybe: string | undefined) {
    if (other && (typeof x === "string" && /*#logicalNestedRight*/x)) {}
}

export function logicalTopLevel(x: string | number, other: unknown, maybe: string | undefined) {
    const result = typeof x === "string" && /*#logicalTopLevel*/x;
}

export function logicalArgument(x: string | number, other: unknown, maybe: string | undefined) {
    consume(typeof x === "string" && /*#logicalArgument*/x);
}
