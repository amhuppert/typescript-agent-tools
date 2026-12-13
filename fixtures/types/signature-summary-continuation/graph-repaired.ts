interface Holder { child: (p: number) => boolean; }
declare const f: Holder;
/*#query*/f;

/*#child*/f.child;
