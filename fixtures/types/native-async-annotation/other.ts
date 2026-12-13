export {};
interface Other<T> { then(onfulfilled: (value: T) => unknown): unknown; }
const /*#query*/query = (async (): Other<number> => { MissingBody; }, 1);
