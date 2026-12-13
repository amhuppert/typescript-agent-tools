interface Holder { child: (p: P) => R; }
declare const f: Holder;
/*#query*/f;

/*#child*/f.child;
