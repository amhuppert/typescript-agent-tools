declare function inspect<T>(): number;
const /*#query*/answer = inspect<{ value: { first: {} & string; second: MissingLater }; [key: string]: number }>();
