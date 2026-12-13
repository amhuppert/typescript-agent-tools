export function jsxDEV(type: unknown, props: { data?: unknown }, key: unknown, isStatic: unknown, source: { lineNumber: unknown }, self: unknown) {
  const devData = props.data;
  const devKey = key;
  const devStatic = isStatic;
  const devLine = source.lineNumber;
  return {tag: "fromDev"};
}
export const Fragment = {tag: "devFragment"};
