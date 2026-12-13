declare const Symbol: { readonly iterator: 'iter'; readonly asyncIterator: 'asyncIter' };
interface Iterator<T, TReturn = any, TNext = any> { next(...args: [] | [TNext]): IteratorResult<T, TReturn>; return?(value?: TReturn): IteratorResult<T, TReturn> }
interface IteratorObject<T, TReturn = unknown, TNext = unknown> extends Iterator<T, TReturn, TNext> { iter(): IteratorObject<T, TReturn, TNext> }
interface IteratorYieldResult<T> { done?: false; value: T }
interface IteratorReturnResult<T> { done: true; value: T }
type IteratorResult<T, TReturn> = IteratorYieldResult<T> | IteratorReturnResult<TReturn>;
interface AsyncIterable<T, TReturn = any, TNext = any> { asyncIter(): AsyncIterator<T, TReturn, TNext> }
interface AsyncIterator<T, TReturn = any, TNext = any> { next(...args: [] | [TNext]): Promise<IteratorResult<T, TReturn>> }
interface AsyncIteratorObject<T, TReturn = unknown, TNext = unknown> extends AsyncIterator<T, TReturn, TNext> { asyncIter(): AsyncIteratorObject<T, TReturn, TNext> }
interface Promise<T> { then(onfulfilled: (value: T) => unknown): unknown }
type Awaited<T> = T extends Promise<infer U> ? Awaited<U> : T;
