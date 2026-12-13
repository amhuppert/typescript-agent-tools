import { item } from "./outside";
// @ts-expect-error This runtime module is supplied by the host.
import { missing } from "./absent";
const libraryRead = Date;
const declaredRead = ambient;
const outsideRead = item;
const unresolvedRead = missing;
const hostRead = import.meta;
const independent = 42;
const options = { with: {} };
const pending = import("node:path", options);
const pathModule = import("node:path");
const secondRead = Date;
