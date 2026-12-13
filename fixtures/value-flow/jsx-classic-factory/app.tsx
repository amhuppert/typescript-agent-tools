import { h, Frag } from "./h";
const rows = {tag: "rows"};
const child = {tag: "child"};
function Panel(props: { data?: unknown }) { return null; }
export const element = <Panel data={rows} />;
export const intrinsic = <div id={rows} />;
export const fragment = <>{child}</>;
