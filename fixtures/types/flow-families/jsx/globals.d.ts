interface Object { hasOwnProperty(v: string): boolean }
interface ObjectConstructor { new (value?: any): Object; readonly prototype: Object }
declare var Object: ObjectConstructor;
interface Function { prototype: any; readonly length: number; [Symbol.hasInstance](value: any): boolean }
interface FunctionConstructor { new (...args: string[]): Function; readonly prototype: Function }
declare var Function: FunctionConstructor;
interface CallableFunction extends Function {}
interface NewableFunction extends Function {}
interface IArguments { length: number; [index: number]: any }
interface String { readonly length: number }
interface Number {}
interface Boolean {}
interface RegExp {}
interface Symbol {}
interface SymbolConstructor {
    readonly hasInstance: unique symbol;
    readonly iterator: unique symbol;
    readonly dispose: unique symbol;
    readonly asyncDispose: unique symbol;
}
declare var Symbol: SymbolConstructor;
interface IteratorYieldResult<TYield> { done?: false; value: TYield }
interface IteratorReturnResult<TReturn> { done: true; value: TReturn }
type IteratorResult<T, TReturn = any> = IteratorYieldResult<T> | IteratorReturnResult<TReturn>;
interface Iterator<T, TReturn = any, TNext = any> { next(...[value]: [] | [TNext]): IteratorResult<T, TReturn> }
interface Iterable<T, TReturn = any, TNext = any> { [Symbol.iterator](): Iterator<T, TReturn, TNext> }
interface IterableIterator<T, TReturn = any, TNext = any> extends Iterator<T, TReturn, TNext> { [Symbol.iterator](): IterableIterator<T, TReturn, TNext> }
interface IteratorObject<T, TReturn = unknown, TNext = unknown> extends Iterator<T, TReturn, TNext> { [Symbol.iterator](): IteratorObject<T, TReturn, TNext> }
interface ArrayIterator<T> extends IteratorObject<T, undefined, unknown> { [Symbol.iterator](): ArrayIterator<T> }
interface Array<T> {
    length: number;
    [n: number]: T;
    push(...items: T[]): number;
    unshift(...items: T[]): number;
    filter<S extends T>(predicate: (value: T, index: number, array: T[]) => value is S): S[];
    filter(predicate: (value: T, index: number, array: T[]) => unknown): T[];
    find<S extends T>(predicate: (value: T, index: number, obj: T[]) => value is S): S | undefined;
    find(predicate: (value: T, index: number, obj: T[]) => unknown): T | undefined;
    [Symbol.iterator](): ArrayIterator<T>;
}
interface ReadonlyArray<T> { readonly length: number; readonly [n: number]: T; [Symbol.iterator](): ArrayIterator<T> }
interface PromiseLike<T> { then(onfulfilled?: (value: T) => unknown): unknown }
interface Promise<T> { then(onfulfilled?: (value: T) => unknown): unknown }
interface Disposable { [Symbol.dispose](): void }
interface AsyncDisposable { [Symbol.asyncDispose](): PromiseLike<void> }
interface Date { getTime(): number }
interface DateConstructor { new (): Date; readonly prototype: Date }
declare var Date: DateConstructor;
type Record<K extends keyof any, T> = { [P in K]: T };
declare namespace JSX {
    interface Element { tag: number }
    interface IntrinsicElements { div: {} }
}
