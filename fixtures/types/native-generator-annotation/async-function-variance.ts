export {};
interface Base { a: number }
interface Sub extends Base { b: string }
interface AsyncFGen extends AsyncIterable<(x: Sub) => void> { next(): Promise<IteratorResult<(x: Base) => void, any>> }
const /*#query*/query = (async function* (): AsyncFGen { MissingBody; }, 1);
