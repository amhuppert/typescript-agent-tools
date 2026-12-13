declare function inspectOrigin<T>(): number;
interface KeyInterface { first: number; second: number }
declare class KeyClass { first: number; second: number }
type KeyAlias = { first: number; second: number };
interface KeyGeneric<T> { first: T; second: T }
type ChildBox = { payload: { hidden: Missing_originChild } };

const /*#interface*/interfaceOrigin = inspectOrigin<{ value: keyof KeyInterface; [key: string]: number }>();
const /*#class*/classOrigin = inspectOrigin<{ value: keyof KeyClass; [key: string]: number }>();
const /*#alias*/aliasOrigin = inspectOrigin<{ value: keyof KeyAlias; [key: string]: number }>();
const /*#child*/childOrigin = inspectOrigin<{ value: keyof KeyGeneric<{ kind: "a" } & { kind: "b" }>; [key: string]: number }>();
const /*#recovery*/recoveryOrigin = inspectOrigin<{ value: keyof KeyGeneric<ChildBox["payload"]>; [key: string]: number }>();
