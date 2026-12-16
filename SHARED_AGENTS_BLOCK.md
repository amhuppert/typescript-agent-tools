## TypeScript Navigation, Queries, and Editing (`tsparse`)

Use `tsparse` (and load the `tsparse` skill) as your primary workflow for reading, searching, analyzing, and editing TypeScript/TSX code—before reaching for `rg`/`grep` or reading whole files. `tsparse` understands TypeScript 7 syntax, scopes, import/export aliases, and receiver types, and reuses a warm background project service; latency depends on project size and machine load. Using it instead of raw file reads and text searches saves time, context tokens, and cost while avoiding false-positive text matches.

- **Skill:** Load the `tsparse` skill whenever navigating unfamiliar TypeScript modules, finding where a name is declared, tracing symbol/member references, types or runtime value relationships, or performing structured code edits.
- **Help:** Run `tsparse --help` for the operation index, or `tsparse --<op> --help` (e.g., `tsparse --edit-batch --help`, `tsparse --apply --help`) for an operation's flags, examples, and exit codes.
- **Service runtime directory:** Project queries reuse a background service whose private directory is `TSPARSE_SERVICE_DIR` when set, else `$TMPDIR/tsparse-UID` when `TMPDIR` is absolute and short enough, else `/tmp/tsparse-UID`. In a sandbox where `/tmp` is not writable, set `TMPDIR` or `TSPARSE_SERVICE_DIR` to a writable directory. Directory creation/inspection and lock failures (exit 2) name these remedies and explain why `TMPDIR` was skipped; privacy failures instead name a permission or ownership remedy, such as `chmod 700`. A passing doctor metadata check does not prove lock writability. If a query reports `transport.socket` and `tsparse --doctor --project TSCONFIG` passes, try the query once with `--direct` to isolate the service.
- **Platform and inputs:** `tsparse` builds and runs on macOS and Linux only. Project loading reads only regular files: a source, `tsconfig.json`, or `package.json` that is a pipe, device, or socket is refused with `PATH: not a regular file` (exit 2).
- **Service memory:** after a load or refresh, a `--references` or `--constructs` search, or a `--value-flow` request, the background service gives the memory the request freed back on a thread of its own (about 2.2 GB settled on a ~4,000-file project). The service replies to `--value-flow` before freeing its solver and graph. The next request waits for that cleanup, which can take several seconds. Queue time counts toward the client wait and falls outside the next query’s watchdog. The allocator trim can add about 0.2 s more.
- **Duplicate packages:** A package installed more than once with the same name, version, and installed peers is one program input, as TypeScript makes it; a request naming the other copy's file fails (`Unsupported`, exit 1) and names the file to query instead.
- **Compiler compatibility:** The nearest `node_modules/typescript/package.json` above the configuration selects TypeScript 5.6 rules for any 5.x version (only 5.6.3 is validated), or TypeScript 7 otherwise; TypeScript 7.0.2 remains the semantic authority. Under the 5.6 dialect, unknown options, enabled removed settings and invalid library names are `Config` failures (exit 1); unsupported settings or defaults such as ES5, classic/node10 resolution, or false `alwaysStrict` are `Unsupported` (exit 1), naming the option to correct. Read the error and the skill's full compatibility limits before changing configuration. Doctor reports the installed manifest/version, dialect, validation caveat and standard-library source.
- **JavaScript:** Under `allowJs`, plain ES module `.js`/`.jsx`/`.mjs`/`.cjs` files are analyzed like TypeScript, as is a CommonJS file whose one export is a top-level `module.exports = name;`, and a JSDoc `@type` on a variable (including `import("pkg").T`) is its declared type. Other CommonJS exports, `require`, expando assignments (`f.x = 1`), class `this.x =` members, and other JSDoc types and tags fail loading at the construct (`unsupported JavaScript: ...`, exit 1); use text search for such files. JavaScript is never edited.
- **Project semantics:** Definitions and construction queries share compiler selection, `baseUrl`/`paths`, JavaScript admission and package redirects with references and types. Import hints on a missed `--show --name` give the source module when present and lead to `--definition` at the existing specifier.

### Operations
- `tsparse [FILE|-]` (`--check`, `--tsx`): Parse a file or stdin into a TypeScript 7 JSON AST, or pass `--check` to validate syntax only (it also rejects `module X {}` namespaces, TS1540, as TypeScript 7 does, and TypeScript-only syntax in a JavaScript file).
- Use `tsparse --outline FILE [--project TSCONFIG] [--literal-limit N|all]` for declarations with `LINE:COLUMN`, kind and signature. Expand long literals with `--literal-limit all` independently of the entry count (`--limit`).
- Use `tsparse --test-outline FILE` to list nested tests and hooks. Copy a `--test-path` into a file-only `--show` after lines shift. Repeated paths remain ambiguous. Each listed `LINE:COLUMN` selects the statement for `--show --at` and, in TypeScript, `--insert-after --at`.
- Use `tsparse --show (--name NAME | --at [FILE:]LINE:COLUMN) [FILE] [--project TSCONFIG]` or `tsparse --show --test-path JSON FILE` for numbered source. Narrow `--name` with `--kind function`, `--top-level` (no catalog parent) or both. Valid misses by position and ambiguities offer exact retries when available. Where no declaration matches, `--at` on a statement's first token selects it. Add `--lines 1-3,8,20-25` (inclusive file lines), `--match deadline --context 2` (literal hits with context), or both. `--compact` marks each merged span with its file and range. Check gaps and the post-filter line cap. Excerpt JSON limits declaration metadata to kind, anchor and range. An empty excerpt still means the declaration was found.
- Use `tsparse --show-batch FILE` (or `-` for stdin) to read several declarations without a project. Supply `{"selections":[{"file":"a.ts","name":"launch","kind":"function","top_level":true},{"at":"b.ts:4:2"},{"file":"a.test.ts","test_path":["describe Widget.name","beforeEach"]}]}`. Keep the ordered excerpts and diagnostics even on a nonzero exit. With `--json`, inspect each entry in `results`.
- `tsparse --type --project TSCONFIG (--name NAME | --at [FILE:]LINE:COLUMN) [--expand]`: Inspect the reduced type summary (and optional structural graph); use-site tokens follow compiler control-flow narrowing, while declaration selection asks the declaration's type. A type name, including a one-name `import("…")` type, reports its whole type. An invalid import type yields a located failure.
- `tsparse --references --project TSCONFIG (--name NAME | --at [FILE:]LINE:COLUMN) [--calls] [--no-tests] [--file FILE]`: Group declarations and uses of a symbol or `Receiver.member`. Occurrence filters such as `--no-tests` apply after the configured project loads. On partial coverage (exit `1`), keep confirmed hits and check the gaps for missing import paths before ruling out callers. A missing optional package behind a dependency’s `export *` or `export type *` contributes no names and leaves other exports searchable.
- `tsparse --definition --project TSCONFIG (--name NAME [FILE] | --at [FILE:]LINE:COLUMN)`: Follow aliases and re-exports to the original declarations even when unrelated imports are broken. Use `--at` to isolate a known path. A member position exits `1` with the `--references` command that finds its declarations.
- `tsparse --constructs --project TSCONFIG (--name NAME | --at [FILE:]LINE:COLUMN) [--missing KEY] [--all-literals] [--no-tests] [--file FILE]`: List the object literals that construct an interface, class, or type alias, and the properties (optional ones too) each does not certainly provide; by default it examines literals naming one of its keys or none, and `--all-literals` (much slower) examines every literal.
- `tsparse --call-paths --project TSCONFIG ENTRY [ENTRY ...] --to TARGET` compares possible calls, branches and other callers in one whole-project value-flow solve. Use exact names, dotted selectors or FILE:LINE:COLUMN. Check uncertain dispatch and missing modules on exit 1.
- `tsparse --value-flow --project TSCONFIG (--name NAME | --at [FILE:]LINE:COLUMN) (--sources | --sinks) [--returns] [--limit N|all]`: A path through a project function's locals returns to the call it entered by. Shared storage and dispatch through a parameter or field can combine callers. Witnesses show possible flows and do not prove execution. Trace runtime origins or destinations with witnesses through bindings, calls (spread arguments from modeled arrays and tagged templates included), ordinary object methods and own accessors, receivers and lexical arrow `this`, plain-object and function fields, object and array patterns, rest and spread, `for … of` over arrays, Map, Set and modeled Map iterators, ordinary/class construction, inheritance, class/object super properties and initialization, public and authored private auto-accessor backing storage, lexical private fields/methods/accessors and brand tests, value-resolved element and computed public definition keys (standard well-known symbols included), distinct unknown-key stores, field/parameter-property declaration roots, exact instance/static callable members, implicit instanceof, selected conversion hooks (including array-length writes), compound/update write-back and primitive property reads, and prototype lookup, own function prototypes and index-insensitive array and rest-parameter elements, and the built-in array methods `push`, `map`, `filter`, `find`, `forEach`, `some`, `every`, `flatMap`, `slice`, `flat()`, `includes`, `indexOf`, `join`, `sort`, `reverse`, `at`, `shift`, `pop`, `findLast`, `findIndex`, `findLastIndex`, `unshift`, `splice`, `reduce` and `entries` on arrays the project created, and `Array.from` of a project array, Map, Set or iterator. Direct library-global `new Map` and `new Set` create `map` and `set` origins. `Map.set/get` and `Set.add` carry stored values, with destinations `map_keys`, `map_values` and `set_elements`. Map `keys/values/entries` return a `map_iterator`. Iteration yields keys, values or an `entry_pair` from a Map, and elements from a Set. Both collections summarize `has/delete/clear` and `size`. Other built-in calls keep their external boundary. These include `forEach` on either collection and `Set.keys()`, `Set.values()` and `Set.entries()`. Ordinary parameters require `--at`, type-only targets are refused, unknowns are located where values cross into external or deferred code, and every result states the assumptions `closed_project`, `unmodified_builtins` and `source_semantics`; it also sets aside rare code (accessors under computed keys, an accessor and a data property replacing each other, `delete`, custom `then` and conversion hooks, prototype rewiring) without listing it. A slot that more than 256 distinct values reach, counted by creation site (a generic helper's parameter, a callback registry), keeps 256 and reports one `too_many_values` unknown at itself: answers through it are partial and name it, a value it turned away is not followed past it, and operations on its values name it too; select a value nearer the point of interest or read the helper. Accessor declaration names select the owning property’s readable value (getter-return sources and existing read destinations); setter input stays separate. `partial` (exit 1) still delivers its results; each unknown names a reason (`external_code` for code outside the project, `too_many_values` for a project slot past its value limit, and others), is not a gap that a re-run could close, and implicit `undefined` is never listed. Output is capped at 200 results, 50 unknowns, 16 steps per path shown and 50 ambiguity candidates, so a `complete` answer may print fewer results than its header counts; a cut changes neither the outcome, the counts nor the exit code, and its last line (or `display.next.argv` with `--json`) gives the command that shows the rest, which runs through the service like any request without `--direct` (to continue a `--direct` request, for example when the service directory is unusable, add `--direct` to it); `--json -o FILE` writes the whole answer. Each request examines the whole project (about a minute and 7 GB on ~4,000 files). Run it occasionally, one at a time, never in a loop. Allow for several seconds of service cleanup after the reply.
- `tsparse --replace-body (--name NAME | --at [FILE:]LINE:COLUMN) --from FRAGMENT [--plan PLAN]`: Preview replacing the body of a function, method, constructor, accessor, or arrow function.
- `tsparse --insert-after (--name NAME | --at [FILE:]LINE:COLUMN) --from FRAGMENT [--plan PLAN]`: Preview inserting complete statements after a selected declaration's statement, or after a statement-list statement whose first token is at `--at` where no declaration is named or anchored at the position (such as an `it(...)` test); a refused callback may name its enclosing statement's position.
- `tsparse --edit-batch EDITS [--project TSCONFIG] [--plan PLAN]` previews `replace_body`, `insert_after`, `replace_declaration`, `insert_member`, `replace_member` and `delete_member` by `name` or `at`. Select the owner for members and supply the exact key for deletion. For `add_import` or `remove_import` give `file` and one named import in `fragment` or `from`. With `--project`, use `move_declaration` or `rename_symbol` alone with `to`. Review the forwarding import and re-export for a self-contained move or the verified lexical references for a rename. Both check for conflicting re-exports. Run the project typecheck after applying.
- `tsparse --apply PLAN`: Atomically write a saved `--plan` to disk after verifying every target file's original bytes and identity; replaced files keep only their permission mode (no extended attributes, ACLs, owner, or group).
- `tsparse --references-status --project TSCONFIG`: Report the state, PID, generation, idle time, and limits of the project's background service.
- `tsparse --references-stop --project TSCONFIG`: Stop the project's background service and release its cached snapshot.
- `tsparse --references-serve --project TSCONFIG`: Run the project's background service in the foreground until idle.
- `tsparse --doctor [--project TSCONFIG [--load]]`: Check build capabilities, `TSPARSE_*` environment variables, the runtime directory (which of `TSPARSE_SERVICE_DIR`, `$TMPDIR/tsparse-UID`, or `/tmp/tsparse-UID` was chosen and why) and its permissions, and service health; with `--project`, also the installed TypeScript compiler and the dialect it selects (a TypeScript 5.x project's configuration, module resolution including `baseUrl`, and its compiler's own standard libraries follow TypeScript 5.6.3's rules). Add `--load` to start or reuse the project service and report the failing stage, dependency path and coverage impact.

### Report Issues, Friction, and Enhancements
Do not work around `tsparse` problems silently. In your final response, surface any bugs, workflow friction, misleading diagnostics or remedies, stale/incorrect results, or missing capabilities/enhancements that forced you to fall back to text search or raw file reads—include the exact command run, its output, and what you needed instead.

### Semantic Results and Failures

Thrown values reach `catch` bindings across calls and through `await`. A catch binding always includes an `external_code` unknown because the runtime and external code can throw. Thrown values can leave examined code at an escaped function, an uncalled export, the file top level or an async function with a possibly unhandled rejection. For these exits, `--sinks` reports one reachable `external_code` site. When an object or callable leaves this way, its storage or callable entry has an `external_code` unknown at its origin. A generator body’s throws reach the iteration deferral at its call.

`--type --at` at a use site follows the compiler's control-flow narrowing; declaration selection (`--name` or a declaration anchor) asks the declaration's type. Member receivers and construction dependencies use the same narrowing behavior. Unsupported or invalid/recovery dependencies remain explicit; resource and internal failures remain whole-query failures. `--value-flow` traces possible runtime identities through bindings, live imports, ordinary calls/returns, object-literal data fields and array elements: one field per allocation and exact key, shared by aliases, written by members, shorthand, `=` and logical assignment, read by dot, literal-key or value-resolved element access; field sinks carry `key` and `owner`. To trace a field's values, select with `--at` a property read's name (what it yields), a `=` target's name or `]` (what it is assigned), or the binding a read initializes. Selecting a literal's data member or shorthand (`--at`, or `--name box.item` from the catalog, which lists no shorthand) answers its own field: every value stored under the key through any alias, and its reads. For a computed name, `--at` its `[` or `]` selects the member the same way (the catalog lists no computed name), while inside the brackets selects the key expression; computed declarations use the runtime key rules below; deferred class forms retain uncertainty and noncomputed prototype initializers set prototype links. Examined ordinary functions retain callable/receiver identity with exact own fields (numeric keys stay separate). Ordinary function declarations/expressions own a distinct `prototype` origin with function owner metadata and a `constructor` back-reference; arrows/methods/accessors acquire prototype data only by a store. Prototype fields stay separate from function fields; replacement includes both old and new values. Function `name`/`length` reads are computed; writes to them and legacy `caller`/`arguments` are unsupported deferrals at the store. Function.prototype keys, including `call`/`apply`/`bind`, stay external under shadows; non-well-known symbol identities remain deferred. Ordinary `new` shares fixed/rest/default/spread entry and supplies its per-site `instance` as `this`; admitted constructor values reach a `constructed` sink. Arrows/methods remain nonconstructible after prototype stores. Results keep the instance plus only object-valued explicit returns (functions, arrays and regexp objects included); `--returns` still includes primitives. Select at `new` or terminal `)`. Internal links follow automatic/replacement/late prototype candidates without copying them into instance values; primitive prototypes use Object.prototype fallback and unknown/unmodeled ones stay explicit. Inherited methods/accessors retain the original receiver; data writes target its own fields. Candidate branches accumulate without shadow pruning, so automatic data branches may coexist with replacement accessors; receiver slots remain shared across new sites. Export/escape traversal retains callable entry and owned-field uncertainty through prototype cycles. Use property-expression anchors; stores add no catalog names. `Object.prototype` key reads are external unknowns; other absent keys add no origin. Each array literal and each function's trailing rest parameter owns one `elements` slot (sinks carry `owner`, no `key`) that every numeric key addresses, so indices merge; other keys are named fields, `Array.prototype` keys (`push`, `map`) are external reads and `length` is computed. Calls of `push`, `map`, `filter`, `find`, `forEach`, `some`, `every`, `flatMap`, `slice`, `flat()`, `includes`, `indexOf` and `join` on an array the project created (a literal, a rest array or an `array_method_result` array one of them returned) carry values as their ECMA-262 definitions do instead (V4h-1): `push` adds its arguments to the elements, a callback receives each element, a `computed` index and the array (`thisArg` as `this`), `map`/`flatMap`/`filter`/`slice`/`flat()` return a new `array_method_result` array per call site, `find` an element, the rest a `computed` value or nothing, and nothing escapes there. Since V4h-3 also `sort` (its comparator receives two elements) and `reverse` (both return the array), `at`/`shift`/`pop`/`findLast` (an element), `findIndex`/`findLastIndex` (a `computed` number), `unshift` and `splice` (store their items; `splice` returns a new `array_method_result`), `reduce` (one accumulator holding the initial value or an element and every callback return, which the call returns) and `entries()` (an `array_iterator` of `entry_pair` index-element pairs); removal is not modeled. `Array.from` of a project array, Map, Set or iterator returns a new `array_method_result` of what iterating it yields (or of what `mapFn` returns); any other argument keeps the external call. Project collection summaries also apply as listed above. Other built-in calls keep their external boundary. A rest parameter's binding holds its own array, never its contents: every call's extra arguments are its elements, and an uncalled export's or escaped function's are unknown elements. A call's spread argument (`f(head, ...xs)`) passes the elements of each array literal, rest array, `template_strings` array or `template_raw` array `xs` holds, never the array, through a `spread` step: arguments before the first spread keep exact positions, while the spread's elements and later arguments may reach every parameter from the count of ordinary arguments before them on, and their `argument` steps carry no `index`. Spreading any other value, a string included, is a located deferral at the spread; an external call's result (`arr.slice()`) or an unexamined global carries its uncertainty at that call or identifier instead. A tagged template (`` tag`a${x}` ``) is an ordinary call: the tag receives its site's `template_strings` array as argument 1 and each substitution unchanged, never converted to a string, as arguments 2 onward, and the call's value is the tag's return (`--at` on the closing backtick). Each template site has one `template_strings` array, located at its backticks and shared by its executions, whose `raw` field holds the site's `template_raw` array; both hold the literal pieces as `computed` values, except an invalid escape's cooked piece. Own object-literal getters and setters at admitted public keys execute through ordinary calls. Reads invoke getters with the actual receiver and return through a `getter` witness; writes pass the assigned value to setters through `setter` and `argument` witnesses. Definitions keep descriptor callables out of property data, and setter returns never replace assignment values. Getter-only writes create no field; setter-only reads have implicit undefined and no origin. A getter has no parameters; a setter has one non-rest, non-optional parameter, an identifier or a destructuring pattern (its default and annotation use the existing rules; an object pattern reads the stored value's keys, and an array pattern iterates it), and an explicit `this` parameter is erased. An accessor TypeScript rejects (a getter with parameters, a setter without exactly one, or with an optional or rest one) is a deferral at its member that its field exchanges with. A getter/setter pair is supported. Select an access's name or closing `]` for its result, or an admitted getter declaration with `--returns` for its own return slot. Setter `--returns` is refused. Accessor declaration names select the owning property’s readable value: `--sources` follows getter returns and `--sinks` their existing read destinations. Both names of a pair project the owning property's readable storage. Setter input stays separate; inspect its parameter or assignment. Setter-only roots are empty implicit undefined, with existing uncertainty preserved. Selection creates no call or receiver. Computed brackets select the field, interiors the key expression; computed names have no catalog entry. Collisions and descriptor replacement remain staged (every candidate kept, one unknown at the colliding field), noncomputed object-literal prototype initializers set prototype links; existing duplicate-member load failures remain whole failures. Built-in terminus uncertainty still applies, including an own getter named `toString`. Exported accessor functions use existing external entry; escaped objects retain located uncertainty at their escape sites.  Ordinary object methods define function values in their literal's exact keyed field: selecting the method token or computed-name bracket traces that field (including other stores), while `--returns` traces only that method's return slot. Property-reference calls and tags pass the actual object, function or modeled array into a non-arrow function's `this` destination, with a `receiver` witness; arrows retain their enclosing non-arrow slot even when called through another object. Parentheses and erased wrappers preserve call references; comma, assignment, logical and conditional values do not. Multiple calls may merge receivers. Free/global/boxed and top-level `this` remain located unknowns; an unused unknown receiver alone is not an effect. Async functions and generators are modeled functions: an async call's value is the function's `async_result`, whose resolution slot is its return slot, a generator call's a deferral at the call. `await` is PromiseResolve: a promise whose `constructor` can only be the built-in gives its resolution without reading `then`; any other value is resolved as an async `return` resolves it. An async `return` reads `then` (getters included), and a returned promise gives its resolution only when its `then` and `constructor` can only be the built-ins. A `then` or `constructor` that may be project or external code, also one external code may define on an escaped object, makes the `await` or `return` a deferral there: the value escapes and its resolution is that unknown. A property read on a nullish base throws and adds no unknown; one on another unmodeled or external receiver retains a located unknown; admitted primitive reads use wrapper termini and computed string own values. A write through an external value, such as `req.user = user` or `a.__proto__[0] = f`, reports the stored value's escape at the assignment and changes no other object's reads (a write to a built-in prototype is outside coverage under `unmodified_builtins`); a write to a primitive or other unmodeled receiver escapes the stored value at the assignment. It states the assumptions `closed_project`, `unmodified_builtins` (built-in objects keep their standard properties and prototypes; external code does not change project objects that never reached it) and `source_semantics` (down-leveling and emit helpers are not modeled), and reports located unknowns for deferred runtime forms (tagged templates in optional chains, iteration of an unmodeled iterable, `for await`, the patterns of `for … in` and `catch` heads; array patterns, array-literal spreads and `for … of` over arrays are modeled), each at its own site, where its operands escape and whose unknown its values are. A `using` or `await using` resource escapes at its declaration and the binding retains its initializer’s value. An identifier with no examined binding (`undefined`, `globalThis`; a write to one escapes there), `import.meta` and a literal `import()` of a module outside the project are external at their site; a JSX element is the call its file's JSX transform emits (a project factory or runtime receives its tag, props object, key and children; one outside the project makes the element an external call located there; without the transform it is an external construct at the element); a decorated class is one deferral at its first decorator (decorator values, the class, its prototype, each instance, decorated initial values and, under `emitDecoratorMetadata`, the classes its metadata names escape there; the class binding receives it); a direct `eval(…)` is a deferral at the call that may read and write every binding visible there and reads its function's `this`, `arguments`, `new.target` and home object, never a sibling scope's bindings; `import * as`, `export * as` and `import = require` give the module's namespace object and `export default`/`export =` expressions reach importers; a literal `import("./m")` of a project module is an `async_result` resolving, wherever it is used, to the module's namespace (a deferral at the import if the module exports `then`); a non-literal `import()` resolves to a summary namespace of every module's exports plus an external unknown at the call; an enum or instantiated namespace is one object (or the function or class it merges with) whose fields are its members and exports, each export's binding read back from its field (an exported `import a = X.y` holds `X.y`'s value), with numeric reverse mappings `computed`, and every name reads what TypeScript resolves it to (an `import x = A.b` alias reads its emitted `A.b`, so a store into that field reaches it; an import of a value the binder cannot identify is a deferral at the name); a JSON module's value is one `json_module` origin whose every read yields it and what was stored into it, and whose `__proto__` store links a prototype; read `results` as the modeled relationships and absence as unknown. Implicit undefined is excluded; complete sources do not enumerate every value. External code is located where values cross: a call's value is an entry at the call and its arguments exit there; a retained value is reported at the call it was passed to; an escaped function reaches its captures only through its body; each read of an ambient or library global has its own unknown, and each script-global binding one at its declaration, so in a script a call of a top-level function may be external, `new` of a top-level class is an external construction at the `new` and objects held by top-level bindings have escaped; a lookup through an escaped or external prototype reports the receiver, stored value and key at that operation; `obj.__proto__` reads the prototype links; a spread of an array whose iterator may be project or external code is a deferral; a store stops at an own definition only when it is guaranteed present. Unrelated reads stay complete. External construction hands out its arguments, receiver and derived class at the `new` or `super(…)`, or at the class declaration for an implicit constructor; `__proto__` stores and `{ __proto__: p }` set prototype links, and a `null` prototype escapes with its owner; nullish and uninitialized bases throw and add no unknown; descriptor collisions, private failures, rejected special writes and invalid heritage are deferrals at their own field, operation or class. No construct makes every answer partial; `with` remains a binder refusal. Async breadth and remaining boundary refinements remain deferred. Use this whole-universe query for occasional exploration, not in loops, and one at a time on a 16 GiB machine: on a ~4,000-file project a request takes about a minute and about 7 GB, and its only budget is `TSPARSE_QUERY_TIMEOUT_MS` (default 120000) and `TSPARSE_MAX_MEMORY_MB` (default 8192), which a failure names (the service client waits 300 s or, when longer, its own deadline plus 15 s, so the failure is that limit's, not `transport.timeout`; a running service keeps the limits it started with, and time queued behind other requests counts against the wait). Its output is capped like other queries' (200 results, 50 unknowns, 16 steps per path shown, 50 candidates; `--limit N|all`).

Demanded JSX dependencies, including contextual JSX, use `jsx_typing_required`. Partial search gaps name excluded locations, not proven matches; other unsupported dependencies keep their distinct reasons. Resource and internal failures still end the whole query.

Type and construction summaries use TypeScript's reduced spelling. Graph kinds/edges and construction alternatives retain their identities, so an intersection can have a `never` label. A missing or malformed dependency encountered during display fails the query even when the text could be shortened or shown as an alias. Encountered unsupported type-query children retain their partial outcome and located issues through display elision. Children excluded before a visit are unchecked; expand elided children when their details matter. Unrelated diagnostics alone do not invalidate a result.


Classes (V3o–V3r): undecorated class declarations/expressions
own distinct class/prototype origins. Explicit and implicit base constructors
share argument entry and per-new-site instances with ordinary construction;
class values cannot be ordinarily called or tagged. Exact instance callable
members live on the prototype and static ones on the class, with actual receivers
and lexical arrow `this`; methods/accessors remain nonconstructible. Own static
`name`/`length` definitions keep their data/accessor values; class `prototype`
stores are deferred. Class names select class objects. Select constructors with
`--at` at the catalog anchor or constructor token (no constructor catalog name).
Class/constructor `--returns` traces existing new results and destinations without
creating execution; uncalled exports retain uncertainty. Method/accessor roots
follow the ordinary field/return rules, including getter-readable roots and setter
return refusal.

Ordinary public-key instance/static fields, identifier parameter properties and
static blocks share constructor/class receivers, including lexical arrows (V3p).
Retained TypeScript options decide definitions versus assignments; definitions
bypass setters. Native parameter properties define an empty field then assign;
downlevel emit uses one value-bearing action. Erased fields do not execute;
implicit undefined creates no origin. Select field/parameter-property declaration
names or computed-name brackets for existing owning storage, including later
stores; instance roots follow actual initialization receivers and create no new
instance. A base replacement can receive derived fields; an unrelated final
return object does not. Parameter uses remain lexical. Field `--returns` is refused, even for
an arrow-valued field. Other symbol keys, decorators and generator calls remain located
deferrals; modeled portions can be partial.

Inheritance (V3q) resolves `extends` from runtime class/ordinary-function values,
including aliases and late candidates. Class-object and prototype chains stay
separate. Implicit derived constructors forward arguments; `super(...)` shares
fixed/default/rest/spread entry. Derived fields initialize the receiver supplied
by base construction, including base replacement objects. Exact class `super`
reads/calls start at the lexical home object's base while retaining actual `this`;
stores write that receiver or call the inherited setter. This includes static
initializers/blocks and lexical arrows; ordinary nested functions keep their own
context. Base field roots include subclass owners, and selection invokes nothing.
External bases retain `external_code` entries/escapes, including derived methods;
invalid heritage and null heritage/prototype chains retain an explicit unsupported
boundary.
Public auto-accessors (V3r) use distinct per-declaration backing storage on
actual initialized receivers. Exact undecorated instance/static keys participate
in initialization, later assignments, inherited and class `super` access; the
initializer bypasses inherited setters. TypeScript accessibility modifiers keep
the public runtime key. Downlevel transformed static redirectors use the declaring
class. ESNext can retain native accessors with dynamic receivers; with
`useDefineForClassFields: false`, initialized ordinary instance fields can force
transformation (named classes then use their class identity, anonymous ones keep
`this`). A receiver without that declaration's initialized backing storage stays
a located unsupported boundary. Declaration roots project existing values with
public keys and real owners, without constructing or invoking anything;
function-valued fields still refuse `--returns`. Backing names and synthesized
functions are never reported. Uninitialized storage has implicit undefined;
erased declarations remain erased. Same-class conflicts rejected by the loader keep their whole, located failure.
Admitted declarations whose spellings normalize to a conflicting public key are
located unsupported cases. A data definition on a replacement receiver that
already owns an accessor descriptor is also a located unsupported case; assignment
semantics still use that accessor. Backing reads/writes wait for actual initializer
arrivals; solver scheduling alone does not create a missing-brand unknown. Decorators, other symbol keys
and descriptor mutation remain deferred. This is the existing
flow-insensitive analysis, not execution-order or performance certification.

Decorators, other symbol keys and
general descriptor/prototype mutation remain deferred. No performance claim.


Value-flow element access (`box[key]`, stores and calls, including class super):
an identifier/property-access key with one string/number literal origin uses its
exact spelling; another origin widens to dynamic. Other expressions are dynamic,
without constant evaluation. Dynamic reads include public fields/elements along
the lookup chain, getter results and built-in uncertainty. Dynamic writes feed
unknown-key storage and array elements invoke possible setters, and take the standard `__proto__` setter (which stores prototype links) when their key may spell it; rejected special stores are deferrals at the store.
Every exact read and declaration storage projection includes relevant unknown
stores, including implicit prototype reads for construction and class heritage. Unknown-key field destinations carry `role: "unknown_key"`, their actual
`owner`, and no `key`; witnesses use `unknown_key_store` / `unknown_key_load`.
They are distinct from `"*"`, `""` and every exact name. Descriptor callables,
internal prototype links and generated private backing are not public data.
Computed public object/class data, methods, getters/setters, fields and auto-accessors use these same key rules. Definitions retain their own storage and initialization semantics; they do not become assignments. Dynamic data uses unknown-key storage, while descriptor callables and generated backing stay separate. Brackets project solved readable storage (including later alias writes), and the interior selects the key expression. Selection creates no calls or construction; method/getter returns and setter/field refusal rules remain unchanged. Computed __proto__ definitions are ordinary keys; the noncomputed object prototype-initializer form sets the prototype links. Descriptor collisions keep every candidate and exchange one unknown with the colliding field, which stores onto the key also write; definitions that may target language-created nonconfigurable properties (class/function prototype, array length and legacy function properties) install nothing and keep that unknown at the field. Other symbol identities and decorators remain deferred (array destructuring is modeled, V4e-2).
Unrepresentable names keep located boundaries; whole failures remain failures.


Selecting the `Symbol` receiver itself still reports an external value;
the intrinsic property's exemption does not make its constructor an examined value.
Library provenance alone is insufficient: the resolved declaration must belong
to the global value scope, including a valid global augmentation.

Well-known symbol keys (V3u): a read such as `Symbol.iterator` produces one
primitive `symbol` origin only when the identifier resolves to the configured
library's global Symbol declaration. Shadows, user ambient declarations,
constructor aliases, `Symbol()` and `Symbol.for()` gain no intrinsic admission.
The closed ECMA-262 2026 inventory has 15 symbols; proposal-only `Symbol.metadata`
is outside it. Singleton symbol-valued entity keys share existing field,
descriptor, initialization and declaration-root operations; mixed candidates
widen to the existing unknown-key behavior. Symbol fields and witness steps
carry `key_kind: "symbol"` beside a canonical `key` such as `Symbol.iterator`;
text displays `[Symbol.iterator]`. String keys retain their JSON shape and
quoted text display. Identity includes the discriminator. Symbol keys on arrays
are named fields, never elements. Explicit built-in symbol-member calls remain
external, including Function.prototype[Symbol.hasInstance]. Automatic iteration,
async iteration and disposal protocols and
later V phases remain staged. See `docs/value-flow-v3u-evidence.md` for proof limits.

Implicit `instanceof` (V3v) looks up `[Symbol.hasInstance]` through each RHS
value's existing property chain and calls authored hooks with that value as
`this` and the LHS as argument zero. Fields, inherited hooks, getters,
unknown-key stores and late candidates participate. Read lookup retains inherited alternatives even beside an own definition, which may not yet have executed; stores still stop at an own definition. The operator has its own
`computed` origin; hook returns are discarded, while payload transfers and
effects remain. Only the implicit Function.prototype built-in branch transfers
and escapes nothing. Explicit built-in reads/calls stay external. External RHS,
opaque bases and escaped receiver state retain uncertainty and LHS escapes.
Primitive RHS and noncallable hook candidates retain the existing conservative
uncertainty boundary; this is not boolean evaluation or a runtime validity check.
Selection creates no calls. Disposal, iteration,
async iteration and later V phases remain staged.


Implicit conversions (V3w) share ordinary property lookup and receiver-correct
calls for `[Symbol.toPrimitive]`, `valueOf` and `toString`. All three are invoked
conservatively; only `toPrimitive` receives one `computed` hint argument.
Untagged substitutions, non-mutating arithmetic/bitwise/shift/relational
operators, unary `+`, `-`, `~`, admitted element/public-definition keys and the
`in` left operand participate. Loose `==`/`!=` converts an operand only when
its opposite may hold a non-null/undefined primitive or an unknown, including
late arrivals. Effect-free object/object
and object/null/implicit-undefined controls do not convert. Primitive origins
invoke nothing; RegExp literals use ordinary object conversion hooks. Tagged substitutions retain identity;
strict equality, logical operators, `!`, `typeof` and `void` add no conversions.
Operators keep their computed origin. A known `void` result retains that public
origin but cannot enable loose-equality conversion, including through aliases
and returns. A logical assignment shares one key conversion and hint identity
between its separate load and store. Hook returns do not refine key identity:
singleton string/number/symbol eligibility and dynamic widening stay unchanged.
Built-in termini, external calls/escapes, getters and key operand effects remain
visible. Computed object-pattern keys convert as other computed keys do (V4e); array
destructuring converts no key (V4e-2), and other protocols remain staged. Product analysis executes no
input. Full V3 and final resource/performance gates remain open.

Compound/update assignments (V3x) read admitted bindings or public properties,
convert through the shared hooks and store computed values through ordinary
assignment. All arithmetic (including exponentiation), bitwise and shift
compounds and prefix/postfix `++`/`--` are admitted through erased wrappers.
Compound and prefix results are the stored computed value. Postfix returns a
separate computed old numeric origin; its stored new origin has role
`write_back` at the same operator location. No numeric value is inferred.
Hook returns and raw operands do not become results or setter arguments.
Flow-insensitive binding/field reads may retain both original and stored
candidates. One evaluated key shares one conversion/hint across load/store;
separate evaluations remain distinct. Getter/setter, super, auto-accessor,
unknown-key and external-store behavior uses existing owners. Async
iteration, disposal and other staged protocols remain deferred.

Primitive property reads (V3y) admit known strings, numbers, booleans, bigints
and well-known symbols through their standard wrapper prototypes and
Object.prototype. Matching built-ins remain external reads/calls with ordinary
argument/callback escapes and unknown returns. Absent exact names contribute
no origin; dynamic keys retain external uncertainty. String length and in-range
canonical integer indices produce computed values at the read, never the input
string origin; indices count UTF-16 units. Computed receivers use the union of
primitive wrappers, including possible string own values, without inferring a
literal spelling or primitive type. Text and symbol keys stay distinct and
singleton/dynamic eligibility is unchanged. Known null/undefined (including void
aliases) and primitive writes retain explicit boundaries.
No wrapper heap, built-in summaries or numeric/string evaluator is implied.

## Authored private members (V3ab)

Authored `#private` fields, methods, getters/setters and auto-accessors in admitted undecorated classes retain lexical declaring-class identity, including nested outer names and distinct instance/static receivers. Private access consults only installed private elements on the actual receiver; it does not search public prototypes. Base private state can belong to derived instances, while a derived constructor has no base static brand. Replacement receivers and late initialization use the existing construction and replay paths. Invalid brands and private accessor operations missing a getter/setter retain located unsupported uncertainty; external receivers retain their uncertainty.

Private elements are not ECMAScript public property keys: public exact/dynamic access, unknown-key storage and public copying cannot address or enumerate them. This is language behavior, not a feature deferral. Conservative escape reachability still includes private state and callables. TypeScript `private`/`protected` modifiers remain erased public names. Private brand tests (`#name in receiver`) evaluate the operand and produce computed boolean origins without a private read or key conversion; they do not evaluate boolean constants.

Private field sites and field witnesses add `key_kind: "private"` and `key_class` (the declaring class's source location) beside the exact `key` and actual storage `owner`. Text prints the private name and declaring location. String and symbol output shapes are unchanged. Declaration selection projects existing readable storage without construction, initialization or an accessor call. Class-created private method functions and getter return slots remain readable before construction; this grants no receiver brand. Methods/getters support `--returns`; fields/auto-accessors and setters retain their existing rejection rules. The graph remains flow-insensitive: initialized receiver alternatives and earlier/later stores join, and uncalled bodies are collected. This is not temporal brand checking or runtime execution.

## Delete references (V3ac)

Value-flow `delete` produces a computed origin, evaluates bases/keys and key
conversion, and never reads the deleted property or invokes its getter/setter.
Inner reads and non-reference operands keep their effects. Erased wrappers and
optional references are admitted; optional branches join conservatively.
Storage candidates remain reachable after deletion. Invalid private/super or
binding deletes are located deferrals; a possibly external receiver's Proxy
trap receives the key, which escapes at the `delete`; a nullish base throws and
adds no unknown. Selection does not execute declarations. This does
not close full V3 or Capability F.

Optional delete chains guard only the receiver at each `?.`; a known nullish
`obj` short-circuits its continuation, and known nullish optional callees skip
dispatch. Parentheses end the chain; erased outer wrappers preserve the
deletion reference. A continuation whose base may be nullish throws at run
time and adds no unknown (V4b, row 9).


Ordinary object methods/getters/setters support `super` properties, including
lexical arrows. Lookup starts at Object.prototype, excluding the home's and
actual receiver's own fields. A moved method keeps its lexical home; calls and
stores use its invocation `this`. Known absent base keys are implicit undefined;
built-in members stay external. Computed keys, compound/update write-back and
receiver descriptors use the ordinary property rules. `super.__proto__` stores
set the actual receiver's prototype links, and a home's `__proto__` literal or
store changes its super lookup base. Escaped homes retain uncertainty; ordinary
function-valued properties acquire no method home.
Selection and `--returns` project existing values without invoking declarations.


RegExp literals (V3ae) retain `literal` identity with ordinary object fields,
including exact numeric and well-known symbol keys. Own `lastIndex` starts as
one stable `computed` origin at the literal (`role: initial_value`, name
`lastIndex`); ordinary stores retain it alongside stored values without
conversion. Dynamic public operations share existing storage and private
isolation. RegExp/Object prototype reads and calls remain external even beside
an authored property. Getter-only prototype accessors such as `source` cannot
be replaced by direct assignment; class own definitions can shadow them.
A resolved `super` data store checks only the actual receiver’s own descriptor:
it can create an own field despite that receiver’s inherited RegExp accessor.
Successful data stores record candidate own-data existence. A store that ran
before that own data existed is not run again (V4p-1), so it can miss the own
field it would then have written. These candidates do not prune
alternative inherited setters; explicit definitions retain their shadowing rule. Reserving a field for a read
does not define it; getter-only rejection waits for descriptor propagation.
Own data does not exempt a write that the storage classifier still defers,
including function `name`/`length` on constructor replacement receivers.
Nonconfigurable `lastIndex` redefinition remains an explicit boundary. Delete
keeps monotone storage and a computed result, without inferring success (strict
delete of `lastIndex` throws). Construction replacements, private stamping,
conversion hooks and escape traversal use the same object owners. No matcher,
method summary or intrinsic `RegExp` constructor is admitted; Promise remains V4.


Admitted length writes on actual arrays perform ArraySetLength, including
dynamic keys, super data stores and late receivers; plain length fields do not.
ArraySetLength performs ToUint32 then ToNumber. The analysis conservatively
calls authored Symbol.toPrimitive with one computed hint and valueOf/toString
with no arguments, using the operand as this and retaining external alternatives
and escape. It does not simulate repetition, order or early stopping. Primitive
operands invoke no hooks. Assignment results keep RHS identity; length reads
stay computed and existing element origins are never removed. DefineField data
on an array replacement can reach conversion before the retained nonconfigurable
property failure; accessor definitions have no value to convert. No numeric
evaluator, index precision or general descriptor support is claimed.
