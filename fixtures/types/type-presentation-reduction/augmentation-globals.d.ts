// Deliberately omit Object; String's member makes the constrained union's
// property lookup ask empty Number, then the initialized Object fallback.
interface String { readonly length: number; }
interface Number {}
interface BigInt {}
interface Function {}
interface CallableFunction {}
interface NewableFunction {}
interface IArguments {}
interface Boolean {}
interface RegExp {}
interface Array<T> { length: number; [index: number]: T; }
type NoInfer<T> = intrinsic;
