//! Capability F, task N4 (docs/flow-plan.md): `instanceof`, `in` and private
//! `#x in` narrowing (`narrowTypeByInstanceof`, `narrowTypeByInKeyword`,
//! `narrowTypeByPrivateIdentifierInInExpression` and the `in` missing-type
//! branch), in every option profile of the N0 flow families, including the
//! `switch (true)` and inlined alias routes to the same dispatch and a project
//! without a global `Record`. The N4 rows of the case files that mix families
//! (the unrelated guards, recovery values, narrowed consumers and
//! `assertsAnyObject`) are queried by `tests/type_flow_predicates.rs`, which
//! holds those files' only inventory. Expected answers are the pinned
//! TypeScript 7.0.2 goldens (`fixtures/types/flow-families/**/expected-*.json`).
#[path = "support/flow_families.rs"]
mod flow_families;
mod support;
use flow_families::Expect::Exact;
use flow_families::{Expect, assert_case};

/// Every `cases/instanceof.ts` read, in source order: both branches of class,
/// `Date`, `Object` and `Function` right operands on unions, `unknown` and
/// `any`; `[Symbol.hasInstance]` with a type predicate and with `boolean`; a
/// non-`any` `prototype` over construct signatures, erased generic construct
/// signatures; operands that are not function objects, so the type is
/// unchanged before any instance type (a value of the library's `Function`
/// interface, which declares no signatures and no `bind`, and a plain
/// object); generic references and a type parameter; a union right operand;
/// an optional chain containing the reference; a property reference; the
/// ten-constituent key-property path; the `switch (true)` and alias routes;
/// and `getInstanceType`'s empty object type (a call-only function object)
/// and a primitive construct return, both branches, whose false branch keeps
/// the type, including a reference of exactly that primitive type.
const INSTANCEOF: [(&str, Expect); 34] = [
    ("instanceofTrue", Exact),
    ("instanceofFalse", Exact),
    ("instanceofUnknown", Exact),
    ("instanceofUnknownFalse", Exact),
    ("instanceofAnyObject", Exact),
    ("instanceofAnyFunction", Exact),
    ("instanceofUnknownObject", Exact),
    ("instanceofAnyDate", Exact),
    ("instanceofAnyFalse", Exact),
    ("instanceofHasInstance", Exact),
    ("instanceofHasInstanceFalse", Exact),
    ("instanceofHasInstanceBoolean", Exact),
    ("instanceofPrototype", Exact),
    ("instanceofErased", Exact),
    ("instanceofEmpty", Exact),
    ("instanceofEmptyFalse", Exact),
    ("instanceofNotFunction", Exact),
    ("instanceofGeneric", Exact),
    ("instanceofGenericUnknown", Exact),
    ("instanceofTypeParameter", Exact),
    ("instanceofUnionRight", Exact),
    ("instanceofOptionalChain", Exact),
    ("instanceofOptionalChainFalse", Exact),
    ("instanceofProperty", Exact),
    ("instanceofKeyProperty", Exact),
    ("instanceofKeyPropertyFalse", Exact),
    ("instanceofSwitchTrue", Exact),
    ("instanceofSwitchTrueDefault", Exact),
    ("instanceofAlias", Exact),
    ("instanceofCallable", Exact),
    ("instanceofCallableFalse", Exact),
    ("instanceofConstructPrimitive", Exact),
    ("instanceofConstructPrimitiveFalse", Exact),
    ("instanceofConstructPrimitiveSame", Exact),
];

/// Every `cases/in.ts` read, in source order: both branches of a known
/// property, constant and wide keys, an unknown property (the `Record`
/// intersection), optional and index-signature members, the missing-type
/// branch under and without `exactOptionalPropertyTypes` (with its
/// `hasOwnProperty` control), a property reference, private `#x in` with
/// instance, static, unmatched (`as`) and undeclared names, and the
/// `switch (true)` and alias routes, private names first.
const IN: [(&str, Expect); 25] = [
    ("inTrue", Exact),
    ("inFalse", Exact),
    ("inConstantName", Exact),
    ("inWideName", Exact),
    ("inUnknownProperty", Exact),
    ("inUnknownPropertyFalse", Exact),
    ("inUnknownPropertyUnion", Exact),
    ("inOptionalTrue", Exact),
    ("inOptionalFalse", Exact),
    ("inIndexTrue", Exact),
    ("inIndexFalse", Exact),
    ("inMissingType", Exact),
    ("inMissingTypeFalse", Exact),
    ("hasOwnMissingType", Exact),
    ("inProperty", Exact),
    ("privateInTrue", Exact),
    ("privateInFalse", Exact),
    ("privateInStatic", Exact),
    ("privateInObject", Exact),
    ("privateInMissing", Exact),
    ("inSwitchTrue", Exact),
    ("inSwitchTrueDefault", Exact),
    ("inAlias", Exact),
    ("privateInSwitchTrue", Exact),
    ("privateInAlias", Exact),
];

/// Both `no-record/cases.ts` reads: without a global `Record`
/// (`getGlobalRecordSymbol` is nil, TS2318), an unknown property leaves the
/// input type; a known one still filters.
const NO_RECORD: [(&str, Expect); 2] = [("inNoRecord", Exact), ("inNoRecordKnown", Exact)];

#[test]
fn instanceof_narrows_as_the_compiler() {
    assert_case("", "cases/instanceof.ts", &INSTANCEOF);
}

#[test]
fn in_and_private_in_narrow_as_the_compiler() {
    assert_case("", "cases/in.ts", &IN);
}

#[test]
fn in_without_a_global_record_returns_the_input_type() {
    assert_case("no-record", "cases.ts", &NO_RECORD);
}
