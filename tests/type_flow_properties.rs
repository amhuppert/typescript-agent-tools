//! Capability F, task N7 (docs/flow-plan.md): property types and reads. The
//! first sixteen rows and the last ten are N7b's: under `noImplicitAny` an
//! unannotated property without initializer takes the type its class's
//! constructor (`getFlowTypeInConstructor`) or static blocks, in order
//! (`getFlowTypeInStaticBlocks`), assign to a fresh `this.name` reference,
//! no type where every assignment is nullable or none exists, and its own
//! `declare` base-class type without a constructor or block; elsewhere it is
//! `any`. The ten between them are N7a's: `getFlowTypeOfAccessExpression`'s
//! used-before-assignment branch, where a `this.p` read in its class's
//! constructor under `strictNullChecks` and `strictPropertyInitialization`,
//! whose flow still contains the assumed `undefined`, answers the declared
//! property type after the diagnostic's prerequisites (TS2565). Its controls
//! cover each gate: an assignment before the read, a declared type that
//! already contains `undefined`, an initializer, a method instead of the
//! constructor, an assignment on only one branch, and the before-declaration
//! reads that TS2729 reports but this branch does not decide; its last two
//! separate the declared type from the flow type without `undefined`: a
//! narrowing that keeps the assumed `undefined`, and a compound assignment
//! target, whose literal-base conversion follows this branch. Expected
//! answers are the pinned TypeScript 7.0.2 goldens
//! (`fixtures/types/flow-families/expected-*.json`).
#[path = "support/flow_families.rs"]
mod flow_families;
mod support;
use flow_families::Expect::{CircularExcept, Exact, RecoveryExcept};
use flow_families::{Expect, assert_case};

/// Every `cases/properties.ts` read, in source order: sixteen automatic
/// property inferences (N7b), the ten before-use reads and controls (N7a),
/// then ten inference controls (N7b): the return flow's exits, an unreachable
/// return flow, the automatic array type, a compound and a circular
/// assignment, the computed and private names the reference is created
/// with, a static block's enclosing flow, and static blocks' first-type stop
/// and nullable continuation.
const PROPERTIES: [(&str, Expect); 36] = [
    ("ctorBranches", Exact),
    ("ctorNullOnly", Exact),
    ("ctorUnassigned", Exact),
    ("ctorOptional", Exact),
    ("ctorNullable", Exact),
    ("ctorPrivate", Exact),
    ("ctorEvolving", Exact),
    ("ctorDeclare", Exact),
    ("declareBase", Exact),
    ("noConstructor", Exact),
    ("staticBlock", Exact),
    ("staticBlocksSecond", Exact),
    ("staticBlockNullOnly", Exact),
    ("staticPrivate", Exact),
    ("staticNoBlock", Exact),
    ("staticDeclare", Exact),
    ("beforeUse", Exact),
    ("afterAssignment", Exact),
    ("beforeUseOptional", Exact),
    ("beforeUseInitialized", Exact),
    ("beforeUseMethod", Exact),
    ("beforeUseBranch", Exact),
    ("parameterPropertyBeforeUse", Exact),
    ("staticInitializerBeforeUse", Exact),
    ("beforeUseNarrowed", Exact),
    ("beforeUseCompound", Exact),
    ("ctorExits", Exact),
    ("ctorAlwaysThrows", Exact),
    ("ctorEmptyArray", Exact),
    ("ctorCompound", Exact),
    // Reading the property in its own assignment is the compiler's circular
    // resolution (TS7022, `any`): the product's located circularity failure.
    (
        "ctorSelfReference",
        CircularExcept {
            class: "CtorSelfReference",
            exact_in: &["loose", "implicit"],
        },
    ),
    ("ctorComputed", Exact),
    ("ctorPrivateText", Exact),
    ("staticEnclosingFlow", Exact),
    ("staticFirstStops", Exact),
    // The first block's comma reads an unresolved value; its result is
    // nullable, so the second block decides, and the read keeps the recovery.
    (
        "staticRecoveredNullable",
        RecoveryExcept {
            missing: "missingFirst",
            occurrence: 0,
            exact_in: &["loose", "implicit"],
            error_typed: false,
            then: None,
        },
    ),
];

#[test]
fn property_inference_and_reads_before_assignment_match_the_compiler() {
    assert_case("", "cases/properties.ts", &PROPERTIES);
}
