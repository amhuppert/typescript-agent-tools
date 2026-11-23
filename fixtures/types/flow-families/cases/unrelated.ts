// Reads whose flow path only crosses a condition about another reference.
export {};
declare function isDate(v: unknown): v is Date;
declare function assertDate(v: unknown): asserts v is Date;
declare function assertTruthy(v: unknown): asserts v;

export function unrelatedInstanceof(o: unknown, a: string | number) {
    if (o instanceof Date) {}
    return /*#unrelatedInstanceof*/a;
}

export function unrelatedInstanceofInside(o: unknown, a: string | number) {
    if (o instanceof Date) {
        return /*#unrelatedInstanceofInside*/a;
    }
}

export function unrelatedIn(o: object, a: string | number) {
    if ("k" in o) {}
    return /*#unrelatedIn*/a;
}

export function unrelatedPrivateIn(a: string | number) {
    class Holder {
        #p = 1;
        static test(v: object) {
            if (#p in v) {}
            return /*#unrelatedPrivateIn*/a;
        }
    }
    return Holder.test({});
}

export function unrelatedPredicate(o: unknown, a: string | number) {
    if (isDate(o)) {}
    return /*#unrelatedPredicate*/a;
}

export function unrelatedAssertion(o: unknown, a: string | number) {
    assertDate(o);
    return /*#unrelatedAssertion*/a;
}

export function unrelatedPlainAssertion(o: unknown, a: string | number) {
    assertTruthy(o);
    return /*#unrelatedPlainAssertion*/a;
}
