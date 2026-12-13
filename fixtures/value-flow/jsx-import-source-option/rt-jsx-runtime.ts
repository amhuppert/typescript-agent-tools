export function jsx(type: unknown, props: { data?: unknown }, key?: unknown) {
  const runtimeData = props.data;
  return {tag: "fromJsx"};
}
export const jsxs = jsx;
export const Fragment = {tag: "runtimeFragment"};
