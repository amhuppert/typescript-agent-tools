// Consumers of narrowed reads: member references whose receiver is narrowed,
// and construction sites whose context comes from a narrowed callee.
export {};

export class Circle {
    /*@drawCircle*/drawCircle(): void {}
}
export class Square {
    renderSquare(): void {}
}
declare function isCircle(value: unknown): value is Circle;
type Shapes = { kind: "circle"; shape: Circle } | { kind: "square"; shape: Square };

export function viaInstanceof(shape: Circle | Square) {
    if (shape instanceof Circle) /*#receiverViaInstanceof*/shape./*#drawViaInstanceof*/drawCircle();
}

export function viaPredicate(shape: Circle | Square) {
    if (isCircle(shape)) /*#receiverViaPredicate*/shape./*#drawViaPredicate*/drawCircle();
}

export function viaDiscriminant(entry: Shapes) {
    if (entry.kind === "circle") entry./*#receiverViaDiscriminant*/shape./*#drawViaDiscriminant*/drawCircle();
}

export interface /*@ConsumerOptions*/ConsumerOptions { mode: string; retries?: number }
declare const run: ((options: ConsumerOptions) => void) | string;
export class Builder {
    add(options: ConsumerOptions): void {}
}

export function narrowedCallee() {
    if (typeof run !== "string") /*#calleeNarrowed*/run({ mode: "callee" });
}

export function narrowedReceiver(target: Builder | string) {
    if (target instanceof Builder) /*#receiverBuilder*/target.add({ mode: "receiver" });
}

export function narrowedPredicate(target: unknown) {
    if (isBuilder(target)) /*#receiverBuilderPredicate*/target.add({ mode: "predicate", retries: 1 });
}
declare function isBuilder(value: unknown): value is Builder;
