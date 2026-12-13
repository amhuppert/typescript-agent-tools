export const payload = {tag: "payload"};
export function then(resolve: (value: unknown) => void) { resolve({tag: "thenValue"}); }
