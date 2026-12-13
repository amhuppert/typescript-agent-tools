export interface Carrier<T> { value?: T }
declare const impossible: never;
export const /*#emptyCarrier*/emptyCarrier: Carrier<{ kind: 'a' } & { kind: 'b' }> = {};
export const /*#filledCarrier*/filledCarrier: Carrier<{ kind: 'a' } & { kind: 'b' }> = { value: impossible };
export const unrelated = { other: 1 };
