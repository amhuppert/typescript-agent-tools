export {};
declare function take(value: { required: string }): "taken";
declare function observe(value: unknown): "observed";
declare const first: {} & string;
const reduced = { first };
observe((take(reduced), take(reduced)) /*#reductionWarm*/);
