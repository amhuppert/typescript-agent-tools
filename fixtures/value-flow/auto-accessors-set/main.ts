const p = {tag: "first"};
const q = {tag: "second"};
class Base {
  accessor item = p;
  static accessor item = p;
}
class Derived extends Base {
  accessor item = q;
  ordinary = p;
  read() { return super.item; }
  write(value: any) { super.item = value; }
  static read() { return super.item; }
}
const box = new Derived();
const base = box.read();
const own = box.item;
box.write(q);
const written = box.read();
const stat = Derived.read();
Derived.item = q;
const changed = Base.item;
class Empty { accessor item: any; static accessor item: any; }
const empty = new Empty().item;
const emptyStatic = Empty.item;
class Mutable { static accessor item = p; }
const saved = Mutable;
Mutable = class Other { static accessor item = q; };
const bound = saved.item;
export {};
