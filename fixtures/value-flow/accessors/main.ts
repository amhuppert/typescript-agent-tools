export {};
const first = {tag: "first"};
const second = {tag: "second"};
const box = {
  saved: first,
  get item() { return this.saved; },
  set item(value: any) {
    const written = value;
    this.saved = value;
  },
  get arrow() { return () => this.saved; },
  get callback() {
    return function inner(value: any) {
      const called = value;
      return value;
    };
  }
};
const before = box.item;
const assigned = (box.item = second);
const after = box.item;
const captured = box.arrow();
const returned = box.callback(first);
const setterOnly = {set item(value: any) {
  const onlyWritten = value;
}};
setterOnly.item = first;
const absent = setterOnly.item;
const twin = {get item() { return first; }};
const distinct = twin.item;
