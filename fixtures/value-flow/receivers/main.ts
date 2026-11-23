export {};
const left = {tag: "left"};
const right = {tag: "right"};
const third = {tag: "third"};
const box = {
  payload: left,
  read() { return this.payload; },
  capture() { return () => () => this.payload; },
  tag(strings: any, value: any) {
    const tagArgument = value;
    return this.payload;
  }
};
const other = {payload: right, read: box.read};
const first = box.read();
const rebound = other.read();
const nested = box.capture();
const holder = {payload: right, nested};
const captured = holder.nested()();
const twin = {payload: third, read() { return this.payload; }};
const distinct = twin.read();
const tagged = box.tag`value${third}`;
function ordinary() { return this.payload; }
const field = {payload: right, ordinary};
const fromField = field.ordinary();
function maker() { return function inner() { return this.payload; }; }
const outer = {payload: left, maker};
const inner = outer.maker();
const innerOwner = {payload: third, inner};
const fromInner = innerOwner.inner();
