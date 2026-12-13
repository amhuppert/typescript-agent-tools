declare namespace JSX { interface Element {} interface IntrinsicElements { div: { children?: any } } interface ElementChildrenAttribute { children: {} } }
interface Props { maxCollapsedHeight?: number; children?: JSX.Element; options?: Options; }
interface Options { value: number; }
declare function CollapsibleText(props: Props): JSX.Element;
import data from "./data.json" with { type: /*#query*/"json" };
