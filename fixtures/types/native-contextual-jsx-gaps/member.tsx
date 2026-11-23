declare namespace JSX { interface Element {} interface IntrinsicElements { div: { children?: any } } interface ElementChildrenAttribute { children: {} } }
interface Props { /*@seed*/maxCollapsedHeight?: number; children?: JSX.Element; }
declare function CollapsibleText(props: Props): JSX.Element;
declare function CompactMarkdown(props: { content: string }): JSX.Element;
declare const tasks: { instructions: string }[];
function view() {
  return <div>{tasks.map(task => {
    return <CollapsibleText maxCollapsedHeight={100}><CompactMarkdown content={task.instructions} /></CollapsibleText>;
  })}</div>;
}
declare const props: Props;
props.maxCollapsedHeight;
const simple = <CollapsibleText maxCollapsedHeight={1} />;
const paired = <CollapsibleText maxCollapsedHeight={2}></CollapsibleText>;
