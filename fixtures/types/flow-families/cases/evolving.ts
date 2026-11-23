// Automatic types: evolving arrays (let a = []) and automatic let (let x;).
export {};
declare const items: number[];
declare const texts: string[];

export function evolvedPush() {
    let arr = [];
    arr.push(1);
    arr.push("s");
    return /*#evolvedPush*/arr;
}

export function evolvedUnshift() {
    let arr = [];
    arr.unshift(true);
    return /*#evolvedUnshift*/arr;
}

export function evolvedIndexNumber() {
    let arr = [];
    arr[0] = 1;
    return /*#evolvedIndexNumber*/arr;
}

export function evolvedIndexString() {
    let arr = [];
    arr["key"] = 1;
    return /*#evolvedIndexString*/arr;
}

export function evolvedEmpty() {
    let arr = [];
    return /*#evolvedEmpty*/arr;
}

export function evolvedLengthTarget() {
    let arr = [];
    return /*#evolvedLengthTarget*/arr.length;
}

export function evolvedPushTarget() {
    let arr = [];
    /*#evolvedPushTarget*/arr.push(1);
    return arr;
}

export function evolvedJoin(c: boolean) {
    let arr = [];
    if (c) arr.push(1);
    else arr.push("s");
    return /*#evolvedJoin*/arr;
}

export function evolvedOneBranch(c: boolean) {
    let arr = [];
    if (c) arr[0] = 1;
    return /*#evolvedOneBranch*/arr;
}

export function evolvedLoop() {
    let arr = [];
    for (let i = 0; i < 3; i++) arr.push(i);
    return /*#evolvedLoop*/arr;
}

export function evolvedForOf() {
    let arr = [];
    for (const text of texts) arr.push(text);
    return /*#evolvedForOf*/arr;
}

export function evolvedCondition() {
    let arr = [];
    arr.push(1);
    if (arr) return /*#evolvedCondition*/arr;
}

export function evolvedAfterCondition() {
    let arr = [];
    arr.push(1);
    if (arr) {
        arr.push("s");
        return /*#evolvedAfterCondition*/arr;
    }
}

export function evolvedReassigned() {
    let arr;
    arr = [];
    arr.push(1);
    return /*#evolvedReassigned*/arr;
}

export function evolvedScalarAssignment() {
    let arr = [];
    arr = 5;
    return /*#evolvedScalarAssignment*/arr;
}

export function evolvedClosure() {
    let arr = [];
    arr.push(1);
    const read = () => /*#evolvedClosure*/arr;
    return read;
}

export function evolvedElementRead() {
    let arr = [];
    arr.push(...items);
    return /*#evolvedElementRead*/arr[0];
}

export function autoBranches(c: boolean) {
    let v;
    if (c) v = 1;
    else v = "s";
    return /*#autoBranches*/v;
}

export function autoOneBranch(c: boolean) {
    let v;
    if (c) v = 1;
    return /*#autoOneBranch*/v;
}

export function autoNone() {
    let v;
    return /*#autoNone*/v;
}

export function autoAssigned() {
    let v;
    v = true;
    return /*#autoAssigned*/v;
}

export function autoLoop() {
    let v;
    for (const item of items) v = item;
    return /*#autoLoop*/v;
}

export function autoLoopBody(c: boolean) {
    let v;
    while (c) {
        const before = /*#autoLoopBody*/v;
        v = "s";
    }
}

export function autoClosurePast() {
    let v;
    v = 1;
    const read = () => /*#autoClosurePast*/v;
    return read;
}

export function autoClosureBefore() {
    let v;
    const read = () => /*#autoClosureBefore*/v;
    v = 1;
    return read;
}

export function autoCompound() {
    let v;
    v = 1;
    v += 1;
    return /*#autoCompound*/v;
}

export function autoNonNull() {
    let v;
    return /*#autoNonNull*/v!;
}

export function autoUnreachable() {
    let v;
    return;
    /*#autoUnreachable*/v;
}

export function autoVar(c: boolean) {
    var v;
    if (c) v = "s";
    return /*#autoVar*/v;
}

export function autoNull() {
    let v = null;
    v = 1;
    return /*#autoNull*/v;
}

export function autoUndefined() {
    let v = undefined;
    v = 1;
    return /*#autoUndefined*/v;
}

// N5a: rows that distinguish the automatic and evolving-array rules. Every
// declaration they use follows the rows above, so no earlier marker moved.
declare const nested: number[][];
declare const one: 1;
declare const anyIndex: any;
declare function pick<T>(): T;
declare function assert(value: unknown): asserts value;
declare function isStrings(value: unknown): value is string[];
interface Base { a: number }
interface Derived extends Base { b: number }
declare const base: Base;
declare const derived: Derived;

// checkIdentifier: an automatic read under a direct non-null parent is
// GetNonNullableType of its flow type; an automatic operation target skips the
// automatic tail and reaches the used-before-assigned branch (TS2454).
export function autoNonNullBranch(c: boolean) {
    let v;
    if (c) v = 1;
    return /*#autoNonNullBranch*/v!;
}

export function autoLengthTarget() {
    let v;
    return /*#autoLengthTarget*/v.length;
}

// getTypeAtFlowAssignment's automatic branch: getWidenedLiteralType of the
// initial or assigned type (null stays null; a regular literal stays
// literal), and
// isEmptyArrayAssignment's syntax: a binding element's empty-array default is
// not one, a destructuring assignment default (parent `=`) is.
export function autoNullInitial() {
    let v = null;
    return /*#autoNullInitial*/v;
}

export function autoAssignedNull() {
    let v;
    v = null;
    return /*#autoAssignedNull*/v;
}

export function autoAssignedRegularLiteral() {
    let v;
    v = one;
    return /*#autoAssignedRegularLiteral*/v;
}

export function autoBindingElementDefault() {
    var v;
    var [v = []] = nested;
    return /*#autoBindingElementDefault*/v;
}

export function evolvedDestructuringDefault() {
    let v;
    [v = []] = nested;
    v.push("s");
    return /*#evolvedDestructuringDefault*/v;
}

// An assigned array assignable to the automatic array type is the antecedent;
// a mutation of that non-evolving type never acquires its argument.
export function evolvedAssignedArray(item: MissingAssignedItem) {
    let arr = [];
    arr = [1];
    arr.push(item);
    return /*#evolvedAssignedArray*/arr;
}

// getTypeAtFlowArrayMutation: every argument's base literal type, the
// receiver's reference candidate, and the context-free index type through
// isTypeAssignableToKind(NumberLike); a non-numeric index never acquires the
// assigned value.
export function evolvedPushArguments() {
    let arr = [];
    arr.push(one, "s");
    return /*#evolvedPushArguments*/arr;
}

export function evolvedUnrelatedReceiver() {
    let arr = [];
    let other = [];
    other.push(1);
    return /*#evolvedUnrelatedReceiver*/arr;
}

export function evolvedReceiverWrappers() {
    let arr = [];
    (arr).push(1);
    (0, arr).unshift("s");
    return /*#evolvedReceiverWrappers*/arr;
}

export function evolvedIndexAny() {
    let arr = [];
    arr[anyIndex] = 1;
    return /*#evolvedIndexAny*/arr;
}

export function evolvedIndexUndefined() {
    let arr = [];
    arr[undefined] = 1;
    return /*#evolvedIndexUndefined*/arr;
}

export function evolvedIndexNumericString() {
    let arr = [];
    arr["0"] = 1;
    return /*#evolvedIndexNumericString*/arr;
}

export function evolvedIndexContextFree() {
    let arr = [];
    arr[pick()] = 1;
    return /*#evolvedIndexContextFree*/arr;
}

export function evolvedIndexStringRecovery(item: MissingIndexedItem) {
    let arr = [];
    arr["k"] = item;
    return /*#evolvedIndexStringRecovery*/arr;
}

// Arguments are acquired left to right after the antecedent: the element
// union lists the object types in creation order, whichever is first.
export function evolvedArgumentOrder() {
    let arr = [];
    arr.push({ y: 1 }, { x: 1 });
    return /*#evolvedArgumentOrder*/arr;
}

export function evolvedArgumentOrderSwapped() {
    let arr = [];
    arr.push({ x: 1 }, { y: 1 });
    return /*#evolvedArgumentOrderSwapped*/arr;
}

// A mutation keeps its antecedent's incomplete flag: the inner loop label,
// first computed while the outer loop is in progress, must not be cached, or
// the read after it loses the outer loop's later element type.
export function evolvedNestedLoop(c: boolean, d: boolean) {
    let arr = [];
    while (c) {
        arr.push(1);
        while (d) arr.push("s");
        const read = /*#evolvedNestedLoop*/arr;
        arr.push(true);
    }
}

// isEvolvingArrayOperationTarget after an evolution: length, called push and
// unshift, an element assignment whose index getTypeOfExpression is
// number-like (unlike the mutation's context-free question for pick()), the
// parenthesized and comma-right roots of getReferenceRoot, and the closely
// related non-targets.
export function evolvedLengthAfterPush() {
    let arr = [];
    arr.push(1);
    return /*#evolvedLengthAfterPush*/arr.length;
}

export function evolvedPushTargetAfterPush() {
    let arr = [];
    arr.push(1);
    /*#evolvedPushTargetAfterPush*/arr.push("s");
    return arr;
}

export function evolvedUnshiftTarget() {
    let arr = [];
    arr.push(1);
    /*#evolvedUnshiftTarget*/arr.unshift("s");
    return arr;
}

export function evolvedIndexTarget() {
    let arr = [];
    arr.push(1);
    /*#evolvedIndexTarget*/arr[1] = 2;
    return arr;
}

export function evolvedIndexStringTarget() {
    let arr = [];
    arr.push(1);
    /*#evolvedIndexStringTarget*/arr["0"] = 2;
    return arr;
}

export function evolvedIndexUndefinedTarget() {
    let arr = [];
    arr.push(1);
    /*#evolvedIndexUndefinedTarget*/arr[undefined] = 2;
    return arr;
}

export function evolvedIndexContextFreeTarget() {
    let arr = [];
    arr.push(1);
    /*#evolvedIndexContextFreeTarget*/arr[pick()] = 2;
    return arr;
}

export function evolvedUncalledPush() {
    let arr = [];
    arr.push(1);
    const push = /*#evolvedUncalledPush*/arr.push;
    return push;
}

export function evolvedParenthesizedTarget() {
    let arr = [];
    arr.push(1);
    return (/*#evolvedParenthesizedTarget*/arr).length;
}

export function evolvedCommaTarget() {
    let arr = [];
    arr.push(1);
    return (0, /*#evolvedCommaTarget*/arr).length;
}

export function evolvedAssignedRightNotTarget() {
    let arr = [];
    let other: unknown[] = [];
    arr.push(1);
    (other = /*#evolvedAssignedRightNotTarget*/arr).push(2);
    return other;
}

export function evolvedDestructuringTarget() {
    let arr = [];
    arr.push(1);
    [/*#evolvedDestructuringTarget*/arr[0] = 5] = items;
    return arr;
}

// Joins and finalization: an evolving list ignores never, a mixed list
// finalizes each member, the final array subtype-reduces its element union;
// a condition or assertion that leaves the finalized type unchanged keeps
// the evolving type, one that changes it does not, `for ... in` finalizes, and
// a switch clause passes the evolving type through. A closure never extends
// the flow container of a constant automatic array.
export function evolvedNeverJoin(c: boolean) {
    let arr = [];
    if (c) arr.push(1);
    else if (arr) arr.push("s");
    return /*#evolvedNeverJoin*/arr;
}

export function evolvedMixedJoin(c: boolean) {
    let arr = [];
    if (c) arr = [1];
    else arr.push("s");
    return /*#evolvedMixedJoin*/arr;
}

export function evolvedSubtypeFinal() {
    let arr = [];
    arr.push(derived);
    arr.push(base);
    return /*#evolvedSubtypeFinal*/arr;
}

export function evolvedAssertion() {
    let arr = [];
    arr.push(1);
    assert(arr);
    arr.push("s");
    return /*#evolvedAssertion*/arr;
}

export function evolvedNarrowed() {
    let arr = [];
    arr.push(1);
    if (isStrings(arr)) {
        arr.push(true);
        return /*#evolvedNarrowed*/arr;
    }
}

export function evolvedForIn() {
    let arr = [];
    arr.push(1);
    for (const key in arr) {
        arr.push("s");
        return /*#evolvedForIn*/arr;
    }
}

export function evolvedSwitch(k: number) {
    let arr = [];
    switch (k) {
        case 0: arr.push(1); break;
        default: arr.push("s");
    }
    return /*#evolvedSwitch*/arr;
}

export function evolvedConstClosure() {
    const arr = [];
    arr.push(1);
    const read = () => /*#evolvedConstClosure*/arr;
    return read;
}

export function compoundEvolving() {
    let arr = [];
    arr.push(1);
    arr += "x";
    return /*#compoundEvolving*/arr;
}
