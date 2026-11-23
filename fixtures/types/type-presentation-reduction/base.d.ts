interface Object {}
interface Function {}
interface CallableFunction {}
interface NewableFunction {}
interface IArguments {}
interface Boolean {}
interface RegExp {}
interface Array<T> { length: number; [index: number]: T; }
type NoInfer<T> = intrinsic;
