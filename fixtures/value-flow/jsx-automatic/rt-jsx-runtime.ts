export function jsx(type: unknown, props: { data?: unknown; children?: unknown }, key?: unknown) {
  const runtimeData = props.data;
  const runtimeChild = props.children;
  const runtimeType = typeof type === "function" ? void 0 : type;
  return {tag: "fromJsx"};
}
export function jsxs(type: unknown, props: { children: unknown[] }, key?: unknown) {
  const staticFirst = props.children[0];
  const staticKey = key;
  return {tag: "fromJsxs"};
}
export const Fragment = {tag: "runtimeFragment"};
