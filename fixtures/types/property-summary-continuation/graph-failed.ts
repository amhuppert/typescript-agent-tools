interface Box { child: { first: MissingFirst; tail: MissingTail; }; }
declare const value: Box;
/*#query*/value;
value./*#child*/child;
