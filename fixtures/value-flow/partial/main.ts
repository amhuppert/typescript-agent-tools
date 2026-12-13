import {echo} from "./outside";
const sent = {tag: "sent"};
const kept = {tag: "kept"};
const returned = echo(sent);
const local = kept;
