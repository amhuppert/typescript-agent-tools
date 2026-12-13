interface Target { /*@seed*/observe: number; }
declare const target: Target;
target.observe;
interface Runtime { alive: boolean; }
function setup() {
  const recreate = async (): Promise<Runtime> => { return MissingBody; };
  return recreate();
}
declare function dispatch(options: { observe: Promise<Runtime> }): void;
dispatch({ /*@candidate*/observe: setup() });
