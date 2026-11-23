let held;
export function give(v) { held = v; }
export function poke(o) { o.items.push(held); }
