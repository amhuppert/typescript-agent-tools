// getFlowTypeInConstructor, getFlowTypeInStaticBlocks and the property
// used-before-assignment branch of getFlowTypeOfAccessExpression.
export {};

export class CtorBranches {
    value;
    constructor(c: boolean) {
        if (c) this.value = 1;
        else this.value = "s";
    }
}
export function ctorBranches(i: CtorBranches) { return i./*#ctorBranches*/value; }

export class CtorNullOnly {
    value;
    constructor() { this.value = null; }
}
export function ctorNullOnly(i: CtorNullOnly) { return i./*#ctorNullOnly*/value; }

export class CtorUnassigned {
    value;
    constructor() {}
}
export function ctorUnassigned(i: CtorUnassigned) { return i./*#ctorUnassigned*/value; }

export class CtorOptional {
    value?;
    constructor() { this.value = 1; }
}
export function ctorOptional(i: CtorOptional) { return i./*#ctorOptional*/value; }

export class CtorNullable {
    value;
    constructor(c: boolean) { this.value = c ? 1 : undefined; }
}
export function ctorNullable(i: CtorNullable) { return i./*#ctorNullable*/value; }

export class CtorPrivate {
    #value;
    constructor() { this.#value = 1; }
    read() { return this./*#ctorPrivate*/#value; }
}

export class CtorEvolving {
    value;
    constructor() {
        this.value = [];
        this.value.push(1);
    }
}
export function ctorEvolving(i: CtorEvolving) { return i./*#ctorEvolving*/value; }

export class CtorDeclare {
    declare value;
    constructor() { this.value = 1; }
}
export function ctorDeclare(i: CtorDeclare) { return i./*#ctorDeclare*/value; }

export class DeclareBase { value: number = 1; static shared: string = "s" }
export class DeclareDerived extends DeclareBase { declare value; }
export function declareBase(i: DeclareDerived) { return i./*#declareBase*/value; }

export class NoConstructor { value; }
export function noConstructor(i: NoConstructor) { return i./*#noConstructor*/value; }

export class StaticBlock {
    static value;
    static { this.value = 1; }
}
export function staticBlock() { return StaticBlock./*#staticBlock*/value; }

export class StaticBlocksSecond {
    static value;
    static { this.value = null; }
    static { this.value = "s"; }
}
export function staticBlocksSecond() { return StaticBlocksSecond./*#staticBlocksSecond*/value; }

export class StaticBlockNullOnly {
    static value;
    static { this.value = undefined; }
}
export function staticBlockNullOnly() { return StaticBlockNullOnly./*#staticBlockNullOnly*/value; }

export class StaticPrivate {
    static #value;
    static { this.#value = 1; }
    static read() { return StaticPrivate./*#staticPrivate*/#value; }
}

export class StaticNoBlock { static value; }
export function staticNoBlock() { return StaticNoBlock./*#staticNoBlock*/value; }

export class StaticDeclare extends DeclareBase { declare static shared; }
export function staticDeclare() { return StaticDeclare./*#staticDeclare*/shared; }

export class BeforeUse {
    value: string;
    constructor() {
        this./*#beforeUse*/value;
        this.value = "";
    }
}

export class AfterAssignment {
    value: string;
    constructor() {
        this.value = "";
        this./*#afterAssignment*/value;
    }
}

export class BeforeUseOptional {
    value: string | undefined;
    constructor() {
        this./*#beforeUseOptional*/value;
        this.value = "";
    }
}

export class BeforeUseInitialized {
    value: string = "";
    constructor() {
        this./*#beforeUseInitialized*/value;
    }
}

export class BeforeUseMethod {
    value: string;
    constructor() { this.value = ""; }
    method() { return this./*#beforeUseMethod*/value; }
}

export class BeforeUseBranch {
    value: string;
    constructor(c: boolean) {
        if (c) this.value = "";
        this./*#beforeUseBranch*/value;
        this.value = "";
    }
}

// Define semantics (ESNext) initialize fields before parameter properties.
export class ParameterPropertyBeforeUse {
    first = this./*#parameterPropertyBeforeUse*/second;
    constructor(public second: number) {}
}

export class StaticInitializerBeforeUse {
    static first = StaticInitializerBeforeUse./*#staticInitializerBeforeUse*/second;
    static second: number = 1;
}

// Read before assignment through a narrowing that keeps the assumed
// undefined: the declared type, not the narrowed flow type.
export class BeforeUseNarrowed {
    value: string | number;
    constructor() {
        if (typeof this.value !== "number") this./*#beforeUseNarrowed*/value;
        this.value = "";
    }
}

// A compound assignment target before assignment: the declared type, before
// the compound target's literal-base conversion of the flow type.
export class BeforeUseCompound {
    value: string;
    constructor() {
        this./*#beforeUseCompound*/value += "x";
        this.value = "";
    }
}

// Inference reads the constructor's return flow: an early return joins it, a
// throw does not.
export class CtorExits {
    value;
    constructor(c: number) {
        if (c === 0) { this.value = 1; return; }
        if (c === 1) { this.value = true; throw 0; }
        this.value = "s";
    }
}
export function ctorExits(i: CtorExits) { return i./*#ctorExits*/value; }

// A constructor that always throws has an unreachable return flow, whose
// automatic declared type the compiler converts to `any` before inference
// sees it (no TS7008). The answer is `any` with or without that conversion.
export class CtorAlwaysThrows {
    value;
    constructor() { this.value = 1; throw 0; }
}
export function ctorAlwaysThrows(i: CtorAlwaysThrows) { return i./*#ctorAlwaysThrows*/value; }

// An empty array finalizes to the automatic array type, which inference
// reports (TS7008) and converts to `any[]`: a type, not an absence.
export class CtorEmptyArray {
    value;
    constructor() { this.value = []; }
}
export function ctorEmptyArray(i: CtorEmptyArray) { return i./*#ctorEmptyArray*/value; }

// A compound assignment takes its antecedent's base type without reading
// the property's own type.
export class CtorCompound {
    value;
    constructor() { this.value = 0; this.value += 1; }
}
export function ctorCompound(i: CtorCompound) { return i./*#ctorCompound*/value; }

// Reading the property in its own assigned value is circular (TS7022): `any`.
export class CtorSelfReference {
    value;
    constructor() { this.value = 0; this.value = this.value + 1; }
}
export function ctorSelfReference(i: CtorSelfReference) { return i./*#ctorSelfReference*/value; }

// The reference's name is the declaration's own symbol name, here the
// binder's computed name, which no `this[key]` access matches: `any`.
declare const key: unique symbol;
export class CtorComputed {
    [key];
    constructor() { this[key] = 1; }
}
export function ctorComputed(i: CtorComputed) { const value = i[key]; return /*#ctorComputed*/value; }

// A private name becomes `#value` text, which the element access with the
// same string also has: the later assignment matches.
export class CtorPrivateText {
    #value;
    constructor() { this.#value = 1; this["#value"] = "s"; }
    read() { return this./*#ctorPrivateText*/#value; }
}

// A static block is part of its enclosing control flow, so a block without
// an assignment continues through earlier module code, where the previous
// class's block assigns a matching `this.value`.
export class StaticEnclosingSource {
    static value;
    static { this.value = 1; }
}
export class StaticEnclosingFlow {
    static value;
    static {}
}
export function staticEnclosingFlow() { return StaticEnclosingFlow./*#staticEnclosingFlow*/value; }

// The first block with a type ends inference: the later block's unresolved
// value is never read.
export class StaticFirstStops {
    static value;
    static { this.value = 1; }
    static { this.value = missingLater; }
}
export function staticFirstStops() { return StaticFirstStops./*#staticFirstStops*/value; }

// A nullable first block continues to the next, keeping what it consumed:
// the unresolved left operand of its comma.
export class StaticRecoveredNullable {
    static value;
    static { this.value = (missingFirst, null); }
    static { this.value = 1; }
}
export function staticRecoveredNullable() { return StaticRecoveredNullable./*#staticRecoveredNullable*/value; }
