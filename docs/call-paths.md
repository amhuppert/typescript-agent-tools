# Compare calls to a target

```sh
tsparse --call-paths --project tsconfig.json createRunRouteHandlers.checkWorkflow createRunRouteHandlers.launchWorkflow --to compileBind2
```

Use one or more entry points and one target. Each is a
[selector](navigation.md#selectors): an exact or dotted `NAME`, `FILE:NAME`,
`FILE:LINE` or `FILE:LINE:COLUMN`. An operand may list several entry points in
one file (`FILE:a,b`), and `--to` takes one selector. A line is the innermost
declaration around it. Choose a callable with a
searchable implementation. A missing or ambiguous selection stops the
comparison. Use a candidate location to disambiguate.

Each entry reports whether the analysis found a path. The result groups
authored calls by their role in the comparison.

- **Paths** shows the union of calls from the entries to the target. A
  shared call appears once per possible callee, even across recursive
  routes. Compare the source arguments, for example `directSource(req, true)`
  versus `directSource(req, false)`.
- **Other callers** lists direct calls to the target outside those paths,
  including calls at module level.
- **Other calls along paths** shows side calls in the same functions. A
  nearby `if (check) return checkedResponse(prepared)` and a call to
  `startLaunch` can explain the fork. A prefix quotes preceding text
  on that line. It makes no claim about the branch a caller takes.

The analysis follows possible dispatch in a single [value-flow](value-flow.md)
solve of the searched project. It can mix values from different callers.
Modeled callbacks such as `items.map(fn)` appear at the calling expression.
Uncertain calls reachable from an entry appear first in `unknowns`.
It cannot prove a route executes or that two modes behave identically.
The same [memory and time considerations](../ENVELOPE.md#capability-f-value-flow-exception-approved-2026-11-30)
apply. Use `--references --calls` for a focused search for uses of one name.

An uncertain call anywhere in the search or a missing module makes the
comparison partial (exit 1), including when no path was found. Inspect
`unknowns` and `coverage.gaps` before removing a caller. An edge marked
`?` has a possible callee and uncertain dispatch. Exit 0 means complete
within the authored call model. Usage or input errors exit 2.

The JSON lists `paths`, `other_callers` and `branches` share a 200-edge
budget in that order. `--limit N` adjusts display budgets and `--limit all`
shows every record. In text, gaps with one cause are
[one line](references.md#gaps), at most 10; JSON has every gap. A display cut leaves reachability and status unchanged.
Each expression shows up to 512 UTF-8 bytes and its prefix up to 128,
with an ellipsis at a cut. The location covers the full expression.
