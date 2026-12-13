import data from "./d.json" with { type: "json" };
import * as whole from "./d.json" with { type: "json" };
import escaped from "./e.json" with { type: "json" };
import { give, poke } from "./outside";
import bare from "./f.json" with { type: "json" };
import chained from "./g.json" with { type: "json" };
const stored = {tag: "stored"};
(data as any).extra = stored;
const back = (data as any).extra;
const viaNamespace = (whole as any).default.extra;
const pushed = {tag: "pushed"};
give(pushed);
poke(escaped);
const fromOutside = (escaped as any).items[1];
const protoPayload = {tag: "protoPayload"};
(bare as any).__proto__ = { answer: protoPayload };
const outProto = (bare as any).answer;
const chainPayload = {tag: "chainPayload"};
const child: any = { __proto__: chained };
child.__proto__ = { answer: chainPayload };
const outChain = child.answer;
async function main() {
  const loaded = await import("./d.json", { with: { type: "json" } });
  const viaDynamic = (loaded as any).default.extra;
}
await main();
import * as barrel from "./barrel";
const shadow = {tag: "shadowOuter"};
namespace JN { export import shadow = barrel.cfg; }
namespace JN { export const seenShadow = shadow; }
const viaShadow = JN.seenShadow;
namespace JC { export import cfg = barrel.cfg; }
(JC as { cfg: unknown }).cfg = {tag: "jsonReplaced"};
import jc = JC.cfg;
const viaJsonChain = jc;
export {};
