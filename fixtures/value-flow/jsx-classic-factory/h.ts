export function h(type: unknown, props: { data?: unknown } | null, ...children: unknown[]) {
  const named = typeof type === "function" ? void 0 : type;
  const passed = props === null ? void 0 : props.data;
  const first = children[0];
  return {tag: "made"};
}
export const Frag = {tag: "frag"};
