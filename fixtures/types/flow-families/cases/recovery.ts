// Compiler recovery values consumed by each family's narrowing operation. A
// `/*$name*/` marker precedes the error-typed dependency whose flow return the
// row records as acquired.
export {};
class A { a = 1 }
class B { b = 2 }
type Discriminated = { kind: "x"; x: number } | { kind: "y"; y: string };
declare const hasMissingInstance: { [Symbol.hasInstance](v: unknown): v is MissingInstance };
declare function isMissingType(v: unknown): v is MissingPredicateType;
declare function assertMissingType(v: unknown): asserts v is MissingAssertedType;

export function recoveryInstanceof(value: A | B, ctor: MissingConstructor) {
    if (value instanceof /*$recoveryInstanceofCtor*/ctor) return /*#recoveryInstanceof*/value;
}

export function recoveryHasInstance(value: A | B) {
    if (value instanceof hasMissingInstance) return /*#recoveryHasInstance*/value;
}

export function recoveryInKey(value: Discriminated, key: MissingKey) {
    if (/*$recoveryInKeyName*/key in value) return /*#recoveryInKey*/value;
}

export function recoveryPredicateCallee(value: A | B, check: MissingCheck) {
    if (/*$recoveryPredicateCheck*/check(value)) return /*#recoveryPredicateCallee*/value;
}

export function recoveryPredicateType(value: A | B) {
    if (isMissingType(value)) return /*#recoveryPredicateType*/value;
}

export function recoveryAssertCallee(value: A | B, check: MissingAssert) {
    /*$recoveryAssertCheck*/check(value);
    return /*#recoveryAssertCallee*/value;
}

export function recoveryAssertType(value: A | B) {
    assertMissingType(value);
    return /*#recoveryAssertType*/value;
}

export function recoveryEvolving(item: MissingItem) {
    let arr = [];
    arr.push(/*$recoveryEvolvingItem*/item);
    return /*#recoveryEvolving*/arr;
}

export function recoveryAuto(item: MissingItem) {
    let v;
    v = /*$recoveryAutoItem*/item;
    return /*#recoveryAuto*/v;
}

export class RecoveryConstructor {
    value;
    constructor(item: MissingItem) { this.value = /*$recoveryConstructorItem*/item; }
}
export function recoveryConstructor(i: RecoveryConstructor) { return i./*#recoveryConstructor*/value; }

export function recoveryInferred(value: unknown, check: MissingCheck) {
    const isChecked = (x: unknown) => /*$recoveryInferredCheck*/check(x) === true;
    if (isChecked(value)) return /*#recoveryInferred*/value;
}

// A repeated predicate over a recovered type: the first narrowing returns
// the declared type, so the branch label stops before the right operand.
export function recoveryPredicateTypeRepeated(value: A | B) {
    if (isMissingType(value) || isMissingType(value)) return /*#recoveryPredicateTypeRepeated*/value;
}

// The right call narrows the left call's unchanged type by the same recovered
// candidate: a getNarrowedType cache hit within one request.
export function recoveryPredicateTypeCacheHit(value: A | B) {
    if (isMissingType(value) && isMissingType(value)) return /*#recoveryPredicateTypeCacheHit*/value;
}

// Two unresolved names in one evolving push: the arguments are acquired in
// order, so the first argument's missing type is the failure and the second
// is one of its causes; the swapped call reverses them.
export function recoveryPushOrder(first: MissingFirst, second: MissingSecond) {
    let arr = [];
    arr.push(/*$recoveryPushOrderFirst*/first, /*$recoveryPushOrderSecond*/second);
    return /*#recoveryPushOrder*/arr;
}

export function recoveryPushOrderSwapped(first: MissingFirst, second: MissingSecond) {
    let arr = [];
    arr.push(/*$recoveryPushOrderSwappedSecond*/second, /*$recoveryPushOrderSwappedFirst*/first);
    return /*#recoveryPushOrderSwapped*/arr;
}
