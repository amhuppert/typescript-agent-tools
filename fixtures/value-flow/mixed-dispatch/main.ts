export {};
const item = {tag: "payload"};
interface Writer { stored?: any; write(value: any): any; }
const structural: Writer = {
  write(structuralInput: any) { this.stored = structuralInput; return this.stored; }
};
class Declared implements Writer {
  stored: any;
  write(declaredInput: any) { this.stored = declaredInput; return this.stored; }
}
class Idle implements Writer {
  stored: any;
  write(idleInput: any) { this.stored = idleInput; return this.stored; }
}
const declared = new Declared();
const idle: Writer = new Idle();
function pick(flag: boolean): Writer { return flag ? structural : declared; }
function invoke(flag: boolean) { return pick(flag).write(item); }
const structuralResult = invoke(true);
const declaredResult = invoke(false);
const structuralStored = structural.stored;
const declaredStored = declared.stored;
