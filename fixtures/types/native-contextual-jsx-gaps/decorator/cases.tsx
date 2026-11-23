declare namespace JSX { interface Element {} interface IntrinsicElements { div: { children?: any } } interface ElementChildrenAttribute { children: {} } }
interface Props { maxCollapsedHeight?: number; children?: JSX.Element; options?: Options; }
interface Options { value: number; }
declare function CollapsibleText(props: Props): JSX.Element;
function outer<T extends ((value: Function) => void) | ((value: Object) => void)>(decorate: T) {
@/*#query*/decorate
class C {}
}
