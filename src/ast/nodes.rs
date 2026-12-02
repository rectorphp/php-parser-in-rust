// Generated from the Go AST definitions; do not edit by hand.

use crate::ast::Attributes;
use crate::position::Position;
use crate::token::{Bytes, Token};

/// Root node
#[derive(Debug, Default)]
pub struct Root<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub stmts: Option<Vec<Node<'a>>>,
    pub end_tkn: Option<Token<'a>>,
}

/// Nullable node
#[derive(Debug, Default)]
pub struct Nullable<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub question_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// Union node holds a union type such as `int|string`, its member types
/// separated by `|`.
#[derive(Debug, Default)]
pub struct Union<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub types: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
}

/// Intersection node holds an intersection type such as `Countable&Traversable`,
/// its member types separated by `&`. In a DNF type the intersection is wrapped
/// in parentheses, e.g. `(A&B)|C`; the parenthesis tokens are then set.
#[derive(Debug, Default)]
pub struct Intersection<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub types: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
}

/// Parameter node
#[derive(Debug, Default)]
pub struct Parameter<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<Node<'a>>>,
    pub modifiers: Option<Vec<Node<'a>>>,
    pub r#type: Option<Node<'a>>,
    pub ampersand_tkn: Option<Token<'a>>,
    pub variadic_tkn: Option<Token<'a>>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub default_value: Option<Node<'a>>,
    /// OpenCurlyBracketTkn, Hooks and CloseCurlyBracketTkn hold the property
    /// hooks of a constructor-promoted parameter; Hooks is nil when it has none.
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub hooks: Option<Vec<Node<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// PropertyHook node: a `get` or `set` hook of a property. The body is either
/// Stmt (a statement list), DoubleArrowTkn and Expr closed by SemiColonTkn, or
/// a lone SemiColonTkn for an abstract hook.
#[derive(Debug, Default)]
pub struct PropertyHook<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<Node<'a>>>,
    pub modifiers: Option<Vec<Node<'a>>>,
    pub ampersand_tkn: Option<Token<'a>>,
    pub name: Option<Node<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub params: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub double_arrow_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub stmt: Option<Node<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// Identifier node
#[derive(Debug, Default)]
pub struct Identifier<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub identifier_tkn: Option<Token<'a>>,
    pub value: Option<Bytes<'a>>,
}

/// Argument node
/// Argument is one call argument. A placeholder of partial function application
/// (`?`, `name: ?`, or a bare `...`) has no Expr: PlaceholderTkn or VariadicTkn is set.
#[derive(Debug, Default)]
pub struct Argument<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub name: Option<Node<'a>>,
    pub colon_tkn: Option<Token<'a>>,
    pub variadic_tkn: Option<Token<'a>>,
    pub placeholder_tkn: Option<Token<'a>>,
    pub ampersand_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// Attribute node
#[derive(Debug, Default)]
pub struct Attribute<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub name: Option<Node<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub args: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
}

/// AttributeGroup node
#[derive(Debug, Default)]
pub struct AttributeGroup<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub open_attribute_tkn: Option<Token<'a>>,
    pub attrs: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_attribute_tkn: Option<Token<'a>>,
}

/// StmtBreak node
#[derive(Debug, Default)]
pub struct StmtBreak<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub break_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtCase node
#[derive(Debug, Default)]
pub struct StmtCase<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub case_tkn: Option<Token<'a>>,
    pub cond: Option<Node<'a>>,
    pub case_separator_tkn: Option<Token<'a>>,
    pub stmts: Option<Vec<Node<'a>>>,
}

/// StmtCatch node
#[derive(Debug, Default)]
pub struct StmtCatch<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub catch_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub types: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub var: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub stmts: Option<Vec<Node<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// StmtClass node
#[derive(Debug, Default)]
pub struct StmtClass<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<Node<'a>>>,
    pub modifiers: Option<Vec<Node<'a>>>,
    pub class_tkn: Option<Token<'a>>,
    pub name: Option<Node<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub args: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub extends_tkn: Option<Token<'a>>,
    pub extends: Option<Node<'a>>,
    pub implements_tkn: Option<Token<'a>>,
    pub implements: Option<Vec<Node<'a>>>,
    pub implements_separator_tkns: Option<Vec<Token<'a>>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub stmts: Option<Vec<Node<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// StmtClassConstList node
#[derive(Debug, Default)]
pub struct StmtClassConstList<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<Node<'a>>>,
    pub modifiers: Option<Vec<Node<'a>>>,
    pub const_tkn: Option<Token<'a>>,
    pub r#type: Option<Node<'a>>,
    pub consts: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtClassMethod node
#[derive(Debug, Default)]
pub struct StmtClassMethod<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<Node<'a>>>,
    pub modifiers: Option<Vec<Node<'a>>>,
    pub function_tkn: Option<Token<'a>>,
    pub ampersand_tkn: Option<Token<'a>>,
    pub name: Option<Node<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub params: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub colon_tkn: Option<Token<'a>>,
    pub return_type: Option<Node<'a>>,
    pub stmt: Option<Node<'a>>,
}

/// StmtConstList node
#[derive(Debug, Default)]
pub struct StmtConstList<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub const_tkn: Option<Token<'a>>,
    pub consts: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtConstant node
#[derive(Debug, Default)]
pub struct StmtConstant<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub name: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// StmtContinue node
#[derive(Debug, Default)]
pub struct StmtContinue<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub continue_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtDeclare node
#[derive(Debug, Default)]
pub struct StmtDeclare<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub declare_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub consts: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub colon_tkn: Option<Token<'a>>,
    pub stmt: Option<Node<'a>>,
    pub end_declare_tkn: Option<Token<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtDefault node
#[derive(Debug, Default)]
pub struct StmtDefault<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub default_tkn: Option<Token<'a>>,
    pub case_separator_tkn: Option<Token<'a>>,
    pub stmts: Option<Vec<Node<'a>>>,
}

/// StmtDo node
#[derive(Debug, Default)]
pub struct StmtDo<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub do_tkn: Option<Token<'a>>,
    pub stmt: Option<Node<'a>>,
    pub while_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub cond: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtEcho node
#[derive(Debug, Default)]
pub struct StmtEcho<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub echo_tkn: Option<Token<'a>>,
    pub exprs: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtElse node
#[derive(Debug, Default)]
pub struct StmtElse<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub else_tkn: Option<Token<'a>>,
    pub colon_tkn: Option<Token<'a>>,
    pub stmt: Option<Node<'a>>,
}

/// StmtElseIf node
#[derive(Debug, Default)]
pub struct StmtElseIf<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub else_if_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub cond: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub colon_tkn: Option<Token<'a>>,
    pub stmt: Option<Node<'a>>,
}

/// StmtExpression node
#[derive(Debug, Default)]
pub struct StmtExpression<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub expr: Option<Node<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtFinally node
#[derive(Debug, Default)]
pub struct StmtFinally<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub finally_tkn: Option<Token<'a>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub stmts: Option<Vec<Node<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// StmtFor node
#[derive(Debug, Default)]
pub struct StmtFor<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub for_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub init: Option<Vec<Node<'a>>>,
    pub init_separator_tkns: Option<Vec<Token<'a>>>,
    pub init_semi_colon_tkn: Option<Token<'a>>,
    pub cond: Option<Vec<Node<'a>>>,
    pub cond_separator_tkns: Option<Vec<Token<'a>>>,
    pub cond_semi_colon_tkn: Option<Token<'a>>,
    pub r#loop: Option<Vec<Node<'a>>>,
    pub loop_separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub colon_tkn: Option<Token<'a>>,
    pub stmt: Option<Node<'a>>,
    pub end_for_tkn: Option<Token<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtForeach node
#[derive(Debug, Default)]
pub struct StmtForeach<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub foreach_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub as_tkn: Option<Token<'a>>,
    pub key: Option<Node<'a>>,
    pub double_arrow_tkn: Option<Token<'a>>,
    pub ampersand_tkn: Option<Token<'a>>,
    pub var: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub colon_tkn: Option<Token<'a>>,
    pub stmt: Option<Node<'a>>,
    pub end_foreach_tkn: Option<Token<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtFunction node
#[derive(Debug, Default)]
pub struct StmtFunction<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<Node<'a>>>,
    pub function_tkn: Option<Token<'a>>,
    pub ampersand_tkn: Option<Token<'a>>,
    pub name: Option<Node<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub params: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub colon_tkn: Option<Token<'a>>,
    pub return_type: Option<Node<'a>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub stmts: Option<Vec<Node<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// StmtGlobal node
#[derive(Debug, Default)]
pub struct StmtGlobal<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub global_tkn: Option<Token<'a>>,
    pub vars: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtGoto node
#[derive(Debug, Default)]
pub struct StmtGoto<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub goto_tkn: Option<Token<'a>>,
    pub label: Option<Node<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtHaltCompiler node
#[derive(Debug, Default)]
pub struct StmtHaltCompiler<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub halt_compiler_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtIf node
#[derive(Debug, Default)]
pub struct StmtIf<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub if_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub cond: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub colon_tkn: Option<Token<'a>>,
    pub stmt: Option<Node<'a>>,
    pub else_if: Option<Vec<Node<'a>>>,
    pub r#else: Option<Node<'a>>,
    pub end_if_tkn: Option<Token<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtInlineHtml node
#[derive(Debug, Default)]
pub struct StmtInlineHtml<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub inline_html_tkn: Option<Token<'a>>,
    pub value: Option<Bytes<'a>>,
}

/// StmtEnum node holds an enum declaration, optionally backed by a scalar type.
#[derive(Debug, Default)]
pub struct StmtEnum<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<Node<'a>>>,
    pub enum_tkn: Option<Token<'a>>,
    pub name: Option<Node<'a>>,
    pub colon_tkn: Option<Token<'a>>,
    pub r#type: Option<Node<'a>>,
    pub implements_tkn: Option<Token<'a>>,
    pub implements: Option<Vec<Node<'a>>>,
    pub implements_separator_tkns: Option<Vec<Token<'a>>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub stmts: Option<Vec<Node<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// StmtEnumCase node holds one `case` of an enum, with a value when the enum is
/// backed.
#[derive(Debug, Default)]
pub struct StmtEnumCase<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<Node<'a>>>,
    pub case_tkn: Option<Token<'a>>,
    pub name: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtInterface node
#[derive(Debug, Default)]
pub struct StmtInterface<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<Node<'a>>>,
    pub interface_tkn: Option<Token<'a>>,
    pub name: Option<Node<'a>>,
    pub extends_tkn: Option<Token<'a>>,
    pub extends: Option<Vec<Node<'a>>>,
    pub extends_separator_tkns: Option<Vec<Token<'a>>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub stmts: Option<Vec<Node<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// StmtLabel node
#[derive(Debug, Default)]
pub struct StmtLabel<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub name: Option<Node<'a>>,
    pub colon_tkn: Option<Token<'a>>,
}

/// StmtNamespace node
#[derive(Debug, Default)]
pub struct StmtNamespace<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub ns_tkn: Option<Token<'a>>,
    pub name: Option<Node<'a>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub stmts: Option<Vec<Node<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtNop node
#[derive(Debug, Default)]
pub struct StmtNop<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtProperty node
#[derive(Debug, Default)]
pub struct StmtProperty<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// StmtPropertyList node
#[derive(Debug, Default)]
pub struct StmtPropertyList<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<Node<'a>>>,
    pub modifiers: Option<Vec<Node<'a>>>,
    pub r#type: Option<Node<'a>>,
    pub props: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub semi_colon_tkn: Option<Token<'a>>,
    /// OpenCurlyBracketTkn, Hooks and CloseCurlyBracketTkn hold the property
    /// hooks; Hooks is nil for a plain property list, which ends in SemiColonTkn.
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub hooks: Option<Vec<Node<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// StmtReturn node
#[derive(Debug, Default)]
pub struct StmtReturn<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub return_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtStatic node
#[derive(Debug, Default)]
pub struct StmtStatic<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub static_tkn: Option<Token<'a>>,
    pub vars: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtStaticVar node
#[derive(Debug, Default)]
pub struct StmtStaticVar<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// StmtStmtList node
#[derive(Debug, Default)]
pub struct StmtStmtList<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub stmts: Option<Vec<Node<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// StmtSwitch node
#[derive(Debug, Default)]
pub struct StmtSwitch<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub switch_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub cond: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub colon_tkn: Option<Token<'a>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub case_separator_tkn: Option<Token<'a>>,
    pub cases: Option<Vec<Node<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
    pub end_switch_tkn: Option<Token<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtThrow node
#[derive(Debug, Default)]
pub struct StmtThrow<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub throw_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtTrait node
#[derive(Debug, Default)]
pub struct StmtTrait<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<Node<'a>>>,
    pub trait_tkn: Option<Token<'a>>,
    pub name: Option<Node<'a>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub stmts: Option<Vec<Node<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// StmtTraitUse node
#[derive(Debug, Default)]
pub struct StmtTraitUse<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub use_tkn: Option<Token<'a>>,
    pub traits: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub adaptations: Option<Vec<Node<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtTraitUseAlias node
#[derive(Debug, Default)]
pub struct StmtTraitUseAlias<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub r#trait: Option<Node<'a>>,
    pub double_colon_tkn: Option<Token<'a>>,
    pub method: Option<Node<'a>>,
    pub as_tkn: Option<Token<'a>>,
    pub modifier: Option<Node<'a>>,
    pub alias: Option<Node<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtTraitUsePrecedence node
#[derive(Debug, Default)]
pub struct StmtTraitUsePrecedence<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub r#trait: Option<Node<'a>>,
    pub double_colon_tkn: Option<Token<'a>>,
    pub method: Option<Node<'a>>,
    pub insteadof_tkn: Option<Token<'a>>,
    pub insteadof: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtTry node
#[derive(Debug, Default)]
pub struct StmtTry<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub try_tkn: Option<Token<'a>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub stmts: Option<Vec<Node<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
    pub catches: Option<Vec<Node<'a>>>,
    pub finally: Option<Node<'a>>,
}

/// StmtUnset node
#[derive(Debug, Default)]
pub struct StmtUnset<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub unset_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub vars: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtUseList node
#[derive(Debug, Default)]
pub struct StmtUseList<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub use_tkn: Option<Token<'a>>,
    pub r#type: Option<Node<'a>>,
    pub uses: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtGroupUseList node
#[derive(Debug, Default)]
pub struct StmtGroupUseList<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub use_tkn: Option<Token<'a>>,
    pub r#type: Option<Node<'a>>,
    pub leading_ns_separator_tkn: Option<Token<'a>>,
    pub prefix: Option<Node<'a>>,
    pub ns_separator_tkn: Option<Token<'a>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub uses: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// StmtUse node
#[derive(Debug, Default)]
pub struct StmtUse<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub r#type: Option<Node<'a>>,
    pub ns_separator_tkn: Option<Token<'a>>,
    pub r#use: Option<Node<'a>>,
    pub as_tkn: Option<Token<'a>>,
    pub alias: Option<Node<'a>>,
}

/// StmtWhile node
#[derive(Debug, Default)]
pub struct StmtWhile<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub while_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub cond: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub colon_tkn: Option<Token<'a>>,
    pub stmt: Option<Node<'a>>,
    pub end_while_tkn: Option<Token<'a>>,
    pub semi_colon_tkn: Option<Token<'a>>,
}

/// ExprArray node
#[derive(Debug, Default)]
pub struct ExprArray<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub array_tkn: Option<Token<'a>>,
    pub open_bracket_tkn: Option<Token<'a>>,
    pub items: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_bracket_tkn: Option<Token<'a>>,
}

/// ExprArrayDimFetch node
#[derive(Debug, Default)]
pub struct ExprArrayDimFetch<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub open_bracket_tkn: Option<Token<'a>>,
    pub dim: Option<Node<'a>>,
    pub close_bracket_tkn: Option<Token<'a>>,
}

/// ExprArrayItem node
#[derive(Debug, Default)]
pub struct ExprArrayItem<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub ellipsis_tkn: Option<Token<'a>>,
    pub key: Option<Node<'a>>,
    pub double_arrow_tkn: Option<Token<'a>>,
    pub ampersand_tkn: Option<Token<'a>>,
    pub val: Option<Node<'a>>,
}

/// ExprArrowFunction node
#[derive(Debug, Default)]
pub struct ExprArrowFunction<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<Node<'a>>>,
    pub static_tkn: Option<Token<'a>>,
    pub fn_tkn: Option<Token<'a>>,
    pub ampersand_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub params: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub colon_tkn: Option<Token<'a>>,
    pub return_type: Option<Node<'a>>,
    pub double_arrow_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

#[derive(Debug, Default)]
pub struct ExprBrackets<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
}

/// ExprBitwiseNot node
#[derive(Debug, Default)]
pub struct ExprBitwiseNot<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub tilda_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprBooleanNot node
#[derive(Debug, Default)]
pub struct ExprBooleanNot<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub exclamation_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprClassConstFetch node
#[derive(Debug, Default)]
pub struct ExprClassConstFetch<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub class: Option<Node<'a>>,
    pub double_colon_tkn: Option<Token<'a>>,
    /// OpenCurlyBracketTkn and CloseCurlyBracketTkn wrap a computed constant name,
    /// `Foo::{$name}` (PHP 8.3); both are nil when Const is a plain identifier.
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub r#const: Option<Node<'a>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// ExprClone node
#[derive(Debug, Default)]
pub struct ExprClone<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub clone_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprThrow node is a `throw` used in expression position, such as
/// `$value ?? throw new InvalidArgumentException()`.
#[derive(Debug, Default)]
pub struct ExprThrow<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub throw_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprClosure node
#[derive(Debug, Default)]
pub struct ExprClosure<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<Node<'a>>>,
    pub static_tkn: Option<Token<'a>>,
    pub function_tkn: Option<Token<'a>>,
    pub ampersand_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub params: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub use_tkn: Option<Token<'a>>,
    pub use_open_parenthesis_tkn: Option<Token<'a>>,
    pub uses: Option<Vec<Node<'a>>>,
    pub use_separator_tkns: Option<Vec<Token<'a>>>,
    pub use_close_parenthesis_tkn: Option<Token<'a>>,
    pub colon_tkn: Option<Token<'a>>,
    pub return_type: Option<Node<'a>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub stmts: Option<Vec<Node<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// ExprClosureUse node
#[derive(Debug, Default)]
pub struct ExprClosureUse<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub ampersand_tkn: Option<Token<'a>>,
    pub var: Option<Node<'a>>,
}

/// ExprConstFetch node
#[derive(Debug, Default)]
pub struct ExprConstFetch<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub r#const: Option<Node<'a>>,
}

/// ExprEmpty node
#[derive(Debug, Default)]
pub struct ExprEmpty<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub empty_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
}

/// ExprErrorSuppress node
#[derive(Debug, Default)]
pub struct ExprErrorSuppress<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub at_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprEval node
#[derive(Debug, Default)]
pub struct ExprEval<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub eval_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
}

/// ExprExit node
#[derive(Debug, Default)]
pub struct ExprExit<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub exit_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
}

/// ExprFunctionCall node
#[derive(Debug, Default)]
pub struct ExprFunctionCall<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub function: Option<Node<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub args: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
}

/// ExprInclude node
#[derive(Debug, Default)]
pub struct ExprInclude<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub include_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprIncludeOnce node
#[derive(Debug, Default)]
pub struct ExprIncludeOnce<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub include_once_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprInstanceOf node
#[derive(Debug, Default)]
pub struct ExprInstanceOf<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub expr: Option<Node<'a>>,
    pub instance_of_tkn: Option<Token<'a>>,
    pub class: Option<Node<'a>>,
}

/// ExprIsset node
#[derive(Debug, Default)]
pub struct ExprIsset<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub isset_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub vars: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
}

/// ExprList node
#[derive(Debug, Default)]
pub struct ExprList<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub list_tkn: Option<Token<'a>>,
    pub open_bracket_tkn: Option<Token<'a>>,
    pub items: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_bracket_tkn: Option<Token<'a>>,
}

/// ExprMethodCall node
#[derive(Debug, Default)]
pub struct ExprMethodCall<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub object_operator_tkn: Option<Token<'a>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub method: Option<Node<'a>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub args: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
}

/// ExprNullsafeMethodCall node is a `$object?->method()` call, which short-circuits
/// to null when the object is null.
#[derive(Debug, Default)]
pub struct ExprNullsafeMethodCall<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub object_operator_tkn: Option<Token<'a>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub method: Option<Node<'a>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub args: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
}

/// ExprNullsafePropertyFetch node is a `$object?->property` access, which
/// short-circuits to null when the object is null.
#[derive(Debug, Default)]
pub struct ExprNullsafePropertyFetch<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub object_operator_tkn: Option<Token<'a>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub prop: Option<Node<'a>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// ExprNew node
#[derive(Debug, Default)]
pub struct ExprNew<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub new_tkn: Option<Token<'a>>,
    pub class: Option<Node<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub args: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
}

/// ExprPostDec node
#[derive(Debug, Default)]
pub struct ExprPostDec<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub dec_tkn: Option<Token<'a>>,
}

/// ExprPostInc node
#[derive(Debug, Default)]
pub struct ExprPostInc<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub inc_tkn: Option<Token<'a>>,
}

/// ExprPreDec node
#[derive(Debug, Default)]
pub struct ExprPreDec<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub dec_tkn: Option<Token<'a>>,
    pub var: Option<Node<'a>>,
}

/// ExprPreInc node
#[derive(Debug, Default)]
pub struct ExprPreInc<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub inc_tkn: Option<Token<'a>>,
    pub var: Option<Node<'a>>,
}

/// ExprPrint node
#[derive(Debug, Default)]
pub struct ExprPrint<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub print_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprPropertyFetch node
#[derive(Debug, Default)]
pub struct ExprPropertyFetch<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub object_operator_tkn: Option<Token<'a>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub prop: Option<Node<'a>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// ExprRequire node
#[derive(Debug, Default)]
pub struct ExprRequire<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub require_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprRequireOnce node
#[derive(Debug, Default)]
pub struct ExprRequireOnce<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub require_once_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprShellExec node
#[derive(Debug, Default)]
pub struct ExprShellExec<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub open_backtick_tkn: Option<Token<'a>>,
    pub parts: Option<Vec<Node<'a>>>,
    pub close_backtick_tkn: Option<Token<'a>>,
}

/// ExprStaticCall node
#[derive(Debug, Default)]
pub struct ExprStaticCall<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub class: Option<Node<'a>>,
    pub double_colon_tkn: Option<Token<'a>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub call: Option<Node<'a>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub args: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
}

/// ExprStaticPropertyFetch node
#[derive(Debug, Default)]
pub struct ExprStaticPropertyFetch<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub class: Option<Node<'a>>,
    pub double_colon_tkn: Option<Token<'a>>,
    pub prop: Option<Node<'a>>,
}

/// ExprTernary node
#[derive(Debug, Default)]
pub struct ExprTernary<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub cond: Option<Node<'a>>,
    pub question_tkn: Option<Token<'a>>,
    pub if_true: Option<Node<'a>>,
    pub colon_tkn: Option<Token<'a>>,
    pub if_false: Option<Node<'a>>,
}

/// ExprMatch node
#[derive(Debug, Default)]
pub struct ExprMatch<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub match_tkn: Option<Token<'a>>,
    pub open_parenthesis_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<Token<'a>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub arms: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// MatchArm node
#[derive(Debug, Default)]
pub struct MatchArm<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub default_tkn: Option<Token<'a>>,
    pub exprs: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
    pub double_arrow_tkn: Option<Token<'a>>,
    pub return_expr: Option<Node<'a>>,
}

/// ExprUnaryMinus node
#[derive(Debug, Default)]
pub struct ExprUnaryMinus<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub minus_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprUnaryPlus node
#[derive(Debug, Default)]
pub struct ExprUnaryPlus<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub plus_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprVariable node
#[derive(Debug, Default)]
pub struct ExprVariable<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub dollar_tkn: Option<Token<'a>>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub name: Option<Node<'a>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// ExprYield node
#[derive(Debug, Default)]
pub struct ExprYield<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub yield_tkn: Option<Token<'a>>,
    pub key: Option<Node<'a>>,
    pub double_arrow_tkn: Option<Token<'a>>,
    pub val: Option<Node<'a>>,
}

/// ExprYieldFrom node
#[derive(Debug, Default)]
pub struct ExprYieldFrom<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub yield_from_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssign node
#[derive(Debug, Default)]
pub struct ExprAssign<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignReference node
#[derive(Debug, Default)]
pub struct ExprAssignReference<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub ampersand_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignBitwiseAnd node
#[derive(Debug, Default)]
pub struct ExprAssignBitwiseAnd<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignBitwiseOr node
#[derive(Debug, Default)]
pub struct ExprAssignBitwiseOr<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignBitwiseXor node
#[derive(Debug, Default)]
pub struct ExprAssignBitwiseXor<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignCoalesce node
#[derive(Debug, Default)]
pub struct ExprAssignCoalesce<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignConcat node
#[derive(Debug, Default)]
pub struct ExprAssignConcat<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignDiv node
#[derive(Debug, Default)]
pub struct ExprAssignDiv<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignMinus node
#[derive(Debug, Default)]
pub struct ExprAssignMinus<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignMod node
#[derive(Debug, Default)]
pub struct ExprAssignMod<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignMul node
#[derive(Debug, Default)]
pub struct ExprAssignMul<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignPlus node
#[derive(Debug, Default)]
pub struct ExprAssignPlus<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignPow node
#[derive(Debug, Default)]
pub struct ExprAssignPow<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignShiftLeft node
#[derive(Debug, Default)]
pub struct ExprAssignShiftLeft<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignShiftRight node
#[derive(Debug, Default)]
pub struct ExprAssignShiftRight<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprBinaryBitwiseAnd node
#[derive(Debug, Default)]
pub struct ExprBinaryBitwiseAnd<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryBitwiseOr node
#[derive(Debug, Default)]
pub struct ExprBinaryBitwiseOr<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryBitwiseXor node
#[derive(Debug, Default)]
pub struct ExprBinaryBitwiseXor<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryBooleanAnd node
#[derive(Debug, Default)]
pub struct ExprBinaryBooleanAnd<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryBooleanOr node
#[derive(Debug, Default)]
pub struct ExprBinaryBooleanOr<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryCoalesce node
#[derive(Debug, Default)]
pub struct ExprBinaryCoalesce<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryPipe node, the PHP 8.5 pipe operator `$value |> callable`
#[derive(Debug, Default)]
pub struct ExprBinaryPipe<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryConcat node
#[derive(Debug, Default)]
pub struct ExprBinaryConcat<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryDiv node
#[derive(Debug, Default)]
pub struct ExprBinaryDiv<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryEqual node
#[derive(Debug, Default)]
pub struct ExprBinaryEqual<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryGreater node
#[derive(Debug, Default)]
pub struct ExprBinaryGreater<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryGreaterOrEqual node
#[derive(Debug, Default)]
pub struct ExprBinaryGreaterOrEqual<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryIdentical node
#[derive(Debug, Default)]
pub struct ExprBinaryIdentical<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryLogicalAnd node
#[derive(Debug, Default)]
pub struct ExprBinaryLogicalAnd<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryLogicalOr node
#[derive(Debug, Default)]
pub struct ExprBinaryLogicalOr<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryLogicalXor node
#[derive(Debug, Default)]
pub struct ExprBinaryLogicalXor<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryMinus node
#[derive(Debug, Default)]
pub struct ExprBinaryMinus<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryMod node
#[derive(Debug, Default)]
pub struct ExprBinaryMod<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryMul node
#[derive(Debug, Default)]
pub struct ExprBinaryMul<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryNotEqual node
#[derive(Debug, Default)]
pub struct ExprBinaryNotEqual<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryNotIdentical node
#[derive(Debug, Default)]
pub struct ExprBinaryNotIdentical<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryPlus node
#[derive(Debug, Default)]
pub struct ExprBinaryPlus<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryPow node
#[derive(Debug, Default)]
pub struct ExprBinaryPow<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryShiftLeft node
#[derive(Debug, Default)]
pub struct ExprBinaryShiftLeft<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryShiftRight node
#[derive(Debug, Default)]
pub struct ExprBinaryShiftRight<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinarySmaller node
#[derive(Debug, Default)]
pub struct ExprBinarySmaller<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinarySmallerOrEqual node
#[derive(Debug, Default)]
pub struct ExprBinarySmallerOrEqual<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinarySpaceship node
#[derive(Debug, Default)]
pub struct ExprBinarySpaceship<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprCastArray node
#[derive(Debug, Default)]
pub struct ExprCastArray<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub cast_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprCastBool node
#[derive(Debug, Default)]
pub struct ExprCastBool<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub cast_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprCastDouble node
#[derive(Debug, Default)]
pub struct ExprCastDouble<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub cast_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprCastInt node
#[derive(Debug, Default)]
pub struct ExprCastInt<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub cast_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprCastObject node
#[derive(Debug, Default)]
pub struct ExprCastObject<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub cast_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprCastString node
#[derive(Debug, Default)]
pub struct ExprCastString<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub cast_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprCastUnset node
#[derive(Debug, Default)]
pub struct ExprCastUnset<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub cast_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprCastVoid node, the PHP 8.5 `(void)` cast; it only appears as a statement
/// or a for expression.
#[derive(Debug, Default)]
pub struct ExprCastVoid<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub cast_tkn: Option<Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ScalarDnumber node
#[derive(Debug, Default)]
pub struct ScalarDnumber<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub number_tkn: Option<Token<'a>>,
    pub value: Option<Bytes<'a>>,
}

/// ScalarEncapsed node
#[derive(Debug, Default)]
pub struct ScalarEncapsed<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub open_quote_tkn: Option<Token<'a>>,
    pub parts: Option<Vec<Node<'a>>>,
    pub close_quote_tkn: Option<Token<'a>>,
}

/// ScalarEncapsedStringPart node
#[derive(Debug, Default)]
pub struct ScalarEncapsedStringPart<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub encapsed_str_tkn: Option<Token<'a>>,
    pub value: Option<Bytes<'a>>,
}

/// ScalarEncapsedStringVar node
#[derive(Debug, Default)]
pub struct ScalarEncapsedStringVar<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub dollar_open_curly_bracket_tkn: Option<Token<'a>>,
    pub name: Option<Node<'a>>,
    pub open_square_bracket_tkn: Option<Token<'a>>,
    pub dim: Option<Node<'a>>,
    pub close_square_bracket_tkn: Option<Token<'a>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// ScalarEncapsedStringVar node
#[derive(Debug, Default)]
pub struct ScalarEncapsedStringBrackets<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub open_curly_bracket_tkn: Option<Token<'a>>,
    pub var: Option<Node<'a>>,
    pub close_curly_bracket_tkn: Option<Token<'a>>,
}

/// ScalarHeredoc node
#[derive(Debug, Default)]
pub struct ScalarHeredoc<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub open_heredoc_tkn: Option<Token<'a>>,
    pub parts: Option<Vec<Node<'a>>>,
    pub close_heredoc_tkn: Option<Token<'a>>,
}

/// ScalarLnumber node
#[derive(Debug, Default)]
pub struct ScalarLnumber<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub number_tkn: Option<Token<'a>>,
    pub value: Option<Bytes<'a>>,
}

/// ScalarMagicConstant node
#[derive(Debug, Default)]
pub struct ScalarMagicConstant<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub magic_const_tkn: Option<Token<'a>>,
    pub value: Option<Bytes<'a>>,
}

/// ScalarString node
#[derive(Debug, Default)]
pub struct ScalarString<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub minus_tkn: Option<Token<'a>>,
    pub string_tkn: Option<Token<'a>>,
    pub value: Option<Bytes<'a>>,
}

#[derive(Debug, Default)]
pub struct Name<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub parts: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
}

#[derive(Debug, Default)]
pub struct NameFullyQualified<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub ns_separator_tkn: Option<Token<'a>>,
    pub parts: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
}

#[derive(Debug, Default)]
pub struct NameRelative<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub ns_tkn: Option<Token<'a>>,
    pub ns_separator_tkn: Option<Token<'a>>,
    pub parts: Option<Vec<Node<'a>>>,
    pub separator_tkns: Option<Vec<Token<'a>>>,
}

#[derive(Debug, Default)]
pub struct NamePart<'a> {
    pub attributes: Attributes,
    pub position: Option<Position>,
    pub string_tkn: Option<Token<'a>>,
    pub value: Option<Bytes<'a>>,
}

/// Any AST node. Every variant is boxed so the enum stays two words wide.
#[derive(Debug)]
pub enum Node<'a> {
    Root(Box<Root<'a>>),
    Nullable(Box<Nullable<'a>>),
    Union(Box<Union<'a>>),
    Intersection(Box<Intersection<'a>>),
    Parameter(Box<Parameter<'a>>),
    PropertyHook(Box<PropertyHook<'a>>),
    Identifier(Box<Identifier<'a>>),
    Argument(Box<Argument<'a>>),
    Attribute(Box<Attribute<'a>>),
    AttributeGroup(Box<AttributeGroup<'a>>),
    StmtBreak(Box<StmtBreak<'a>>),
    StmtCase(Box<StmtCase<'a>>),
    StmtCatch(Box<StmtCatch<'a>>),
    StmtClass(Box<StmtClass<'a>>),
    StmtClassConstList(Box<StmtClassConstList<'a>>),
    StmtClassMethod(Box<StmtClassMethod<'a>>),
    StmtConstList(Box<StmtConstList<'a>>),
    StmtConstant(Box<StmtConstant<'a>>),
    StmtContinue(Box<StmtContinue<'a>>),
    StmtDeclare(Box<StmtDeclare<'a>>),
    StmtDefault(Box<StmtDefault<'a>>),
    StmtDo(Box<StmtDo<'a>>),
    StmtEcho(Box<StmtEcho<'a>>),
    StmtElse(Box<StmtElse<'a>>),
    StmtElseIf(Box<StmtElseIf<'a>>),
    StmtExpression(Box<StmtExpression<'a>>),
    StmtFinally(Box<StmtFinally<'a>>),
    StmtFor(Box<StmtFor<'a>>),
    StmtForeach(Box<StmtForeach<'a>>),
    StmtFunction(Box<StmtFunction<'a>>),
    StmtGlobal(Box<StmtGlobal<'a>>),
    StmtGoto(Box<StmtGoto<'a>>),
    StmtHaltCompiler(Box<StmtHaltCompiler<'a>>),
    StmtIf(Box<StmtIf<'a>>),
    StmtInlineHtml(Box<StmtInlineHtml<'a>>),
    StmtEnum(Box<StmtEnum<'a>>),
    StmtEnumCase(Box<StmtEnumCase<'a>>),
    StmtInterface(Box<StmtInterface<'a>>),
    StmtLabel(Box<StmtLabel<'a>>),
    StmtNamespace(Box<StmtNamespace<'a>>),
    StmtNop(Box<StmtNop<'a>>),
    StmtProperty(Box<StmtProperty<'a>>),
    StmtPropertyList(Box<StmtPropertyList<'a>>),
    StmtReturn(Box<StmtReturn<'a>>),
    StmtStatic(Box<StmtStatic<'a>>),
    StmtStaticVar(Box<StmtStaticVar<'a>>),
    StmtStmtList(Box<StmtStmtList<'a>>),
    StmtSwitch(Box<StmtSwitch<'a>>),
    StmtThrow(Box<StmtThrow<'a>>),
    StmtTrait(Box<StmtTrait<'a>>),
    StmtTraitUse(Box<StmtTraitUse<'a>>),
    StmtTraitUseAlias(Box<StmtTraitUseAlias<'a>>),
    StmtTraitUsePrecedence(Box<StmtTraitUsePrecedence<'a>>),
    StmtTry(Box<StmtTry<'a>>),
    StmtUnset(Box<StmtUnset<'a>>),
    StmtUseList(Box<StmtUseList<'a>>),
    StmtGroupUseList(Box<StmtGroupUseList<'a>>),
    StmtUse(Box<StmtUse<'a>>),
    StmtWhile(Box<StmtWhile<'a>>),
    ExprArray(Box<ExprArray<'a>>),
    ExprArrayDimFetch(Box<ExprArrayDimFetch<'a>>),
    ExprArrayItem(Box<ExprArrayItem<'a>>),
    ExprArrowFunction(Box<ExprArrowFunction<'a>>),
    ExprBrackets(Box<ExprBrackets<'a>>),
    ExprBitwiseNot(Box<ExprBitwiseNot<'a>>),
    ExprBooleanNot(Box<ExprBooleanNot<'a>>),
    ExprClassConstFetch(Box<ExprClassConstFetch<'a>>),
    ExprClone(Box<ExprClone<'a>>),
    ExprThrow(Box<ExprThrow<'a>>),
    ExprClosure(Box<ExprClosure<'a>>),
    ExprClosureUse(Box<ExprClosureUse<'a>>),
    ExprConstFetch(Box<ExprConstFetch<'a>>),
    ExprEmpty(Box<ExprEmpty<'a>>),
    ExprErrorSuppress(Box<ExprErrorSuppress<'a>>),
    ExprEval(Box<ExprEval<'a>>),
    ExprExit(Box<ExprExit<'a>>),
    ExprFunctionCall(Box<ExprFunctionCall<'a>>),
    ExprInclude(Box<ExprInclude<'a>>),
    ExprIncludeOnce(Box<ExprIncludeOnce<'a>>),
    ExprInstanceOf(Box<ExprInstanceOf<'a>>),
    ExprIsset(Box<ExprIsset<'a>>),
    ExprList(Box<ExprList<'a>>),
    ExprMethodCall(Box<ExprMethodCall<'a>>),
    ExprNullsafeMethodCall(Box<ExprNullsafeMethodCall<'a>>),
    ExprNullsafePropertyFetch(Box<ExprNullsafePropertyFetch<'a>>),
    ExprNew(Box<ExprNew<'a>>),
    ExprPostDec(Box<ExprPostDec<'a>>),
    ExprPostInc(Box<ExprPostInc<'a>>),
    ExprPreDec(Box<ExprPreDec<'a>>),
    ExprPreInc(Box<ExprPreInc<'a>>),
    ExprPrint(Box<ExprPrint<'a>>),
    ExprPropertyFetch(Box<ExprPropertyFetch<'a>>),
    ExprRequire(Box<ExprRequire<'a>>),
    ExprRequireOnce(Box<ExprRequireOnce<'a>>),
    ExprShellExec(Box<ExprShellExec<'a>>),
    ExprStaticCall(Box<ExprStaticCall<'a>>),
    ExprStaticPropertyFetch(Box<ExprStaticPropertyFetch<'a>>),
    ExprTernary(Box<ExprTernary<'a>>),
    ExprMatch(Box<ExprMatch<'a>>),
    MatchArm(Box<MatchArm<'a>>),
    ExprUnaryMinus(Box<ExprUnaryMinus<'a>>),
    ExprUnaryPlus(Box<ExprUnaryPlus<'a>>),
    ExprVariable(Box<ExprVariable<'a>>),
    ExprYield(Box<ExprYield<'a>>),
    ExprYieldFrom(Box<ExprYieldFrom<'a>>),
    ExprAssign(Box<ExprAssign<'a>>),
    ExprAssignReference(Box<ExprAssignReference<'a>>),
    ExprAssignBitwiseAnd(Box<ExprAssignBitwiseAnd<'a>>),
    ExprAssignBitwiseOr(Box<ExprAssignBitwiseOr<'a>>),
    ExprAssignBitwiseXor(Box<ExprAssignBitwiseXor<'a>>),
    ExprAssignCoalesce(Box<ExprAssignCoalesce<'a>>),
    ExprAssignConcat(Box<ExprAssignConcat<'a>>),
    ExprAssignDiv(Box<ExprAssignDiv<'a>>),
    ExprAssignMinus(Box<ExprAssignMinus<'a>>),
    ExprAssignMod(Box<ExprAssignMod<'a>>),
    ExprAssignMul(Box<ExprAssignMul<'a>>),
    ExprAssignPlus(Box<ExprAssignPlus<'a>>),
    ExprAssignPow(Box<ExprAssignPow<'a>>),
    ExprAssignShiftLeft(Box<ExprAssignShiftLeft<'a>>),
    ExprAssignShiftRight(Box<ExprAssignShiftRight<'a>>),
    ExprBinaryBitwiseAnd(Box<ExprBinaryBitwiseAnd<'a>>),
    ExprBinaryBitwiseOr(Box<ExprBinaryBitwiseOr<'a>>),
    ExprBinaryBitwiseXor(Box<ExprBinaryBitwiseXor<'a>>),
    ExprBinaryBooleanAnd(Box<ExprBinaryBooleanAnd<'a>>),
    ExprBinaryBooleanOr(Box<ExprBinaryBooleanOr<'a>>),
    ExprBinaryCoalesce(Box<ExprBinaryCoalesce<'a>>),
    ExprBinaryPipe(Box<ExprBinaryPipe<'a>>),
    ExprBinaryConcat(Box<ExprBinaryConcat<'a>>),
    ExprBinaryDiv(Box<ExprBinaryDiv<'a>>),
    ExprBinaryEqual(Box<ExprBinaryEqual<'a>>),
    ExprBinaryGreater(Box<ExprBinaryGreater<'a>>),
    ExprBinaryGreaterOrEqual(Box<ExprBinaryGreaterOrEqual<'a>>),
    ExprBinaryIdentical(Box<ExprBinaryIdentical<'a>>),
    ExprBinaryLogicalAnd(Box<ExprBinaryLogicalAnd<'a>>),
    ExprBinaryLogicalOr(Box<ExprBinaryLogicalOr<'a>>),
    ExprBinaryLogicalXor(Box<ExprBinaryLogicalXor<'a>>),
    ExprBinaryMinus(Box<ExprBinaryMinus<'a>>),
    ExprBinaryMod(Box<ExprBinaryMod<'a>>),
    ExprBinaryMul(Box<ExprBinaryMul<'a>>),
    ExprBinaryNotEqual(Box<ExprBinaryNotEqual<'a>>),
    ExprBinaryNotIdentical(Box<ExprBinaryNotIdentical<'a>>),
    ExprBinaryPlus(Box<ExprBinaryPlus<'a>>),
    ExprBinaryPow(Box<ExprBinaryPow<'a>>),
    ExprBinaryShiftLeft(Box<ExprBinaryShiftLeft<'a>>),
    ExprBinaryShiftRight(Box<ExprBinaryShiftRight<'a>>),
    ExprBinarySmaller(Box<ExprBinarySmaller<'a>>),
    ExprBinarySmallerOrEqual(Box<ExprBinarySmallerOrEqual<'a>>),
    ExprBinarySpaceship(Box<ExprBinarySpaceship<'a>>),
    ExprCastArray(Box<ExprCastArray<'a>>),
    ExprCastBool(Box<ExprCastBool<'a>>),
    ExprCastDouble(Box<ExprCastDouble<'a>>),
    ExprCastInt(Box<ExprCastInt<'a>>),
    ExprCastObject(Box<ExprCastObject<'a>>),
    ExprCastString(Box<ExprCastString<'a>>),
    ExprCastUnset(Box<ExprCastUnset<'a>>),
    ExprCastVoid(Box<ExprCastVoid<'a>>),
    ScalarDnumber(Box<ScalarDnumber<'a>>),
    ScalarEncapsed(Box<ScalarEncapsed<'a>>),
    ScalarEncapsedStringPart(Box<ScalarEncapsedStringPart<'a>>),
    ScalarEncapsedStringVar(Box<ScalarEncapsedStringVar<'a>>),
    ScalarEncapsedStringBrackets(Box<ScalarEncapsedStringBrackets<'a>>),
    ScalarHeredoc(Box<ScalarHeredoc<'a>>),
    ScalarLnumber(Box<ScalarLnumber<'a>>),
    ScalarMagicConstant(Box<ScalarMagicConstant<'a>>),
    ScalarString(Box<ScalarString<'a>>),
    Name(Box<Name<'a>>),
    NameFullyQualified(Box<NameFullyQualified<'a>>),
    NameRelative(Box<NameRelative<'a>>),
    NamePart(Box<NamePart<'a>>),
}

impl<'a> Node<'a> {
    /// Position of the node, if it has one.
    pub fn position(&self) -> Option<Position> {
        match self {
            Node::Root(n) => n.position,
            Node::Nullable(n) => n.position,
            Node::Union(n) => n.position,
            Node::Intersection(n) => n.position,
            Node::Parameter(n) => n.position,
            Node::PropertyHook(n) => n.position,
            Node::Identifier(n) => n.position,
            Node::Argument(n) => n.position,
            Node::Attribute(n) => n.position,
            Node::AttributeGroup(n) => n.position,
            Node::StmtBreak(n) => n.position,
            Node::StmtCase(n) => n.position,
            Node::StmtCatch(n) => n.position,
            Node::StmtClass(n) => n.position,
            Node::StmtClassConstList(n) => n.position,
            Node::StmtClassMethod(n) => n.position,
            Node::StmtConstList(n) => n.position,
            Node::StmtConstant(n) => n.position,
            Node::StmtContinue(n) => n.position,
            Node::StmtDeclare(n) => n.position,
            Node::StmtDefault(n) => n.position,
            Node::StmtDo(n) => n.position,
            Node::StmtEcho(n) => n.position,
            Node::StmtElse(n) => n.position,
            Node::StmtElseIf(n) => n.position,
            Node::StmtExpression(n) => n.position,
            Node::StmtFinally(n) => n.position,
            Node::StmtFor(n) => n.position,
            Node::StmtForeach(n) => n.position,
            Node::StmtFunction(n) => n.position,
            Node::StmtGlobal(n) => n.position,
            Node::StmtGoto(n) => n.position,
            Node::StmtHaltCompiler(n) => n.position,
            Node::StmtIf(n) => n.position,
            Node::StmtInlineHtml(n) => n.position,
            Node::StmtEnum(n) => n.position,
            Node::StmtEnumCase(n) => n.position,
            Node::StmtInterface(n) => n.position,
            Node::StmtLabel(n) => n.position,
            Node::StmtNamespace(n) => n.position,
            Node::StmtNop(n) => n.position,
            Node::StmtProperty(n) => n.position,
            Node::StmtPropertyList(n) => n.position,
            Node::StmtReturn(n) => n.position,
            Node::StmtStatic(n) => n.position,
            Node::StmtStaticVar(n) => n.position,
            Node::StmtStmtList(n) => n.position,
            Node::StmtSwitch(n) => n.position,
            Node::StmtThrow(n) => n.position,
            Node::StmtTrait(n) => n.position,
            Node::StmtTraitUse(n) => n.position,
            Node::StmtTraitUseAlias(n) => n.position,
            Node::StmtTraitUsePrecedence(n) => n.position,
            Node::StmtTry(n) => n.position,
            Node::StmtUnset(n) => n.position,
            Node::StmtUseList(n) => n.position,
            Node::StmtGroupUseList(n) => n.position,
            Node::StmtUse(n) => n.position,
            Node::StmtWhile(n) => n.position,
            Node::ExprArray(n) => n.position,
            Node::ExprArrayDimFetch(n) => n.position,
            Node::ExprArrayItem(n) => n.position,
            Node::ExprArrowFunction(n) => n.position,
            Node::ExprBrackets(n) => n.position,
            Node::ExprBitwiseNot(n) => n.position,
            Node::ExprBooleanNot(n) => n.position,
            Node::ExprClassConstFetch(n) => n.position,
            Node::ExprClone(n) => n.position,
            Node::ExprThrow(n) => n.position,
            Node::ExprClosure(n) => n.position,
            Node::ExprClosureUse(n) => n.position,
            Node::ExprConstFetch(n) => n.position,
            Node::ExprEmpty(n) => n.position,
            Node::ExprErrorSuppress(n) => n.position,
            Node::ExprEval(n) => n.position,
            Node::ExprExit(n) => n.position,
            Node::ExprFunctionCall(n) => n.position,
            Node::ExprInclude(n) => n.position,
            Node::ExprIncludeOnce(n) => n.position,
            Node::ExprInstanceOf(n) => n.position,
            Node::ExprIsset(n) => n.position,
            Node::ExprList(n) => n.position,
            Node::ExprMethodCall(n) => n.position,
            Node::ExprNullsafeMethodCall(n) => n.position,
            Node::ExprNullsafePropertyFetch(n) => n.position,
            Node::ExprNew(n) => n.position,
            Node::ExprPostDec(n) => n.position,
            Node::ExprPostInc(n) => n.position,
            Node::ExprPreDec(n) => n.position,
            Node::ExprPreInc(n) => n.position,
            Node::ExprPrint(n) => n.position,
            Node::ExprPropertyFetch(n) => n.position,
            Node::ExprRequire(n) => n.position,
            Node::ExprRequireOnce(n) => n.position,
            Node::ExprShellExec(n) => n.position,
            Node::ExprStaticCall(n) => n.position,
            Node::ExprStaticPropertyFetch(n) => n.position,
            Node::ExprTernary(n) => n.position,
            Node::ExprMatch(n) => n.position,
            Node::MatchArm(n) => n.position,
            Node::ExprUnaryMinus(n) => n.position,
            Node::ExprUnaryPlus(n) => n.position,
            Node::ExprVariable(n) => n.position,
            Node::ExprYield(n) => n.position,
            Node::ExprYieldFrom(n) => n.position,
            Node::ExprAssign(n) => n.position,
            Node::ExprAssignReference(n) => n.position,
            Node::ExprAssignBitwiseAnd(n) => n.position,
            Node::ExprAssignBitwiseOr(n) => n.position,
            Node::ExprAssignBitwiseXor(n) => n.position,
            Node::ExprAssignCoalesce(n) => n.position,
            Node::ExprAssignConcat(n) => n.position,
            Node::ExprAssignDiv(n) => n.position,
            Node::ExprAssignMinus(n) => n.position,
            Node::ExprAssignMod(n) => n.position,
            Node::ExprAssignMul(n) => n.position,
            Node::ExprAssignPlus(n) => n.position,
            Node::ExprAssignPow(n) => n.position,
            Node::ExprAssignShiftLeft(n) => n.position,
            Node::ExprAssignShiftRight(n) => n.position,
            Node::ExprBinaryBitwiseAnd(n) => n.position,
            Node::ExprBinaryBitwiseOr(n) => n.position,
            Node::ExprBinaryBitwiseXor(n) => n.position,
            Node::ExprBinaryBooleanAnd(n) => n.position,
            Node::ExprBinaryBooleanOr(n) => n.position,
            Node::ExprBinaryCoalesce(n) => n.position,
            Node::ExprBinaryPipe(n) => n.position,
            Node::ExprBinaryConcat(n) => n.position,
            Node::ExprBinaryDiv(n) => n.position,
            Node::ExprBinaryEqual(n) => n.position,
            Node::ExprBinaryGreater(n) => n.position,
            Node::ExprBinaryGreaterOrEqual(n) => n.position,
            Node::ExprBinaryIdentical(n) => n.position,
            Node::ExprBinaryLogicalAnd(n) => n.position,
            Node::ExprBinaryLogicalOr(n) => n.position,
            Node::ExprBinaryLogicalXor(n) => n.position,
            Node::ExprBinaryMinus(n) => n.position,
            Node::ExprBinaryMod(n) => n.position,
            Node::ExprBinaryMul(n) => n.position,
            Node::ExprBinaryNotEqual(n) => n.position,
            Node::ExprBinaryNotIdentical(n) => n.position,
            Node::ExprBinaryPlus(n) => n.position,
            Node::ExprBinaryPow(n) => n.position,
            Node::ExprBinaryShiftLeft(n) => n.position,
            Node::ExprBinaryShiftRight(n) => n.position,
            Node::ExprBinarySmaller(n) => n.position,
            Node::ExprBinarySmallerOrEqual(n) => n.position,
            Node::ExprBinarySpaceship(n) => n.position,
            Node::ExprCastArray(n) => n.position,
            Node::ExprCastBool(n) => n.position,
            Node::ExprCastDouble(n) => n.position,
            Node::ExprCastInt(n) => n.position,
            Node::ExprCastObject(n) => n.position,
            Node::ExprCastString(n) => n.position,
            Node::ExprCastUnset(n) => n.position,
            Node::ExprCastVoid(n) => n.position,
            Node::ScalarDnumber(n) => n.position,
            Node::ScalarEncapsed(n) => n.position,
            Node::ScalarEncapsedStringPart(n) => n.position,
            Node::ScalarEncapsedStringVar(n) => n.position,
            Node::ScalarEncapsedStringBrackets(n) => n.position,
            Node::ScalarHeredoc(n) => n.position,
            Node::ScalarLnumber(n) => n.position,
            Node::ScalarMagicConstant(n) => n.position,
            Node::ScalarString(n) => n.position,
            Node::Name(n) => n.position,
            Node::NameFullyQualified(n) => n.position,
            Node::NameRelative(n) => n.position,
            Node::NamePart(n) => n.position,
        }
    }

    /// Mutable access to the position of the node.
    pub fn position_mut(&mut self) -> &mut Option<Position> {
        match self {
            Node::Root(n) => &mut n.position,
            Node::Nullable(n) => &mut n.position,
            Node::Union(n) => &mut n.position,
            Node::Intersection(n) => &mut n.position,
            Node::Parameter(n) => &mut n.position,
            Node::PropertyHook(n) => &mut n.position,
            Node::Identifier(n) => &mut n.position,
            Node::Argument(n) => &mut n.position,
            Node::Attribute(n) => &mut n.position,
            Node::AttributeGroup(n) => &mut n.position,
            Node::StmtBreak(n) => &mut n.position,
            Node::StmtCase(n) => &mut n.position,
            Node::StmtCatch(n) => &mut n.position,
            Node::StmtClass(n) => &mut n.position,
            Node::StmtClassConstList(n) => &mut n.position,
            Node::StmtClassMethod(n) => &mut n.position,
            Node::StmtConstList(n) => &mut n.position,
            Node::StmtConstant(n) => &mut n.position,
            Node::StmtContinue(n) => &mut n.position,
            Node::StmtDeclare(n) => &mut n.position,
            Node::StmtDefault(n) => &mut n.position,
            Node::StmtDo(n) => &mut n.position,
            Node::StmtEcho(n) => &mut n.position,
            Node::StmtElse(n) => &mut n.position,
            Node::StmtElseIf(n) => &mut n.position,
            Node::StmtExpression(n) => &mut n.position,
            Node::StmtFinally(n) => &mut n.position,
            Node::StmtFor(n) => &mut n.position,
            Node::StmtForeach(n) => &mut n.position,
            Node::StmtFunction(n) => &mut n.position,
            Node::StmtGlobal(n) => &mut n.position,
            Node::StmtGoto(n) => &mut n.position,
            Node::StmtHaltCompiler(n) => &mut n.position,
            Node::StmtIf(n) => &mut n.position,
            Node::StmtInlineHtml(n) => &mut n.position,
            Node::StmtEnum(n) => &mut n.position,
            Node::StmtEnumCase(n) => &mut n.position,
            Node::StmtInterface(n) => &mut n.position,
            Node::StmtLabel(n) => &mut n.position,
            Node::StmtNamespace(n) => &mut n.position,
            Node::StmtNop(n) => &mut n.position,
            Node::StmtProperty(n) => &mut n.position,
            Node::StmtPropertyList(n) => &mut n.position,
            Node::StmtReturn(n) => &mut n.position,
            Node::StmtStatic(n) => &mut n.position,
            Node::StmtStaticVar(n) => &mut n.position,
            Node::StmtStmtList(n) => &mut n.position,
            Node::StmtSwitch(n) => &mut n.position,
            Node::StmtThrow(n) => &mut n.position,
            Node::StmtTrait(n) => &mut n.position,
            Node::StmtTraitUse(n) => &mut n.position,
            Node::StmtTraitUseAlias(n) => &mut n.position,
            Node::StmtTraitUsePrecedence(n) => &mut n.position,
            Node::StmtTry(n) => &mut n.position,
            Node::StmtUnset(n) => &mut n.position,
            Node::StmtUseList(n) => &mut n.position,
            Node::StmtGroupUseList(n) => &mut n.position,
            Node::StmtUse(n) => &mut n.position,
            Node::StmtWhile(n) => &mut n.position,
            Node::ExprArray(n) => &mut n.position,
            Node::ExprArrayDimFetch(n) => &mut n.position,
            Node::ExprArrayItem(n) => &mut n.position,
            Node::ExprArrowFunction(n) => &mut n.position,
            Node::ExprBrackets(n) => &mut n.position,
            Node::ExprBitwiseNot(n) => &mut n.position,
            Node::ExprBooleanNot(n) => &mut n.position,
            Node::ExprClassConstFetch(n) => &mut n.position,
            Node::ExprClone(n) => &mut n.position,
            Node::ExprThrow(n) => &mut n.position,
            Node::ExprClosure(n) => &mut n.position,
            Node::ExprClosureUse(n) => &mut n.position,
            Node::ExprConstFetch(n) => &mut n.position,
            Node::ExprEmpty(n) => &mut n.position,
            Node::ExprErrorSuppress(n) => &mut n.position,
            Node::ExprEval(n) => &mut n.position,
            Node::ExprExit(n) => &mut n.position,
            Node::ExprFunctionCall(n) => &mut n.position,
            Node::ExprInclude(n) => &mut n.position,
            Node::ExprIncludeOnce(n) => &mut n.position,
            Node::ExprInstanceOf(n) => &mut n.position,
            Node::ExprIsset(n) => &mut n.position,
            Node::ExprList(n) => &mut n.position,
            Node::ExprMethodCall(n) => &mut n.position,
            Node::ExprNullsafeMethodCall(n) => &mut n.position,
            Node::ExprNullsafePropertyFetch(n) => &mut n.position,
            Node::ExprNew(n) => &mut n.position,
            Node::ExprPostDec(n) => &mut n.position,
            Node::ExprPostInc(n) => &mut n.position,
            Node::ExprPreDec(n) => &mut n.position,
            Node::ExprPreInc(n) => &mut n.position,
            Node::ExprPrint(n) => &mut n.position,
            Node::ExprPropertyFetch(n) => &mut n.position,
            Node::ExprRequire(n) => &mut n.position,
            Node::ExprRequireOnce(n) => &mut n.position,
            Node::ExprShellExec(n) => &mut n.position,
            Node::ExprStaticCall(n) => &mut n.position,
            Node::ExprStaticPropertyFetch(n) => &mut n.position,
            Node::ExprTernary(n) => &mut n.position,
            Node::ExprMatch(n) => &mut n.position,
            Node::MatchArm(n) => &mut n.position,
            Node::ExprUnaryMinus(n) => &mut n.position,
            Node::ExprUnaryPlus(n) => &mut n.position,
            Node::ExprVariable(n) => &mut n.position,
            Node::ExprYield(n) => &mut n.position,
            Node::ExprYieldFrom(n) => &mut n.position,
            Node::ExprAssign(n) => &mut n.position,
            Node::ExprAssignReference(n) => &mut n.position,
            Node::ExprAssignBitwiseAnd(n) => &mut n.position,
            Node::ExprAssignBitwiseOr(n) => &mut n.position,
            Node::ExprAssignBitwiseXor(n) => &mut n.position,
            Node::ExprAssignCoalesce(n) => &mut n.position,
            Node::ExprAssignConcat(n) => &mut n.position,
            Node::ExprAssignDiv(n) => &mut n.position,
            Node::ExprAssignMinus(n) => &mut n.position,
            Node::ExprAssignMod(n) => &mut n.position,
            Node::ExprAssignMul(n) => &mut n.position,
            Node::ExprAssignPlus(n) => &mut n.position,
            Node::ExprAssignPow(n) => &mut n.position,
            Node::ExprAssignShiftLeft(n) => &mut n.position,
            Node::ExprAssignShiftRight(n) => &mut n.position,
            Node::ExprBinaryBitwiseAnd(n) => &mut n.position,
            Node::ExprBinaryBitwiseOr(n) => &mut n.position,
            Node::ExprBinaryBitwiseXor(n) => &mut n.position,
            Node::ExprBinaryBooleanAnd(n) => &mut n.position,
            Node::ExprBinaryBooleanOr(n) => &mut n.position,
            Node::ExprBinaryCoalesce(n) => &mut n.position,
            Node::ExprBinaryPipe(n) => &mut n.position,
            Node::ExprBinaryConcat(n) => &mut n.position,
            Node::ExprBinaryDiv(n) => &mut n.position,
            Node::ExprBinaryEqual(n) => &mut n.position,
            Node::ExprBinaryGreater(n) => &mut n.position,
            Node::ExprBinaryGreaterOrEqual(n) => &mut n.position,
            Node::ExprBinaryIdentical(n) => &mut n.position,
            Node::ExprBinaryLogicalAnd(n) => &mut n.position,
            Node::ExprBinaryLogicalOr(n) => &mut n.position,
            Node::ExprBinaryLogicalXor(n) => &mut n.position,
            Node::ExprBinaryMinus(n) => &mut n.position,
            Node::ExprBinaryMod(n) => &mut n.position,
            Node::ExprBinaryMul(n) => &mut n.position,
            Node::ExprBinaryNotEqual(n) => &mut n.position,
            Node::ExprBinaryNotIdentical(n) => &mut n.position,
            Node::ExprBinaryPlus(n) => &mut n.position,
            Node::ExprBinaryPow(n) => &mut n.position,
            Node::ExprBinaryShiftLeft(n) => &mut n.position,
            Node::ExprBinaryShiftRight(n) => &mut n.position,
            Node::ExprBinarySmaller(n) => &mut n.position,
            Node::ExprBinarySmallerOrEqual(n) => &mut n.position,
            Node::ExprBinarySpaceship(n) => &mut n.position,
            Node::ExprCastArray(n) => &mut n.position,
            Node::ExprCastBool(n) => &mut n.position,
            Node::ExprCastDouble(n) => &mut n.position,
            Node::ExprCastInt(n) => &mut n.position,
            Node::ExprCastObject(n) => &mut n.position,
            Node::ExprCastString(n) => &mut n.position,
            Node::ExprCastUnset(n) => &mut n.position,
            Node::ExprCastVoid(n) => &mut n.position,
            Node::ScalarDnumber(n) => &mut n.position,
            Node::ScalarEncapsed(n) => &mut n.position,
            Node::ScalarEncapsedStringPart(n) => &mut n.position,
            Node::ScalarEncapsedStringVar(n) => &mut n.position,
            Node::ScalarEncapsedStringBrackets(n) => &mut n.position,
            Node::ScalarHeredoc(n) => &mut n.position,
            Node::ScalarLnumber(n) => &mut n.position,
            Node::ScalarMagicConstant(n) => &mut n.position,
            Node::ScalarString(n) => &mut n.position,
            Node::Name(n) => &mut n.position,
            Node::NameFullyQualified(n) => &mut n.position,
            Node::NameRelative(n) => &mut n.position,
            Node::NamePart(n) => &mut n.position,
        }
    }

    /// Attributes assigned to the node after parsing.
    pub fn attributes(&self) -> &Attributes {
        match self {
            Node::Root(n) => &n.attributes,
            Node::Nullable(n) => &n.attributes,
            Node::Union(n) => &n.attributes,
            Node::Intersection(n) => &n.attributes,
            Node::Parameter(n) => &n.attributes,
            Node::PropertyHook(n) => &n.attributes,
            Node::Identifier(n) => &n.attributes,
            Node::Argument(n) => &n.attributes,
            Node::Attribute(n) => &n.attributes,
            Node::AttributeGroup(n) => &n.attributes,
            Node::StmtBreak(n) => &n.attributes,
            Node::StmtCase(n) => &n.attributes,
            Node::StmtCatch(n) => &n.attributes,
            Node::StmtClass(n) => &n.attributes,
            Node::StmtClassConstList(n) => &n.attributes,
            Node::StmtClassMethod(n) => &n.attributes,
            Node::StmtConstList(n) => &n.attributes,
            Node::StmtConstant(n) => &n.attributes,
            Node::StmtContinue(n) => &n.attributes,
            Node::StmtDeclare(n) => &n.attributes,
            Node::StmtDefault(n) => &n.attributes,
            Node::StmtDo(n) => &n.attributes,
            Node::StmtEcho(n) => &n.attributes,
            Node::StmtElse(n) => &n.attributes,
            Node::StmtElseIf(n) => &n.attributes,
            Node::StmtExpression(n) => &n.attributes,
            Node::StmtFinally(n) => &n.attributes,
            Node::StmtFor(n) => &n.attributes,
            Node::StmtForeach(n) => &n.attributes,
            Node::StmtFunction(n) => &n.attributes,
            Node::StmtGlobal(n) => &n.attributes,
            Node::StmtGoto(n) => &n.attributes,
            Node::StmtHaltCompiler(n) => &n.attributes,
            Node::StmtIf(n) => &n.attributes,
            Node::StmtInlineHtml(n) => &n.attributes,
            Node::StmtEnum(n) => &n.attributes,
            Node::StmtEnumCase(n) => &n.attributes,
            Node::StmtInterface(n) => &n.attributes,
            Node::StmtLabel(n) => &n.attributes,
            Node::StmtNamespace(n) => &n.attributes,
            Node::StmtNop(n) => &n.attributes,
            Node::StmtProperty(n) => &n.attributes,
            Node::StmtPropertyList(n) => &n.attributes,
            Node::StmtReturn(n) => &n.attributes,
            Node::StmtStatic(n) => &n.attributes,
            Node::StmtStaticVar(n) => &n.attributes,
            Node::StmtStmtList(n) => &n.attributes,
            Node::StmtSwitch(n) => &n.attributes,
            Node::StmtThrow(n) => &n.attributes,
            Node::StmtTrait(n) => &n.attributes,
            Node::StmtTraitUse(n) => &n.attributes,
            Node::StmtTraitUseAlias(n) => &n.attributes,
            Node::StmtTraitUsePrecedence(n) => &n.attributes,
            Node::StmtTry(n) => &n.attributes,
            Node::StmtUnset(n) => &n.attributes,
            Node::StmtUseList(n) => &n.attributes,
            Node::StmtGroupUseList(n) => &n.attributes,
            Node::StmtUse(n) => &n.attributes,
            Node::StmtWhile(n) => &n.attributes,
            Node::ExprArray(n) => &n.attributes,
            Node::ExprArrayDimFetch(n) => &n.attributes,
            Node::ExprArrayItem(n) => &n.attributes,
            Node::ExprArrowFunction(n) => &n.attributes,
            Node::ExprBrackets(n) => &n.attributes,
            Node::ExprBitwiseNot(n) => &n.attributes,
            Node::ExprBooleanNot(n) => &n.attributes,
            Node::ExprClassConstFetch(n) => &n.attributes,
            Node::ExprClone(n) => &n.attributes,
            Node::ExprThrow(n) => &n.attributes,
            Node::ExprClosure(n) => &n.attributes,
            Node::ExprClosureUse(n) => &n.attributes,
            Node::ExprConstFetch(n) => &n.attributes,
            Node::ExprEmpty(n) => &n.attributes,
            Node::ExprErrorSuppress(n) => &n.attributes,
            Node::ExprEval(n) => &n.attributes,
            Node::ExprExit(n) => &n.attributes,
            Node::ExprFunctionCall(n) => &n.attributes,
            Node::ExprInclude(n) => &n.attributes,
            Node::ExprIncludeOnce(n) => &n.attributes,
            Node::ExprInstanceOf(n) => &n.attributes,
            Node::ExprIsset(n) => &n.attributes,
            Node::ExprList(n) => &n.attributes,
            Node::ExprMethodCall(n) => &n.attributes,
            Node::ExprNullsafeMethodCall(n) => &n.attributes,
            Node::ExprNullsafePropertyFetch(n) => &n.attributes,
            Node::ExprNew(n) => &n.attributes,
            Node::ExprPostDec(n) => &n.attributes,
            Node::ExprPostInc(n) => &n.attributes,
            Node::ExprPreDec(n) => &n.attributes,
            Node::ExprPreInc(n) => &n.attributes,
            Node::ExprPrint(n) => &n.attributes,
            Node::ExprPropertyFetch(n) => &n.attributes,
            Node::ExprRequire(n) => &n.attributes,
            Node::ExprRequireOnce(n) => &n.attributes,
            Node::ExprShellExec(n) => &n.attributes,
            Node::ExprStaticCall(n) => &n.attributes,
            Node::ExprStaticPropertyFetch(n) => &n.attributes,
            Node::ExprTernary(n) => &n.attributes,
            Node::ExprMatch(n) => &n.attributes,
            Node::MatchArm(n) => &n.attributes,
            Node::ExprUnaryMinus(n) => &n.attributes,
            Node::ExprUnaryPlus(n) => &n.attributes,
            Node::ExprVariable(n) => &n.attributes,
            Node::ExprYield(n) => &n.attributes,
            Node::ExprYieldFrom(n) => &n.attributes,
            Node::ExprAssign(n) => &n.attributes,
            Node::ExprAssignReference(n) => &n.attributes,
            Node::ExprAssignBitwiseAnd(n) => &n.attributes,
            Node::ExprAssignBitwiseOr(n) => &n.attributes,
            Node::ExprAssignBitwiseXor(n) => &n.attributes,
            Node::ExprAssignCoalesce(n) => &n.attributes,
            Node::ExprAssignConcat(n) => &n.attributes,
            Node::ExprAssignDiv(n) => &n.attributes,
            Node::ExprAssignMinus(n) => &n.attributes,
            Node::ExprAssignMod(n) => &n.attributes,
            Node::ExprAssignMul(n) => &n.attributes,
            Node::ExprAssignPlus(n) => &n.attributes,
            Node::ExprAssignPow(n) => &n.attributes,
            Node::ExprAssignShiftLeft(n) => &n.attributes,
            Node::ExprAssignShiftRight(n) => &n.attributes,
            Node::ExprBinaryBitwiseAnd(n) => &n.attributes,
            Node::ExprBinaryBitwiseOr(n) => &n.attributes,
            Node::ExprBinaryBitwiseXor(n) => &n.attributes,
            Node::ExprBinaryBooleanAnd(n) => &n.attributes,
            Node::ExprBinaryBooleanOr(n) => &n.attributes,
            Node::ExprBinaryCoalesce(n) => &n.attributes,
            Node::ExprBinaryPipe(n) => &n.attributes,
            Node::ExprBinaryConcat(n) => &n.attributes,
            Node::ExprBinaryDiv(n) => &n.attributes,
            Node::ExprBinaryEqual(n) => &n.attributes,
            Node::ExprBinaryGreater(n) => &n.attributes,
            Node::ExprBinaryGreaterOrEqual(n) => &n.attributes,
            Node::ExprBinaryIdentical(n) => &n.attributes,
            Node::ExprBinaryLogicalAnd(n) => &n.attributes,
            Node::ExprBinaryLogicalOr(n) => &n.attributes,
            Node::ExprBinaryLogicalXor(n) => &n.attributes,
            Node::ExprBinaryMinus(n) => &n.attributes,
            Node::ExprBinaryMod(n) => &n.attributes,
            Node::ExprBinaryMul(n) => &n.attributes,
            Node::ExprBinaryNotEqual(n) => &n.attributes,
            Node::ExprBinaryNotIdentical(n) => &n.attributes,
            Node::ExprBinaryPlus(n) => &n.attributes,
            Node::ExprBinaryPow(n) => &n.attributes,
            Node::ExprBinaryShiftLeft(n) => &n.attributes,
            Node::ExprBinaryShiftRight(n) => &n.attributes,
            Node::ExprBinarySmaller(n) => &n.attributes,
            Node::ExprBinarySmallerOrEqual(n) => &n.attributes,
            Node::ExprBinarySpaceship(n) => &n.attributes,
            Node::ExprCastArray(n) => &n.attributes,
            Node::ExprCastBool(n) => &n.attributes,
            Node::ExprCastDouble(n) => &n.attributes,
            Node::ExprCastInt(n) => &n.attributes,
            Node::ExprCastObject(n) => &n.attributes,
            Node::ExprCastString(n) => &n.attributes,
            Node::ExprCastUnset(n) => &n.attributes,
            Node::ExprCastVoid(n) => &n.attributes,
            Node::ScalarDnumber(n) => &n.attributes,
            Node::ScalarEncapsed(n) => &n.attributes,
            Node::ScalarEncapsedStringPart(n) => &n.attributes,
            Node::ScalarEncapsedStringVar(n) => &n.attributes,
            Node::ScalarEncapsedStringBrackets(n) => &n.attributes,
            Node::ScalarHeredoc(n) => &n.attributes,
            Node::ScalarLnumber(n) => &n.attributes,
            Node::ScalarMagicConstant(n) => &n.attributes,
            Node::ScalarString(n) => &n.attributes,
            Node::Name(n) => &n.attributes,
            Node::NameFullyQualified(n) => &n.attributes,
            Node::NameRelative(n) => &n.attributes,
            Node::NamePart(n) => &n.attributes,
        }
    }

    /// Mutable attributes of the node.
    pub fn attributes_mut(&mut self) -> &mut Attributes {
        match self {
            Node::Root(n) => &mut n.attributes,
            Node::Nullable(n) => &mut n.attributes,
            Node::Union(n) => &mut n.attributes,
            Node::Intersection(n) => &mut n.attributes,
            Node::Parameter(n) => &mut n.attributes,
            Node::PropertyHook(n) => &mut n.attributes,
            Node::Identifier(n) => &mut n.attributes,
            Node::Argument(n) => &mut n.attributes,
            Node::Attribute(n) => &mut n.attributes,
            Node::AttributeGroup(n) => &mut n.attributes,
            Node::StmtBreak(n) => &mut n.attributes,
            Node::StmtCase(n) => &mut n.attributes,
            Node::StmtCatch(n) => &mut n.attributes,
            Node::StmtClass(n) => &mut n.attributes,
            Node::StmtClassConstList(n) => &mut n.attributes,
            Node::StmtClassMethod(n) => &mut n.attributes,
            Node::StmtConstList(n) => &mut n.attributes,
            Node::StmtConstant(n) => &mut n.attributes,
            Node::StmtContinue(n) => &mut n.attributes,
            Node::StmtDeclare(n) => &mut n.attributes,
            Node::StmtDefault(n) => &mut n.attributes,
            Node::StmtDo(n) => &mut n.attributes,
            Node::StmtEcho(n) => &mut n.attributes,
            Node::StmtElse(n) => &mut n.attributes,
            Node::StmtElseIf(n) => &mut n.attributes,
            Node::StmtExpression(n) => &mut n.attributes,
            Node::StmtFinally(n) => &mut n.attributes,
            Node::StmtFor(n) => &mut n.attributes,
            Node::StmtForeach(n) => &mut n.attributes,
            Node::StmtFunction(n) => &mut n.attributes,
            Node::StmtGlobal(n) => &mut n.attributes,
            Node::StmtGoto(n) => &mut n.attributes,
            Node::StmtHaltCompiler(n) => &mut n.attributes,
            Node::StmtIf(n) => &mut n.attributes,
            Node::StmtInlineHtml(n) => &mut n.attributes,
            Node::StmtEnum(n) => &mut n.attributes,
            Node::StmtEnumCase(n) => &mut n.attributes,
            Node::StmtInterface(n) => &mut n.attributes,
            Node::StmtLabel(n) => &mut n.attributes,
            Node::StmtNamespace(n) => &mut n.attributes,
            Node::StmtNop(n) => &mut n.attributes,
            Node::StmtProperty(n) => &mut n.attributes,
            Node::StmtPropertyList(n) => &mut n.attributes,
            Node::StmtReturn(n) => &mut n.attributes,
            Node::StmtStatic(n) => &mut n.attributes,
            Node::StmtStaticVar(n) => &mut n.attributes,
            Node::StmtStmtList(n) => &mut n.attributes,
            Node::StmtSwitch(n) => &mut n.attributes,
            Node::StmtThrow(n) => &mut n.attributes,
            Node::StmtTrait(n) => &mut n.attributes,
            Node::StmtTraitUse(n) => &mut n.attributes,
            Node::StmtTraitUseAlias(n) => &mut n.attributes,
            Node::StmtTraitUsePrecedence(n) => &mut n.attributes,
            Node::StmtTry(n) => &mut n.attributes,
            Node::StmtUnset(n) => &mut n.attributes,
            Node::StmtUseList(n) => &mut n.attributes,
            Node::StmtGroupUseList(n) => &mut n.attributes,
            Node::StmtUse(n) => &mut n.attributes,
            Node::StmtWhile(n) => &mut n.attributes,
            Node::ExprArray(n) => &mut n.attributes,
            Node::ExprArrayDimFetch(n) => &mut n.attributes,
            Node::ExprArrayItem(n) => &mut n.attributes,
            Node::ExprArrowFunction(n) => &mut n.attributes,
            Node::ExprBrackets(n) => &mut n.attributes,
            Node::ExprBitwiseNot(n) => &mut n.attributes,
            Node::ExprBooleanNot(n) => &mut n.attributes,
            Node::ExprClassConstFetch(n) => &mut n.attributes,
            Node::ExprClone(n) => &mut n.attributes,
            Node::ExprThrow(n) => &mut n.attributes,
            Node::ExprClosure(n) => &mut n.attributes,
            Node::ExprClosureUse(n) => &mut n.attributes,
            Node::ExprConstFetch(n) => &mut n.attributes,
            Node::ExprEmpty(n) => &mut n.attributes,
            Node::ExprErrorSuppress(n) => &mut n.attributes,
            Node::ExprEval(n) => &mut n.attributes,
            Node::ExprExit(n) => &mut n.attributes,
            Node::ExprFunctionCall(n) => &mut n.attributes,
            Node::ExprInclude(n) => &mut n.attributes,
            Node::ExprIncludeOnce(n) => &mut n.attributes,
            Node::ExprInstanceOf(n) => &mut n.attributes,
            Node::ExprIsset(n) => &mut n.attributes,
            Node::ExprList(n) => &mut n.attributes,
            Node::ExprMethodCall(n) => &mut n.attributes,
            Node::ExprNullsafeMethodCall(n) => &mut n.attributes,
            Node::ExprNullsafePropertyFetch(n) => &mut n.attributes,
            Node::ExprNew(n) => &mut n.attributes,
            Node::ExprPostDec(n) => &mut n.attributes,
            Node::ExprPostInc(n) => &mut n.attributes,
            Node::ExprPreDec(n) => &mut n.attributes,
            Node::ExprPreInc(n) => &mut n.attributes,
            Node::ExprPrint(n) => &mut n.attributes,
            Node::ExprPropertyFetch(n) => &mut n.attributes,
            Node::ExprRequire(n) => &mut n.attributes,
            Node::ExprRequireOnce(n) => &mut n.attributes,
            Node::ExprShellExec(n) => &mut n.attributes,
            Node::ExprStaticCall(n) => &mut n.attributes,
            Node::ExprStaticPropertyFetch(n) => &mut n.attributes,
            Node::ExprTernary(n) => &mut n.attributes,
            Node::ExprMatch(n) => &mut n.attributes,
            Node::MatchArm(n) => &mut n.attributes,
            Node::ExprUnaryMinus(n) => &mut n.attributes,
            Node::ExprUnaryPlus(n) => &mut n.attributes,
            Node::ExprVariable(n) => &mut n.attributes,
            Node::ExprYield(n) => &mut n.attributes,
            Node::ExprYieldFrom(n) => &mut n.attributes,
            Node::ExprAssign(n) => &mut n.attributes,
            Node::ExprAssignReference(n) => &mut n.attributes,
            Node::ExprAssignBitwiseAnd(n) => &mut n.attributes,
            Node::ExprAssignBitwiseOr(n) => &mut n.attributes,
            Node::ExprAssignBitwiseXor(n) => &mut n.attributes,
            Node::ExprAssignCoalesce(n) => &mut n.attributes,
            Node::ExprAssignConcat(n) => &mut n.attributes,
            Node::ExprAssignDiv(n) => &mut n.attributes,
            Node::ExprAssignMinus(n) => &mut n.attributes,
            Node::ExprAssignMod(n) => &mut n.attributes,
            Node::ExprAssignMul(n) => &mut n.attributes,
            Node::ExprAssignPlus(n) => &mut n.attributes,
            Node::ExprAssignPow(n) => &mut n.attributes,
            Node::ExprAssignShiftLeft(n) => &mut n.attributes,
            Node::ExprAssignShiftRight(n) => &mut n.attributes,
            Node::ExprBinaryBitwiseAnd(n) => &mut n.attributes,
            Node::ExprBinaryBitwiseOr(n) => &mut n.attributes,
            Node::ExprBinaryBitwiseXor(n) => &mut n.attributes,
            Node::ExprBinaryBooleanAnd(n) => &mut n.attributes,
            Node::ExprBinaryBooleanOr(n) => &mut n.attributes,
            Node::ExprBinaryCoalesce(n) => &mut n.attributes,
            Node::ExprBinaryPipe(n) => &mut n.attributes,
            Node::ExprBinaryConcat(n) => &mut n.attributes,
            Node::ExprBinaryDiv(n) => &mut n.attributes,
            Node::ExprBinaryEqual(n) => &mut n.attributes,
            Node::ExprBinaryGreater(n) => &mut n.attributes,
            Node::ExprBinaryGreaterOrEqual(n) => &mut n.attributes,
            Node::ExprBinaryIdentical(n) => &mut n.attributes,
            Node::ExprBinaryLogicalAnd(n) => &mut n.attributes,
            Node::ExprBinaryLogicalOr(n) => &mut n.attributes,
            Node::ExprBinaryLogicalXor(n) => &mut n.attributes,
            Node::ExprBinaryMinus(n) => &mut n.attributes,
            Node::ExprBinaryMod(n) => &mut n.attributes,
            Node::ExprBinaryMul(n) => &mut n.attributes,
            Node::ExprBinaryNotEqual(n) => &mut n.attributes,
            Node::ExprBinaryNotIdentical(n) => &mut n.attributes,
            Node::ExprBinaryPlus(n) => &mut n.attributes,
            Node::ExprBinaryPow(n) => &mut n.attributes,
            Node::ExprBinaryShiftLeft(n) => &mut n.attributes,
            Node::ExprBinaryShiftRight(n) => &mut n.attributes,
            Node::ExprBinarySmaller(n) => &mut n.attributes,
            Node::ExprBinarySmallerOrEqual(n) => &mut n.attributes,
            Node::ExprBinarySpaceship(n) => &mut n.attributes,
            Node::ExprCastArray(n) => &mut n.attributes,
            Node::ExprCastBool(n) => &mut n.attributes,
            Node::ExprCastDouble(n) => &mut n.attributes,
            Node::ExprCastInt(n) => &mut n.attributes,
            Node::ExprCastObject(n) => &mut n.attributes,
            Node::ExprCastString(n) => &mut n.attributes,
            Node::ExprCastUnset(n) => &mut n.attributes,
            Node::ExprCastVoid(n) => &mut n.attributes,
            Node::ScalarDnumber(n) => &mut n.attributes,
            Node::ScalarEncapsed(n) => &mut n.attributes,
            Node::ScalarEncapsedStringPart(n) => &mut n.attributes,
            Node::ScalarEncapsedStringVar(n) => &mut n.attributes,
            Node::ScalarEncapsedStringBrackets(n) => &mut n.attributes,
            Node::ScalarHeredoc(n) => &mut n.attributes,
            Node::ScalarLnumber(n) => &mut n.attributes,
            Node::ScalarMagicConstant(n) => &mut n.attributes,
            Node::ScalarString(n) => &mut n.attributes,
            Node::Name(n) => &mut n.attributes,
            Node::NameFullyQualified(n) => &mut n.attributes,
            Node::NameRelative(n) => &mut n.attributes,
            Node::NamePart(n) => &mut n.attributes,
        }
    }

    /// Name of the node type, e.g. "StmtClass".
    pub fn kind(&self) -> &'static str {
        match self {
            Node::Root(_) => "Root",
            Node::Nullable(_) => "Nullable",
            Node::Union(_) => "Union",
            Node::Intersection(_) => "Intersection",
            Node::Parameter(_) => "Parameter",
            Node::PropertyHook(_) => "PropertyHook",
            Node::Identifier(_) => "Identifier",
            Node::Argument(_) => "Argument",
            Node::Attribute(_) => "Attribute",
            Node::AttributeGroup(_) => "AttributeGroup",
            Node::StmtBreak(_) => "StmtBreak",
            Node::StmtCase(_) => "StmtCase",
            Node::StmtCatch(_) => "StmtCatch",
            Node::StmtClass(_) => "StmtClass",
            Node::StmtClassConstList(_) => "StmtClassConstList",
            Node::StmtClassMethod(_) => "StmtClassMethod",
            Node::StmtConstList(_) => "StmtConstList",
            Node::StmtConstant(_) => "StmtConstant",
            Node::StmtContinue(_) => "StmtContinue",
            Node::StmtDeclare(_) => "StmtDeclare",
            Node::StmtDefault(_) => "StmtDefault",
            Node::StmtDo(_) => "StmtDo",
            Node::StmtEcho(_) => "StmtEcho",
            Node::StmtElse(_) => "StmtElse",
            Node::StmtElseIf(_) => "StmtElseIf",
            Node::StmtExpression(_) => "StmtExpression",
            Node::StmtFinally(_) => "StmtFinally",
            Node::StmtFor(_) => "StmtFor",
            Node::StmtForeach(_) => "StmtForeach",
            Node::StmtFunction(_) => "StmtFunction",
            Node::StmtGlobal(_) => "StmtGlobal",
            Node::StmtGoto(_) => "StmtGoto",
            Node::StmtHaltCompiler(_) => "StmtHaltCompiler",
            Node::StmtIf(_) => "StmtIf",
            Node::StmtInlineHtml(_) => "StmtInlineHtml",
            Node::StmtEnum(_) => "StmtEnum",
            Node::StmtEnumCase(_) => "StmtEnumCase",
            Node::StmtInterface(_) => "StmtInterface",
            Node::StmtLabel(_) => "StmtLabel",
            Node::StmtNamespace(_) => "StmtNamespace",
            Node::StmtNop(_) => "StmtNop",
            Node::StmtProperty(_) => "StmtProperty",
            Node::StmtPropertyList(_) => "StmtPropertyList",
            Node::StmtReturn(_) => "StmtReturn",
            Node::StmtStatic(_) => "StmtStatic",
            Node::StmtStaticVar(_) => "StmtStaticVar",
            Node::StmtStmtList(_) => "StmtStmtList",
            Node::StmtSwitch(_) => "StmtSwitch",
            Node::StmtThrow(_) => "StmtThrow",
            Node::StmtTrait(_) => "StmtTrait",
            Node::StmtTraitUse(_) => "StmtTraitUse",
            Node::StmtTraitUseAlias(_) => "StmtTraitUseAlias",
            Node::StmtTraitUsePrecedence(_) => "StmtTraitUsePrecedence",
            Node::StmtTry(_) => "StmtTry",
            Node::StmtUnset(_) => "StmtUnset",
            Node::StmtUseList(_) => "StmtUseList",
            Node::StmtGroupUseList(_) => "StmtGroupUseList",
            Node::StmtUse(_) => "StmtUse",
            Node::StmtWhile(_) => "StmtWhile",
            Node::ExprArray(_) => "ExprArray",
            Node::ExprArrayDimFetch(_) => "ExprArrayDimFetch",
            Node::ExprArrayItem(_) => "ExprArrayItem",
            Node::ExprArrowFunction(_) => "ExprArrowFunction",
            Node::ExprBrackets(_) => "ExprBrackets",
            Node::ExprBitwiseNot(_) => "ExprBitwiseNot",
            Node::ExprBooleanNot(_) => "ExprBooleanNot",
            Node::ExprClassConstFetch(_) => "ExprClassConstFetch",
            Node::ExprClone(_) => "ExprClone",
            Node::ExprThrow(_) => "ExprThrow",
            Node::ExprClosure(_) => "ExprClosure",
            Node::ExprClosureUse(_) => "ExprClosureUse",
            Node::ExprConstFetch(_) => "ExprConstFetch",
            Node::ExprEmpty(_) => "ExprEmpty",
            Node::ExprErrorSuppress(_) => "ExprErrorSuppress",
            Node::ExprEval(_) => "ExprEval",
            Node::ExprExit(_) => "ExprExit",
            Node::ExprFunctionCall(_) => "ExprFunctionCall",
            Node::ExprInclude(_) => "ExprInclude",
            Node::ExprIncludeOnce(_) => "ExprIncludeOnce",
            Node::ExprInstanceOf(_) => "ExprInstanceOf",
            Node::ExprIsset(_) => "ExprIsset",
            Node::ExprList(_) => "ExprList",
            Node::ExprMethodCall(_) => "ExprMethodCall",
            Node::ExprNullsafeMethodCall(_) => "ExprNullsafeMethodCall",
            Node::ExprNullsafePropertyFetch(_) => "ExprNullsafePropertyFetch",
            Node::ExprNew(_) => "ExprNew",
            Node::ExprPostDec(_) => "ExprPostDec",
            Node::ExprPostInc(_) => "ExprPostInc",
            Node::ExprPreDec(_) => "ExprPreDec",
            Node::ExprPreInc(_) => "ExprPreInc",
            Node::ExprPrint(_) => "ExprPrint",
            Node::ExprPropertyFetch(_) => "ExprPropertyFetch",
            Node::ExprRequire(_) => "ExprRequire",
            Node::ExprRequireOnce(_) => "ExprRequireOnce",
            Node::ExprShellExec(_) => "ExprShellExec",
            Node::ExprStaticCall(_) => "ExprStaticCall",
            Node::ExprStaticPropertyFetch(_) => "ExprStaticPropertyFetch",
            Node::ExprTernary(_) => "ExprTernary",
            Node::ExprMatch(_) => "ExprMatch",
            Node::MatchArm(_) => "MatchArm",
            Node::ExprUnaryMinus(_) => "ExprUnaryMinus",
            Node::ExprUnaryPlus(_) => "ExprUnaryPlus",
            Node::ExprVariable(_) => "ExprVariable",
            Node::ExprYield(_) => "ExprYield",
            Node::ExprYieldFrom(_) => "ExprYieldFrom",
            Node::ExprAssign(_) => "ExprAssign",
            Node::ExprAssignReference(_) => "ExprAssignReference",
            Node::ExprAssignBitwiseAnd(_) => "ExprAssignBitwiseAnd",
            Node::ExprAssignBitwiseOr(_) => "ExprAssignBitwiseOr",
            Node::ExprAssignBitwiseXor(_) => "ExprAssignBitwiseXor",
            Node::ExprAssignCoalesce(_) => "ExprAssignCoalesce",
            Node::ExprAssignConcat(_) => "ExprAssignConcat",
            Node::ExprAssignDiv(_) => "ExprAssignDiv",
            Node::ExprAssignMinus(_) => "ExprAssignMinus",
            Node::ExprAssignMod(_) => "ExprAssignMod",
            Node::ExprAssignMul(_) => "ExprAssignMul",
            Node::ExprAssignPlus(_) => "ExprAssignPlus",
            Node::ExprAssignPow(_) => "ExprAssignPow",
            Node::ExprAssignShiftLeft(_) => "ExprAssignShiftLeft",
            Node::ExprAssignShiftRight(_) => "ExprAssignShiftRight",
            Node::ExprBinaryBitwiseAnd(_) => "ExprBinaryBitwiseAnd",
            Node::ExprBinaryBitwiseOr(_) => "ExprBinaryBitwiseOr",
            Node::ExprBinaryBitwiseXor(_) => "ExprBinaryBitwiseXor",
            Node::ExprBinaryBooleanAnd(_) => "ExprBinaryBooleanAnd",
            Node::ExprBinaryBooleanOr(_) => "ExprBinaryBooleanOr",
            Node::ExprBinaryCoalesce(_) => "ExprBinaryCoalesce",
            Node::ExprBinaryPipe(_) => "ExprBinaryPipe",
            Node::ExprBinaryConcat(_) => "ExprBinaryConcat",
            Node::ExprBinaryDiv(_) => "ExprBinaryDiv",
            Node::ExprBinaryEqual(_) => "ExprBinaryEqual",
            Node::ExprBinaryGreater(_) => "ExprBinaryGreater",
            Node::ExprBinaryGreaterOrEqual(_) => "ExprBinaryGreaterOrEqual",
            Node::ExprBinaryIdentical(_) => "ExprBinaryIdentical",
            Node::ExprBinaryLogicalAnd(_) => "ExprBinaryLogicalAnd",
            Node::ExprBinaryLogicalOr(_) => "ExprBinaryLogicalOr",
            Node::ExprBinaryLogicalXor(_) => "ExprBinaryLogicalXor",
            Node::ExprBinaryMinus(_) => "ExprBinaryMinus",
            Node::ExprBinaryMod(_) => "ExprBinaryMod",
            Node::ExprBinaryMul(_) => "ExprBinaryMul",
            Node::ExprBinaryNotEqual(_) => "ExprBinaryNotEqual",
            Node::ExprBinaryNotIdentical(_) => "ExprBinaryNotIdentical",
            Node::ExprBinaryPlus(_) => "ExprBinaryPlus",
            Node::ExprBinaryPow(_) => "ExprBinaryPow",
            Node::ExprBinaryShiftLeft(_) => "ExprBinaryShiftLeft",
            Node::ExprBinaryShiftRight(_) => "ExprBinaryShiftRight",
            Node::ExprBinarySmaller(_) => "ExprBinarySmaller",
            Node::ExprBinarySmallerOrEqual(_) => "ExprBinarySmallerOrEqual",
            Node::ExprBinarySpaceship(_) => "ExprBinarySpaceship",
            Node::ExprCastArray(_) => "ExprCastArray",
            Node::ExprCastBool(_) => "ExprCastBool",
            Node::ExprCastDouble(_) => "ExprCastDouble",
            Node::ExprCastInt(_) => "ExprCastInt",
            Node::ExprCastObject(_) => "ExprCastObject",
            Node::ExprCastString(_) => "ExprCastString",
            Node::ExprCastUnset(_) => "ExprCastUnset",
            Node::ExprCastVoid(_) => "ExprCastVoid",
            Node::ScalarDnumber(_) => "ScalarDnumber",
            Node::ScalarEncapsed(_) => "ScalarEncapsed",
            Node::ScalarEncapsedStringPart(_) => "ScalarEncapsedStringPart",
            Node::ScalarEncapsedStringVar(_) => "ScalarEncapsedStringVar",
            Node::ScalarEncapsedStringBrackets(_) => "ScalarEncapsedStringBrackets",
            Node::ScalarHeredoc(_) => "ScalarHeredoc",
            Node::ScalarLnumber(_) => "ScalarLnumber",
            Node::ScalarMagicConstant(_) => "ScalarMagicConstant",
            Node::ScalarString(_) => "ScalarString",
            Node::Name(_) => "Name",
            Node::NameFullyQualified(_) => "NameFullyQualified",
            Node::NameRelative(_) => "NameRelative",
            Node::NamePart(_) => "NamePart",
        }
    }

    /// Dispatch to the visitor method of the node type.
    pub fn accept<V: crate::visitor::Visitor<'a> + ?Sized>(&mut self, visitor: &mut V) {
        match self {
            Node::Root(n) => visitor.root(n),
            Node::Nullable(n) => visitor.nullable(n),
            Node::Union(n) => visitor.union(n),
            Node::Intersection(n) => visitor.intersection(n),
            Node::Parameter(n) => visitor.parameter(n),
            Node::PropertyHook(n) => visitor.property_hook(n),
            Node::Identifier(n) => visitor.identifier(n),
            Node::Argument(n) => visitor.argument(n),
            Node::Attribute(n) => visitor.attribute(n),
            Node::AttributeGroup(n) => visitor.attribute_group(n),
            Node::StmtBreak(n) => visitor.stmt_break(n),
            Node::StmtCase(n) => visitor.stmt_case(n),
            Node::StmtCatch(n) => visitor.stmt_catch(n),
            Node::StmtClass(n) => visitor.stmt_class(n),
            Node::StmtClassConstList(n) => visitor.stmt_class_const_list(n),
            Node::StmtClassMethod(n) => visitor.stmt_class_method(n),
            Node::StmtConstList(n) => visitor.stmt_const_list(n),
            Node::StmtConstant(n) => visitor.stmt_constant(n),
            Node::StmtContinue(n) => visitor.stmt_continue(n),
            Node::StmtDeclare(n) => visitor.stmt_declare(n),
            Node::StmtDefault(n) => visitor.stmt_default(n),
            Node::StmtDo(n) => visitor.stmt_do(n),
            Node::StmtEcho(n) => visitor.stmt_echo(n),
            Node::StmtElse(n) => visitor.stmt_else(n),
            Node::StmtElseIf(n) => visitor.stmt_else_if(n),
            Node::StmtExpression(n) => visitor.stmt_expression(n),
            Node::StmtFinally(n) => visitor.stmt_finally(n),
            Node::StmtFor(n) => visitor.stmt_for(n),
            Node::StmtForeach(n) => visitor.stmt_foreach(n),
            Node::StmtFunction(n) => visitor.stmt_function(n),
            Node::StmtGlobal(n) => visitor.stmt_global(n),
            Node::StmtGoto(n) => visitor.stmt_goto(n),
            Node::StmtHaltCompiler(n) => visitor.stmt_halt_compiler(n),
            Node::StmtIf(n) => visitor.stmt_if(n),
            Node::StmtInlineHtml(n) => visitor.stmt_inline_html(n),
            Node::StmtEnum(n) => visitor.stmt_enum(n),
            Node::StmtEnumCase(n) => visitor.stmt_enum_case(n),
            Node::StmtInterface(n) => visitor.stmt_interface(n),
            Node::StmtLabel(n) => visitor.stmt_label(n),
            Node::StmtNamespace(n) => visitor.stmt_namespace(n),
            Node::StmtNop(n) => visitor.stmt_nop(n),
            Node::StmtProperty(n) => visitor.stmt_property(n),
            Node::StmtPropertyList(n) => visitor.stmt_property_list(n),
            Node::StmtReturn(n) => visitor.stmt_return(n),
            Node::StmtStatic(n) => visitor.stmt_static(n),
            Node::StmtStaticVar(n) => visitor.stmt_static_var(n),
            Node::StmtStmtList(n) => visitor.stmt_stmt_list(n),
            Node::StmtSwitch(n) => visitor.stmt_switch(n),
            Node::StmtThrow(n) => visitor.stmt_throw(n),
            Node::StmtTrait(n) => visitor.stmt_trait(n),
            Node::StmtTraitUse(n) => visitor.stmt_trait_use(n),
            Node::StmtTraitUseAlias(n) => visitor.stmt_trait_use_alias(n),
            Node::StmtTraitUsePrecedence(n) => visitor.stmt_trait_use_precedence(n),
            Node::StmtTry(n) => visitor.stmt_try(n),
            Node::StmtUnset(n) => visitor.stmt_unset(n),
            Node::StmtUseList(n) => visitor.stmt_use(n),
            Node::StmtGroupUseList(n) => visitor.stmt_group_use(n),
            Node::StmtUse(n) => visitor.stmt_use_declaration(n),
            Node::StmtWhile(n) => visitor.stmt_while(n),
            Node::ExprArray(n) => visitor.expr_array(n),
            Node::ExprArrayDimFetch(n) => visitor.expr_array_dim_fetch(n),
            Node::ExprArrayItem(n) => visitor.expr_array_item(n),
            Node::ExprArrowFunction(n) => visitor.expr_arrow_function(n),
            Node::ExprBrackets(n) => visitor.expr_brackets(n),
            Node::ExprBitwiseNot(n) => visitor.expr_bitwise_not(n),
            Node::ExprBooleanNot(n) => visitor.expr_boolean_not(n),
            Node::ExprClassConstFetch(n) => visitor.expr_class_const_fetch(n),
            Node::ExprClone(n) => visitor.expr_clone(n),
            Node::ExprThrow(n) => visitor.expr_throw(n),
            Node::ExprClosure(n) => visitor.expr_closure(n),
            Node::ExprClosureUse(n) => visitor.expr_closure_use(n),
            Node::ExprConstFetch(n) => visitor.expr_const_fetch(n),
            Node::ExprEmpty(n) => visitor.expr_empty(n),
            Node::ExprErrorSuppress(n) => visitor.expr_error_suppress(n),
            Node::ExprEval(n) => visitor.expr_eval(n),
            Node::ExprExit(n) => visitor.expr_exit(n),
            Node::ExprFunctionCall(n) => visitor.expr_function_call(n),
            Node::ExprInclude(n) => visitor.expr_include(n),
            Node::ExprIncludeOnce(n) => visitor.expr_include_once(n),
            Node::ExprInstanceOf(n) => visitor.expr_instance_of(n),
            Node::ExprIsset(n) => visitor.expr_isset(n),
            Node::ExprList(n) => visitor.expr_list(n),
            Node::ExprMethodCall(n) => visitor.expr_method_call(n),
            Node::ExprNullsafeMethodCall(n) => visitor.expr_nullsafe_method_call(n),
            Node::ExprNullsafePropertyFetch(n) => visitor.expr_nullsafe_property_fetch(n),
            Node::ExprNew(n) => visitor.expr_new(n),
            Node::ExprPostDec(n) => visitor.expr_post_dec(n),
            Node::ExprPostInc(n) => visitor.expr_post_inc(n),
            Node::ExprPreDec(n) => visitor.expr_pre_dec(n),
            Node::ExprPreInc(n) => visitor.expr_pre_inc(n),
            Node::ExprPrint(n) => visitor.expr_print(n),
            Node::ExprPropertyFetch(n) => visitor.expr_property_fetch(n),
            Node::ExprRequire(n) => visitor.expr_require(n),
            Node::ExprRequireOnce(n) => visitor.expr_require_once(n),
            Node::ExprShellExec(n) => visitor.expr_shell_exec(n),
            Node::ExprStaticCall(n) => visitor.expr_static_call(n),
            Node::ExprStaticPropertyFetch(n) => visitor.expr_static_property_fetch(n),
            Node::ExprTernary(n) => visitor.expr_ternary(n),
            Node::ExprMatch(n) => visitor.expr_match(n),
            Node::MatchArm(n) => visitor.match_arm(n),
            Node::ExprUnaryMinus(n) => visitor.expr_unary_minus(n),
            Node::ExprUnaryPlus(n) => visitor.expr_unary_plus(n),
            Node::ExprVariable(n) => visitor.expr_variable(n),
            Node::ExprYield(n) => visitor.expr_yield(n),
            Node::ExprYieldFrom(n) => visitor.expr_yield_from(n),
            Node::ExprAssign(n) => visitor.expr_assign(n),
            Node::ExprAssignReference(n) => visitor.expr_assign_reference(n),
            Node::ExprAssignBitwiseAnd(n) => visitor.expr_assign_bitwise_and(n),
            Node::ExprAssignBitwiseOr(n) => visitor.expr_assign_bitwise_or(n),
            Node::ExprAssignBitwiseXor(n) => visitor.expr_assign_bitwise_xor(n),
            Node::ExprAssignCoalesce(n) => visitor.expr_assign_coalesce(n),
            Node::ExprAssignConcat(n) => visitor.expr_assign_concat(n),
            Node::ExprAssignDiv(n) => visitor.expr_assign_div(n),
            Node::ExprAssignMinus(n) => visitor.expr_assign_minus(n),
            Node::ExprAssignMod(n) => visitor.expr_assign_mod(n),
            Node::ExprAssignMul(n) => visitor.expr_assign_mul(n),
            Node::ExprAssignPlus(n) => visitor.expr_assign_plus(n),
            Node::ExprAssignPow(n) => visitor.expr_assign_pow(n),
            Node::ExprAssignShiftLeft(n) => visitor.expr_assign_shift_left(n),
            Node::ExprAssignShiftRight(n) => visitor.expr_assign_shift_right(n),
            Node::ExprBinaryBitwiseAnd(n) => visitor.expr_binary_bitwise_and(n),
            Node::ExprBinaryBitwiseOr(n) => visitor.expr_binary_bitwise_or(n),
            Node::ExprBinaryBitwiseXor(n) => visitor.expr_binary_bitwise_xor(n),
            Node::ExprBinaryBooleanAnd(n) => visitor.expr_binary_boolean_and(n),
            Node::ExprBinaryBooleanOr(n) => visitor.expr_binary_boolean_or(n),
            Node::ExprBinaryCoalesce(n) => visitor.expr_binary_coalesce(n),
            Node::ExprBinaryPipe(n) => visitor.expr_binary_pipe(n),
            Node::ExprBinaryConcat(n) => visitor.expr_binary_concat(n),
            Node::ExprBinaryDiv(n) => visitor.expr_binary_div(n),
            Node::ExprBinaryEqual(n) => visitor.expr_binary_equal(n),
            Node::ExprBinaryGreater(n) => visitor.expr_binary_greater(n),
            Node::ExprBinaryGreaterOrEqual(n) => visitor.expr_binary_greater_or_equal(n),
            Node::ExprBinaryIdentical(n) => visitor.expr_binary_identical(n),
            Node::ExprBinaryLogicalAnd(n) => visitor.expr_binary_logical_and(n),
            Node::ExprBinaryLogicalOr(n) => visitor.expr_binary_logical_or(n),
            Node::ExprBinaryLogicalXor(n) => visitor.expr_binary_logical_xor(n),
            Node::ExprBinaryMinus(n) => visitor.expr_binary_minus(n),
            Node::ExprBinaryMod(n) => visitor.expr_binary_mod(n),
            Node::ExprBinaryMul(n) => visitor.expr_binary_mul(n),
            Node::ExprBinaryNotEqual(n) => visitor.expr_binary_not_equal(n),
            Node::ExprBinaryNotIdentical(n) => visitor.expr_binary_not_identical(n),
            Node::ExprBinaryPlus(n) => visitor.expr_binary_plus(n),
            Node::ExprBinaryPow(n) => visitor.expr_binary_pow(n),
            Node::ExprBinaryShiftLeft(n) => visitor.expr_binary_shift_left(n),
            Node::ExprBinaryShiftRight(n) => visitor.expr_binary_shift_right(n),
            Node::ExprBinarySmaller(n) => visitor.expr_binary_smaller(n),
            Node::ExprBinarySmallerOrEqual(n) => visitor.expr_binary_smaller_or_equal(n),
            Node::ExprBinarySpaceship(n) => visitor.expr_binary_spaceship(n),
            Node::ExprCastArray(n) => visitor.expr_cast_array(n),
            Node::ExprCastBool(n) => visitor.expr_cast_bool(n),
            Node::ExprCastDouble(n) => visitor.expr_cast_double(n),
            Node::ExprCastInt(n) => visitor.expr_cast_int(n),
            Node::ExprCastObject(n) => visitor.expr_cast_object(n),
            Node::ExprCastString(n) => visitor.expr_cast_string(n),
            Node::ExprCastUnset(n) => visitor.expr_cast_unset(n),
            Node::ExprCastVoid(n) => visitor.expr_cast_void(n),
            Node::ScalarDnumber(n) => visitor.scalar_dnumber(n),
            Node::ScalarEncapsed(n) => visitor.scalar_encapsed(n),
            Node::ScalarEncapsedStringPart(n) => visitor.scalar_encapsed_string_part(n),
            Node::ScalarEncapsedStringVar(n) => visitor.scalar_encapsed_string_var(n),
            Node::ScalarEncapsedStringBrackets(n) => visitor.scalar_encapsed_string_brackets(n),
            Node::ScalarHeredoc(n) => visitor.scalar_heredoc(n),
            Node::ScalarLnumber(n) => visitor.scalar_lnumber(n),
            Node::ScalarMagicConstant(n) => visitor.scalar_magic_constant(n),
            Node::ScalarString(n) => visitor.scalar_string(n),
            Node::Name(n) => visitor.name_name(n),
            Node::NameFullyQualified(n) => visitor.name_fully_qualified(n),
            Node::NameRelative(n) => visitor.name_relative(n),
            Node::NamePart(n) => visitor.name_name_part(n),
        }
    }
}

impl<'a> From<Root<'a>> for Node<'a> {
    fn from(node: Root<'a>) -> Self {
        Node::Root(Box::new(node))
    }
}

impl<'a> From<Nullable<'a>> for Node<'a> {
    fn from(node: Nullable<'a>) -> Self {
        Node::Nullable(Box::new(node))
    }
}

impl<'a> From<Union<'a>> for Node<'a> {
    fn from(node: Union<'a>) -> Self {
        Node::Union(Box::new(node))
    }
}

impl<'a> From<Intersection<'a>> for Node<'a> {
    fn from(node: Intersection<'a>) -> Self {
        Node::Intersection(Box::new(node))
    }
}

impl<'a> From<Parameter<'a>> for Node<'a> {
    fn from(node: Parameter<'a>) -> Self {
        Node::Parameter(Box::new(node))
    }
}

impl<'a> From<PropertyHook<'a>> for Node<'a> {
    fn from(node: PropertyHook<'a>) -> Self {
        Node::PropertyHook(Box::new(node))
    }
}

impl<'a> From<Identifier<'a>> for Node<'a> {
    fn from(node: Identifier<'a>) -> Self {
        Node::Identifier(Box::new(node))
    }
}

impl<'a> From<Argument<'a>> for Node<'a> {
    fn from(node: Argument<'a>) -> Self {
        Node::Argument(Box::new(node))
    }
}

impl<'a> From<Attribute<'a>> for Node<'a> {
    fn from(node: Attribute<'a>) -> Self {
        Node::Attribute(Box::new(node))
    }
}

impl<'a> From<AttributeGroup<'a>> for Node<'a> {
    fn from(node: AttributeGroup<'a>) -> Self {
        Node::AttributeGroup(Box::new(node))
    }
}

impl<'a> From<StmtBreak<'a>> for Node<'a> {
    fn from(node: StmtBreak<'a>) -> Self {
        Node::StmtBreak(Box::new(node))
    }
}

impl<'a> From<StmtCase<'a>> for Node<'a> {
    fn from(node: StmtCase<'a>) -> Self {
        Node::StmtCase(Box::new(node))
    }
}

impl<'a> From<StmtCatch<'a>> for Node<'a> {
    fn from(node: StmtCatch<'a>) -> Self {
        Node::StmtCatch(Box::new(node))
    }
}

impl<'a> From<StmtClass<'a>> for Node<'a> {
    fn from(node: StmtClass<'a>) -> Self {
        Node::StmtClass(Box::new(node))
    }
}

impl<'a> From<StmtClassConstList<'a>> for Node<'a> {
    fn from(node: StmtClassConstList<'a>) -> Self {
        Node::StmtClassConstList(Box::new(node))
    }
}

impl<'a> From<StmtClassMethod<'a>> for Node<'a> {
    fn from(node: StmtClassMethod<'a>) -> Self {
        Node::StmtClassMethod(Box::new(node))
    }
}

impl<'a> From<StmtConstList<'a>> for Node<'a> {
    fn from(node: StmtConstList<'a>) -> Self {
        Node::StmtConstList(Box::new(node))
    }
}

impl<'a> From<StmtConstant<'a>> for Node<'a> {
    fn from(node: StmtConstant<'a>) -> Self {
        Node::StmtConstant(Box::new(node))
    }
}

impl<'a> From<StmtContinue<'a>> for Node<'a> {
    fn from(node: StmtContinue<'a>) -> Self {
        Node::StmtContinue(Box::new(node))
    }
}

impl<'a> From<StmtDeclare<'a>> for Node<'a> {
    fn from(node: StmtDeclare<'a>) -> Self {
        Node::StmtDeclare(Box::new(node))
    }
}

impl<'a> From<StmtDefault<'a>> for Node<'a> {
    fn from(node: StmtDefault<'a>) -> Self {
        Node::StmtDefault(Box::new(node))
    }
}

impl<'a> From<StmtDo<'a>> for Node<'a> {
    fn from(node: StmtDo<'a>) -> Self {
        Node::StmtDo(Box::new(node))
    }
}

impl<'a> From<StmtEcho<'a>> for Node<'a> {
    fn from(node: StmtEcho<'a>) -> Self {
        Node::StmtEcho(Box::new(node))
    }
}

impl<'a> From<StmtElse<'a>> for Node<'a> {
    fn from(node: StmtElse<'a>) -> Self {
        Node::StmtElse(Box::new(node))
    }
}

impl<'a> From<StmtElseIf<'a>> for Node<'a> {
    fn from(node: StmtElseIf<'a>) -> Self {
        Node::StmtElseIf(Box::new(node))
    }
}

impl<'a> From<StmtExpression<'a>> for Node<'a> {
    fn from(node: StmtExpression<'a>) -> Self {
        Node::StmtExpression(Box::new(node))
    }
}

impl<'a> From<StmtFinally<'a>> for Node<'a> {
    fn from(node: StmtFinally<'a>) -> Self {
        Node::StmtFinally(Box::new(node))
    }
}

impl<'a> From<StmtFor<'a>> for Node<'a> {
    fn from(node: StmtFor<'a>) -> Self {
        Node::StmtFor(Box::new(node))
    }
}

impl<'a> From<StmtForeach<'a>> for Node<'a> {
    fn from(node: StmtForeach<'a>) -> Self {
        Node::StmtForeach(Box::new(node))
    }
}

impl<'a> From<StmtFunction<'a>> for Node<'a> {
    fn from(node: StmtFunction<'a>) -> Self {
        Node::StmtFunction(Box::new(node))
    }
}

impl<'a> From<StmtGlobal<'a>> for Node<'a> {
    fn from(node: StmtGlobal<'a>) -> Self {
        Node::StmtGlobal(Box::new(node))
    }
}

impl<'a> From<StmtGoto<'a>> for Node<'a> {
    fn from(node: StmtGoto<'a>) -> Self {
        Node::StmtGoto(Box::new(node))
    }
}

impl<'a> From<StmtHaltCompiler<'a>> for Node<'a> {
    fn from(node: StmtHaltCompiler<'a>) -> Self {
        Node::StmtHaltCompiler(Box::new(node))
    }
}

impl<'a> From<StmtIf<'a>> for Node<'a> {
    fn from(node: StmtIf<'a>) -> Self {
        Node::StmtIf(Box::new(node))
    }
}

impl<'a> From<StmtInlineHtml<'a>> for Node<'a> {
    fn from(node: StmtInlineHtml<'a>) -> Self {
        Node::StmtInlineHtml(Box::new(node))
    }
}

impl<'a> From<StmtEnum<'a>> for Node<'a> {
    fn from(node: StmtEnum<'a>) -> Self {
        Node::StmtEnum(Box::new(node))
    }
}

impl<'a> From<StmtEnumCase<'a>> for Node<'a> {
    fn from(node: StmtEnumCase<'a>) -> Self {
        Node::StmtEnumCase(Box::new(node))
    }
}

impl<'a> From<StmtInterface<'a>> for Node<'a> {
    fn from(node: StmtInterface<'a>) -> Self {
        Node::StmtInterface(Box::new(node))
    }
}

impl<'a> From<StmtLabel<'a>> for Node<'a> {
    fn from(node: StmtLabel<'a>) -> Self {
        Node::StmtLabel(Box::new(node))
    }
}

impl<'a> From<StmtNamespace<'a>> for Node<'a> {
    fn from(node: StmtNamespace<'a>) -> Self {
        Node::StmtNamespace(Box::new(node))
    }
}

impl<'a> From<StmtNop<'a>> for Node<'a> {
    fn from(node: StmtNop<'a>) -> Self {
        Node::StmtNop(Box::new(node))
    }
}

impl<'a> From<StmtProperty<'a>> for Node<'a> {
    fn from(node: StmtProperty<'a>) -> Self {
        Node::StmtProperty(Box::new(node))
    }
}

impl<'a> From<StmtPropertyList<'a>> for Node<'a> {
    fn from(node: StmtPropertyList<'a>) -> Self {
        Node::StmtPropertyList(Box::new(node))
    }
}

impl<'a> From<StmtReturn<'a>> for Node<'a> {
    fn from(node: StmtReturn<'a>) -> Self {
        Node::StmtReturn(Box::new(node))
    }
}

impl<'a> From<StmtStatic<'a>> for Node<'a> {
    fn from(node: StmtStatic<'a>) -> Self {
        Node::StmtStatic(Box::new(node))
    }
}

impl<'a> From<StmtStaticVar<'a>> for Node<'a> {
    fn from(node: StmtStaticVar<'a>) -> Self {
        Node::StmtStaticVar(Box::new(node))
    }
}

impl<'a> From<StmtStmtList<'a>> for Node<'a> {
    fn from(node: StmtStmtList<'a>) -> Self {
        Node::StmtStmtList(Box::new(node))
    }
}

impl<'a> From<StmtSwitch<'a>> for Node<'a> {
    fn from(node: StmtSwitch<'a>) -> Self {
        Node::StmtSwitch(Box::new(node))
    }
}

impl<'a> From<StmtThrow<'a>> for Node<'a> {
    fn from(node: StmtThrow<'a>) -> Self {
        Node::StmtThrow(Box::new(node))
    }
}

impl<'a> From<StmtTrait<'a>> for Node<'a> {
    fn from(node: StmtTrait<'a>) -> Self {
        Node::StmtTrait(Box::new(node))
    }
}

impl<'a> From<StmtTraitUse<'a>> for Node<'a> {
    fn from(node: StmtTraitUse<'a>) -> Self {
        Node::StmtTraitUse(Box::new(node))
    }
}

impl<'a> From<StmtTraitUseAlias<'a>> for Node<'a> {
    fn from(node: StmtTraitUseAlias<'a>) -> Self {
        Node::StmtTraitUseAlias(Box::new(node))
    }
}

impl<'a> From<StmtTraitUsePrecedence<'a>> for Node<'a> {
    fn from(node: StmtTraitUsePrecedence<'a>) -> Self {
        Node::StmtTraitUsePrecedence(Box::new(node))
    }
}

impl<'a> From<StmtTry<'a>> for Node<'a> {
    fn from(node: StmtTry<'a>) -> Self {
        Node::StmtTry(Box::new(node))
    }
}

impl<'a> From<StmtUnset<'a>> for Node<'a> {
    fn from(node: StmtUnset<'a>) -> Self {
        Node::StmtUnset(Box::new(node))
    }
}

impl<'a> From<StmtUseList<'a>> for Node<'a> {
    fn from(node: StmtUseList<'a>) -> Self {
        Node::StmtUseList(Box::new(node))
    }
}

impl<'a> From<StmtGroupUseList<'a>> for Node<'a> {
    fn from(node: StmtGroupUseList<'a>) -> Self {
        Node::StmtGroupUseList(Box::new(node))
    }
}

impl<'a> From<StmtUse<'a>> for Node<'a> {
    fn from(node: StmtUse<'a>) -> Self {
        Node::StmtUse(Box::new(node))
    }
}

impl<'a> From<StmtWhile<'a>> for Node<'a> {
    fn from(node: StmtWhile<'a>) -> Self {
        Node::StmtWhile(Box::new(node))
    }
}

impl<'a> From<ExprArray<'a>> for Node<'a> {
    fn from(node: ExprArray<'a>) -> Self {
        Node::ExprArray(Box::new(node))
    }
}

impl<'a> From<ExprArrayDimFetch<'a>> for Node<'a> {
    fn from(node: ExprArrayDimFetch<'a>) -> Self {
        Node::ExprArrayDimFetch(Box::new(node))
    }
}

impl<'a> From<ExprArrayItem<'a>> for Node<'a> {
    fn from(node: ExprArrayItem<'a>) -> Self {
        Node::ExprArrayItem(Box::new(node))
    }
}

impl<'a> From<ExprArrowFunction<'a>> for Node<'a> {
    fn from(node: ExprArrowFunction<'a>) -> Self {
        Node::ExprArrowFunction(Box::new(node))
    }
}

impl<'a> From<ExprBrackets<'a>> for Node<'a> {
    fn from(node: ExprBrackets<'a>) -> Self {
        Node::ExprBrackets(Box::new(node))
    }
}

impl<'a> From<ExprBitwiseNot<'a>> for Node<'a> {
    fn from(node: ExprBitwiseNot<'a>) -> Self {
        Node::ExprBitwiseNot(Box::new(node))
    }
}

impl<'a> From<ExprBooleanNot<'a>> for Node<'a> {
    fn from(node: ExprBooleanNot<'a>) -> Self {
        Node::ExprBooleanNot(Box::new(node))
    }
}

impl<'a> From<ExprClassConstFetch<'a>> for Node<'a> {
    fn from(node: ExprClassConstFetch<'a>) -> Self {
        Node::ExprClassConstFetch(Box::new(node))
    }
}

impl<'a> From<ExprClone<'a>> for Node<'a> {
    fn from(node: ExprClone<'a>) -> Self {
        Node::ExprClone(Box::new(node))
    }
}

impl<'a> From<ExprThrow<'a>> for Node<'a> {
    fn from(node: ExprThrow<'a>) -> Self {
        Node::ExprThrow(Box::new(node))
    }
}

impl<'a> From<ExprClosure<'a>> for Node<'a> {
    fn from(node: ExprClosure<'a>) -> Self {
        Node::ExprClosure(Box::new(node))
    }
}

impl<'a> From<ExprClosureUse<'a>> for Node<'a> {
    fn from(node: ExprClosureUse<'a>) -> Self {
        Node::ExprClosureUse(Box::new(node))
    }
}

impl<'a> From<ExprConstFetch<'a>> for Node<'a> {
    fn from(node: ExprConstFetch<'a>) -> Self {
        Node::ExprConstFetch(Box::new(node))
    }
}

impl<'a> From<ExprEmpty<'a>> for Node<'a> {
    fn from(node: ExprEmpty<'a>) -> Self {
        Node::ExprEmpty(Box::new(node))
    }
}

impl<'a> From<ExprErrorSuppress<'a>> for Node<'a> {
    fn from(node: ExprErrorSuppress<'a>) -> Self {
        Node::ExprErrorSuppress(Box::new(node))
    }
}

impl<'a> From<ExprEval<'a>> for Node<'a> {
    fn from(node: ExprEval<'a>) -> Self {
        Node::ExprEval(Box::new(node))
    }
}

impl<'a> From<ExprExit<'a>> for Node<'a> {
    fn from(node: ExprExit<'a>) -> Self {
        Node::ExprExit(Box::new(node))
    }
}

impl<'a> From<ExprFunctionCall<'a>> for Node<'a> {
    fn from(node: ExprFunctionCall<'a>) -> Self {
        Node::ExprFunctionCall(Box::new(node))
    }
}

impl<'a> From<ExprInclude<'a>> for Node<'a> {
    fn from(node: ExprInclude<'a>) -> Self {
        Node::ExprInclude(Box::new(node))
    }
}

impl<'a> From<ExprIncludeOnce<'a>> for Node<'a> {
    fn from(node: ExprIncludeOnce<'a>) -> Self {
        Node::ExprIncludeOnce(Box::new(node))
    }
}

impl<'a> From<ExprInstanceOf<'a>> for Node<'a> {
    fn from(node: ExprInstanceOf<'a>) -> Self {
        Node::ExprInstanceOf(Box::new(node))
    }
}

impl<'a> From<ExprIsset<'a>> for Node<'a> {
    fn from(node: ExprIsset<'a>) -> Self {
        Node::ExprIsset(Box::new(node))
    }
}

impl<'a> From<ExprList<'a>> for Node<'a> {
    fn from(node: ExprList<'a>) -> Self {
        Node::ExprList(Box::new(node))
    }
}

impl<'a> From<ExprMethodCall<'a>> for Node<'a> {
    fn from(node: ExprMethodCall<'a>) -> Self {
        Node::ExprMethodCall(Box::new(node))
    }
}

impl<'a> From<ExprNullsafeMethodCall<'a>> for Node<'a> {
    fn from(node: ExprNullsafeMethodCall<'a>) -> Self {
        Node::ExprNullsafeMethodCall(Box::new(node))
    }
}

impl<'a> From<ExprNullsafePropertyFetch<'a>> for Node<'a> {
    fn from(node: ExprNullsafePropertyFetch<'a>) -> Self {
        Node::ExprNullsafePropertyFetch(Box::new(node))
    }
}

impl<'a> From<ExprNew<'a>> for Node<'a> {
    fn from(node: ExprNew<'a>) -> Self {
        Node::ExprNew(Box::new(node))
    }
}

impl<'a> From<ExprPostDec<'a>> for Node<'a> {
    fn from(node: ExprPostDec<'a>) -> Self {
        Node::ExprPostDec(Box::new(node))
    }
}

impl<'a> From<ExprPostInc<'a>> for Node<'a> {
    fn from(node: ExprPostInc<'a>) -> Self {
        Node::ExprPostInc(Box::new(node))
    }
}

impl<'a> From<ExprPreDec<'a>> for Node<'a> {
    fn from(node: ExprPreDec<'a>) -> Self {
        Node::ExprPreDec(Box::new(node))
    }
}

impl<'a> From<ExprPreInc<'a>> for Node<'a> {
    fn from(node: ExprPreInc<'a>) -> Self {
        Node::ExprPreInc(Box::new(node))
    }
}

impl<'a> From<ExprPrint<'a>> for Node<'a> {
    fn from(node: ExprPrint<'a>) -> Self {
        Node::ExprPrint(Box::new(node))
    }
}

impl<'a> From<ExprPropertyFetch<'a>> for Node<'a> {
    fn from(node: ExprPropertyFetch<'a>) -> Self {
        Node::ExprPropertyFetch(Box::new(node))
    }
}

impl<'a> From<ExprRequire<'a>> for Node<'a> {
    fn from(node: ExprRequire<'a>) -> Self {
        Node::ExprRequire(Box::new(node))
    }
}

impl<'a> From<ExprRequireOnce<'a>> for Node<'a> {
    fn from(node: ExprRequireOnce<'a>) -> Self {
        Node::ExprRequireOnce(Box::new(node))
    }
}

impl<'a> From<ExprShellExec<'a>> for Node<'a> {
    fn from(node: ExprShellExec<'a>) -> Self {
        Node::ExprShellExec(Box::new(node))
    }
}

impl<'a> From<ExprStaticCall<'a>> for Node<'a> {
    fn from(node: ExprStaticCall<'a>) -> Self {
        Node::ExprStaticCall(Box::new(node))
    }
}

impl<'a> From<ExprStaticPropertyFetch<'a>> for Node<'a> {
    fn from(node: ExprStaticPropertyFetch<'a>) -> Self {
        Node::ExprStaticPropertyFetch(Box::new(node))
    }
}

impl<'a> From<ExprTernary<'a>> for Node<'a> {
    fn from(node: ExprTernary<'a>) -> Self {
        Node::ExprTernary(Box::new(node))
    }
}

impl<'a> From<ExprMatch<'a>> for Node<'a> {
    fn from(node: ExprMatch<'a>) -> Self {
        Node::ExprMatch(Box::new(node))
    }
}

impl<'a> From<MatchArm<'a>> for Node<'a> {
    fn from(node: MatchArm<'a>) -> Self {
        Node::MatchArm(Box::new(node))
    }
}

impl<'a> From<ExprUnaryMinus<'a>> for Node<'a> {
    fn from(node: ExprUnaryMinus<'a>) -> Self {
        Node::ExprUnaryMinus(Box::new(node))
    }
}

impl<'a> From<ExprUnaryPlus<'a>> for Node<'a> {
    fn from(node: ExprUnaryPlus<'a>) -> Self {
        Node::ExprUnaryPlus(Box::new(node))
    }
}

impl<'a> From<ExprVariable<'a>> for Node<'a> {
    fn from(node: ExprVariable<'a>) -> Self {
        Node::ExprVariable(Box::new(node))
    }
}

impl<'a> From<ExprYield<'a>> for Node<'a> {
    fn from(node: ExprYield<'a>) -> Self {
        Node::ExprYield(Box::new(node))
    }
}

impl<'a> From<ExprYieldFrom<'a>> for Node<'a> {
    fn from(node: ExprYieldFrom<'a>) -> Self {
        Node::ExprYieldFrom(Box::new(node))
    }
}

impl<'a> From<ExprAssign<'a>> for Node<'a> {
    fn from(node: ExprAssign<'a>) -> Self {
        Node::ExprAssign(Box::new(node))
    }
}

impl<'a> From<ExprAssignReference<'a>> for Node<'a> {
    fn from(node: ExprAssignReference<'a>) -> Self {
        Node::ExprAssignReference(Box::new(node))
    }
}

impl<'a> From<ExprAssignBitwiseAnd<'a>> for Node<'a> {
    fn from(node: ExprAssignBitwiseAnd<'a>) -> Self {
        Node::ExprAssignBitwiseAnd(Box::new(node))
    }
}

impl<'a> From<ExprAssignBitwiseOr<'a>> for Node<'a> {
    fn from(node: ExprAssignBitwiseOr<'a>) -> Self {
        Node::ExprAssignBitwiseOr(Box::new(node))
    }
}

impl<'a> From<ExprAssignBitwiseXor<'a>> for Node<'a> {
    fn from(node: ExprAssignBitwiseXor<'a>) -> Self {
        Node::ExprAssignBitwiseXor(Box::new(node))
    }
}

impl<'a> From<ExprAssignCoalesce<'a>> for Node<'a> {
    fn from(node: ExprAssignCoalesce<'a>) -> Self {
        Node::ExprAssignCoalesce(Box::new(node))
    }
}

impl<'a> From<ExprAssignConcat<'a>> for Node<'a> {
    fn from(node: ExprAssignConcat<'a>) -> Self {
        Node::ExprAssignConcat(Box::new(node))
    }
}

impl<'a> From<ExprAssignDiv<'a>> for Node<'a> {
    fn from(node: ExprAssignDiv<'a>) -> Self {
        Node::ExprAssignDiv(Box::new(node))
    }
}

impl<'a> From<ExprAssignMinus<'a>> for Node<'a> {
    fn from(node: ExprAssignMinus<'a>) -> Self {
        Node::ExprAssignMinus(Box::new(node))
    }
}

impl<'a> From<ExprAssignMod<'a>> for Node<'a> {
    fn from(node: ExprAssignMod<'a>) -> Self {
        Node::ExprAssignMod(Box::new(node))
    }
}

impl<'a> From<ExprAssignMul<'a>> for Node<'a> {
    fn from(node: ExprAssignMul<'a>) -> Self {
        Node::ExprAssignMul(Box::new(node))
    }
}

impl<'a> From<ExprAssignPlus<'a>> for Node<'a> {
    fn from(node: ExprAssignPlus<'a>) -> Self {
        Node::ExprAssignPlus(Box::new(node))
    }
}

impl<'a> From<ExprAssignPow<'a>> for Node<'a> {
    fn from(node: ExprAssignPow<'a>) -> Self {
        Node::ExprAssignPow(Box::new(node))
    }
}

impl<'a> From<ExprAssignShiftLeft<'a>> for Node<'a> {
    fn from(node: ExprAssignShiftLeft<'a>) -> Self {
        Node::ExprAssignShiftLeft(Box::new(node))
    }
}

impl<'a> From<ExprAssignShiftRight<'a>> for Node<'a> {
    fn from(node: ExprAssignShiftRight<'a>) -> Self {
        Node::ExprAssignShiftRight(Box::new(node))
    }
}

impl<'a> From<ExprBinaryBitwiseAnd<'a>> for Node<'a> {
    fn from(node: ExprBinaryBitwiseAnd<'a>) -> Self {
        Node::ExprBinaryBitwiseAnd(Box::new(node))
    }
}

impl<'a> From<ExprBinaryBitwiseOr<'a>> for Node<'a> {
    fn from(node: ExprBinaryBitwiseOr<'a>) -> Self {
        Node::ExprBinaryBitwiseOr(Box::new(node))
    }
}

impl<'a> From<ExprBinaryBitwiseXor<'a>> for Node<'a> {
    fn from(node: ExprBinaryBitwiseXor<'a>) -> Self {
        Node::ExprBinaryBitwiseXor(Box::new(node))
    }
}

impl<'a> From<ExprBinaryBooleanAnd<'a>> for Node<'a> {
    fn from(node: ExprBinaryBooleanAnd<'a>) -> Self {
        Node::ExprBinaryBooleanAnd(Box::new(node))
    }
}

impl<'a> From<ExprBinaryBooleanOr<'a>> for Node<'a> {
    fn from(node: ExprBinaryBooleanOr<'a>) -> Self {
        Node::ExprBinaryBooleanOr(Box::new(node))
    }
}

impl<'a> From<ExprBinaryCoalesce<'a>> for Node<'a> {
    fn from(node: ExprBinaryCoalesce<'a>) -> Self {
        Node::ExprBinaryCoalesce(Box::new(node))
    }
}

impl<'a> From<ExprBinaryPipe<'a>> for Node<'a> {
    fn from(node: ExprBinaryPipe<'a>) -> Self {
        Node::ExprBinaryPipe(Box::new(node))
    }
}

impl<'a> From<ExprBinaryConcat<'a>> for Node<'a> {
    fn from(node: ExprBinaryConcat<'a>) -> Self {
        Node::ExprBinaryConcat(Box::new(node))
    }
}

impl<'a> From<ExprBinaryDiv<'a>> for Node<'a> {
    fn from(node: ExprBinaryDiv<'a>) -> Self {
        Node::ExprBinaryDiv(Box::new(node))
    }
}

impl<'a> From<ExprBinaryEqual<'a>> for Node<'a> {
    fn from(node: ExprBinaryEqual<'a>) -> Self {
        Node::ExprBinaryEqual(Box::new(node))
    }
}

impl<'a> From<ExprBinaryGreater<'a>> for Node<'a> {
    fn from(node: ExprBinaryGreater<'a>) -> Self {
        Node::ExprBinaryGreater(Box::new(node))
    }
}

impl<'a> From<ExprBinaryGreaterOrEqual<'a>> for Node<'a> {
    fn from(node: ExprBinaryGreaterOrEqual<'a>) -> Self {
        Node::ExprBinaryGreaterOrEqual(Box::new(node))
    }
}

impl<'a> From<ExprBinaryIdentical<'a>> for Node<'a> {
    fn from(node: ExprBinaryIdentical<'a>) -> Self {
        Node::ExprBinaryIdentical(Box::new(node))
    }
}

impl<'a> From<ExprBinaryLogicalAnd<'a>> for Node<'a> {
    fn from(node: ExprBinaryLogicalAnd<'a>) -> Self {
        Node::ExprBinaryLogicalAnd(Box::new(node))
    }
}

impl<'a> From<ExprBinaryLogicalOr<'a>> for Node<'a> {
    fn from(node: ExprBinaryLogicalOr<'a>) -> Self {
        Node::ExprBinaryLogicalOr(Box::new(node))
    }
}

impl<'a> From<ExprBinaryLogicalXor<'a>> for Node<'a> {
    fn from(node: ExprBinaryLogicalXor<'a>) -> Self {
        Node::ExprBinaryLogicalXor(Box::new(node))
    }
}

impl<'a> From<ExprBinaryMinus<'a>> for Node<'a> {
    fn from(node: ExprBinaryMinus<'a>) -> Self {
        Node::ExprBinaryMinus(Box::new(node))
    }
}

impl<'a> From<ExprBinaryMod<'a>> for Node<'a> {
    fn from(node: ExprBinaryMod<'a>) -> Self {
        Node::ExprBinaryMod(Box::new(node))
    }
}

impl<'a> From<ExprBinaryMul<'a>> for Node<'a> {
    fn from(node: ExprBinaryMul<'a>) -> Self {
        Node::ExprBinaryMul(Box::new(node))
    }
}

impl<'a> From<ExprBinaryNotEqual<'a>> for Node<'a> {
    fn from(node: ExprBinaryNotEqual<'a>) -> Self {
        Node::ExprBinaryNotEqual(Box::new(node))
    }
}

impl<'a> From<ExprBinaryNotIdentical<'a>> for Node<'a> {
    fn from(node: ExprBinaryNotIdentical<'a>) -> Self {
        Node::ExprBinaryNotIdentical(Box::new(node))
    }
}

impl<'a> From<ExprBinaryPlus<'a>> for Node<'a> {
    fn from(node: ExprBinaryPlus<'a>) -> Self {
        Node::ExprBinaryPlus(Box::new(node))
    }
}

impl<'a> From<ExprBinaryPow<'a>> for Node<'a> {
    fn from(node: ExprBinaryPow<'a>) -> Self {
        Node::ExprBinaryPow(Box::new(node))
    }
}

impl<'a> From<ExprBinaryShiftLeft<'a>> for Node<'a> {
    fn from(node: ExprBinaryShiftLeft<'a>) -> Self {
        Node::ExprBinaryShiftLeft(Box::new(node))
    }
}

impl<'a> From<ExprBinaryShiftRight<'a>> for Node<'a> {
    fn from(node: ExprBinaryShiftRight<'a>) -> Self {
        Node::ExprBinaryShiftRight(Box::new(node))
    }
}

impl<'a> From<ExprBinarySmaller<'a>> for Node<'a> {
    fn from(node: ExprBinarySmaller<'a>) -> Self {
        Node::ExprBinarySmaller(Box::new(node))
    }
}

impl<'a> From<ExprBinarySmallerOrEqual<'a>> for Node<'a> {
    fn from(node: ExprBinarySmallerOrEqual<'a>) -> Self {
        Node::ExprBinarySmallerOrEqual(Box::new(node))
    }
}

impl<'a> From<ExprBinarySpaceship<'a>> for Node<'a> {
    fn from(node: ExprBinarySpaceship<'a>) -> Self {
        Node::ExprBinarySpaceship(Box::new(node))
    }
}

impl<'a> From<ExprCastArray<'a>> for Node<'a> {
    fn from(node: ExprCastArray<'a>) -> Self {
        Node::ExprCastArray(Box::new(node))
    }
}

impl<'a> From<ExprCastBool<'a>> for Node<'a> {
    fn from(node: ExprCastBool<'a>) -> Self {
        Node::ExprCastBool(Box::new(node))
    }
}

impl<'a> From<ExprCastDouble<'a>> for Node<'a> {
    fn from(node: ExprCastDouble<'a>) -> Self {
        Node::ExprCastDouble(Box::new(node))
    }
}

impl<'a> From<ExprCastInt<'a>> for Node<'a> {
    fn from(node: ExprCastInt<'a>) -> Self {
        Node::ExprCastInt(Box::new(node))
    }
}

impl<'a> From<ExprCastObject<'a>> for Node<'a> {
    fn from(node: ExprCastObject<'a>) -> Self {
        Node::ExprCastObject(Box::new(node))
    }
}

impl<'a> From<ExprCastString<'a>> for Node<'a> {
    fn from(node: ExprCastString<'a>) -> Self {
        Node::ExprCastString(Box::new(node))
    }
}

impl<'a> From<ExprCastUnset<'a>> for Node<'a> {
    fn from(node: ExprCastUnset<'a>) -> Self {
        Node::ExprCastUnset(Box::new(node))
    }
}

impl<'a> From<ExprCastVoid<'a>> for Node<'a> {
    fn from(node: ExprCastVoid<'a>) -> Self {
        Node::ExprCastVoid(Box::new(node))
    }
}

impl<'a> From<ScalarDnumber<'a>> for Node<'a> {
    fn from(node: ScalarDnumber<'a>) -> Self {
        Node::ScalarDnumber(Box::new(node))
    }
}

impl<'a> From<ScalarEncapsed<'a>> for Node<'a> {
    fn from(node: ScalarEncapsed<'a>) -> Self {
        Node::ScalarEncapsed(Box::new(node))
    }
}

impl<'a> From<ScalarEncapsedStringPart<'a>> for Node<'a> {
    fn from(node: ScalarEncapsedStringPart<'a>) -> Self {
        Node::ScalarEncapsedStringPart(Box::new(node))
    }
}

impl<'a> From<ScalarEncapsedStringVar<'a>> for Node<'a> {
    fn from(node: ScalarEncapsedStringVar<'a>) -> Self {
        Node::ScalarEncapsedStringVar(Box::new(node))
    }
}

impl<'a> From<ScalarEncapsedStringBrackets<'a>> for Node<'a> {
    fn from(node: ScalarEncapsedStringBrackets<'a>) -> Self {
        Node::ScalarEncapsedStringBrackets(Box::new(node))
    }
}

impl<'a> From<ScalarHeredoc<'a>> for Node<'a> {
    fn from(node: ScalarHeredoc<'a>) -> Self {
        Node::ScalarHeredoc(Box::new(node))
    }
}

impl<'a> From<ScalarLnumber<'a>> for Node<'a> {
    fn from(node: ScalarLnumber<'a>) -> Self {
        Node::ScalarLnumber(Box::new(node))
    }
}

impl<'a> From<ScalarMagicConstant<'a>> for Node<'a> {
    fn from(node: ScalarMagicConstant<'a>) -> Self {
        Node::ScalarMagicConstant(Box::new(node))
    }
}

impl<'a> From<ScalarString<'a>> for Node<'a> {
    fn from(node: ScalarString<'a>) -> Self {
        Node::ScalarString(Box::new(node))
    }
}

impl<'a> From<Name<'a>> for Node<'a> {
    fn from(node: Name<'a>) -> Self {
        Node::Name(Box::new(node))
    }
}

impl<'a> From<NameFullyQualified<'a>> for Node<'a> {
    fn from(node: NameFullyQualified<'a>) -> Self {
        Node::NameFullyQualified(Box::new(node))
    }
}

impl<'a> From<NameRelative<'a>> for Node<'a> {
    fn from(node: NameRelative<'a>) -> Self {
        Node::NameRelative(Box::new(node))
    }
}

impl<'a> From<NamePart<'a>> for Node<'a> {
    fn from(node: NamePart<'a>) -> Self {
        Node::NamePart(Box::new(node))
    }
}
