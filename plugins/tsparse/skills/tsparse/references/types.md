# Types, and the literals that build one

How to list the members of a type, how to ask for the type of an expression or a declaration,
and how to find every object literal that builds a type, for example after you add a property
to it. These questions load a project, so each takes `--project` with the `tsconfig.json` that
includes the files. The paths and names in the commands are examples. `tsparse --type --help` and
`tsparse --constructs --help` list every flag.

## The members of a type

```sh
tsparse --type --expand --project tsconfig.json src/types.ts:Job
```

```text
src/types.ts:6:18 interface Job: Job
src/types.ts:7:3 property id: string
src/types.ts:8:3 property state: "claimed" | "done"
```

Use it where the source does not show the members: a type that is inferred from a schema
(`z.infer`), a `Pick`, an `Omit`, an intersection, an inherited member, the result of a function.
To see what one interface declares, `--show` is cheaper.

- Each row stands alone and begins with the place where the member is declared, so filter it
  with `rg` and pass it on. A member that only a library declares has `-`.

```sh
set -o pipefail
tsparse --type --expand --project tsconfig.json src/types.ts:Job | rg ' state' | tsparse --references --summary --project tsconfig.json -
tsparse --type --project tsconfig.json src/types.ts:Job.state      # the type of one member
```

- A union has a row for each alternative, with its members below.
- A long type is cut in its row. The whole one: ask for the member by its name, as above.
- `--depth N` prints the type as a graph of N levels instead, for the types inside the types.

## The type at a place

```sh
tsparse --type --project tsconfig.json src/host.ts:8:11 src/store.ts:createStore
```

- `FILE:LINE:COLUMN` on a use gives the type there, after narrowing: inside
  `if (value)`, `value` is no longer `undefined`. A name, or the position of a
  declaration, gives the declared type.
- To ask for the result of a call or an element access, give the position of its closing
  `)` or `]`. A position on the name of the method gives the method's type.
- `FILE:LINE` asks for the innermost declaration around the line, not for an expression
  on it.
- An intersection that nothing satisfies is printed as `never`, also inside another
  type. `--expand` shows its parts.
- An ambiguous name exits 1 and lists each declaration with its position.
- Exit 1 with a printed type is partial, and the row or the issue says which part is unknown
  and why. Exit 1 without one names what has no answer. It is never answered as `any`. An
  import that leads nowhere matters only where the type needs it.

This is not a type check of the project. Run `tsc --noEmit` for that.

`Box` in `Box<string>` or in `import("./lib").Box<string>` gives the whole type with its
arguments. The names between, as `Outer` in `import("./lib").Outer.Leaf`, cannot be
selected. Select the declaration that uses the type.

## The literals that build a type

The compiler does not report a literal that lacks an optional property. This does:

```sh
tsparse --constructs --project tsconfig.json --name StoreOptions --missing lane
tsparse --constructs --project tsconfig.json --name Job src/types.ts --no-tests
```

Select the interface, class or type alias by `--name`, with its FILE if others have the
name, or by `--at` on its declared name. `FILE:NAME` does not work here.

```text
src/host.ts:42:10 lacks "lane"?, "status" (unknown)
```

- `?` marks an optional property.
- `(unknown)` marks a property that a spread, an index signature or `any` may provide.
  Read that literal.
- `--missing KEY` keeps the sites that lack KEY. A key that the type does not declare
  exits 1. The message suggests one only when a declared key is spelled much like it.
- The answer is what the compiler knows of the literal, not the object at run time.

What counts as a site:

- A literal whose context has the type: an annotation, `satisfies`, `as`, an argument, a
  return, an element of an array, a nested value, one alternative of a union.
- Generic types count with any arguments. A constraint stands for its type parameter.
- A literal that is spread into another belongs to the outer one.
- `Partial<T>` and other mapped forms, a base interface, and one part of an intersection
  are separate types. Ask for those by their names.
- An object that is built some other way is not found: by assigning properties one after
  the other, by `Object.assign`, by `JSON.parse`, or by a constructor. A literal that
  passes through an inferred type parameter, as in `const p: Plain = id({...})`, has the
  inferred type.

By default only literals that name a key of the type, or that name none, are examined. The
header says `N of M literals examined` and a line counts the others. One of those can
still build the type, such as `{ other: 1 } as Options`. `--all-literals` examines them
too. In a project of about 4,000 files that takes more than a minute, so narrow it with
`--file` or `--no-tests`.

`partial` with exit 1 is normal in a project with JSX. Every site that is listed is right.
Each `gap` names a literal whose type could not be decided. Read those by hand.
