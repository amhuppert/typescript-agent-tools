declare function bad(): MissingEnum;
enum E { A = bad(), B = 1 }
declare const value: { first: E.A; tail: MissingTail };
/*#query*/value;
