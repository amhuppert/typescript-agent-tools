export function h(type: unknown, props: { data?: unknown } | null) {
  const hData = props === null ? void 0 : props.data;
  return {tag: "fromH"};
}
