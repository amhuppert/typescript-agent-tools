// narrowTypeByInstanceof and getInstanceType.
export {};
class A { a = 1 }
class B { b = 2 }
class Generic<T> { value!: T }
interface Prototyped { proto: true }
declare const WithPrototype: { new (): { constructed: true }; prototype: Prototyped };
declare const Erased: { new <T>(): { item: T } };
declare const Bare: Function;
declare const plain: { foo: number };
declare const hasInstance: { [Symbol.hasInstance](v: unknown): v is A };
declare const hasInstanceBoolean: { [Symbol.hasInstance](v: unknown): boolean; prototype: B };

export function instanceofTrue(ab: A | B) {
    if (ab instanceof A) return /*#instanceofTrue*/ab;
}

export function instanceofFalse(ab: A | B) {
    if (!(ab instanceof A)) return /*#instanceofFalse*/ab;
}

export function instanceofUnknown(value: unknown) {
    if (value instanceof Date) return /*#instanceofUnknown*/value;
}

export function instanceofUnknownFalse(value: unknown) {
    if (!(value instanceof Date)) return /*#instanceofUnknownFalse*/value;
}

export function instanceofAnyObject(value: any) {
    if (value instanceof Object) return /*#instanceofAnyObject*/value;
}

export function instanceofAnyFunction(value: any) {
    if (value instanceof Function) return /*#instanceofAnyFunction*/value;
}

export function instanceofUnknownObject(value: unknown) {
    if (value instanceof Object) return /*#instanceofUnknownObject*/value;
}

export function instanceofAnyDate(value: any) {
    if (value instanceof Date) return /*#instanceofAnyDate*/value;
}

export function instanceofAnyFalse(value: any) {
    if (!(value instanceof Date)) return /*#instanceofAnyFalse*/value;
}

export function instanceofHasInstance(value: A | B) {
    if (value instanceof hasInstance) return /*#instanceofHasInstance*/value;
}

export function instanceofHasInstanceFalse(value: A | B) {
    if (!(value instanceof hasInstance)) return /*#instanceofHasInstanceFalse*/value;
}

export function instanceofHasInstanceBoolean(value: A | B) {
    if (value instanceof hasInstanceBoolean) return /*#instanceofHasInstanceBoolean*/value;
}

export function instanceofPrototype(value: unknown) {
    if (value instanceof WithPrototype) return /*#instanceofPrototype*/value;
}

export function instanceofErased(value: unknown) {
    if (value instanceof Erased) return /*#instanceofErased*/value;
}

export function instanceofEmpty(value: string | { a: 1 }) {
    if (value instanceof Bare) return /*#instanceofEmpty*/value;
}

export function instanceofEmptyFalse(value: string | { a: 1 }) {
    if (!(value instanceof Bare)) return /*#instanceofEmptyFalse*/value;
}

export function instanceofNotFunction(value: A | B) {
    if (value instanceof plain) return /*#instanceofNotFunction*/value;
}

export function instanceofGeneric(value: Generic<string> | number) {
    if (value instanceof Generic) return /*#instanceofGeneric*/value;
}

export function instanceofGenericUnknown(value: unknown) {
    if (value instanceof Generic) return /*#instanceofGenericUnknown*/value;
}

export function instanceofTypeParameter<T>(value: T) {
    if (value instanceof A) return /*#instanceofTypeParameter*/value;
}

export function instanceofUnionRight(value: unknown, pick: boolean) {
    if (value instanceof (pick ? A : B)) return /*#instanceofUnionRight*/value;
}

export function instanceofOptionalChain(holder: { inner: A | B } | undefined) {
    if (holder?.inner instanceof A) return /*#instanceofOptionalChain*/holder;
}

export function instanceofOptionalChainFalse(holder: { inner: A | B } | undefined) {
    if (!(holder?.inner instanceof A)) return /*#instanceofOptionalChainFalse*/holder;
}

export function instanceofProperty(holder: { inner: A | B }) {
    if (holder.inner instanceof B) return holder./*#instanceofProperty*/inner;
}

// getNarrowedTypeWorker's key-property path through instanceof: ten class
// constituents discriminated by a unit-typed kind.
class K0 { readonly kind = "k0"; v0 = 0 }
class K1 { readonly kind = "k1"; v1 = 1 }
class K2 { readonly kind = "k2"; v2 = 2 }
class K3 { readonly kind = "k3"; v3 = 3 }
class K4 { readonly kind = "k4"; v4 = 4 }
class K5 { readonly kind = "k5"; v5 = 5 }
class K6 { readonly kind = "k6"; v6 = 6 }
class K7 { readonly kind = "k7"; v7 = 7 }
class K8 { readonly kind = "k8"; v8 = 8 }
class K9 { readonly kind = "k9"; v9 = 9 }

export function instanceofKeyProperty(value: K0 | K1 | K2 | K3 | K4 | K5 | K6 | K7 | K8 | K9) {
    if (value instanceof K3) return /*#instanceofKeyProperty*/value;
}

export function instanceofKeyPropertyFalse(value: K0 | K1 | K2 | K3 | K4 | K5 | K6 | K7 | K8 | K9) {
    if (!(value instanceof K3)) return /*#instanceofKeyPropertyFalse*/value;
}

// narrowTypeBySwitchOnTrue and an inlined alias condition reach the same
// narrowTypeByInstanceof dispatch.
export function instanceofSwitchTrue(ab: A | B) {
    switch (true) {
        case ab instanceof A: return /*#instanceofSwitchTrue*/ab;
        default: return /*#instanceofSwitchTrueDefault*/ab;
    }
}

export function instanceofAlias(ab: A | B) {
    const isA = ab instanceof A;
    if (isA) return /*#instanceofAlias*/ab;
}

// getInstanceType's last outcomes. A function object with only a call
// signature and an `any` prototype has the empty object type as its instance
// type: the true branch narrows by it, the false branch keeps the type. A
// construct signature returning a primitive gives a non-object instance type,
// which the false branch keeps as well; for a reference of exactly that type
// (the last row) narrowing would otherwise give `never`.
declare const Callable: { (): void; prototype: any };
declare const PrimitiveConstruct: { new (): string };

export function instanceofCallable(value: string | { a: 1 }) {
    if (value instanceof Callable) return /*#instanceofCallable*/value;
}

export function instanceofCallableFalse(value: string | { a: 1 }) {
    if (!(value instanceof Callable)) return /*#instanceofCallableFalse*/value;
}

export function instanceofConstructPrimitive(value: string | { a: 1 }) {
    if (value instanceof PrimitiveConstruct) return /*#instanceofConstructPrimitive*/value;
}

export function instanceofConstructPrimitiveFalse(value: string | { a: 1 }) {
    if (!(value instanceof PrimitiveConstruct)) return /*#instanceofConstructPrimitiveFalse*/value;
}

export function instanceofConstructPrimitiveSame(value: string) {
    if (!(value instanceof PrimitiveConstruct)) return /*#instanceofConstructPrimitiveSame*/value;
}
