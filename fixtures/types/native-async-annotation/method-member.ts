interface Target { /*@seed*/observe: number; }
declare const target: Target;
target.observe;
function createDispatcher() {
  return { observe: 1, async stop(): Promise<void> { MissingBody; } };
}
createDispatcher()./*@candidate*/observe;
