// narrowTypeByInKeyword, isTypePresencePossible, the missing-type branch and
// narrowTypeByPrivateIdentifierInInExpression.
export {};
type Discriminated = { kind: "x"; x: number } | { kind: "y"; y: string };
type Optional = { a?: number } | { b: string };
type Indexed = { [key: string]: number } | { b: string };
declare const nameKey: "x";
declare const wideKey: string;

export function inTrue(value: Discriminated) {
    if ("x" in value) return /*#inTrue*/value;
}

export function inFalse(value: Discriminated) {
    if (!("x" in value)) return /*#inFalse*/value;
}

export function inConstantName(value: Discriminated) {
    if (nameKey in value) return /*#inConstantName*/value;
}

export function inWideName(value: Discriminated) {
    if (wideKey in value) return /*#inWideName*/value;
}

export function inUnknownProperty(value: object) {
    if ("q" in value) return /*#inUnknownProperty*/value;
}

export function inUnknownPropertyFalse(value: object) {
    if (!("q" in value)) return /*#inUnknownPropertyFalse*/value;
}

export function inUnknownPropertyUnion(value: { a: 1 } | { b: 2 }) {
    if ("q" in value) return /*#inUnknownPropertyUnion*/value;
}

export function inOptionalTrue(value: Optional) {
    if ("a" in value) return /*#inOptionalTrue*/value;
}

export function inOptionalFalse(value: Optional) {
    if (!("a" in value)) return /*#inOptionalFalse*/value;
}

export function inIndexTrue(value: Indexed) {
    if ("z" in value) return /*#inIndexTrue*/value;
}

export function inIndexFalse(value: Indexed) {
    if (!("z" in value)) return /*#inIndexFalse*/value;
}

export function inMissingType(value: { p?: string }) {
    if ("p" in value) return value./*#inMissingType*/p;
}

export function inMissingTypeFalse(value: { p?: string }) {
    if (!("p" in value)) return value./*#inMissingTypeFalse*/p;
}

export function hasOwnMissingType(value: { p?: string }) {
    if (value.hasOwnProperty("p")) return value./*#hasOwnMissingType*/p;
}

export function inProperty(holder: { inner: Discriminated }) {
    if ("y" in holder.inner) return holder./*#inProperty*/inner;
}

export class PrivateHolder {
    #p = 1;
    static #s = 2;
    static instance(value: PrivateHolder | Discriminated) {
        if (#p in value) return /*#privateInTrue*/value;
    }
    static instanceFalse(value: PrivateHolder | Discriminated) {
        if (!(#p in value)) return /*#privateInFalse*/value;
    }
    static staticMember(value: typeof PrivateHolder | Discriminated) {
        if (#s in value) return /*#privateInStatic*/value;
    }
    static unknownValue(value: unknown) {
        if (#p in (value as object)) return /*#privateInObject*/value;
    }
    static missing(value: PrivateHolder | Discriminated) {
        if (#missing in value) return /*#privateInMissing*/value;
    }
}

// narrowTypeBySwitchOnTrue and an inlined alias condition reach the same
// `in` dispatch, private names first.
export function inSwitchTrue(value: Discriminated) {
    switch (true) {
        case "x" in value: return /*#inSwitchTrue*/value;
        default: return /*#inSwitchTrueDefault*/value;
    }
}

export function inAlias(value: Discriminated) {
    const hasX = "x" in value;
    if (hasX) return /*#inAlias*/value;
}

export class PrivateRoutes {
    #r = 1;
    static switchTrue(value: PrivateRoutes | Discriminated) {
        switch (true) {
            case #r in value: return /*#privateInSwitchTrue*/value;
        }
    }
    static alias(value: PrivateRoutes | Discriminated) {
        const hasR = #r in value;
        if (hasR) return /*#privateInAlias*/value;
    }
}
