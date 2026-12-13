export {};
interface BadThen { then(onfulfilled: number): void }
const /*#query*/query = (async function* (): Iterable<BadThen> { MissingBody; }, 1);
