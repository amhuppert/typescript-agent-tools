# Where a value comes from or goes, and who can reach a call

`--value-flow` follows a value through the code that runs: assignments, calls, returns,
fields, arrays, classes. `--call-paths` compares how several functions reach one target.
Use them when the answer crosses functions and `--references` would need many rounds. The
paths and names in the commands are examples. `tsparse --value-flow --help` and
`tsparse --call-paths --help` list every flag.

## Cost, before you run one

Each request examines the whole project. On about 4,000 files it takes about a minute and
7 GB of memory. Run one at a time, not in a loop, and nothing else through TSParse beside
it, since other questions to the same project wait for it. `--value-flow` needs every import in
the project to resolve. `--call-paths` answers without one, as `partial`, and names it. Over 120
seconds or 8,192 MiB the request fails with exit 1 and names the
variable to raise, `TSPARSE_QUERY_TIMEOUT_MS` or `TSPARSE_MAX_MEMORY_MB`. A running
service keeps its old limits, so stop it first with
`tsparse --references-stop --project tsconfig.json`.

For one step, a cheaper question is enough: `--references` with `--calls` for the callers
of one function, `--type` for what a value can be.

## Ask

```sh
tsparse --value-flow --project tsconfig.json --at src/host.ts:8:11 --sources
tsparse --value-flow --project tsconfig.json --name checkRun src/host.ts --returns --sinks
```

Give exactly one of `--sources`, where the value comes from, and `--sinks`, where it goes.
Select with `--name`, and a FILE if others have the name, or with `--at`. `FILE:NAME` does
not work here.

| To follow | Select |
| --- | --- |
| a variable, function or class | its `--name` |
| a parameter | `--at` its name; `--name` does not find parameters |
| what a function returns | its `--name` with `--returns` |
| what an arrow function, or one held in a variable, returns | `--at` the closing `)` of a call to it, with `--sources` |
| the result of a call or an element access | `--at` its closing `)` or `]` |
| a property of an object literal | `--name box.item`, or `--at` the key in the literal |
| a shorthand property, or a computed key | `--at` the name in the literal, or `--at` its `[` |
| what a property read gives | `--at` the name after the dot |
| a constructor | `--at` the word `constructor` |
| the instances of a class | its `--name` with `--returns` |
| what `this` is in a function or method | `--at` a `this` in it, with `--sources` |
| the value that a getter gives | its `--name` |

- Without `--returns`, a function stands for the function itself.
- `--returns` does not work on a variable, a parameter, a setter or a field, also when
  that holds a function.
- A parameter property, `constructor(private size: number)`, is the field when you select
  the name in the declaration. Its uses inside the constructor are the parameter.
- A type has no value at run time and is refused.

## Read the answer

The first line says `complete` or `partial` and counts all results. Each `origin` or
`destination` is followed by its path, one `via` line for each step. A path is a possible
flow. It does not show that the code runs that way.

- `complete`, exit 0: these are all origins or destinations, under the assumptions below.
- `partial`, exit 1: every result stands, and values may be missing at each `unknown`. Read
  the unknowns before you conclude that something never happens. Asking again changes
  nothing.

| Unknown | Meaning and what to do |
| --- | --- |
| `external_code` | The value enters or leaves the project there: a library call, an exported function that nothing here calls, a `catch`, an object that was handed out. Read that place. |
| `unsupported_semantic_form` | The construct there is not modeled. Read it. |
| `too_many_values` | More than 256 different values reach that place, usually a parameter of a general helper or a registry of callbacks. Only the first 256 were followed. Select a value nearer to what you want to know, such as the argument of one call, or read the helper. |
| `unrepresentable_identity` | The name of a property there has no exact spelling. |

The text shows 200 results, 50 unknowns and 16 steps of a path. The counts and the exit code
are those of the whole answer. To work through a large one, keep it in a file:

```sh
set -o pipefail
tsparse --value-flow --project tsconfig.json --name DEFAULTS --sinks --json --limit all |
  tee flow.json | jq '.outcome, (.results | length)'
```

Read `outcome` before you count. With `not_found`, `ambiguous` or `error` there are no results
because the question was not answered, not because the value goes nowhere. With `complete` or
`partial`, read `results` before `coverage.unknowns`.

## What an answer assumes

- Closed project: callers outside the project exist only for exports that nothing in the
  project calls, and for functions handed to other code.
- Built-in objects are not modified.
- The build does not change the meaning of the source.
- Getters and setters come from class and object syntax, not from
  `Object.defineProperty`. A property with a value is not replaced later by a getter or setter,
  or the reverse. A prototype is fixed when its object is created. Only real promises are
  awaited. A computed key is not `then`, `constructor`, `__proto__` or a well-known symbol such
  as `Symbol.iterator`. Converting an object to a string or a number runs no code of the
  project. Accessors under a computed key, `get [key]()`, can be missed.

Where the code breaks one of these, an answer can be wrong and still say `complete`. Look for
such code before you rely on an absence, and read it.

## What it does not tell apart

These answers are right but wider than you may expect:

- Order in time. A read can show a value that is stored later, and a deleted or removed
  one.
- Positions in an array. `const [a, b] = [x, y]` gives both values to each name, and so do
  tuples, `Map` entries and rest parameters.
- Keys with more than one possible value. `box[key]` reads the one property when `key` can only
  be one string or number, as after `const key = "a"`. Else it reads every property, and a store
  through it can reach every read.
- Calls of one function, where values meet in a field, an array or a captured variable. A
  plain argument that is returned stays with its own call.

These are not in the answer:

- `undefined` from a variable or property that was never set.
- Values that are only computed with. `a === b`, `a + b` and `x.length` are new values, and
  using a value there is not a destination.

Most answers are `partial` in files without `import` or `export`, where every top-level name
is global, and near decorators, generators, `for await`, `eval`, JSX whose factory is a
library, and most built-in functions. The common methods of arrays, `Map` and `Set` are
followed for objects that the project creates. `Object.keys`, `Object.assign`,
`Promise.all`, `toSorted`, `reduceRight`, `fill`, and `forEach` on a `Map` or `Set` are not:
they are external code at the call.

## Compare the paths to a call

```sh
tsparse --call-paths --project tsconfig.json src/host.ts:checkRun,launchRun --to src/host.ts:RunHost.launch  # exit 1: partial
```

Give one or more entries and one target, each by any selector. The target needs a body in
the project. The answer has these parts:

- whether a path was found from each entry
- `Paths`: the calls between the entries and the target, with their source text. Compare
  the arguments.
- `Other callers`: direct calls of the target that are not on those paths
- `Other calls along paths`: what else those functions call
- `Uncertain dispatch`: calls whose target could not be decided

One uncertain call anywhere, for example to a test library, makes the answer `partial` with
exit 1. The paths still stand. Look at the uncertain calls and the gaps before you conclude
that there is no path, or remove a caller. A path shows a possible call, not one that
happens.
