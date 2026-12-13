export class Base {
  h(type: unknown, props: { data: unknown }) {
    const gotSuper = props.data;
    return {tag: "fromSuper"};
  }
}
export class SuperBase {
  constructor(type: unknown, props: { data: unknown }) {
    const gotBase = props.data;
  }
}
