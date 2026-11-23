const initial = {tag: "initial"};
const written = {tag: "written"};
const publicValue = {tag: "public"};
class Box {
  #field = initial;
  ['#field'] = publicValue;
  accessor #auto = initial;
  static #static = written;
  #method() { return this.#field; }
  get #getter() { return this.#method(); }
  set #setter(v: any) { this.#field = v; }
  read() { return this.#getter; }
  write(v: any) { this.#setter = v; this.#auto = v; }
  auto() { return this.#auto; }
  static read() { return this.#static; }
  nested() { return class { read(o: any) { return o.#field; } }; }
}
const box = new Box();
const first = box.read();
box.write(written);
const later = box.read();
const automatic = box.auto();
const stat = Box.read();
const pub = box['#field'];
const Nested = box.nested();
const nested = new Nested();
const lexical = nested.read(box);
const replacement = {};
class Base { constructor() { return replacement; } }
class Stamp extends Base { #field = initial; static read(o: any) { return o.#field; } }
const stamped = new Stamp();
const stampResult = Stamp.read(replacement);
export {};
