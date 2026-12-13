export {};
interface Source { iter(): Iterator<number> }
declare const source: Source;
async function consume() {
  for await (const /*#query*/item of (async function* (): Source { MissingBody; }, source)) {}
}
