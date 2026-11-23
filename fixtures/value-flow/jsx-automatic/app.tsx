import { viaClassic } from "./classic";
const rows = {tag: "rows"};
const a = {tag: "a"};
const b = {tag: "b"};
const keyValue = {tag: "keyValue"};
const spread = {};
const payload = {tag: "payload"};
const only = {tag: "only"};
function Panel(props: unknown) { return null; }
export const element = <Panel data={rows} />;
export const keyed = <Panel key={keyValue}>{a}{b}</Panel>;
export const fallback = <Panel {...spread} key="k">{payload}</Panel>;
export const fragment = <>{only}</>;
export const fromClassic = viaClassic;
