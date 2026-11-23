const payload = {tag: "payload"};
const old: any = {
  item: payload,
  valueOf() {
    const converted = this.item;
    return 4;
  }
};
let stored = 0;
const box = {
  payload,
  get item(): any {
    const getterPayload = this.payload;
    return old;
  },
  set item(value: any) {
    const setterPayload = this.payload;
    stored = value;
  }
};
const compound = box.item **= 2;
check(compound, 16); check(stored, 16);
const postfix = box.item++;
check(postfix, 4); check(stored, 5);
const prefix = --box.item;
check(prefix, 3); check(stored, 3);
let binding: any = old;
const decremented = binding--;
check(decremented, 4); check(binding, 3);
let primitive = 2;
const incremented = ++primitive;
check(incremented, 3); check(primitive, 3);
function check(actual: number, expected: number) {
  if (actual !== expected) throw "numeric write-back mismatch";
}
export {};
