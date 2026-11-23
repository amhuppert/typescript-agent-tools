let held;
export function give(v) { held = v; }
export function store(o) { o.added = held; }
