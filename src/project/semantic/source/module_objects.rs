//! What each use of a module object reads of it: the exports that the text
//! names, or anything. TypeScript has no such question; its reference search
//! leaves the second to the reader. The one owner of the decision: a use is
//! followed where a case below says what it reads, and every other one may read
//! any export.
use super::super::model::DemandError;
use super::{CapturedSyntax, ExpressionRoot, ReferenceSite, ReferenceSiteTarget, Source};
use crate::project::binding::flow::Site;
use crate::project::sources::FileId;
use crate::syntax::{self, id, ids};
use crate::syntax_kind::SyntaxKind as K;
use crate::{Ast, NodeId, Span};

/// Where the text has a module object.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(in crate::project::semantic) enum ObjectPlace {
    /// The value of an expression, or a name for the module in one.
    Value(ExpressionRoot),
    /// What the value of an expression is a promise of.
    Promise(ExpressionRoot),
    /// The value of a declared name or pattern.
    Binding(ExpressionRoot),
    /// The value that is assigned to an expression or a pattern.
    Assigned(ExpressionRoot),
    /// A type that is the object's.
    Type(ExpressionRoot),
    /// A name of a type alias of the object's type.
    TypeName(ExpressionRoot),
}

impl ObjectPlace {
    fn root(self) -> ExpressionRoot {
        let (Self::Value(root)
        | Self::Promise(root)
        | Self::Binding(root)
        | Self::Assigned(root)
        | Self::Type(root)
        | Self::TypeName(root)) = self;
        root
    }

    pub(in crate::project::semantic) fn span(self) -> (FileId, Span) {
        let ExpressionRoot { file, site } = self.root();
        (file, site.span)
    }
}

/// What a use of a module object reads of it.
pub(in crate::project::semantic) enum ObjectRead {
    /// The export `name`, whose value is then at `value`.
    Export { name: String, value: ObjectPlace },
    /// A variable or a parameter without a type of its own, whose name is at
    /// `name`, holds the object, or with `is_promise` a promise of it.
    Held { name: usize, is_promise: bool },
    /// A type alias, whose name is at `name`, is the type of the object.
    Named { name: usize },
    /// Any export: the text does not say.
    Any(Span),
}

impl Source<'_, '_> {
    /// The `import()` call in `file` whose specifier is at `specifier`.
    pub(in crate::project::semantic) fn import_call(
        &mut self,
        file: FileId,
        specifier: Span,
    ) -> Result<ExpressionRoot, DemandError> {
        let captured = self.syntax(file)?;
        let literal =
            super::reference_import_tracker::captured_module_literal(captured, specifier)?;
        let call = captured.parents[literal.index()]
            .filter(|&call| syntax::is_import_call(&captured.ast, call))
            .ok_or_else(|| super::super::internal("a dynamic request lacks its import call"))?;
        Ok(ExpressionRoot {
            file,
            site: Site::new(&captured.ast, call),
        })
    }

    /// What the import type in `file` whose specifier is at `specifier` reads of
    /// the module object: nothing unless it is `typeof import("./m")`.
    pub(in crate::project::semantic) fn import_type_reads(
        &mut self,
        file: FileId,
        specifier: Span,
    ) -> Result<Vec<ObjectRead>, DemandError> {
        let captured = self.syntax(file)?;
        let ast = &captured.ast;
        let mut node =
            super::reference_import_tracker::captured_module_literal(captured, specifier)?;
        while ast.node(node).syntax_kind != K::ImportType {
            node = captured.parents[node.index()]
                .ok_or_else(|| super::super::internal("a type request lacks its import type"))?;
        }
        let uses = Uses {
            captured,
            ast,
            file,
        };
        if !syntax::flag(ast.node(node), "isTypeOf") {
            return Ok(Vec::new());
        }
        let Some(mut first) = id(ast.node(node), "qualifier") else {
            return Ok(uses.of_type(node, false));
        };
        while let Some(left) = id(ast.node(first), "left") {
            first = left;
        }
        Ok(match uses.key(first) {
            Some(name) => uses.export(name, ObjectPlace::Value, first),
            None => vec![ObjectRead::Any(ast.token_span(first))],
        })
    }

    /// What the use of the module object at `place` reads of it: nothing where
    /// there is no element.
    pub(in crate::project::semantic) fn module_object_reads(
        &mut self,
        place: ObjectPlace,
    ) -> Result<Vec<ObjectRead>, DemandError> {
        let root = place.root();
        let captured = self.syntax(root.file)?;
        let node = captured.node_at(root.site)?;
        let uses = Uses {
            captured,
            ast: &captured.ast,
            file: root.file,
        };
        Ok(match place {
            ObjectPlace::Value(_) => uses.of_value(node, false),
            ObjectPlace::Promise(_) => uses.of_value(node, true),
            ObjectPlace::Binding(_) => uses.of_binding(node, false),
            ObjectPlace::Assigned(_) => uses.of_assigned(node),
            ObjectPlace::Type(_) => uses.of_type(node, false),
            ObjectPlace::TypeName(_) => uses.of_type_name(node),
        })
    }
}

/// The uses of module objects in one file.
struct Uses<'a, 's> {
    captured: &'a CapturedSyntax<'s>,
    ast: &'a Ast<'s>,
    file: FileId,
}

impl Uses<'_, '_> {
    /// What `name` is the last name of: `ns` in `barrel.ns` stands for the whole.
    fn whole(&self, name: NodeId) -> NodeId {
        let mut node = name;
        while let Some(parent) = self.above(node) {
            let above = self.ast.node(parent);
            let last = match above.syntax_kind {
                K::PropertyAccessExpression => id(above, "name"),
                K::QualifiedName => id(above, "right"),
                _ => None,
            };
            if last != Some(node) {
                break;
            }
            node = parent;
        }
        node
    }

    fn of_value(&self, object: NodeId, mut is_promise: bool) -> Vec<ObjectRead> {
        let ast = self.ast;
        let mut node = self.whole(object);
        let any = vec![ObjectRead::Any(ast.token_span(node))];
        let nothing = Vec::new();
        loop {
            let Some(parent) = self.above(node) else {
                return any;
            };
            let above = ast.node(parent);
            let is = |name| id(above, name) == Some(node);
            return match above.syntax_kind {
                K::ParenthesizedExpression | K::NonNullExpression => {
                    node = parent;
                    continue;
                }
                // The type that it is checked against may ask for any export,
                // and what the expression gives is still the object.
                K::SatisfiesExpression => {
                    let mut reads = self.of_value(parent, is_promise);
                    if !reads.iter().any(|read| matches!(read, ObjectRead::Any(_))) {
                        reads.extend(any);
                    }
                    reads
                }
                K::AwaitExpression => {
                    is_promise = false;
                    node = parent;
                    continue;
                }
                // Its value is used by nothing, or is no more than `"object"`.
                K::ExpressionStatement | K::VoidExpression | K::TypeOfExpression => nothing,
                // An alias of the module, whose uses are its own.
                K::ExportSpecifier
                | K::ImportSpecifier
                | K::NamespaceImport
                | K::NamespaceExport
                | K::NamespaceExportDeclaration
                | K::ImportClause
                | K::ImportEqualsDeclaration => nothing,
                // `export = N` makes `N` the module, which each import of it is.
                // Any other expression has no alias that an import leads to.
                K::ExportAssignment
                    if !is_promise
                        && syntax::flag(above, "isExportEquals")
                        && syntax::is_entity_name_expression(ast, node) =>
                {
                    nothing
                }
                K::TypeQuery | K::ImportType => self.of_type(parent, is_promise),
                // The name that declares it.
                K::VariableDeclaration
                | K::Parameter
                | K::BindingElement
                | K::ModuleDeclaration
                | K::ClassDeclaration
                | K::FunctionDeclaration
                | K::EnumDeclaration
                    if is("name") =>
                {
                    nothing
                }
                // A class or a function that has the exports of a namespace is
                // also used as what it is.
                K::CallExpression | K::NewExpression if !is_promise && is("expression") => nothing,
                K::JsxOpeningElement | K::JsxSelfClosingElement | K::JsxClosingElement
                    if is("tagName") =>
                {
                    nothing
                }
                K::ExpressionWithTypeArguments | K::TypeReference => nothing,
                K::PropertyAccessExpression if is_promise => self.of_promise(parent).unwrap_or(any),
                K::PropertyAccessExpression => {
                    let name = id(above, "name").and_then(|name| self.key(name));
                    name.map_or(any, |name| self.export(name, ObjectPlace::Value, parent))
                }
                K::QualifiedName if is("left") => {
                    let name = id(above, "right").and_then(|name| self.key(name));
                    name.map_or(any, |name| self.export(name, ObjectPlace::Value, parent))
                }
                K::ElementAccessExpression if !is_promise && is("expression") => {
                    let name =
                        id(above, "argumentExpression").and_then(|key| self.key_in_quotes(key));
                    name.map_or(any, |name| self.export(name, ObjectPlace::Value, parent))
                }
                // A type of its own says less than the module's does.
                K::VariableDeclaration if is("initializer") && id(above, "type").is_none() => {
                    match id(above, "name") {
                        Some(name) => self.of_binding(name, is_promise),
                        None => any,
                    }
                }
                K::BinaryExpression if !is_promise && self.assigns(parent) => {
                    match id(above, "left") {
                        Some(left) if left == node => nothing,
                        Some(left) => {
                            let mut reads = self.of_assigned(left);
                            // The assignment has the object as its value.
                            reads.extend(self.of_value(parent, false));
                            reads
                        }
                        None => any,
                    }
                }
                _ => any,
            };
        }
    }

    /// What gives a value the type at `object`, which is the module object's or
    /// that of a promise of it. The exports that such a value is asked for are
    /// read by name; where the text does not say which value has the type, one
    /// may be passed on.
    fn of_type(&self, object: NodeId, mut is_promise: bool) -> Vec<ObjectRead> {
        let ast = self.ast;
        let any = vec![ObjectRead::Any(ast.token_span(object))];
        let mut node = object;
        loop {
            let Some(parent) = self.above(node) else {
                return any;
            };
            let above = ast.node(parent);
            let is = |name| id(above, name) == Some(node);
            return match above.syntax_kind {
                K::ParenthesizedType | K::UnionType | K::IntersectionType => {
                    node = parent;
                    continue;
                }
                K::TypeReference if !is_promise && self.is_promise_of_one(parent) => {
                    is_promise = true;
                    node = parent;
                    continue;
                }
                K::IndexedAccessType if !is_promise && is("objectType") => {
                    let index = id(above, "indexType")
                        .and_then(|index| id(ast.node(index), "literal"))
                        .and_then(|key| self.key_in_quotes(key));
                    index.map_or(any, |name| self.export(name, ObjectPlace::Type, parent))
                }
                K::AsExpression | K::TypeAssertionExpression if is("type") => {
                    self.of_value(parent, is_promise)
                }
                K::VariableDeclaration if is("type") => match id(above, "name") {
                    Some(name) => self.of_binding(name, is_promise),
                    None => any,
                },
                K::Parameter if is("type") && self.is_variable_of_a_body(parent) => {
                    id(above, "name").map_or(any, |name| self.of_binding(name, is_promise))
                }
                K::TypeAliasDeclaration
                    if !is_promise && ids(above, "typeParameters").is_empty() =>
                {
                    id(above, "name").map_or(any, |name| {
                        let name = ast.token_span(name).start;
                        vec![ObjectRead::Named { name }]
                    })
                }
                _ => any,
            };
        }
    }

    /// What the use `name` of a type alias of the object's type reads.
    fn of_type_name(&self, name: NodeId) -> Vec<ObjectRead> {
        let node = self.whole(name);
        let parent = self.above(node);
        match parent.map(|parent| (parent, self.ast.node(parent).syntax_kind)) {
            Some((of, K::TypeReference | K::ImportType)) => self.of_type(of, false),
            // An alias of the alias, whose uses are its own.
            Some((_, K::ExportSpecifier | K::ImportSpecifier | K::ImportClause)) => Vec::new(),
            Some(_) | None => vec![ObjectRead::Any(self.ast.token_span(node))],
        }
    }

    /// Whether `reference` is `Promise<…>` with one argument.
    fn is_promise_of_one(&self, reference: NodeId) -> bool {
        let node = self.ast.node(reference);
        let name = id(node, "typeName").and_then(|name| self.ast.identifier_name(name));
        name == Some("Promise") && ids(node, "typeArguments").len() == 1
    }

    /// Whether `parameter` is a variable that only the body of its function
    /// uses. One that is a property too is not, and one of a signature says
    /// what a function elsewhere is given.
    fn is_variable_of_a_body(&self, parameter: NodeId) -> bool {
        let node = self.ast.node(parameter);
        let function = self.above(parameter);
        id(node, "dotDotDotToken").is_none()
            && ids(node, "modifiers").is_empty()
            && function.is_some_and(|function| id(self.ast.node(function), "body").is_some())
    }

    /// What `.then((m) => …)` at `access` reads of what the promise is of, or
    /// `None` where that is another use of the promise.
    fn of_promise(&self, access: NodeId) -> Option<Vec<ObjectRead>> {
        let ast = self.ast;
        let method = id(ast.node(access), "name").and_then(|name| ast.identifier_name(name));
        let call = self.above(access).map(|call| ast.node(call))?;
        if method != Some("then")
            || call.syntax_kind != K::CallExpression
            || id(call, "expression") != Some(access)
        {
            return None;
        }
        let &callback = ids(call, "arguments").first()?;
        let function = ast.node(callback);
        if !matches!(
            function.syntax_kind,
            K::ArrowFunction | K::FunctionExpression
        ) {
            return None;
        }
        let Some(&parameter) = ids(function, "parameters").first() else {
            return Some(Vec::new());
        };
        let parameter = ast.node(parameter);
        if id(parameter, "dotDotDotToken").is_some() || id(parameter, "type").is_some() {
            return None;
        }
        id(parameter, "name").map(|name| self.of_binding(name, false))
    }

    /// What the declared name or pattern `name` reads of its value.
    fn of_binding(&self, name: NodeId, is_promise: bool) -> Vec<ObjectRead> {
        let ast = self.ast;
        let node = ast.node(name);
        match node.syntax_kind {
            K::Identifier => vec![ObjectRead::Held {
                name: ast.token_span(name).start,
                is_promise,
            }],
            K::ObjectBindingPattern if !is_promise => {
                let elements = ids(node, "elements").iter();
                let read = elements.flat_map(|&element| {
                    let read = ast.node(element);
                    let is_rest = id(read, "dotDotDotToken").is_some();
                    let name = id(read, "name");
                    let key = id(read, "propertyName").or(name);
                    match (key.and_then(|key| self.key(key)), name) {
                        (Some(key), Some(name)) if !is_rest => {
                            self.export(key, ObjectPlace::Binding, name)
                        }
                        _ => vec![ObjectRead::Any(ast.token_span(name.unwrap_or(element)))],
                    }
                });
                read.collect()
            }
            _ => vec![ObjectRead::Any(ast.token_span(name))],
        }
    }

    /// What an assignment to `target` reads of the value. One to a variable
    /// that is declared elsewhere is not followed.
    fn of_assigned(&self, target: NodeId) -> Vec<ObjectRead> {
        let ast = self.ast;
        let node = ast.node(target);
        let any = |node| vec![ObjectRead::Any(ast.token_span(node))];
        match node.syntax_kind {
            K::ParenthesizedExpression => {
                id(node, "expression").map_or_else(|| any(target), |inner| self.of_assigned(inner))
            }
            // `{ key: target = 1 }`.
            K::BinaryExpression if self.assigns(target) => {
                id(node, "left").map_or_else(|| any(target), |inner| self.of_assigned(inner))
            }
            K::ObjectLiteralExpression => {
                let properties = ids(node, "properties").iter();
                let read = properties.flat_map(|&property| {
                    let read = ast.node(property);
                    let name = id(read, "name");
                    let value = match read.syntax_kind {
                        K::ShorthandPropertyAssignment => name,
                        K::PropertyAssignment => id(read, "initializer"),
                        _ => None,
                    };
                    match (name.and_then(|name| self.key(name)), value) {
                        (Some(key), Some(value)) => self.export(key, ObjectPlace::Assigned, value),
                        _ => any(property),
                    }
                });
                read.collect()
            }
            _ => any(target),
        }
    }

    fn export(
        &self,
        name: String,
        place: impl Fn(ExpressionRoot) -> ObjectPlace,
        value: NodeId,
    ) -> Vec<ObjectRead> {
        let value = place(ExpressionRoot {
            file: self.file,
            site: Site::new(self.ast, value),
        });
        vec![ObjectRead::Export { name, value }]
    }

    /// The name that `key`, of a member or a property, is if the text has it.
    fn key(&self, key: NodeId) -> Option<String> {
        let node = self.ast.node(key);
        match node.syntax_kind {
            K::ComputedPropertyName => {
                id(node, "expression").and_then(|key| self.key_in_quotes(key))
            }
            K::Identifier => self.ast.identifier_name(key).map(str::to_owned),
            _ => self.key_in_quotes(key),
        }
    }

    fn key_in_quotes(&self, key: NodeId) -> Option<String> {
        let ast = self.ast;
        let is_literal = syntax::is_string_literal_like(ast, key);
        let bytes = is_literal.then(|| ast.cooked_literal(ast.node(key)));
        // No module can export a name with half a character in it.
        String::from_utf8(bytes.flatten()?.to_vec()).ok()
    }

    /// Whether `expression` is a plain assignment.
    fn assigns(&self, expression: NodeId) -> bool {
        let operator = id(self.ast.node(expression), "operatorToken");
        operator.is_some_and(|operator| self.ast.node(operator).syntax_kind == K::EqualsToken)
    }

    fn above(&self, node: NodeId) -> Option<NodeId> {
        self.captured.parents[node.index()]
    }
}

impl Source<'_, '_> {
    /// The object pattern of `const { "name": x } = …` whose key is at `site`.
    /// `getSymbolAtLocation` answers for a key that is an identifier alone.
    pub(in crate::project::semantic) fn quoted_key_pattern(
        &mut self,
        site: &ReferenceSite,
    ) -> Result<Option<ExpressionRoot>, DemandError> {
        let ReferenceSiteTarget::Captured { root, .. } = site.target else {
            return Ok(None);
        };
        let captured = self.syntax(root.file)?;
        let ast = &captured.ast;
        let mut key = captured.node_at(root.site)?;
        if !syntax::is_string_literal_like(ast, key) {
            return Ok(None);
        }
        let above = |node: NodeId| captured.parents[node.index()];
        if let Some(computed) = above(key)
            && ast.node(computed).syntax_kind == K::ComputedPropertyName
        {
            key = computed;
        }
        let element = above(key).filter(|&element| {
            let element = ast.node(element);
            element.syntax_kind == K::BindingElement && id(element, "propertyName") == Some(key)
        });
        let pattern = element.and_then(above);
        Ok(pattern.map(|pattern| ExpressionRoot {
            file: root.file,
            site: Site::new(ast, pattern),
        }))
    }
}
