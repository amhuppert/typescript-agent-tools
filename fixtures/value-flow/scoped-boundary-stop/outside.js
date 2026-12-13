// Runtime only: no analysed body, argument, receiver or return conveys box.
export function install() {
  Object.defineProperty(Object.prototype, "trigger", {
    configurable: true,
    get() {
      this.callback(this.payload);
      return 0;
    }
  });
}
