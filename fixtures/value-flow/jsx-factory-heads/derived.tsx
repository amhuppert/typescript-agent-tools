/** @jsx super.h */
import { Base } from "./base";
import { superRows } from "./data";
function Other(props: { data: unknown }) { return null; }
class Derived extends Base {
  render() { return <Other data={superRows} />; }
}
export const derived = new Derived().render();
