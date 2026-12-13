# ArraySetLength authored payload oracle

ECMA-262 ArraySetLength performs ToUint32 then ToNumber; object operands use
ToPrimitive with a number hint. Hook returns determine the runtime number,
not payload identity. The fixture observes payloads assigned inside valueOf,
toString and Symbol.toPrimitive, a moved super store, and TypeScript 7.0.2's
ES2021/useDefineForClassFields emit. DefineField converts before the incompatible
configurable descriptor fails. Plain length fields and primitive writes are
negative controls. The oracle grants no unknown allowance for these payloads.

The analysis is a may-call graph: no call counts, stopping order, numerical
length computation or destructive element removal. Native Node class fields
can reject before hooks; the retained fixture deliberately uses the compiler's
Object.defineProperty lowering, which exposes the specified conversion path.
