import { payload } from "./shared";
import { runOutside, hostRejection } from "./outside";
function fail(): never { throw payload; }
function relay() { fail(); }
function visit(cb: () => void) { cb(); }
class Construct { constructor() { fail(); } }
class Fields { field = fail(); }
class Derived extends Fields {}
const accessor = { get value(): never { throw payload; }, set value(v: never) { fail(); } };
class ProjectError extends Error { detail = payload; }
async function reject() { throw payload; }
async function forward() { try { return reject(); } catch { throw new Error("unexpected synchronous throw"); } }
try {
  throw payload;
} catch (e) {
  const local = e;
}
try {
  fail();
} catch (e) {
  const one = e;
}
try {
  relay();
} catch (e) {
  const two = e;
}
try {
  try { fail(); } catch (inner) { throw inner; }
} catch (e) {
  const rethrow = e;
}
try {
  try { throw 0; } catch { throw payload; }
} catch (e) {
  const inCatch = e;
}
try {
  try {} catch {} finally { fail(); }
} catch (e) {
  const inFinally = e;
}
try {
  try { fail(); } finally {}
} catch (e) {
  const onlyFinally = e;
}
try {
  new Construct();
} catch (e) {
  const constructorBody = e;
}
try {
  new Fields();
} catch (e) {
  const fromInitializer = e;
}
try {
  new Derived();
} catch (e) {
  const superField = e;
}
try {
  accessor.value;
} catch (e) {
  const read = e;
}
try {
  accessor.value = 1 as never;
} catch (e) {
  const written = e;
}
try {
  visit(fail);
} catch (e) {
  const callback = e;
}
try {
  [0].forEach(fail);
} catch (e) {
  const arrayCallback = e;
}
try {
  await reject();
} catch (e) {
  const awaited = e;
}
try {
  await forward();
} catch (e) {
  const relayed = e;
}
try {
  throw new ProjectError();
} catch (e) {
  const errorField = (e as ProjectError).detail;
}
try {
  (function run(x = fail()) {})();
} catch (e) {
  const defaultArgument = e;
}
try {
  class B { static { fail(); } }
} catch (e) {
  const staticBlock = e;
}
try {
  class B { static x = fail(); }
} catch (e) {
  const staticField = e;
}
try {
  class B { [fail()]() {} }
} catch (e) {
  const computedName = e;
}
try {
  class B extends (fail() as any) {}
} catch (e) {
  const heritage = e;
}
runOutside(fail, payload);
await hostRejection(() => { reject(); }, payload);
try { await import("./module-throw"); throw new Error("module completed"); } catch (e) { if (e !== payload) throw e; }

const original = reject();
void original.catch(() => {});
try { await original; } catch (e) {
  const observedOriginal = e;
}
async function adoptObserved() { return original; }
try { await adoptObserved(); } catch (e) {
  const observedAdopted = e;
}

const generatorPayload = { origin: "iteration" };
function checkDeadline(): never { throw generatorPayload; }
function* records() { checkDeadline(); }
function* delegated() { yield* records(); }
async function* asyncRecords() { throw generatorPayload; }
try { delegated().next(); throw new Error("missing synchronous generator throw"); }
catch (e) { if (e !== generatorPayload) throw e; }
try { for await (const value of asyncRecords()) { void value; } throw new Error("missing async generator throw"); }
catch (e) { if (e !== generatorPayload) throw e; }
