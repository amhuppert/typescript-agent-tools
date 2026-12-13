export {};
interface BadAsync extends AsyncIterable<number>, AsyncIterator<string> {}
const /*#query*/query = (async function* (): BadAsync { MissingBody; }, 1);
