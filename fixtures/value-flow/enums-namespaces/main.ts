const seed = {tag: "seed"};
namespace N {
  export const exported = {tag: "exported"};
  export function use(x: unknown) {
    const got = x;
    return got;
  }
  use(seed);
  export let replaced: unknown = {tag: "first"};
  export function readReplaced() {
    const seenInside = replaced;
    return seenInside;
  }
}
N.use({tag: "outside"});
const readN = N.exported;
N.replaced = {tag: "second"};
N.readReplaced();
namespace N { export const more = {tag: "more"}; }
const readMore = N.more;
function fn() { return 1; }
namespace fn { export const fx = {tag: "fx"}; }
const readFx = fn.fx;
class C {}
namespace C { export const cx = {tag: "cx"}; }
const readCx = C.cx;
namespace A.B { export const ab = {tag: "ab"}; }
const readAb = A.B.ab;
import alias = N.exported;
const viaAlias = alias;
enum Color { Red, Green = 5 }
namespace Color { export const meta = {tag: "meta"}; }
const readMeta = Color.meta;
const redName = Color[0];
const green = Color.Green;
namespace R { export function make() { return {tag: "old"}; } }
const freshMade = {tag: "freshMade"};
(R as any).make = () => freshMade;
import makeAlias = R.make;
const outMade = makeAlias();
namespace Src { export const fixed = {tag: "fixed"}; }
namespace Q {
  export import a = Src.fixed;
  export function readA() {
    const ra = a;
    return ra;
  }
}
(Q as { a: unknown }).a = {tag: "qReplacement"};
Q.readA();
namespace AE { export import grn = Color.Green; }
const viaEnumAlias = AE.grn;
namespace Left { import x = Color.Red; export const value = x; }
namespace Right { import x = Color.Green; export const value = x; }
const right = Right.value;
const held = {tag: "held"};
enum Holder { M = (held as any) }
import heldAlias = Holder.M;
enum Uses { B = (heldAlias as any) }
const viaEnumObject = Uses.B;
import x = Color.Red;
namespace Merged { export import x = Color.Green; }
namespace Merged { export const value = x; }
const viaMergedAlias = Merged.value;
const outerMember = {tag: "outerMember"};
enum OuterE {
  A = (outerMember as any),
  B = (() => {
    enum InnerE { C = A }
    const nestedOuter = InnerE.C;
    return 0;
  })(),
}
import { importedObj } from "./members";
enum UsesImported { B = (importedObj as any) }
const viaImportedMember = UsesImported.B;
const y = {tag: "outerY"};
enum MY { y = 3 }
namespace MY { export const mergedRead = y; }
const viaMergedEnum = MY.mergedRead;
namespace FQ { export const fqObj = {tag: "fqObj"}; }
namespace FQ { export const fqRead = fqObj; }
const viaOtherDecl = FQ.fqRead;
const chainObj = {tag: "chainObj"};
enum CE { A = (chainObj as any) }
namespace CN { export import a = CE.A; }
const chainReplacement = {tag: "chainReplacement"};
(CN as { a: unknown }).a = chainReplacement;
import chainB = CN.a;
const viaChain = chainB;
import * as mem from "./members";
const viaNamespaceImport = mem.importedObj;
import { routed } from "./routes-joined";
const viaRoutes = routed;
export {};
