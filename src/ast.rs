//! An arena of syntax nodes. Child links are indices, so dropping an AST never
//! recursively walks the tree. Source text is borrowed rather than copied.

use crate::syntax_kind::SyntaxKind;
use serde::{
    Deserialize, Serialize, Serializer,
    ser::{SerializeMap, SerializeSeq},
};
use std::borrow::Cow;

/// An arena-local link. Use it only with the `Ast` that produced it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub(crate) usize);

impl NodeId {
    /// The node's index within its originating arena.
    pub fn index(self) -> usize {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Span {
    /// Inclusive UTF-8 byte offset.
    pub start: usize,
    /// Exclusive UTF-8 byte offset.
    pub end: usize,
}

#[derive(Debug, Clone)]
pub enum Value<'src> {
    Node(NodeId),
    Nodes(Vec<NodeId>),
    Text(Cow<'src, str>),
    /// JavaScript strings can contain unpaired UTF-16 surrogates. Use
    /// `Ast::write_json` for a lossless JSON encoding of these values.
    Utf16(Vec<u16>),
    Bool(bool),
    Number(u32),
}

impl<'src> From<NodeId> for Value<'src> {
    fn from(id: NodeId) -> Self {
        Self::Node(id)
    }
}
impl<'src> From<Vec<NodeId>> for Value<'src> {
    fn from(ids: Vec<NodeId>) -> Self {
        Self::Nodes(ids)
    }
}
impl<'src> From<&'src str> for Value<'src> {
    fn from(text: &'src str) -> Self {
        Self::Text(Cow::Borrowed(text))
    }
}
impl<'src> From<String> for Value<'src> {
    fn from(text: String) -> Self {
        Self::Text(Cow::Owned(text))
    }
}
impl<'src> From<bool> for Value<'src> {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

#[derive(Debug, Clone)]
pub struct Node<'src> {
    /// TypeScript syntax name, e.g. `BinaryExpression` or `ConditionalType`.
    pub kind: &'static str,
    pub span: Span,
    pub flags: u32,
    pub fields: Fields<'src>,
    pub(crate) syntax_kind: crate::syntax_kind::SyntaxKind,
    pub(crate) possible_top_level_await: bool,
    /// A JSDoc type the parser reparsed into a JavaScript declaration
    /// (`crate::parser::jsdoc`, TypeScript's `NodeFlagsReparsed`): part of
    /// the tree TypeScript binds and checks, not of the written syntax.
    pub(crate) reparsed: bool,
    // Native TS7 parser metadata is distinct from the public TS6 AST flags.
    pub(crate) native_jsdoc: Option<crate::parser::jsdoc::Attachment>,
    // Native scanner bytes only when the public UTF-16 projection loses their
    // spelling. The parser owns this allocation.
    pub(crate) native_literal_text: Option<Vec<u8>>,
}

/// Syntax fields, with one field stored inline to avoid allocating leaf nodes.
pub type Fields<'src> = smallvec::SmallVec<[(&'static str, Value<'src>); 1]>;

impl<'src> Node<'src> {
    pub fn field(&self, name: &str) -> Option<&Value<'src>> {
        self.fields
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value)
    }

    /// The name of an identifier or private identifier exactly as the source
    /// spells it, escapes decoded; `None` for another node. It is the only
    /// reader of `escapedText`, whose name for `__x` is `___x`: this is
    /// TypeScript's `unescapeLeadingUnderscores` of that field. TypeScript 7
    /// has no such escape: its `Identifier.Text` is the name.
    pub fn identifier_name(&self) -> Option<&str> {
        match self.field("escapedText") {
            Some(Value::Text(text)) if text.starts_with("___") => Some(&text[1..]),
            Some(Value::Text(text)) => Some(text),
            _ => None,
        }
    }

    /// TypeScript 7's `Node.Text()` of an identifier, a private identifier or
    /// a literal: a name as `identifier_name` reads it, or a literal's value.
    pub(crate) fn text(&self) -> Option<NodeText<'_>> {
        if let Some(name) = self.identifier_name() {
            return Some(NodeText::Text(name));
        }
        match self.field("text") {
            Some(Value::Text(text)) => Some(NodeText::Text(text)),
            Some(Value::Utf16(units)) => Some(NodeText::Utf16(units)),
            _ => None,
        }
    }
}

/// `Node::text`: a literal with an unpaired UTF-16 surrogate has no `str`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NodeText<'n> {
    Text(&'n str),
    Utf16(&'n [u16]),
}

/// TypeScript's `escapeLeadingUnderscores`, which `createIdentifier` applies
/// to every name it stores: the `escapedText` of an identifier named `name`,
/// which `Node::identifier_name` reads back.
pub(crate) fn escape_leading_underscores(name: Cow<'_, str>) -> Value<'_> {
    Value::Text(if name.starts_with("__") {
        Cow::Owned(format!("_{name}"))
    } else {
        name
    })
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Diagnostic {
    pub message: String,
    pub span: Span,
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} at bytes {}..{}",
            self.message, self.span.start, self.span.end
        )
    }
}

impl std::error::Error for Diagnostic {}

impl Diagnostic {
    /// One-based line and UTF-16 column, including all ECMAScript line breaks.
    /// Pass the source that produced this diagnostic.
    ///
    /// # Panics
    /// Panics if the span start is not a UTF-8 boundary within `source`.
    pub fn line_column(&self, source: &str) -> (usize, usize) {
        let mut line = 1;
        let mut column = 1;
        let mut previous_cr = false;
        for c in source[..self.span.start].chars() {
            match c {
                '\n' if previous_cr => {}
                c if crate::lexer::line_break(c) => {
                    line += 1;
                    column = 1;
                }
                _ => column += c.len_utf16(),
            }
            previous_cr = c == '\r';
        }
        (line, column)
    }
}

/// TypeScript's `isFileProbablyExternalModule`: whether `import.meta`, in
/// the root's `flags`, or a top-level statement makes a file a module. As in
/// `isAnExternalModuleIndicatorNode`, any statement with an `export`
/// modifier counts (`export import x = N.y` too), an unexported `import =`
/// only with `require(...)`, and `export as namespace` does not count.
pub(crate) fn external_module(nodes: &[Node<'_>], statements: &[NodeId], flags: u32) -> bool {
    use SyntaxKind::*;
    let has_kind = |value: Option<&Value<'_>>, kind| match value {
        Some(Value::Node(id)) => nodes[id.0].syntax_kind == kind,
        Some(Value::Nodes(ids)) => ids.iter().any(|id| nodes[id.0].syntax_kind == kind),
        _ => false,
    };
    flags & crate::compiler::node::POSSIBLY_CONTAINS_IMPORT_META != 0
        || statements.iter().any(|id| {
            let node = &nodes[id.0];
            match node.syntax_kind {
                ImportDeclaration | ExportDeclaration | ExportAssignment => true,
                ImportEqualsDeclaration => {
                    has_kind(node.field("modifiers"), ExportKeyword)
                        || has_kind(node.field("moduleReference"), ExternalModuleReference)
                }
                _ => has_kind(node.field("modifiers"), ExportKeyword),
            }
        })
}

/// An immutable syntax arena borrowing its original source. Child IDs and the
/// UTF-16 position index stay valid for the lifetime of this arena.
#[derive(Debug)]
pub struct Ast<'src> {
    pub(crate) source: &'src str,
    pub(crate) nodes: Vec<Node<'src>>,
    pub(crate) root: NodeId,
    pub(crate) utf16_deltas: Vec<(usize, usize)>,
}

impl<'src> Ast<'src> {
    pub fn source(&self) -> &'src str {
        self.source
    }
    /// All allocated nodes, including nodes superseded by module reparsing.
    /// Use `walk()` to visit only the final syntax tree.
    pub fn nodes(&self) -> &[Node<'src>] {
        &self.nodes
    }
    pub fn root_id(&self) -> NodeId {
        self.root
    }
    /// Look up a link from this arena.
    ///
    /// # Panics
    /// Panics if the index is out of bounds. IDs from another arena are invalid
    /// even when their numeric index happens to be in bounds.
    pub fn node(&self, id: NodeId) -> &Node<'src> {
        &self.nodes[id.0]
    }
    pub fn root(&self) -> &Node<'src> {
        self.node(self.root)
    }
    /// Original node text, including its preceding trivia. `id` must belong to
    /// this arena, with the same lookup preconditions as `node()`.
    pub fn text(&self, id: NodeId) -> &'src str {
        let span = self.node(id).span;
        &self.source[span.start..span.end]
    }
    /// Native scanner text of a string/template token, with no allocation or
    /// re-decoding. Non-scalar bytes are retained by the parser; scalar Text
    /// is already exact, including JSX's distinct raw attribute-string mode.
    pub(crate) fn cooked_literal<'a>(&self, node: &'a Node<'_>) -> Option<&'a [u8]> {
        if !matches!(
            node.syntax_kind,
            SyntaxKind::StringLiteral
                | SyntaxKind::NoSubstitutionTemplateLiteral
                | SyntaxKind::TemplateHead
                | SyntaxKind::TemplateMiddle
                | SyntaxKind::TemplateTail
        ) {
            return None;
        }
        if let Some(bytes) = &node.native_literal_text {
            return Some(bytes);
        }
        match node.field("text") {
            Some(Value::Text(text)) => Some(text.as_bytes()),
            _ => None,
        }
    }
    /// A node's span without its preceding trivia: from the start of its first
    /// token to its end. For an identifier or literal, this is the exact token.
    pub fn token_span(&self, id: NodeId) -> Span {
        self.token_span_of(self.node(id))
    }
    pub(crate) fn token_span_controlled(
        &self,
        id: NodeId,
        control: &crate::resources::Control,
    ) -> Result<Span, crate::resources::Stop> {
        self.token_span_worker(self.node(id), Some(control))
    }
    /// `token_span` for a node of this arena already in hand.
    pub(crate) fn token_span_of(&self, node: &Node<'src>) -> Span {
        self.token_span_worker(node, None)
            .expect("uncontrolled span lookup cannot stop")
    }
    fn token_span_worker(
        &self,
        node: &Node<'src>,
        control: Option<&crate::resources::Control>,
    ) -> Result<Span, crate::resources::Stop> {
        // JSX text has no trivia; text such as `// x` in it is not a comment.
        if matches!(
            node.syntax_kind,
            SyntaxKind::JsxText | SyntaxKind::JsxTextAllWhiteSpaces
        ) {
            return Ok(node.span);
        }
        Ok(Span {
            start: self.first_token_span_worker(node, control)?.start,
            end: node.span.end,
        })
    }
    /// TypeScript `getFirstToken`: the first token's exact lexical range after
    /// leading trivia. The shared lexer owns trivia and token boundaries; a
    /// structural node's remaining text is not part of this token.
    pub(crate) fn first_token_span(&self, id: NodeId) -> Span {
        self.first_token_span_worker(self.node(id), None)
            .expect("uncontrolled span lookup cannot stop")
    }
    pub(crate) fn first_token_span_controlled(
        &self,
        id: NodeId,
        control: &crate::resources::Control,
    ) -> Result<Span, crate::resources::Stop> {
        self.first_token_span_worker(self.node(id), Some(control))
    }
    fn first_token_span_worker(
        &self,
        node: &Node<'src>,
        control: Option<&crate::resources::Control>,
    ) -> Result<Span, crate::resources::Stop> {
        let mut lexer = crate::lexer::Lexer::new(self.source, node.span.start);
        let token = lexer.next_controlled(control)?;
        Ok(Span {
            start: token.start.min(node.span.end),
            end: token.end.min(node.span.end),
        })
    }
    /// `Node::identifier_name` of the node `id`.
    pub fn identifier_name(&self, id: NodeId) -> Option<&str> {
        self.node(id).identifier_name()
    }
    /// The tokens of the final tree whose text is literal content rather
    /// than trivia, sorted by start: string, template, regular expression,
    /// and JSX text tokens. Between them, `//` and `/*` always begin comments,
    /// so scans of source text for comments and whitespace skip these spans.
    /// Whitespace-only JSX text holds neither and may be scanned as trivia.
    pub(crate) fn literal_token_spans(&self) -> Vec<Span> {
        let mut spans: Vec<Span> = self
            .source_walk()
            .filter(|&id| {
                matches!(
                    self.node(id).syntax_kind,
                    SyntaxKind::StringLiteral
                        | SyntaxKind::NoSubstitutionTemplateLiteral
                        | SyntaxKind::TemplateHead
                        | SyntaxKind::TemplateMiddle
                        | SyntaxKind::TemplateTail
                        | SyntaxKind::RegularExpressionLiteral
                        | SyntaxKind::JsxText
                )
            })
            .map(|id| self.token_span(id))
            .collect();
        spans.sort_by_key(|span| span.start);
        spans
    }
    /// A node's fields in order, without the `assertClause` compatibility
    /// alias, which repeats `attributes`: its logical fields, each visited
    /// once by every traversal and comparison.
    pub(crate) fn logical_fields(
        &self,
        id: NodeId,
    ) -> impl Iterator<Item = (&'static str, &Value<'src>)> + '_ {
        self.node(id)
            .fields
            .iter()
            .filter(|(key, _)| *key != "assertClause")
            .map(|(key, value)| (*key, value))
    }
    /// Whether `id` is a JSDoc type the parser reparsed into a JavaScript
    /// declaration, which only the bound and checked tree contains.
    pub(crate) fn is_reparsed(&self, id: NodeId) -> bool {
        self.node(id).reparsed
    }
    /// `children` of the written syntax: without the JSDoc types the parser
    /// reparsed into it, which TypeScript's own syntax checks and the
    /// public tree leave out (`NodeFlagsReparsed`).
    pub(crate) fn source_children(&self, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        self.children(id).filter(|&child| !self.is_reparsed(child))
    }
    /// `walk` of the written syntax (`source_children`).
    pub(crate) fn source_walk(&self) -> impl Iterator<Item = NodeId> + '_ {
        let mut stack = vec![self.root];
        std::iter::from_fn(move || {
            let id = stack.pop()?;
            let start = stack.len();
            stack.extend(self.source_children(id));
            stack[start..].reverse();
            Some(id)
        })
    }
    /// Child links in field order, of the logical fields (`logical_fields`),
    /// including the JSDoc types the parser reparsed into a JavaScript
    /// declaration, as TypeScript binds and checks them.
    pub fn children(&self, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        self.logical_fields(id)
            .flat_map(|(_, value)| match value {
                Value::Node(id) => std::slice::from_ref(id),
                Value::Nodes(ids) => ids.as_slice(),
                _ => &[],
            })
            .copied()
    }
    /// The final syntax tree in pre-order: each node before its children, and
    /// children in field order, each visited once. Nodes superseded by
    /// reparsing are not visited. An explicit stack of each open node's
    /// remaining children bounds native recursion, and makes each step
    /// constant work however many children a node has, so a caller that
    /// checks between steps (a request's capture) is never held by a wide
    /// node.
    pub fn walk(&self) -> impl Iterator<Item = NodeId> + '_ {
        let mut next = Some(self.root);
        let mut open = Vec::new();
        std::iter::from_fn(move || {
            if let Some(id) = next.take() {
                open.push(self.children(id));
                return Some(id);
            }
            loop {
                let child = open.last_mut()?.next();
                match child {
                    Some(id) => {
                        open.push(self.children(id));
                        return Some(id);
                    }
                    None => {
                        open.pop();
                    }
                }
            }
        })
    }
    /// A JSON view of a link from this arena; see `node()` for ID preconditions.
    pub fn view(&self, id: NodeId) -> NodeView<'_, 'src> {
        NodeView { ast: self, id }
    }
    /// Convert a UTF-8 byte boundary in the original source to a UTF-16 offset.
    ///
    /// # Panics
    /// Panics if `byte_offset` is outside the source or splits a UTF-8 character.
    pub fn utf16_offset(&self, byte_offset: usize) -> usize {
        assert!(
            self.source.is_char_boundary(byte_offset),
            "source byte boundary"
        );
        let index = self
            .utf16_deltas
            .partition_point(|(byte, _)| *byte <= byte_offset);
        byte_offset
            - if index == 0 {
                0
            } else {
                self.utf16_deltas[index - 1].1
            }
    }
}

/// A nested, serializable view of an arena node.
pub struct NodeView<'ast, 'src> {
    pub(crate) ast: &'ast Ast<'src>,
    pub(crate) id: NodeId,
}

impl Serialize for Ast<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.view(self.root).serialize(serializer)
    }
}

impl Serialize for NodeView<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let node = self.ast.node(self.id);
        let reparsed = node
            .fields
            .iter()
            .filter(|(_, value)| matches!(value, Value::Node(id) if self.ast.is_reparsed(*id)))
            .count();
        let mut map = serializer.serialize_map(Some(4 + node.fields.len() - reparsed))?;
        map.serialize_entry("kind", &node.syntax_kind.number())?;
        map.serialize_entry("pos", &self.ast.utf16_offset(node.span.start))?;
        map.serialize_entry("end", &self.ast.utf16_offset(node.span.end))?;
        map.serialize_entry("flags", &node.flags)?;
        for (key, value) in &node.fields {
            match value {
                Value::Node(id) if self.ast.is_reparsed(*id) => {}
                Value::Node(id) => map.serialize_entry(key, &self.ast.view(*id))?,
                Value::Nodes(ids) => map.serialize_entry(key, &NodeList { ast: self.ast, ids })?,
                Value::Text(text) => map.serialize_entry(key, text)?,
                Value::Utf16(text) => {
                    let text = String::from_utf16(text).map_err(serde::ser::Error::custom)?;
                    map.serialize_entry(key, &text)?;
                }
                Value::Bool(value) => map.serialize_entry(key, value)?,
                Value::Number(value) => map.serialize_entry(key, value)?,
            }
        }
        map.end()
    }
}

struct NodeList<'ast, 'src> {
    ast: &'ast Ast<'src>,
    ids: &'ast [NodeId],
}
impl Serialize for NodeList<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(self.ids.len()))?;
        for id in self.ids {
            seq.serialize_element(&self.ast.view(*id))?;
        }
        seq.end()
    }
}

#[cfg(test)]
mod walk_tests {
    /// Each step of a walk is constant work however wide the tree: the first
    /// step of a 100,000-statement file allocates no list of the root's
    /// children, and the walk is the tree in pre-order, children in field
    /// order, as a recursive visit gives it.
    #[test]
    fn a_walk_steps_in_constant_work_however_wide_the_tree() {
        let source = "x;\n".repeat(100_000);
        let ast = crate::parse(&source).unwrap();
        let mut walk = ast.walk();
        let (first, bytes) = crate::test_allocations::counted_bytes(|| walk.next());
        assert_eq!(first, Some(ast.root));
        assert!(bytes < 4096, "the first step requested {bytes} bytes");

        let nested = "function f(a, b) { if (a) { return [a, { b }]; } return g(a)(b); }\n\
                      class C { m() { return this.x?.y; } }\n";
        let ast = crate::parse(nested).unwrap();
        fn visit(ast: &super::Ast<'_>, id: super::NodeId, out: &mut Vec<super::NodeId>) {
            out.push(id);
            for child in ast.children(id) {
                visit(ast, child, out);
            }
        }
        let mut expected = Vec::new();
        visit(&ast, ast.root, &mut expected);
        assert_eq!(ast.walk().collect::<Vec<_>>(), expected);
    }
}
