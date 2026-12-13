export {};
declare const source: Iterable<number>;
async function consume() {
  for await (const /*#query*/item of (async function* (): Iterable<number> { MissingBody; }, source)) {}
}
