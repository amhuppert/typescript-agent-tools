import * as m from "./a";
import { reNs } from "./re";
m.f({tag: "through"});
reNs.f({tag: "again"});
const pending = import("./a");
function hold(p: Promise<typeof m>) { return p; }
async function main() {
  const loaded = await hold(pending);
  loaded.f({tag: "dynamic"});
  const kk = loaded.k;
  const t = await import("./thenable");
  const fromThenable = t;
}
await main();
export {};
