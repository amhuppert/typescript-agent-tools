# Contextual JSX classification (C-N1b)

`tools/type-native-contextual-jsx-gaps-oracle.test.mjs` verifies the pristine
TypeScript Go 7.0.2 release and compares ordinary compiler requests to the
three immutable `expected-*.json` files. It never captures product answers.
The dedicated Rust file combines those native relationships/types with the
maintained product exclusion contract: demanded JSX dependencies use
`jsx_typing_required`. Native TypeScript does not use that failure vocabulary.

`member.tsx` minimizes the frozen TasksSection callback/prelude route. Its
nested `tasks.map` expression encloses a CollapsibleText attribute and a
CompactMarkdown child. Native has five occurrences. The product must retain
the declaration and ordinary property read, and report three gaps: the nested
contextual dependency with its separate parent range, then two simpler
attribute-role exclusions. An excluded native occurrence remains a gap.

| Parent / control | Public proof and limit |
| --- | --- |
| JsxExpression | `jsx-expression` and `forward` use a generic union constraint to demand context; Q5's options object and the member prelude demand it too. Parent range remains distinct from the candidate/literal. |
| JsxSpreadAttribute | `spread` demands context for a generic union constraint; Q5 all-literals also demands the spread object's context even though native does not construct Options there. |
| JsxAttribute | Direct string selection stops at the existing semantic-selection gate (`attribute-string`); an element-valued attribute is intercepted by the containing JSX result gate (`attribute`). Neither proves traversal of this pending branch. |
| JsxOpeningElement / JsxSelfClosingElement | Tag reads return the declared callable type without generic-context demand. Independently, `reference_has_context_role` excludes tag names; the attributes container is not a supported public type anchor. These controls do not prove pending-branch traversal. |
| YieldExpression | `yield` reaches the distinct contextual yield refusal; generic reason stays unchanged. |
| Decorator | `decorator` reaches the distinct contextual decorator refusal; generic reason stays unchanged. |
| ImportAttribute | `import` selects the literal string and stops at semantic selection. No claim that its pending recipe ran; ordinary compiler type requests return the native error-type sentinel here. |
| Healthy/no demand | `no-demand` reads a concrete number in JSX; `ordinary` reads a generic with absent context; `annotation` supplies its own supported assertion context inside JSX. |

The two string-position native requests (`import`, `attribute-string`) return
`any` with `errorType: true`, not valid contextual types. The native source
parent dispatch is the evidence for their separate contextual operations;
the public control shows this product's earlier selection boundary.

All JSX uses preserve mode, strict checking and ordinary modern decorators.
The parent switch has no compiler-option split. No legacy-decorator, JSX
runtime-mode, InWith, or active-frame precedence conformance is claimed here;
those guards and request/cache identities are unchanged. Forwarding through
parentheses/non-null and assertion interception are directly tested. This
matrix is classification and public reachability proof, not full contextual
or JSX conformance. See `docs/flow-contextual-jsx-evidence.md` for receipts and
remaining corpus/performance gates.
