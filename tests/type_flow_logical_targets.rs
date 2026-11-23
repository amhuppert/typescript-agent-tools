//! Capability F, task N6 (docs/flow-plan.md): reads inside a logical
//! expression that `isTopLevelLogicalExpression` excludes, which the binder
//! (`bindLogicalLikeExpression`) binds with the enclosing conditional targets
//! instead of its own post-expression join. Each parent role that excludes it
//! (`if`, `while`, `do`, `for` and conditional-expression conditions, a logical
//! parent and an optional chain's receiver) is reached plain, through
//! parentheses and through `!`, in every option profile of the N0 flow
//! families. Expected answers are the pinned TypeScript 7.0.2 goldens
//! (`fixtures/types/flow-families/expected-*.json`).
#[path = "support/flow_families.rs"]
mod flow_families;
mod support;
use flow_families::Expect::Exact;
use flow_families::{Expect, assert_case};

/// Every `cases/logical.ts` read, in source order: the seven excluded parent
/// roles, each plain, parenthesized and negated; `||` and `??` under an `if`;
/// a logical expression nested in another's right operand; and the top-level
/// controls (an initializer and a call argument), which own their join.
const LOGICAL: [(&str, Expect); 26] = [
    ("logicalIf", Exact),
    ("logicalIfParen", Exact),
    ("logicalIfNot", Exact),
    ("logicalWhile", Exact),
    ("logicalWhileParen", Exact),
    ("logicalWhileNot", Exact),
    ("logicalDo", Exact),
    ("logicalDoParen", Exact),
    ("logicalDoNot", Exact),
    ("logicalFor", Exact),
    ("logicalForParen", Exact),
    ("logicalForNot", Exact),
    ("logicalConditional", Exact),
    ("logicalConditionalParen", Exact),
    ("logicalConditionalNot", Exact),
    ("logicalLogicalParent", Exact),
    ("logicalLogicalParentParen", Exact),
    ("logicalLogicalParentNot", Exact),
    ("logicalOptionalReceiver", Exact),
    ("logicalOptionalReceiverParen", Exact),
    ("logicalOptionalReceiverNot", Exact),
    ("logicalIfOr", Exact),
    ("logicalIfCoalesce", Exact),
    ("logicalNestedRight", Exact),
    ("logicalTopLevel", Exact),
    ("logicalArgument", Exact),
];

#[test]
fn logical_reads_bind_with_their_enclosing_targets() {
    assert_case("", "cases/logical.ts", &LOGICAL);
}
