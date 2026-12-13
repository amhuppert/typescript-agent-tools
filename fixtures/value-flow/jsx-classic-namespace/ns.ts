export const R = {
  createElement(type: unknown, props: unknown, ...children: unknown[]) {
    const rType = typeof type === "function" ? void 0 : type;
    const rChild = children[0];
    return {tag: "fromR"};
  },
  Fragment: {tag: "rFragment"},
};
export const React = {
  createElement(type: unknown, props: unknown, ...children: unknown[]) {
    return {tag: "fromReact"};
  },
  Fragment: {tag: "reactFragment"},
};
export function h(type: unknown, props: { data?: unknown } | null) {
  const hData = props === null ? void 0 : props.data;
  return {tag: "fromH"};
}
