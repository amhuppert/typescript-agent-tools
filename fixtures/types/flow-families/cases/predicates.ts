// narrowTypeByTypePredicate (is, this is, asserts, asserts is) and
// getNarrowedType through calls and assertion calls.
export {};
class A { a = 1 }
class B { b = 2 }
interface Shape { isCircle(): this is Circle; assertCircle(): asserts this is Circle }
interface Circle extends Shape { radius: number }
type Tagged = { kind: "a"; a: number } | { kind: "b"; b: string };
declare function isA(v: unknown): v is A;
declare function isString(v: unknown): v is string;
declare function isUndefined(v: unknown): v is undefined;
declare function isKindA(v: string): v is "a";
declare function isKindAOf(v: string, owner: unknown): v is "a";
declare function isObject(v: unknown): v is Object;
declare function isFunction(v: unknown): v is Function;
declare function assertA(v: unknown): asserts v is A;
declare function assertKindA(v: string): asserts v is "a";
declare function assertTruthy(v: unknown): asserts v;
declare function fail(): never;
declare const helpers: { isA(v: unknown): v is A; assertA(v: unknown): asserts v is A };

export function predicateTrue(value: A | B) {
    if (isA(value)) return /*#predicateTrue*/value;
}

export function predicateFalse(value: A | B) {
    if (!isA(value)) return /*#predicateFalse*/value;
}

export function predicateUnknown(value: unknown) {
    if (isString(value)) return /*#predicateUnknown*/value;
}

export function predicateUnionFalse(value: string | number) {
    if (!isString(value)) return /*#predicateUnionFalse*/value;
}

export function predicateNonMatching(value: A | B, other: unknown) {
    if (isA(other)) return /*#predicateNonMatching*/value;
}

export function predicateMethod(value: A | B) {
    if (helpers.isA(value)) return /*#predicateMethod*/value;
}

export function predicateThis(shape: Shape) {
    if (shape.isCircle()) return /*#predicateThis*/shape;
}

export function predicateThisFalse(shape: Shape | Circle) {
    if (!shape.isCircle()) return /*#predicateThisFalse*/shape;
}

export function predicateOptionalChain(holder: { inner: A | B } | undefined) {
    if (isA(holder?.inner)) return /*#predicateOptionalChain*/holder;
}

export function predicateOptionalChainFalse(holder: { inner: A | undefined } | undefined) {
    if (!isUndefined(holder?.inner)) return /*#predicateOptionalChainFalse*/holder;
}

export function predicateDiscriminant(value: Tagged) {
    if (isKindA(value.kind)) return /*#predicateDiscriminant*/value;
}

// hasMatchingArgument admits the call through its second argument; the
// predicate argument is then a discriminant access of the reference.
export function predicateDiscriminantArgument(value: Tagged) {
    if (isKindAOf(value.kind, value)) return /*#predicateDiscriminantArgument*/value;
}

export function predicateAnyObject(value: any) {
    if (isObject(value)) return /*#predicateAnyObject*/value;
}

export function predicateAnyFunction(value: any) {
    if (isFunction(value)) return /*#predicateAnyFunction*/value;
}

export function predicateAnyClass(value: any) {
    if (isA(value)) return /*#predicateAnyClass*/value;
}

export function predicateUnknownObject(value: unknown) {
    if (isObject(value)) return /*#predicateUnknownObject*/value;
}

export function predicateOptionalCallFalse(value: A | B, maybe: typeof isA | undefined) {
    if (!maybe?.(value)) return /*#predicateOptionalCallFalse*/value;
}

export function predicateGeneric<T>(value: T) {
    if (isA(value)) return /*#predicateGeneric*/value;
}

export function assertsIs(value: unknown) {
    assertA(value);
    return /*#assertsIs*/value;
}

export function assertsIsUnion(value: A | B) {
    assertA(value);
    return /*#assertsIsUnion*/value;
}

export function assertsMethod(value: unknown) {
    helpers.assertA(value);
    return /*#assertsMethod*/value;
}

export function assertsThis(shape: Shape) {
    shape.assertCircle();
    return /*#assertsThis*/shape;
}

export function assertsNonMatching(value: A | B, other: unknown) {
    assertA(other);
    return /*#assertsNonMatching*/value;
}

export function assertsOptionalChain(holder: { inner: A | B } | undefined) {
    assertA(holder?.inner);
    return /*#assertsOptionalChain*/holder;
}

export function assertsDiscriminant(value: Tagged) {
    assertKindA(value.kind);
    return /*#assertsDiscriminant*/value;
}

export function assertsPlain(value: string | undefined) {
    assertTruthy(value);
    return /*#assertsPlain*/value;
}

export function assertsPlainAnd(value: string | number | undefined) {
    assertTruthy(value !== undefined && typeof value === "string");
    return /*#assertsPlainAnd*/value;
}

export function assertsAnyObject(value: any) {
    assertTruthy(value instanceof Object);
    return /*#assertsAnyObject*/value;
}

export function neverReturn(value: string | undefined) {
    if (value === undefined) fail();
    return /*#neverReturn*/value;
}

// getNarrowedTypeWorker's key-property path: getKeyPropertyName needs a union
// of at least ten object constituents with a unit-typed discriminant.
type Keyed = { kind: "k0"; v0: number } | { kind: "k1"; v1: number } | { kind: "k2"; v2: number } | { kind: "k3"; v3: number } | { kind: "k4"; v4: number } | { kind: "k5"; v5: number } | { kind: "k6"; v6: number } | { kind: "k7"; v7: number } | { kind: "k8"; v8: number } | { kind: "k9"; v9: number };
declare function isK3(v: unknown): v is { kind: "k3"; v3: number };
declare function isUnknownKey(v: unknown): v is { kind: "zz"; extra: string };

export function predicateKeyProperty(value: Keyed) {
    if (isK3(value)) return /*#predicateKeyProperty*/value;
}

export function predicateKeyPropertyFalse(value: Keyed) {
    if (!isK3(value)) return /*#predicateKeyPropertyFalse*/value;
}

export function predicateKeyPropertyUnknownKey(value: Keyed) {
    if (isUnknownKey(value)) return /*#predicateKeyPropertyUnknownKey*/value;
}

// getNarrowedTypeWorker's false branch for an unknown reference: the unknown
// union, the true narrowing, then recombineUnknownType.
export function predicateUnknownReferenceFalse(value: unknown) {
    if (!isString(value)) return /*#predicateUnknownReferenceFalse*/value;
}

// One getNarrowedType key twice in a request: the left call's false branch,
// the right operand's antecedent, asks the true key again (a cache hit).
export function predicateRepeated(value: A | B) {
    if (isA(value) || isA(value)) return /*#predicateRepeated*/value;
}
