declare function bad(): number;
enum E { A = bad(), B = 1 }
declare const value: { first: E.A | { child: MissingChild }; tail: MissingTail };
/*#query*/value;
