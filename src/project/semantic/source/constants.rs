//! Constant evaluation traverses syntax independently of checked types.
use super::super::{constants::ConstantValue, model::DemandError};
use super::{DeclarationIdentity, ExpressionRoot, Source};
use crate::project::binding::flow::Site;
use crate::{Value, syntax, syntax_kind::SyntaxKind as K};

pub(in crate::project::semantic) enum ConstantExpression {
    Literal(ConstantValue),
    Unary(K, ExpressionRoot),
    Binary(K, ExpressionRoot, ExpressionRoot),
    Template,
    Entity {
        name: Option<String>,
    },
    EnumElement {
        receiver: ExpressionRoot,
        name: ExpressionRoot,
    },
    None,
}

/// What syntax alone decides about a constant expression's value, for a
/// consumer that does not evaluate entities (value flow's enum reverse
/// mappings): a number, a string, or neither decided.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::project::semantic) enum SyntacticConstant {
    Number,
    String,
    Other,
}

impl ConstantExpression {
    /// `evaluator.go` `NewEvaluator`'s `IsSyntacticallyString` of this form,
    /// given its operands' flags (`left`, `right`): a string literal, a
    /// no-substitution template and a template expression are, a `+` is if
    /// either operand is, a unary operation is not. An entity's flag is its
    /// evaluation's (`evaluateEntity`), so it is `false` here. The one owner of
    /// the rule: the checker's evaluator and `syntactic_constant` ask it.
    pub(in crate::project::semantic) fn syntactically_string(
        &self,
        left: bool,
        right: bool,
    ) -> bool {
        match self {
            ConstantExpression::Literal(value) => matches!(value, ConstantValue::String(_)),
            ConstantExpression::Binary(operator, _, _) => {
                *operator == K::PlusToken && (left || right)
            }
            ConstantExpression::Template => true,
            ConstantExpression::Unary(..)
            | ConstantExpression::Entity { .. }
            | ConstantExpression::EnumElement { .. }
            | ConstantExpression::None => false,
        }
    }
    /// `NewEvaluator`'s unary operators: `+`, `-` and `~` of a number give a
    /// number; any other operand or operator gives no value.
    pub(in crate::project::semantic) fn numeric_unary(operator: K) -> bool {
        matches!(operator, K::PlusToken | K::MinusToken | K::TildeToken)
    }
}

impl Source<'_, '_> {
    /// What syntax decides about `root`'s constant value without resolving
    /// entities: a numeric literal, and a numeric unary operation of a
    /// number, are numbers (`NewEvaluator`); an expression that
    /// `IsSyntacticallyString` is a string (`ConstantExpression::syntactically_string`);
    /// anything else, an entity included, is undecided.
    pub(in crate::project::semantic) fn syntactic_constant(
        &mut self,
        root: ExpressionRoot,
    ) -> Result<SyntacticConstant, DemandError> {
        let (_, form) = self.constant_expression(root)?;
        let (left, right) = match &form {
            ConstantExpression::Literal(ConstantValue::Number(_)) => {
                return Ok(SyntacticConstant::Number);
            }
            ConstantExpression::Unary(operator, operand) => {
                if ConstantExpression::numeric_unary(*operator)
                    && self.syntactic_constant(*operand)? == SyntacticConstant::Number
                {
                    return Ok(SyntacticConstant::Number);
                }
                (false, false)
            }
            ConstantExpression::Binary(_, left, right) => (
                self.syntactic_constant(*left)? == SyntacticConstant::String,
                self.syntactic_constant(*right)? == SyntacticConstant::String,
            ),
            _ => (false, false),
        };
        Ok(if form.syntactically_string(left, right) {
            SyntacticConstant::String
        } else {
            SyntacticConstant::Other
        })
    }
    /// `NewEvaluator` skips parentheses only. Assertions deliberately break
    /// constant evaluation even when their checked type is a literal.
    pub(in crate::project::semantic) fn constant_expression(
        &mut self,
        root: ExpressionRoot,
    ) -> Result<(ExpressionRoot, ConstantExpression), DemandError> {
        let captured = self.syntax(root.file)?;
        let ast = &captured.ast;
        let id = syntax::skip_parentheses(ast, captured.node_at(root.site)?);
        let node = ast.node(id);
        let at = |id| ExpressionRoot {
            file: root.file,
            site: Site::new(ast, id),
        };
        let child = |name| {
            syntax::id(node, name)
                .map(at)
                .ok_or_else(|| super::super::internal("constant expression lacks operand"))
        };
        let form = match node.syntax_kind {
            K::StringLiteral | K::NoSubstitutionTemplateLiteral => {
                let text =
                    captured.literal_value(ast.cooked_literal(node).ok_or_else(|| {
                        super::super::internal("constant literal lacks cooked text")
                    })?);
                ConstantExpression::Literal(ConstantValue::String(text))
            }
            K::NumericLiteral => {
                let Some(Value::Text(text)) = node.field("text") else {
                    return Err(super::super::internal("constant number lacks scanner text").into());
                };
                ConstantExpression::Literal(ConstantValue::Number(
                    crate::numbers::number_from_string(text),
                ))
            }
            K::PrefixUnaryExpression => {
                let operator = syntax::unary_operator(node)
                    .ok_or_else(|| super::super::internal("constant unary lacks operator"))?;
                ConstantExpression::Unary(operator, child("operand")?)
            }
            K::BinaryExpression => {
                let operator = syntax::id(node, "operatorToken")
                    .ok_or_else(|| super::super::internal("constant binary lacks operator"))?;
                ConstantExpression::Binary(
                    ast.node(operator).syntax_kind,
                    child("left")?,
                    child("right")?,
                )
            }
            K::TemplateExpression => ConstantExpression::Template,
            K::Identifier => ConstantExpression::Entity {
                name: ast.identifier_name(id).map(str::to_owned),
            },
            K::PropertyAccessExpression
                if syntax::is_entity_name_expression(
                    ast,
                    syntax::id(node, "expression")
                        .ok_or_else(|| super::super::internal("constant access lacks receiver"))?,
                ) =>
            {
                ConstantExpression::Entity { name: None }
            }
            K::ElementAccessExpression => {
                let receiver = syntax::id(node, "expression")
                    .ok_or_else(|| super::super::internal("constant access lacks receiver"))?;
                let argument = syntax::id(node, "argumentExpression")
                    .ok_or_else(|| super::super::internal("constant access lacks key"))?;
                if syntax::is_entity_name_expression(ast, receiver)
                    && matches!(
                        ast.node(argument).syntax_kind,
                        K::StringLiteral | K::NoSubstitutionTemplateLiteral
                    )
                {
                    ConstantExpression::EnumElement {
                        receiver: at(receiver),
                        name: at(argument),
                    }
                } else {
                    ConstantExpression::None
                }
            }
            _ => ConstantExpression::None,
        };
        Ok((at(id), form))
    }

    /// Syntax projection for `getCombinedNodeFlagsCached`; the evaluator
    /// supplies the actual ValueDeclaration and handles its absence.
    pub(in crate::project::semantic) fn constant_declaration_flags(
        &mut self,
        declaration: DeclarationIdentity,
    ) -> Result<u32, DemandError> {
        let captured = self.syntax(declaration.file)?;
        Ok(syntax::combined_node_flags(
            &captured.ast,
            &captured.parents,
            declaration.node,
        ))
    }
}
