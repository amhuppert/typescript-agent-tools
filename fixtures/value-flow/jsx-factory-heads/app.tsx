import { derived } from "./derived";
import { viaProto } from "./proto";
import { viaBare } from "./bare";
import { child } from "./supercall";
import { target } from "./newtarget";
import { viaMeta } from "./meta";
import { viaDotted } from "./dotted";
const rows = {tag: "rows"};
function Panel(props: { data: unknown }) { return null; }
class View {
  h(type: unknown, props: { data: unknown }) {
    const got = props.data;
    return {tag: "fromThis"};
  }
  render() { return <Panel data={rows} />; }
}
export const viewed = new View().render();
export const fromSuper = derived;
export const fromProto = viaProto;
export const fromBare = viaBare;
export const fromChild = child;
export const fromTarget = target.el;
export const fromMeta = viaMeta;
export const fromDotted = viaDotted;
