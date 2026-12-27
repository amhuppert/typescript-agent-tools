//! TypeScript's JSX transform, as one owner: whether a file's JSX is lowered,
//! to which factory or runtime, and the call `jsxtransforms/jsx.go` emits for
//! each element. Program loading asks it which automatic runtime a file
//! imports (and which base its `createElement` fallback imports); binding
//! resolves the names a file's calls read; value flow lowers each element to
//! the call described here. No other code decides these questions.

use crate::ast::Ast;
use crate::syntax_kind::SyntaxKind as K;
use crate::{NodeId, Value};

/// The `jsx` compiler option (`core.JsxEmit`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum JsxEmit {
    #[default]
    None,
    Preserve,
    ReactNative,
    React,
    ReactJsx,
    ReactJsxDev,
}

impl JsxEmit {
    /// The option's value as spelled in a configuration file.
    pub(super) fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "preserve" => Self::Preserve,
            "react-native" => Self::ReactNative,
            "react" => Self::React,
            "react-jsx" => Self::ReactJsx,
            "react-jsxdev" => Self::ReactJsxDev,
            _ => return None,
        })
    }
    /// Port of `CompilerOptions.GetJSXTransformEnabled`
    /// (internal/core/compileroptions.go): `react`, `react-jsx` and
    /// `react-jsxdev` lower JSX; unset, `preserve` and `react-native` leave
    /// it to a later toolchain.
    pub(crate) fn transform_enabled(self) -> bool {
        matches!(self, Self::React | Self::ReactJsx | Self::ReactJsxDev)
    }
}

/// The options this owner reads, from the configuration.
#[derive(Debug, Clone, Copy)]
pub(super) struct JsxOptions<'a> {
    pub(super) jsx: JsxEmit,
    pub(super) import_source: Option<&'a str>,
    pub(super) factory: Option<&'a str>,
    pub(super) fragment_factory: Option<&'a str>,
    pub(super) react_namespace: Option<&'a str>,
}

/// An entity name the transform emits as an expression: an identifier read
/// by its lexical meaning, then a property read per further segment
/// (`createJsxFactoryExpressionFromEntityName`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entity(Box<[String]>);

/// What an entity's head means in the emitted code. `createReactNamespace`
/// emits the head as an identifier with its text, which the printer writes
/// as is, so a reserved word means that word, not a binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Head<'a> {
    /// An identifier, read by its lexical meaning at the element.
    Name(&'a str),
    /// `this` at the element.
    This,
    /// `super.…` at the element: a property read from the home's base with
    /// the element's `this`.
    Super,
    /// A bare `super` as the callee: the element is `super(…)`, a call of
    /// the base constructor.
    SuperCall,
    /// `new.target…` at the element.
    NewTarget,
    /// `import.meta…` at the element.
    ImportMeta,
    /// `null`, `true` or `false`.
    Literal(&'a str),
    /// A bare callee whose emitted call is another construct: a direct
    /// eval, a dynamic `import(…)` whatever the tag, or a `return` of the
    /// last argument (`Construct`). The element takes that construct's
    /// treatment.
    Unmodelled(Construct),
    /// Any other reserved-word head, and a bare `super`, `import` or
    /// `return` passed as the tag. In strict code the emit is then either not
    /// JavaScript or one of `delete`, `do`, `else`, `if`, `new`, `throw`,
    /// `typeof`, `void` or `while` applied to the arguments' comma expression,
    /// whose effect is bounded by those operands: a deferral at the element.
    Invalid,
}

/// The construct a bare `eval`, `import` or `return` factory emits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Construct {
    /// `eval(…)`: a direct eval (row 19).
    DirectEval,
    /// `import(…)`: a dynamic import whose specifier is the tag (row 18).
    DynamicImport,
    /// `return(…)`: a return of the last argument from the enclosing
    /// function.
    Return,
}

impl Entity {
    /// Its head's meaning (`Head`) and the property names read after it, by
    /// `identifier_class`'s reserved words; `callee` when the entity is the
    /// call's callee rather than its tag argument.
    pub(crate) fn head_kind(&self, callee: bool) -> (Head<'_>, &[String]) {
        let head = self.head();
        let members = self.members();
        let after =
            |name: &str| (members.first().map(String::as_str) == Some(name)).then(|| &members[1..]);
        let bare_callee = callee && members.is_empty();
        match head {
            "this" => (Head::This, members),
            "super" if !members.is_empty() => (Head::Super, members),
            "super" if callee => (Head::SuperCall, members),
            "new" => {
                after("target").map_or((Head::Invalid, members), |rest| (Head::NewTarget, rest))
            }
            "import" => match after("meta") {
                Some(rest) => (Head::ImportMeta, rest),
                None if bare_callee => (Head::Unmodelled(Construct::DynamicImport), members),
                None => (Head::Invalid, members),
            },
            // A call spelled `eval(…)` is a direct eval, as the source form
            // is (`syntax::spells_direct_eval`).
            _ if bare_callee && crate::syntax::spells_direct_eval(head) => {
                (Head::Unmodelled(Construct::DirectEval), members)
            }
            "return" if bare_callee => (Head::Unmodelled(Construct::Return), members),
            "null" | "true" | "false" => (Head::Literal(head), members),
            _ if crate::lexer::identifier_class(head)
                == crate::lexer::IdentifierClass::ReservedWord =>
            {
                (Head::Invalid, members)
            }
            _ => (Head::Name(head), members),
        }
    }
    fn qualified(head: &str, member: &str) -> Self {
        Self(Box::new([head.to_owned(), member.to_owned()]))
    }
    /// The identifier read at the element.
    pub(crate) fn head(&self) -> &str {
        &self.0[0]
    }
    /// The property names read after the head, in order.
    pub(crate) fn members(&self) -> &[String] {
        &self.0[1..]
    }
}

/// Port of `parser.ParseIsolatedEntityName` (internal/parser/parser.go):
/// identifier names, reserved words included, separated by `.`, with trivia
/// between tokens, ending the text; anything else is no entity.
fn parse_isolated_entity_name(text: &str) -> Option<Entity> {
    let mut lexer = crate::lexer::Lexer::new(text, 0);
    let mut segments = Vec::new();
    loop {
        let token = lexer.next();
        if token.kind != crate::lexer::Kind::Word || token.error.is_some() {
            return None;
        }
        segments.push(crate::parser::decode_identifier_text(token.raw)?);
        let token = lexer.next();
        match token.kind {
            crate::lexer::Kind::Eof if token.error.is_none() => break,
            crate::lexer::Kind::Punct if token.raw == "." => {}
            _ => return None,
        }
    }
    Some(Entity(segments.into_boxed_slice()))
}

/// What a file's JSX becomes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Transform {
    /// `GetJSXTransformEnabled` is false, or the file has no JSX.
    Off,
    /// The classic runtime (`createElement` placement).
    Classic {
        /// `getJsxFactoryEntity`: the element calls it.
        factory: Entity,
        /// `getJsxFragmentFactoryEntity`, else `reactNamespace.Fragment`: a
        /// fragment's tag.
        fragment: Entity,
    },
    /// The automatic runtime of `base`.
    Automatic {
        /// `GetJSXImplicitImportBase`: `createElement` comes from here.
        base: String,
        /// `GetJSXRuntimeImport(base)`: `jsx`, `jsxs`, `jsxDEV` and
        /// `Fragment` come from here.
        runtime: String,
        /// `jsx: react-jsxdev`: elements call `jsxDEV`.
        dev: bool,
    },
}

impl Transform {
    /// The transform of a file with JSX syntax (`jsx`, its language variant)
    /// and source `text`, under `options`. A declaration file emits nothing.
    pub(super) fn for_file(
        options: JsxOptions<'_>,
        jsx: bool,
        declaration: bool,
        text: &str,
    ) -> Self {
        if !jsx || declaration || !options.jsx.transform_enabled() {
            return Self::Off;
        }
        let pragmas = crate::pragmas::jsx_pragmas(text);
        if let Some(base) = implicit_import_base(options, &pragmas) {
            let runtime = runtime_import(&base, options.jsx);
            return Self::Automatic {
                base,
                runtime,
                dev: options.jsx == JsxEmit::ReactJsxDev,
            };
        }
        Self::Classic {
            factory: factory_entity(options, &pragmas),
            fragment: fragment_factory_entity(options, &pragmas),
        }
    }

    /// The base the automatic runtime's `createElement` fallback imports
    /// (`getImplicitImportForName("createElement")`).
    pub(super) fn base(&self) -> Option<&str> {
        match self {
            Self::Automatic { base, .. } => Some(base),
            _ => None,
        }
    }
}

/// The automatic runtime a JSX-variant file imports, which program loading
/// resolves: port of the file loader's synthetic import
/// (`collectExternalModuleReferences`, internal/compiler/fileloader.go),
/// `GetJSXRuntimeImport(GetJSXImplicitImportBase(...))`. Unlike the
/// transform, it does not depend on `GetJSXTransformEnabled`.
pub(super) fn implicit_runtime_import(
    options: JsxOptions<'_>,
    jsx: bool,
    declaration: bool,
    text: &str,
) -> Option<String> {
    if !jsx || declaration {
        return None;
    }
    implicit_import_base(options, &crate::pragmas::jsx_pragmas(text))
        .map(|base| runtime_import(&base, options.jsx))
}

/// Where the automatic runtime's `createElement` fallback comes from: the
/// base, resolved from the file as the emitted import declaration is. The
/// program does not load it (`GetJSXRuntimeImport` is its only JSX import),
/// so the base counts only where the program has its file by another route.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Base {
    /// The file uses no automatic runtime, or has no JSX.
    Unneeded,
    /// A program file.
    File(crate::project::sources::FileId),
    /// Nothing in the program: the later toolchain's module, external code.
    Outside,
    /// Resolution stopped at a limit of this tool. Kept as this failure
    /// until an element needs the base.
    Unsupported(String),
}

/// A file's JSX: its transform, its fallback's base, and the name that types
/// its elements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FileJsx {
    pub(crate) transform: Transform,
    pub(crate) base: Base,
    /// `element_namespace`; `None` in a file without JSX syntax.
    pub(crate) namespace: Option<String>,
}

/// Port of the checker's `getJsxNamespace` (internal/checker/jsx.go) at any
/// location but a fragment: the head of the file's element factory. The
/// checker looks for `JSX` in what it names wherever the file has no
/// automatic runtime, so unlike the transform it does not depend on
/// `GetJSXTransformEnabled`.
pub(super) fn element_namespace(options: JsxOptions<'_>, text: &str) -> String {
    factory_entity(options, &crate::pragmas::jsx_pragmas(text))
        .head()
        .to_owned()
}

/// Port of `ast.GetJSXImplicitImportBase` (internal/ast/utilities.go): a
/// `@jsxRuntime classic` pragma gives none; `react-jsx`, `react-jsxdev`, a
/// `jsxImportSource` option, an `@jsxImportSource` pragma or `@jsxRuntime
/// automatic` give the pragma's source, else the option's, else `react`.
fn implicit_import_base(
    options: JsxOptions<'_>,
    pragmas: &crate::pragmas::JsxPragmas,
) -> Option<String> {
    if pragmas.runtime.as_deref() == Some("classic") {
        return None;
    }
    let automatic = matches!(options.jsx, JsxEmit::ReactJsx | JsxEmit::ReactJsxDev)
        || options
            .import_source
            .is_some_and(|source| !source.is_empty())
        || pragmas.import_source.is_some()
        || pragmas.runtime.as_deref() == Some("automatic");
    automatic.then(|| {
        pragmas
            .import_source
            .clone()
            .or_else(|| {
                options
                    .import_source
                    .filter(|source| !source.is_empty())
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| "react".to_owned())
    })
}

/// Port of `ast.GetJSXRuntimeImport` (internal/ast/utilities.go).
fn runtime_import(base: &str, jsx: JsxEmit) -> String {
    let module = if jsx == JsxEmit::ReactJsxDev {
        "jsx-dev-runtime"
    } else {
        "jsx-runtime"
    };
    format!("{base}/{module}")
}

/// `reactNamespace`, else `React` (`createReactNamespace`).
fn react_namespace(options: JsxOptions<'_>) -> &str {
    options
        .react_namespace
        .filter(|namespace| !namespace.is_empty())
        .unwrap_or("React")
}

/// Port of the checker's `getJsxFactoryEntity`, with `getJsxNamespace` and
/// `getLocalJsxNamespace` (internal/checker/jsx.go), as
/// `createJsxFactoryExpression` reads it: a valid `@jsx` pragma; else a
/// valid `jsxFactory`; else `React.createElement` when `jsxFactory` is set
/// but invalid, `reactNamespace.createElement` otherwise.
fn factory_entity(options: JsxOptions<'_>, pragmas: &crate::pragmas::JsxPragmas) -> Entity {
    if let Some(local) = pragmas
        .factory
        .as_deref()
        .and_then(parse_isolated_entity_name)
    {
        return local;
    }
    match options.factory.filter(|factory| !factory.is_empty()) {
        Some(factory) => parse_isolated_entity_name(factory)
            .unwrap_or_else(|| Entity::qualified("React", "createElement")),
        None => Entity::qualified(react_namespace(options), "createElement"),
    }
}

/// Port of the checker's `getJsxFragmentFactoryEntity` (internal/checker/
/// jsx.go), as `createJsxFragmentFactoryExpression` reads it: an `@jsxFrag`
/// pragma decides alone (an invalid one gives none); else `jsxFragmentFactory`;
/// none gives `reactNamespace.Fragment`.
fn fragment_factory_entity(
    options: JsxOptions<'_>,
    pragmas: &crate::pragmas::JsxPragmas,
) -> Entity {
    let entity = match &pragmas.fragment {
        Some(local) => parse_isolated_entity_name(local),
        None => options
            .fragment_factory
            .filter(|factory| !factory.is_empty())
            .and_then(parse_isolated_entity_name),
    };
    entity.unwrap_or_else(|| Entity::qualified(react_namespace(options), "Fragment"))
}

// ---------------------------------------------------------------------------
// The call each element lowers to (`jsxtransforms/jsx.go`)

/// A name an automatic runtime call imports (`getImplicitImportForName`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum RuntimeName {
    Jsx,
    Jsxs,
    JsxDev,
    Fragment,
    /// From the base itself, not its runtime module.
    CreateElement,
}

impl RuntimeName {
    pub(crate) const ALL: [Self; 5] = [
        Self::Jsx,
        Self::Jsxs,
        Self::JsxDev,
        Self::Fragment,
        Self::CreateElement,
    ];
    /// The export it imports.
    pub(crate) fn export(self) -> &'static str {
        match self {
            Self::Jsx => "jsx",
            Self::Jsxs => "jsxs",
            Self::JsxDev => "jsxDEV",
            Self::Fragment => "Fragment",
            Self::CreateElement => "createElement",
        }
    }
}

/// The callee of an element's call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Callee {
    /// The classic factory entity, read at the element.
    Factory,
    /// An import of the automatic runtime or its base.
    Runtime(RuntimeName),
}

/// The tag argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Tag {
    /// An intrinsic or namespaced name: a string with this exact value,
    /// produced at the tag name node.
    Name(String, NodeId),
    /// A component: the value of this tag expression.
    Expression(NodeId),
    /// A classic fragment: the fragment entity, read at the fragment.
    FragmentFactory,
    /// An automatic fragment: the runtime's `Fragment`.
    RuntimeFragment,
}

/// The value an attribute, the key or a child passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Operand {
    /// `true`, for an attribute without an initializer, at this node.
    True(NodeId),
    /// A string the emit produces from source text (a JSX string attribute
    /// or JSX text), at this node.
    Text(NodeId),
    /// The value of this expression (an element initializer included).
    Expression(NodeId),
}

/// One entry of the props object, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Part {
    /// A data property with this exact key, named at `name`.
    Field {
        key: String,
        name: NodeId,
        value: Operand,
    },
    /// `__proto__={e}`: the emitted `{ __proto__: e }` sets the props
    /// object's prototype (`IsProtoSetter`), named at `name`.
    Prototype { name: NodeId, value: Operand },
    /// `{...e}`: an object spread of `e` (its `JsxSpreadAttribute` node).
    Spread(NodeId),
    /// `{...{ … }}`: the literal's properties, flattened into the props
    /// object (`transformJsxSpreadAttributesToProps`).
    Flattened(NodeId),
    /// The automatic runtime's `children` property.
    Children(Children),
}

/// The automatic runtime's `children` property.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Children {
    /// One child, its value.
    One(Child),
    /// Several, in one array.
    Many(Vec<Child>),
}

/// A child, as `transformJsxChildToExpression` emits it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Child {
    Value(Operand),
    /// `{...e}`: a spread of `e`.
    Spread(NodeId),
}

/// The props argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Props {
    /// `null` (classic placement without attributes).
    Null,
    /// A new object literal.
    Object(Vec<Part>),
}

/// The call one element or fragment lowers to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ElementCall {
    pub(crate) callee: Callee,
    pub(crate) tag: Tag,
    pub(crate) props: Props,
    /// The automatic runtime's `key` argument.
    pub(crate) key: Option<Operand>,
    /// Classic placement: the children as further arguments.
    pub(crate) children: Vec<Child>,
    /// `jsxDEV`'s development arguments follow the key (or `void 0`):
    /// whether the children are static (a boolean), a new source-location
    /// object, and the element's `this`.
    pub(crate) development: bool,
}

/// The opening element of a JSX element or self-closing element, and the
/// element's children.
fn parts<'a>(ast: &'a Ast<'_>, element: NodeId) -> (Option<NodeId>, &'a [NodeId]) {
    let node = ast.node(element);
    match node.syntax_kind {
        K::JsxElement => (
            crate::syntax::id(node, "openingElement"),
            crate::syntax::ids(node, "children"),
        ),
        K::JsxSelfClosingElement => (Some(element), &[]),
        K::JsxFragment => (None, crate::syntax::ids(node, "children")),
        _ => (None, &[]),
    }
}

/// The attributes of an opening element, in order.
pub(crate) fn attributes<'a>(ast: &'a Ast<'_>, opening: NodeId) -> &'a [NodeId] {
    crate::syntax::id(ast.node(opening), "attributes").map_or(&[][..], |attributes| {
        crate::syntax::ids(ast.node(attributes), "properties")
    })
}

/// An attribute's name, when it is an identifier.
fn identifier_attribute<'a>(ast: &'a Ast<'_>, attribute: NodeId) -> Option<&'a str> {
    let name = crate::syntax::id(ast.node(attribute), "name")?;
    (ast.node(name).syntax_kind == K::Identifier)
        .then(|| ast.identifier_name(name))
        .flatten()
}

/// Port of `scanner.IsIntrinsicJsxName` (internal/scanner/utilities.go):
/// whether a tag's name is the string the emit passes (`getTagName`). The
/// binder asks it too, so an intrinsic name binds no reference.
pub(crate) fn intrinsic_name(name: &str) -> bool {
    name.as_bytes().first().is_some_and(u8::is_ascii_lowercase) || name.contains('-')
}

/// Port of `getTagName`: an intrinsic or namespaced name is a string;
/// anything else is its expression.
fn tag(ast: &Ast<'_>, opening: NodeId) -> Option<Tag> {
    let name = crate::syntax::id(ast.node(opening), "tagName")?;
    let node = ast.node(name);
    Some(match node.syntax_kind {
        K::Identifier => match ast.identifier_name(name) {
            Some(text) if intrinsic_name(text) => Tag::Name(text.to_owned(), name),
            _ => Tag::Expression(name),
        },
        K::JsxNamespacedName => Tag::Name(namespaced(ast, name)?, name),
        _ => Tag::Expression(name),
    })
}

/// `namespace:name` of a `JsxNamespacedName`.
fn namespaced(ast: &Ast<'_>, name: NodeId) -> Option<String> {
    let node = ast.node(name);
    let namespace = ast.identifier_name(crate::syntax::id(node, "namespace")?)?;
    let local = ast.identifier_name(crate::syntax::id(node, "name")?)?;
    Some(format!("{namespace}:{local}"))
}

/// Port of `ast.GetSemanticJsxChildren` (internal/ast/utilities.go).
fn semantic_children<'a>(
    ast: &'a Ast<'_>,
    children: &'a [NodeId],
) -> impl Iterator<Item = NodeId> + 'a {
    children.iter().copied().filter(|&child| {
        let node = ast.node(child);
        match node.syntax_kind {
            K::JsxExpression => crate::syntax::id(node, "expression").is_some(),
            K::JsxText => !matches!(
                node.field("containsOnlyTriviaWhiteSpaces"),
                Some(Value::Bool(true))
            ),
            _ => true,
        }
    })
}

/// Port of `transformJsxChildToExpression` for one child: none for JSX text
/// that `fixupWhitespaceAndDecodeEntities` empties (only whitespace across
/// lines) or an empty expression container.
fn child(ast: &Ast<'_>, child: NodeId) -> Option<Child> {
    let node = ast.node(child);
    match node.syntax_kind {
        K::JsxText => fixed_text(node).then_some(Child::Value(Operand::Text(child))),
        K::JsxExpression => {
            let expression = crate::syntax::id(node, "expression")?;
            Some(if crate::syntax::id(node, "dotDotDotToken").is_some() {
                Child::Spread(expression)
            } else {
                Child::Value(Operand::Expression(expression))
            })
        }
        _ => Some(Child::Value(Operand::Expression(child))),
    }
}

/// Whether `fixupWhitespaceAndDecodeEntities` leaves JSX text non-empty.
/// It keeps the trimmed content of each line, and a text without line
/// breaks whole; decoding an entity never empties it. So only text across
/// lines that holds nothing but whitespace becomes empty.
fn fixed_text(node: &crate::Node<'_>) -> bool {
    let Some(Value::Text(text)) = node.field("text") else {
        return false;
    };
    if text.contains(crate::lexer::line_break) {
        text.chars()
            .any(|c| !single_line_whitespace(c) && !crate::lexer::line_break(c))
    } else {
        !text.is_empty()
    }
}

/// `stringutil.IsWhiteSpaceSingleLine`: the lexer's whitespace other than
/// line breaks.
fn single_line_whitespace(c: char) -> bool {
    crate::lexer::whitespace(c) && !crate::lexer::line_break(c)
}

/// Port of `hasKeyAfterPropsSpread`: a `key` attribute after a spread
/// attribute, other than a spread of an object literal without its own
/// spreads.
fn key_after_props_spread(ast: &Ast<'_>, opening: NodeId) -> bool {
    let mut spread = false;
    for &attribute in attributes(ast, opening) {
        let node = ast.node(attribute);
        if node.syntax_kind == K::JsxSpreadAttribute {
            let expression = crate::syntax::id(node, "expression");
            let literal_without_spreads = expression.is_some_and(|expression| {
                let expression = ast.node(expression);
                expression.syntax_kind == K::ObjectLiteralExpression
                    && !crate::syntax::ids(expression, "properties")
                        .iter()
                        .any(|&p| ast.node(p).syntax_kind == K::SpreadAssignment)
            });
            if !literal_without_spreads {
                spread = true;
            }
        } else if spread && identifier_attribute(ast, attribute) == Some("key") {
            return true;
        }
    }
    false
}

/// Port of `hasProto`: whether an object literal has a `__proto__:`
/// property spelled with an identifier or a string literal.
fn has_proto(ast: &Ast<'_>, literal: NodeId) -> bool {
    crate::syntax::ids(ast.node(literal), "properties")
        .iter()
        .any(|&property| {
            let node = ast.node(property);
            node.syntax_kind == K::PropertyAssignment
                && crate::syntax::id(node, "name").is_some_and(|name| {
                    let name_node = ast.node(name);
                    match name_node.syntax_kind {
                        K::Identifier => ast.identifier_name(name) == Some("__proto__"),
                        K::StringLiteral => {
                            matches!(name_node.field("text"), Some(Value::Text(text)) if text == "__proto__")
                        }
                        _ => false,
                    }
                })
        })
}

/// Whether a spread attribute's operand is an object literal the props
/// object takes the properties of (`transformJsxSpreadAttributesToProps`).
pub(crate) fn flattened_spread(ast: &Ast<'_>, attribute: NodeId) -> Option<NodeId> {
    let expression = crate::syntax::id(ast.node(attribute), "expression")?;
    (ast.node(expression).syntax_kind == K::ObjectLiteralExpression && !has_proto(ast, expression))
        .then_some(expression)
}

/// Port of `transformJsxAttributeInitializer`.
fn initializer(ast: &Ast<'_>, attribute: NodeId) -> Operand {
    let Some(initializer) = crate::syntax::id(ast.node(attribute), "initializer") else {
        return Operand::True(attribute);
    };
    let node = ast.node(initializer);
    match node.syntax_kind {
        K::StringLiteral => Operand::Text(initializer),
        K::JsxExpression => match crate::syntax::id(node, "expression") {
            Some(expression) => Operand::Expression(expression),
            None => Operand::True(initializer),
        },
        _ => Operand::Expression(initializer),
    }
}

/// Port of `getAttributeName`: the attribute's exact name, `namespace:name`
/// for a namespaced one.
fn attribute_name(ast: &Ast<'_>, attribute: NodeId) -> Option<(String, NodeId)> {
    let name = crate::syntax::id(ast.node(attribute), "name")?;
    match ast.node(name).syntax_kind {
        K::Identifier => Some((ast.identifier_name(name)?.to_owned(), name)),
        K::JsxNamespacedName => Some((namespaced(ast, name)?, name)),
        _ => None,
    }
}

/// Port of `transformJsxAttributesToProps` (the object-spread form; the
/// `Object.assign` form below ES2018 is down-leveling, which
/// `source_semantics` covers), without `skip`.
fn props_parts(ast: &Ast<'_>, opening: NodeId, skip: Option<NodeId>) -> Option<Vec<Part>> {
    let mut parts = Vec::new();
    for &attribute in attributes(ast, opening) {
        if Some(attribute) == skip {
            continue;
        }
        if ast.node(attribute).syntax_kind == K::JsxSpreadAttribute {
            parts.push(match flattened_spread(ast, attribute) {
                Some(literal) => Part::Flattened(literal),
                None => Part::Spread(attribute),
            });
        } else {
            let (key, name) = attribute_name(ast, attribute)?;
            let value = initializer(ast, attribute);
            // `transformJsxAttributeToObjectLiteralElement` emits a property
            // assignment named by the attribute's text (`getAttributeName`),
            // so it is the prototype setter exactly when that text is one.
            parts.push(if crate::syntax::is_proto_setter_name(&key) {
                Part::Prototype { name, value }
            } else {
                Part::Field { key, name, value }
            });
        }
    }
    Some(parts)
}

/// The call `element` (a `JsxElement`, `JsxSelfClosingElement` or
/// `JsxFragment`) lowers to under `transform`: port of `visitJsxElement`,
/// `visitJsxSelfClosingElement` and `visitJsxFragment` with
/// `visitJsxOpeningLikeElementJSX`, `visitJsxOpeningLikeElementOrFragmentJSX`,
/// `visitJsxOpeningFragmentJSX`, `visitJsxOpeningLikeElementCreateElement`
/// and `visitJsxOpeningFragmentCreateElement`. `None` for `Transform::Off`
/// and for syntax that is not an element.
pub(crate) fn element_call(
    ast: &Ast<'_>,
    element: NodeId,
    transform: &Transform,
) -> Option<ElementCall> {
    let (opening, children) = parts(ast, element);
    let fragment = ast.node(element).syntax_kind == K::JsxFragment;
    if !fragment && opening.is_none() {
        return None;
    }
    let (automatic, dev) = match transform {
        Transform::Off => return None,
        Transform::Classic { .. } => (false, false),
        Transform::Automatic { dev, .. } => (true, *dev),
    };
    // `shouldUseCreateElement`: classic, or a key after a spread; a
    // fragment under the automatic runtime never falls back.
    let create_element = !automatic || opening.is_some_and(|o| key_after_props_spread(ast, o));
    if create_element {
        let (callee, tag, props) = match opening {
            Some(opening) => {
                let props = if attributes(ast, opening).is_empty() {
                    Props::Null
                } else {
                    Props::Object(props_parts(ast, opening, None)?)
                };
                let callee = if automatic {
                    Callee::Runtime(RuntimeName::CreateElement)
                } else {
                    Callee::Factory
                };
                (callee, tag(ast, opening)?, props)
            }
            None => (Callee::Factory, Tag::FragmentFactory, Props::Null),
        };
        return Some(ElementCall {
            callee,
            tag,
            props,
            key: None,
            children: children
                .iter()
                .filter_map(|&c| self::child(ast, c))
                .collect(),
            development: false,
        });
    }
    let semantic: Vec<NodeId> = semantic_children(ast, children).collect();
    // `isStaticChildren`.
    let static_children = semantic.len() > 1
        || semantic.len() == 1 && {
            let only = ast.node(semantic[0]);
            only.syntax_kind == K::JsxExpression
                && crate::syntax::id(only, "dotDotDotToken").is_some()
        };
    // `convertJsxChildrenToChildrenPropAssignment`.
    let children_prop = if semantic.len() == 1 && !static_children {
        self::child(ast, semantic[0]).map(Children::One)
    } else {
        let many: Vec<Child> = semantic
            .iter()
            .filter_map(|&c| self::child(ast, c))
            .collect();
        (!many.is_empty()).then_some(Children::Many(many))
    };
    let (tag, mut parts, key) = match opening {
        Some(opening) => {
            // The first `key` attribute named by an identifier is the
            // third argument, not a property.
            let key = attributes(ast, opening).iter().copied().find(|&attribute| {
                ast.node(attribute).syntax_kind == K::JsxAttribute
                    && identifier_attribute(ast, attribute) == Some("key")
            });
            (
                tag(ast, opening)?,
                props_parts(ast, opening, key)?,
                key.map(|key| initializer(ast, key)),
            )
        }
        None => (Tag::RuntimeFragment, Vec::new(), None),
    };
    if let Some(children) = children_prop {
        parts.push(Part::Children(children));
    }
    let callee = if dev {
        RuntimeName::JsxDev
    } else if static_children {
        RuntimeName::Jsxs
    } else {
        RuntimeName::Jsx
    };
    Some(ElementCall {
        callee: Callee::Runtime(callee),
        tag,
        props: Props::Object(parts),
        key,
        children: Vec::new(),
        development: dev,
    })
}

/// Whether `id` is syntax the transform consumes rather than evaluates: a
/// closing element or fragment and everything in it, an opening element or
/// fragment, attributes, JSX text and expression containers, namespaced
/// names, attribute names, and an intrinsic tag name, which is a string and
/// not a read. Their element's call row owns them.
pub(crate) fn consumed(ast: &Ast<'_>, parents: &[Option<NodeId>], id: NodeId) -> bool {
    let kind = ast.node(id).syntax_kind;
    if matches!(
        kind,
        K::JsxOpeningElement
            | K::JsxClosingElement
            | K::JsxOpeningFragment
            | K::JsxClosingFragment
            | K::JsxAttributes
            | K::JsxAttribute
            | K::JsxSpreadAttribute
            | K::JsxNamespacedName
            | K::JsxText
            | K::JsxExpression
    ) {
        return true;
    }
    let mut child = id;
    while let Some(parent) = parents[child.index()] {
        let parent_node = ast.node(parent);
        match parent_node.syntax_kind {
            K::JsxClosingElement | K::JsxNamespacedName => return true,
            // A dotted tag name: its closing copy is consumed whole.
            K::PropertyAccessExpression => child = parent,
            // Its name, and a string initializer the element row produces.
            K::JsxAttribute => {
                return crate::syntax::id(parent_node, "name") == Some(child)
                    || child == id && kind == K::StringLiteral;
            }
            K::JsxOpeningElement | K::JsxSelfClosingElement => {
                return child == id
                    && crate::syntax::id(parent_node, "tagName") == Some(id)
                    && kind == K::Identifier
                    && ast.identifier_name(id).is_some_and(intrinsic_name);
            }
            _ => return false,
        }
    }
    false
}

/// The operands an element evaluates when no transform runs, in source
/// order: a component tag, attribute initializers, spread attribute operands
/// and child expressions (child elements included). Strings and `true` are
/// primitives, which carry nothing out.
pub(crate) fn operands(ast: &Ast<'_>, element: NodeId) -> Vec<NodeId> {
    let (opening, children) = parts(ast, element);
    let mut operands = Vec::new();
    if let Some(opening) = opening {
        if let Some(Tag::Expression(tag)) = tag(ast, opening) {
            operands.push(tag);
        }
        for &attribute in attributes(ast, opening) {
            let node = ast.node(attribute);
            if node.syntax_kind == K::JsxSpreadAttribute {
                operands.extend(crate::syntax::id(node, "expression"));
            } else if let Operand::Expression(value) = initializer(ast, attribute) {
                operands.push(value);
            }
        }
    }
    for &child in children {
        if let Some(Child::Value(Operand::Expression(value)) | Child::Spread(value)) =
            self::child(ast, child)
        {
            operands.push(value);
        }
    }
    operands
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(jsx: JsxEmit) -> JsxOptions<'static> {
        JsxOptions {
            jsx,
            import_source: None,
            factory: None,
            fragment_factory: None,
            react_namespace: None,
        }
    }

    #[test]
    fn entity_names_parse_as_the_isolated_entity_parser_does() {
        let parsed = |text| parse_isolated_entity_name(text).map(|entity| entity.0.to_vec());
        assert_eq!(parsed("h"), Some(vec!["h".to_string()]));
        assert_eq!(
            parsed(" Preact . h "),
            Some(vec!["Preact".to_string(), "h".to_string()])
        );
        assert_eq!(
            parsed("a.default"),
            Some(vec!["a".to_string(), "default".to_string()])
        );
        assert_eq!(parsed("\\u0068"), Some(vec!["h".to_string()]));
        for invalid in ["", "1bad", "a.", "a.b;", "a b", "#x", "a.1"] {
            assert_eq!(parsed(invalid), None, "{invalid:?}");
        }
    }

    #[test]
    fn each_option_and_pragma_state_selects_its_transform() {
        let classic = |factory: &[&str], fragment: &[&str]| Transform::Classic {
            factory: Entity(factory.iter().map(|s| s.to_string()).collect()),
            fragment: Entity(fragment.iter().map(|s| s.to_string()).collect()),
        };
        let automatic = |base: &str, runtime: &str, dev| Transform::Automatic {
            base: base.into(),
            runtime: runtime.into(),
            dev,
        };
        for jsx in [JsxEmit::None, JsxEmit::Preserve, JsxEmit::ReactNative] {
            assert_eq!(
                Transform::for_file(options(jsx), true, false, ""),
                Transform::Off
            );
        }
        let react = options(JsxEmit::React);
        assert_eq!(Transform::for_file(react, false, false, ""), Transform::Off);
        assert_eq!(Transform::for_file(react, true, true, ""), Transform::Off);
        assert_eq!(
            Transform::for_file(react, true, false, ""),
            classic(&["React", "createElement"], &["React", "Fragment"])
        );
        let namespace = JsxOptions {
            react_namespace: Some("R"),
            ..react
        };
        assert_eq!(
            Transform::for_file(namespace, true, false, ""),
            classic(&["R", "createElement"], &["R", "Fragment"])
        );
        let factory = JsxOptions {
            factory: Some("h"),
            fragment_factory: Some("Frag"),
            ..react
        };
        assert_eq!(
            Transform::for_file(factory, true, false, ""),
            classic(&["h"], &["Frag"])
        );
        // An invalid `jsxFactory` falls back to `React.createElement`.
        let invalid = JsxOptions {
            factory: Some("1bad"),
            react_namespace: Some("R"),
            ..react
        };
        assert_eq!(
            Transform::for_file(invalid, true, false, ""),
            classic(&["React", "createElement"], &["R", "Fragment"])
        );
        // Pragmas win; an invalid `@jsx` falls back, an invalid `@jsxFrag`
        // gives the namespace's `Fragment`.
        assert_eq!(
            Transform::for_file(namespace, true, false, "/** @jsx h */\n"),
            classic(&["h"], &["R", "Fragment"])
        );
        assert_eq!(
            Transform::for_file(
                factory,
                true,
                false,
                "/** @jsx 1bad */\n/** @jsxFrag 2 */\n"
            ),
            classic(&["h"], &["React", "Fragment"])
        );
        // The automatic runtime, per option and pragma.
        assert_eq!(
            Transform::for_file(options(JsxEmit::ReactJsx), true, false, ""),
            automatic("react", "react/jsx-runtime", false)
        );
        assert_eq!(
            Transform::for_file(options(JsxEmit::ReactJsxDev), true, false, ""),
            automatic("react", "react/jsx-dev-runtime", true)
        );
        assert_eq!(
            Transform::for_file(react, true, false, "/** @jsxImportSource preact */\n"),
            automatic("preact", "preact/jsx-runtime", false)
        );
        assert_eq!(
            Transform::for_file(react, true, false, "/** @jsxRuntime automatic */\n"),
            automatic("react", "react/jsx-runtime", false)
        );
        let source = JsxOptions {
            import_source: Some("projrt"),
            ..react
        };
        assert_eq!(
            Transform::for_file(source, true, false, ""),
            automatic("projrt", "projrt/jsx-runtime", false)
        );
        assert_eq!(
            Transform::for_file(
                options(JsxEmit::ReactJsx),
                true,
                false,
                "/**\n * @jsxRuntime classic\n * @jsx h\n */\n"
            ),
            classic(&["h"], &["React", "Fragment"])
        );
    }
}
