interface Box { child: { first: number; tail: boolean; }; }
declare const value: Box;
/*#query*/value;
value./*#child*/child;
