export function createElement(type: unknown, props: unknown, child?: unknown) {
  const third = child;
  return {tag: "fromCreate"};
}
