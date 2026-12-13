declare function bad(): number;
enum E { A = bad(), B = 1 }
interface Box { child: { first: E.A | { child: string }; tail: boolean; }; }
declare const value: Box;
/*#query*/value;
value./*#child*/child;
