function make() {
  return {tag: "made"};
}
const first = make();
const second = make();
const alias = first;
let latest = first;
latest = second;
export {};
