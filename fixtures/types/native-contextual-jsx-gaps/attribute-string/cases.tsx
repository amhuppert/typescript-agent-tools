declare namespace JSX { interface Element {} interface IntrinsicElements { div: { children?: any } } interface ElementChildrenAttribute { children: {} } }
interface Props { maxCollapsedHeight?: number; children?: JSX.Element; options?: Options; }
interface Options { value: number; }
declare function CollapsibleText(props: Props): JSX.Element;
declare function Label(props: { text: string }): JSX.Element;
const view = <Label text=/*#query*/"text" />;
