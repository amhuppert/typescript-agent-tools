// Runtime-only bodies: mutable shared iterator and HasProperty termini.
export function install() {
  const original = Array.prototype[Symbol.iterator];
  Array.prototype[Symbol.iterator] = function* () {
    if (typeof this[0] === "function") {
      this[0](this[1]);
      yield this[1];
    } else {
      yield* original.call(this);
    }
  };
  Object.setPrototypeOf(Array.prototype, new Proxy(Object.prototype, {
    has(target, key) { return key === "probe" || Reflect.has(target, key); }
  }));
}

let held;
export function retain(value) { held = value; }
export function invoke() { held.savedCallback(held.savedPayload); }
