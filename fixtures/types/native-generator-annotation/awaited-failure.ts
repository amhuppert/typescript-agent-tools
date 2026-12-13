export {};
interface BadThen { then(onfulfilled: number): void }
const /*#query*/query = (async function* (): AsyncIterable<BadThen, BadThen> { MissingBody; }, 1);
