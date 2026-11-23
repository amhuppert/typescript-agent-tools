/** @jsx super */
import { SuperBase } from "./base";
import { superCallRows } from "./data";
export class Child extends SuperBase {
  constructor() { return <div data={superCallRows} />; }
}
export const child = new Child();
