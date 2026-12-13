declare namespace JSX { interface Element {} interface IntrinsicElements { div: { children?: any } } interface ElementChildrenAttribute { children: {} } }
interface Props { maxCollapsedHeight?: number; children?: JSX.Element; options?: Options; }
interface Options { value: number; }
declare function CollapsibleText(props: Props): JSX.Element;
function f<T extends string | number>(value: T) { return <div>{(/*#query*/value as string | number)}</div>; }
