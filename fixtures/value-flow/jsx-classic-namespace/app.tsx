import { R } from "./ns";
import { viaPragma } from "./pragma";
import { viaSource } from "./source";
const child = {tag: "child"};
function Panel() { return null; }
export const element = <Panel />;
export const fragment = <>{child}</>;
export const fromPragma = viaPragma;
export const fromSource = viaSource;
