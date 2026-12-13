declare namespace JSX { interface Element {} interface IntrinsicElements { div: { children?: any } } interface ElementChildrenAttribute { children: {} } }
interface Props { maxCollapsedHeight?: number; children?: JSX.Element; options?: Options; }
interface Options { value: number; }
declare function CollapsibleText(props: Props): JSX.Element;
const healthy: Options = { value: 1 };
const view = <CollapsibleText options={{ value: 2 }} {...{maxCollapsedHeight: 3}} />;
