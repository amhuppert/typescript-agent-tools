declare function bad(): number;
enum E { A = bad(), B = 1 }
declare const value: { first: E.A | { child: string }; tail: boolean };
/*#query*/value;
