declare function inspect<T>(): number;
const /*#query*/answer = inspect<{ value: { first: {} & string; second: boolean }; [key: string]: number }>();
