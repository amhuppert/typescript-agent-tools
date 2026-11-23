/** @jsx new.target.h */
import { ntRows } from "./data";
function Other(props: { data: unknown }) { return null; }
export class Target {
  static h(type: unknown, props: { data: unknown }) { return props.data; }
  el: unknown;
  constructor() { this.el = <Other data={ntRows} />; }
}
export const target = new Target();
