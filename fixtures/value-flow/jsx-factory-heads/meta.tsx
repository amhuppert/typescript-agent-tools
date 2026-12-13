/**
 * @jsx hk
 * @jsxFrag import.meta
 */
import { hk } from "./hk";
import { metaKid } from "./data";
export const viaMeta = <>{metaKid}</>;
// An element keeps the factory import, which a fragment alone does not.
export const keep = <span />;
