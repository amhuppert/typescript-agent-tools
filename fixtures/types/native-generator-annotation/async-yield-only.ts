export {};
interface AsyncYieldOnly { next(): Promise<IteratorYieldResult<number>> }
const /*#query*/query = (async function* (): AsyncYieldOnly { MissingBody; }, 1);
