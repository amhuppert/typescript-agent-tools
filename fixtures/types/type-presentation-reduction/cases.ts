declare const /*#string*/stringEmpty: {} & string;
declare const /*#number*/numberEmpty: number & {};
declare const /*#bigint*/bigintEmpty: {} & bigint;
function constrained<U extends string | number>() {
  let /*#constrained*/narrowed!: U & 'ready';
}
// Failed relation emits a diagnostic but returns the healthy expression type.
const /*#diagnostic*/diagnostic = (1 satisfies string);
// Neither a nonliteral never property nor an optional discriminant reduces
// its containing intersection. The private-name alternative does.
declare const /*#nonliteral*/nonliteral: { value: string } & { value: number };
declare class Left { private key: string; }
declare class Right { private key: string; }
declare const /*#private*/privateConflict: Left & Right;
// Existing normalized union retains its unreduced display origin.
interface A { a: number }
interface B { b: string }
declare const /*#origin*/origin: (A | { c: boolean }) & (B | { d: bigint });
// Reduction recovery in the first child must not erase the independent
// unresolved annotation acquired while formatting the second child.
declare const /*#independent*/independent: { first: {} & string; second: MissingDisplay };
type Named = {} & string;
declare const /*#alias*/named: Named;
// A real substitution type sends its base through typeToTypeNode again.
declare const /*#substitution*/substitution: NoInfer<{ kind: 'a' } & { kind: 'b' }>;
