/** @jsx h */
import { h } from "./ns";
import { rows } from "./data";
function Other(props: { data: unknown }) { return null; }
export const viaPragma = <Other data={rows} />;
