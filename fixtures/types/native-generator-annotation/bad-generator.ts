export {};
interface BadGenerator extends Iterable<number>, Iterator<string> {}
const /*#query*/query = (function* (): BadGenerator { MissingBody; }, 1);
