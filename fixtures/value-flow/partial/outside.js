// The runtime behind outside.d.ts, outside the analyzed universe. The oracle
// copies it beside the emitted program only; no analysis copy contains it.
export function echo(value) {
  return value;
}
