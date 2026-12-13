interface IterableIterator<T, TReturn = any, TNext = any> extends Iterator<T, TReturn, TNext> { iter(): IterableIterator<T, TReturn, TNext> }
interface AsyncIterableIterator<T, TReturn = any, TNext = any> extends AsyncIterator<T, TReturn, TNext> { asyncIter(): AsyncIterableIterator<T, TReturn, TNext> }
