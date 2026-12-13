const payload = {tag: "payload"};
const primitive = {
  item: payload,
  [Symbol.toPrimitive](hint: string) {
    const primitiveGot = this.item;
    return 'x';
  }
};
const numeric = {
  item: payload,
  valueOf() {
    const numericGot = this.item;
    return 2;
  }
};
class Base {
  item = payload;
  get toString() {
    const getterGot = this.item;
    return function(this: any) {
      const stringGot = this.item;
      return 'x';
    };
  }
}
class Derived extends Base {}
const stringy = new Derived();
const rendered = `${stringy}`;
const arithmetic = +numeric;
const comparison = numeric == 2;
class Unused { [primitive as any] = payload; }
const target = {[primitive as any]: payload};
const read = target[primitive as any];
const present = primitive as any in target;
function tag(strings: any, value: any) {
  const taggedGot = value.item;
  return value;
}
tag`${primitive}`;
export {};
