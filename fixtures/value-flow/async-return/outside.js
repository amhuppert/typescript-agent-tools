let held;
export function give(v) { held = v; }
export function tamper(o) { o.then = (resolve) => { resolve(held); }; }
