export {};

// Aliases share one array's elements; a later numeric store joins them.
const first = {tag: "first"};
const second = {tag: "second"};
const list: any = [first];
const alias = list;
alias[1] = second;
const readFirst = list[0];
const readSecond = alias[1];

// Two arrays keep separate elements.
const left = {tag: "left"};
const right = {tag: "right"};
const leftList: any = [left];
const rightList: any = [right];
const fromLeft = leftList[0];
const fromRight = rightList[0];

// A hole adds nothing; an empty array is still an allocation.
const holed = {tag: "holed"};
const holes: any = [, holed, ];
const fromHole = holes[1];
const stored = {tag: "stored"};
const empty: any = [];
empty[0] = stored;
const fromEmpty = empty[0];

// A nested array, and an object held in an array.
const deep = {tag: "deep"};
const boxed = {tag: "boxed"};
const inner = [deep];
const outer: any = [inner, {item: boxed}];
const nestedRead = outer[0][0];
const boxedRead = outer[1].item;

// A store through a parameter.
const param = {tag: "param"};
const target: any = [];
function put(receiver: any, value: object) {
  receiver[0] = value;
}
put(target, param);
const fromPut = target[0];

// A function held in an array and called through it.
const argument = {tag: "argument"};
function handle(input: object) {
  const handled = input;
  return handled;
}
const handlers: any = [handle];
const handledResult = handlers[0](argument);

// Named own fields stay separate from the elements.
const named = {tag: "named"};
const indexed = {tag: "indexed"};
const mixed: any = [indexed];
mixed.extra = named;
mixed["01"] = named;
const fromNamed = mixed.extra;
const fromLeading = mixed["01"];
const fromIndex = mixed["0"];

// One elements slot for every index.
const zeroth = {tag: "zeroth"};
const oneth = {tag: "oneth"};
const pair: any = [zeroth, oneth];
const atZero = pair[0];
const atOne = pair[1];

// An array's length is computed.
const counted: any = [zeroth];
const size = counted.length;
