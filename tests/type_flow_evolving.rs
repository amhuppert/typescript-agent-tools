//! Capability F, task N5: automatic types and evolving arrays, in every
//! option profile of the N0 flow families: `checkIdentifier`'s automatic
//! tail, `getTypeAtFlowAssignment`'s automatic branch and
//! `isEmptyArrayAssignment`, `getTypeAtFlowArrayMutation`, the evolving-array
//! family (`getEvolvingArrayType`, `addEvolvingArrayElementType`,
//! `isEvolvingArrayTypeList`, `getUnionOrEvolvingArrayType`,
//! `finalizeEvolvingArrayType`, `createFinalArrayType`),
//! `isEvolvingArrayOperationTarget` with `getReferenceRoot`, and
//! `getFlowTypeOfReferenceEx`'s operation-target result. The N5 rows of
//! `cases/recovery.ts` (`recoveryEvolving`, `recoveryAuto`) are queried by
//! `tests/type_flow_predicates.rs`, which holds that file's only inventory.
//! Expected answers are the pinned TypeScript 7.0.2 goldens
//! (`fixtures/types/flow-families/expected-*.json`).
#[path = "support/flow_families.rs"]
mod flow_families;
mod support;
use flow_families::Expect::{Exact, PreludeOverload};
use flow_families::{Expect, assert_case};

/// The four reads inside a `push` or `unshift` call, in `implicit`, where
/// nothing is automatic: the array is the declared `never[]`, the call has no
/// applicable overload (TS2345), and the request's call prelude consumes that
/// recovery before the read.
const IMPLICIT_PRELUDE: Expect = PreludeOverload {
    prelude_in: &["implicit"],
};

/// Every `cases/evolving.ts` read, in source order. Every golden is an exact
/// answer in all eleven profiles (`errorAcquisitions` 0): the rows with an
/// unresolved parameter type (`evolvedAssignedArray`,
/// `evolvedIndexStringRecovery`) never acquire it, because the mutation's
/// antecedent is not evolving or its index is not number-like (evidence,
/// N5a). `compoundEvolving`'s compound assignment takes the base literal type
/// of an evolving antecedent, which is itself (evidence, N5b).
const EVOLVING: [(&str, Expect); 71] = [
    ("evolvedPush", Exact),
    ("evolvedUnshift", Exact),
    ("evolvedIndexNumber", Exact),
    ("evolvedIndexString", Exact),
    ("evolvedEmpty", Exact),
    ("evolvedLengthTarget", Exact),
    ("evolvedPushTarget", IMPLICIT_PRELUDE),
    ("evolvedJoin", Exact),
    ("evolvedOneBranch", Exact),
    ("evolvedLoop", Exact),
    ("evolvedForOf", Exact),
    ("evolvedCondition", Exact),
    ("evolvedAfterCondition", Exact),
    ("evolvedReassigned", Exact),
    ("evolvedScalarAssignment", Exact),
    ("evolvedClosure", Exact),
    ("evolvedElementRead", Exact),
    ("autoBranches", Exact),
    ("autoOneBranch", Exact),
    ("autoNone", Exact),
    ("autoAssigned", Exact),
    ("autoLoop", Exact),
    ("autoLoopBody", Exact),
    ("autoClosurePast", Exact),
    ("autoClosureBefore", Exact),
    ("autoCompound", Exact),
    ("autoNonNull", Exact),
    ("autoUnreachable", Exact),
    ("autoVar", Exact),
    ("autoNull", Exact),
    ("autoUndefined", Exact),
    ("autoNonNullBranch", Exact),
    ("autoLengthTarget", Exact),
    ("autoNullInitial", Exact),
    ("autoAssignedNull", Exact),
    ("autoAssignedRegularLiteral", Exact),
    ("autoBindingElementDefault", Exact),
    ("evolvedDestructuringDefault", Exact),
    ("evolvedAssignedArray", Exact),
    ("evolvedPushArguments", Exact),
    ("evolvedUnrelatedReceiver", Exact),
    ("evolvedReceiverWrappers", Exact),
    ("evolvedIndexAny", Exact),
    ("evolvedIndexUndefined", Exact),
    ("evolvedIndexNumericString", Exact),
    ("evolvedIndexContextFree", Exact),
    ("evolvedIndexStringRecovery", Exact),
    ("evolvedArgumentOrder", Exact),
    ("evolvedArgumentOrderSwapped", Exact),
    ("evolvedNestedLoop", Exact),
    ("evolvedLengthAfterPush", Exact),
    ("evolvedPushTargetAfterPush", IMPLICIT_PRELUDE),
    ("evolvedUnshiftTarget", IMPLICIT_PRELUDE),
    ("evolvedIndexTarget", Exact),
    ("evolvedIndexStringTarget", Exact),
    ("evolvedIndexUndefinedTarget", Exact),
    ("evolvedIndexContextFreeTarget", Exact),
    ("evolvedUncalledPush", Exact),
    ("evolvedParenthesizedTarget", Exact),
    ("evolvedCommaTarget", Exact),
    ("evolvedAssignedRightNotTarget", IMPLICIT_PRELUDE),
    ("evolvedDestructuringTarget", Exact),
    ("evolvedNeverJoin", Exact),
    ("evolvedMixedJoin", Exact),
    ("evolvedSubtypeFinal", Exact),
    ("evolvedAssertion", Exact),
    ("evolvedNarrowed", Exact),
    ("evolvedForIn", Exact),
    ("evolvedSwitch", Exact),
    ("evolvedConstClosure", Exact),
    ("compoundEvolving", Exact),
];

#[test]
fn automatic_types_and_evolving_arrays_evolve_as_the_compiler() {
    assert_case("", "cases/evolving.ts", &EVOLVING);
}
