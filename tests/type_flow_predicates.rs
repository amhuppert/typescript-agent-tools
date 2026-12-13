//! Capability F, tasks N3 and N4 (docs/flow-plan.md): predicate narrowing.
//! Reads narrowed by declared `is`/`this is` predicates in conditions,
//! `asserts` and `asserts is` calls, inferred predicates
//! (`getTypePredicateFromBody`) and `never`-returning calls, through
//! `narrowTypeByTypePredicate` and `getNarrowedType`, in every option profile
//! of the N0 flow families. The tables of the case files that mix families
//! (`unrelated.ts`, `recovery.ts`, `consumers.ts`) are their only inventory:
//! this file also queries their `instanceof` and `in` rows (N4), whose own
//! case files are `tests/type_flow_instanceof_in.rs`'s. Expected answers are
//! the pinned TypeScript 7.0.2 goldens
//! (`fixtures/types/flow-families/expected-*.json`).
#[path = "support/flow_families.rs"]
mod flow_families;
mod support;
use flow_families::Expect::{Exact, Recovery, RecoveryExcept};
use flow_families::{Expect, assert_case};

/// Every `cases/predicates.ts` read, in source order. `assertsAnyObject`
/// narrows `assertTruthy(value instanceof Object)` by `narrowTypeByInstanceof`
/// (N4): `any` stays `any` for the global `Object`.
const PREDICATES: [(&str, Expect); 34] = [
    ("predicateTrue", Exact),
    ("predicateFalse", Exact),
    ("predicateUnknown", Exact),
    ("predicateUnionFalse", Exact),
    ("predicateNonMatching", Exact),
    ("predicateMethod", Exact),
    ("predicateThis", Exact),
    ("predicateThisFalse", Exact),
    ("predicateOptionalChain", Exact),
    ("predicateOptionalChainFalse", Exact),
    ("predicateDiscriminant", Exact),
    ("predicateDiscriminantArgument", Exact),
    ("predicateAnyObject", Exact),
    ("predicateAnyFunction", Exact),
    ("predicateAnyClass", Exact),
    ("predicateUnknownObject", Exact),
    ("predicateOptionalCallFalse", Exact),
    ("predicateGeneric", Exact),
    ("assertsIs", Exact),
    ("assertsIsUnion", Exact),
    ("assertsMethod", Exact),
    ("assertsThis", Exact),
    ("assertsNonMatching", Exact),
    ("assertsOptionalChain", Exact),
    ("assertsDiscriminant", Exact),
    ("assertsPlain", Exact),
    ("assertsPlainAnd", Exact),
    ("assertsAnyObject", Exact),
    ("neverReturn", Exact),
    ("predicateKeyProperty", Exact),
    ("predicateKeyPropertyFalse", Exact),
    // Display reduces the established narrowed intersection to normal never.
    ("predicateKeyPropertyUnknownKey", Exact),
    // The worker's false branch for an `unknown` reference, and a repeated
    // narrowing: the left call's false branch, reached through the right
    // operand, asks the true key the left call stored, a cache hit.
    ("predicateUnknownReferenceFalse", Exact),
    ("predicateRepeated", Exact),
];

/// Every `cases/inferred.ts` read: inferred predicates through calls and the
/// `filter`/`find` overloads that take a predicate.
const INFERRED: [(&str, Expect); 11] = [
    ("inferredFilter", Exact),
    ("inferredFilterDefined", Exact),
    ("inferredFind", Exact),
    ("inferredCall", Exact),
    ("inferredCallFalse", Exact),
    ("inferredDeclaration", Exact),
    ("inferredBooleanAlias", Exact),
    ("inferredOneSided", Exact),
    ("inferredEmptyObject", Exact),
    ("inferredUnconstrained", Exact),
    ("inferredConstrained", Exact),
];

/// Every `cases/unrelated.ts` read: a read whose flow path crosses an
/// `instanceof`, `in` or private `#x in` condition, or a predicate or
/// assertion call, about another reference keeps its declared type; the
/// plain assertion is the control.
const UNRELATED: [(&str, Expect); 7] = [
    ("unrelatedInstanceof", Exact),
    ("unrelatedInstanceofInside", Exact),
    ("unrelatedIn", Exact),
    ("unrelatedPrivateIn", Exact),
    ("unrelatedPredicate", Exact),
    ("unrelatedAssertion", Exact),
    ("unrelatedPlainAssertion", Exact),
];

/// Every `cases/recovery.ts` read. The `instanceof` rows consume an
/// unresolved constructor or `[Symbol.hasInstance]` predicate type, the `in`
/// row an unresolved key type, the predicate and assertion rows an
/// unresolved callee or predicate type, the automatic and evolving rows one
/// or two unresolved parameter types, and the constructor row an unresolved
/// parameter type that property inference reads (N7b).
const RECOVERY: [(&str, Expect); 15] = [
    (
        "recoveryInstanceof",
        Recovery {
            missing: "MissingConstructor",
            occurrence: 0,
        },
    ),
    (
        "recoveryHasInstance",
        Recovery {
            missing: "MissingInstance",
            occurrence: 0,
        },
    ),
    (
        "recoveryInKey",
        Recovery {
            missing: "MissingKey",
            occurrence: 0,
        },
    ),
    (
        "recoveryPredicateCallee",
        Recovery {
            missing: "MissingCheck",
            occurrence: 0,
        },
    ),
    (
        "recoveryPredicateType",
        Recovery {
            missing: "MissingPredicateType",
            occurrence: 0,
        },
    ),
    (
        "recoveryAssertCallee",
        Recovery {
            missing: "MissingAssert",
            occurrence: 0,
        },
    ),
    (
        "recoveryAssertType",
        Recovery {
            missing: "MissingAssertedType",
            occurrence: 0,
        },
    ),
    // The evolving push and the automatic assignment consume the unresolved
    // item only where `noImplicitAny` makes the variable automatic; elsewhere
    // the declared `any[]`, `never[]` or `any` is the answer (evidence, N5a).
    (
        "recoveryEvolving",
        RecoveryExcept {
            missing: "MissingItem",
            occurrence: 0,
            exact_in: &["loose", "implicit"],
            error_typed: false,
            then: None,
        },
    ),
    (
        "recoveryAuto",
        RecoveryExcept {
            missing: "MissingItem",
            occurrence: 1,
            exact_in: &["loose", "implicit"],
            error_typed: true,
            then: None,
        },
    ),
    // Constructor inference reads the unresolved parameter's error type
    // through the assignment; only `noImplicitAny` infers (evidence, N7b).
    (
        "recoveryConstructor",
        RecoveryExcept {
            missing: "MissingItem",
            occurrence: 2,
            exact_in: &["loose", "implicit"],
            error_typed: true,
            then: None,
        },
    ),
    (
        "recoveryInferred",
        Recovery {
            missing: "MissingCheck",
            occurrence: 1,
        },
    ),
    // A repeated predicate over the recovered type. Its first narrowing
    // returns the declared type, so the branch label stops before the right
    // operand: no second narrowing and no cache hit (evidence, N3).
    (
        "recoveryPredicateTypeRepeated",
        Recovery {
            missing: "MissingPredicateType",
            occurrence: 0,
        },
    ),
    // The right call narrows the left call's unchanged declared union by the
    // same recovered candidate: the `getNarrowedType` key the left call
    // stored, a cache hit that must replay its recovery (evidence, N4).
    (
        "recoveryPredicateTypeCacheHit",
        Recovery {
            missing: "MissingPredicateType",
            occurrence: 0,
        },
    ),
    // Two unresolved names in one evolving push. The compiler acquires the
    // arguments in order (the golden's `errorTypeNodes`), so the first
    // argument's missing type is the failure and the second is among its
    // causes; the swapped call reverses them (evidence, N5b).
    (
        "recoveryPushOrder",
        RecoveryExcept {
            missing: "MissingFirst",
            occurrence: 0,
            exact_in: &["loose", "implicit"],
            error_typed: false,
            then: Some(("MissingSecond", 0)),
        },
    ),
    (
        "recoveryPushOrderSwapped",
        RecoveryExcept {
            missing: "MissingSecond",
            occurrence: 1,
            exact_in: &["loose", "implicit"],
            error_typed: false,
            then: Some(("MissingFirst", 1)),
        },
    ),
];

/// Every `cases/consumers.ts` read: receivers and members narrowed by
/// `instanceof`, predicates or discriminants, and the narrowed callee (N8b).
const CONSUMERS: [(&str, Expect); 9] = [
    ("receiverViaInstanceof", Exact),
    ("drawViaInstanceof", Exact),
    ("receiverViaPredicate", Exact),
    ("drawViaPredicate", Exact),
    ("receiverViaDiscriminant", Exact),
    ("drawViaDiscriminant", Exact),
    ("calleeNarrowed", Exact),
    ("receiverBuilder", Exact),
    ("receiverBuilderPredicate", Exact),
];

#[test]
fn declared_and_assertion_predicates_narrow_as_the_compiler() {
    assert_case("", "cases/predicates.ts", &PREDICATES);
}

#[test]
fn inferred_predicates_narrow_calls_and_array_methods_as_the_compiler() {
    assert_case("", "cases/inferred.ts", &INFERRED);
}

#[test]
fn conditions_about_another_reference_leave_the_read_unchanged() {
    assert_case("", "cases/unrelated.ts", &UNRELATED);
}

#[test]
fn recovery_values_consumed_by_narrowing_stay_located_failures() {
    assert_case("", "cases/recovery.ts", &RECOVERY);
}

#[test]
fn narrowed_receivers_answer_their_narrowed_types() {
    assert_case("", "cases/consumers.ts", &CONSUMERS);
}
