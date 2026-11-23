// Inferred type predicates (getTypePredicateFromBody) and the reads they
// enable through calls and array methods.
export {};
declare const mixed: (string | number)[];
declare const optional: (string | undefined)[];

export function inferredFilter() {
    const strings = mixed.filter(x => typeof x === "string");
    return /*#inferredFilter*/strings;
}

export function inferredFilterDefined() {
    const defined = optional.filter(x => x !== undefined);
    return /*#inferredFilterDefined*/defined;
}

export function inferredFind() {
    const found = mixed.find(x => typeof x === "number");
    return /*#inferredFind*/found;
}

export function inferredCall(value: unknown) {
    const isText = (x: unknown) => typeof x === "string";
    if (isText(value)) return /*#inferredCall*/value;
}

export function inferredCallFalse(value: string | number) {
    const isText = (x: unknown) => typeof x === "string";
    if (!isText(value)) return /*#inferredCallFalse*/value;
}

export function inferredDeclaration(value: string | number) {
    function isNumber(x: string | number) { return typeof x === "number"; }
    if (isNumber(value)) return /*#inferredDeclaration*/value;
}

export function inferredBooleanAlias(value: unknown) {
    const isNumber = (x: unknown) => {
        const ok = typeof x === "number";
        return ok;
    };
    if (isNumber(value)) return /*#inferredBooleanAlias*/value;
}

export function inferredOneSided(value: unknown, flag: boolean) {
    const check = (x: unknown) => typeof x === "string" && flag;
    if (check(value)) return /*#inferredOneSided*/value;
}

export function inferredEmptyObject(value: string | undefined) {
    const present = (x: {} | undefined) => x !== undefined;
    if (present(value)) return /*#inferredEmptyObject*/value;
}

export function inferredUnconstrained(value: string | undefined) {
    const present = <T,>(x: T) => x !== undefined;
    if (present(value)) return /*#inferredUnconstrained*/value;
}

export function inferredConstrained(value: string | number | undefined) {
    const present = <T extends string | number | undefined>(x: T) => x !== undefined;
    if (present(value)) return /*#inferredConstrained*/value;
}
