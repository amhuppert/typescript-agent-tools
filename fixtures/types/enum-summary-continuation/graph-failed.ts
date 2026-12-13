declare function bad(): MissingEnum;
enum E { A = bad(), B = 1 }
interface Box { child: { first: E.A | { child: MissingChild }; tail: MissingTail; }; }
declare const value: Box;
/*#query*/value;
value./*#child*/child;
