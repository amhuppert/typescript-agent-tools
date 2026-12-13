enum E { A = 0, B = 1 }
declare const value: { first: E.A | E.B | true | false | null | undefined; tail: boolean };
/*#query*/value;
