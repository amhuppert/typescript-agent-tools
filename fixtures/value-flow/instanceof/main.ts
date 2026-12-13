const payload = {tag: "payload"};
const receiverPayload = {tag: "receiver"};
class Base {
  static item = receiverPayload;
  static get [Symbol.hasInstance]() {
    const getterReceiver = this.item;
    return function(this: any, value: any) {
      const argument = value;
      const receiver = this.item;
      return value;
    };
  }
}
class Derived extends Base {}
const result = payload instanceof Derived;
class EarlierBase {
  static [Symbol.hasInstance](value: any) {
    const inheritedBeforeOwn = value;
    return true;
  }
}
class LaterOwn extends EarlierBase {
  static check = payload instanceof this;
  static [Symbol.hasInstance] = (value: any) => false;
}
export {};
