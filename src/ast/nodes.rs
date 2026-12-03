// Generated from the Go AST definitions; do not edit by hand.

use crate::ast::{Arena, Attributes, IntoNode, Vec};
use crate::position::Position;
use crate::token::{Bytes, Token};

/// Root node
#[derive(Debug, Default)]
pub struct Root<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub stmts: Option<Vec<'a, Node<'a>>>,
    pub end_tkn: Option<&'a Token<'a>>,
}

/// Nullable node
#[derive(Debug, Default)]
pub struct Nullable<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub question_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// Union node holds a union type such as `int|string`, its member types
/// separated by `|`.
#[derive(Debug, Default)]
pub struct Union<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub types: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
}

/// Intersection node holds an intersection type such as `Countable&Traversable`,
/// its member types separated by `&`. In a DNF type the intersection is wrapped
/// in parentheses, e.g. `(A&B)|C`; the parenthesis tokens are then set.
#[derive(Debug, Default)]
pub struct Intersection<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub types: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
}

/// Parameter node
#[derive(Debug, Default)]
pub struct Parameter<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<'a, Node<'a>>>,
    pub modifiers: Option<Vec<'a, Node<'a>>>,
    pub r#type: Option<Node<'a>>,
    pub ampersand_tkn: Option<&'a Token<'a>>,
    pub variadic_tkn: Option<&'a Token<'a>>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub default_value: Option<Node<'a>>,
    /// OpenCurlyBracketTkn, Hooks and CloseCurlyBracketTkn hold the property
    /// hooks of a constructor-promoted parameter; Hooks is nil when it has none.
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub hooks: Option<Vec<'a, Node<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// PropertyHook node: a `get` or `set` hook of a property. The body is either
/// Stmt (a statement list), DoubleArrowTkn and Expr closed by SemiColonTkn, or
/// a lone SemiColonTkn for an abstract hook.
#[derive(Debug, Default)]
pub struct PropertyHook<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<'a, Node<'a>>>,
    pub modifiers: Option<Vec<'a, Node<'a>>>,
    pub ampersand_tkn: Option<&'a Token<'a>>,
    pub name: Option<Node<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub params: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub double_arrow_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub stmt: Option<Node<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// Identifier node
#[derive(Debug, Default)]
pub struct Identifier<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub identifier_tkn: Option<&'a Token<'a>>,
    pub value: Option<Bytes<'a>>,
}

/// Argument node
/// Argument is one call argument. A placeholder of partial function application
/// (`?`, `name: ?`, or a bare `...`) has no Expr: PlaceholderTkn or VariadicTkn is set.
#[derive(Debug, Default)]
pub struct Argument<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub name: Option<Node<'a>>,
    pub colon_tkn: Option<&'a Token<'a>>,
    pub variadic_tkn: Option<&'a Token<'a>>,
    pub placeholder_tkn: Option<&'a Token<'a>>,
    pub ampersand_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// Attribute node
#[derive(Debug, Default)]
pub struct Attribute<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub name: Option<Node<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub args: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
}

/// AttributeGroup node
#[derive(Debug, Default)]
pub struct AttributeGroup<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub open_attribute_tkn: Option<&'a Token<'a>>,
    pub attrs: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_attribute_tkn: Option<&'a Token<'a>>,
}

/// StmtBreak node
#[derive(Debug, Default)]
pub struct StmtBreak<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub break_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtCase node
#[derive(Debug, Default)]
pub struct StmtCase<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub case_tkn: Option<&'a Token<'a>>,
    pub cond: Option<Node<'a>>,
    pub case_separator_tkn: Option<&'a Token<'a>>,
    pub stmts: Option<Vec<'a, Node<'a>>>,
}

/// StmtCatch node
#[derive(Debug, Default)]
pub struct StmtCatch<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub catch_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub types: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub var: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub stmts: Option<Vec<'a, Node<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// StmtClass node
#[derive(Debug, Default)]
pub struct StmtClass<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<'a, Node<'a>>>,
    pub modifiers: Option<Vec<'a, Node<'a>>>,
    pub class_tkn: Option<&'a Token<'a>>,
    pub name: Option<Node<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub args: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub extends_tkn: Option<&'a Token<'a>>,
    pub extends: Option<Node<'a>>,
    pub implements_tkn: Option<&'a Token<'a>>,
    pub implements: Option<Vec<'a, Node<'a>>>,
    pub implements_separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub stmts: Option<Vec<'a, Node<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// StmtClassConstList node
#[derive(Debug, Default)]
pub struct StmtClassConstList<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<'a, Node<'a>>>,
    pub modifiers: Option<Vec<'a, Node<'a>>>,
    pub const_tkn: Option<&'a Token<'a>>,
    pub r#type: Option<Node<'a>>,
    pub consts: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtClassMethod node
#[derive(Debug, Default)]
pub struct StmtClassMethod<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<'a, Node<'a>>>,
    pub modifiers: Option<Vec<'a, Node<'a>>>,
    pub function_tkn: Option<&'a Token<'a>>,
    pub ampersand_tkn: Option<&'a Token<'a>>,
    pub name: Option<Node<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub params: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub colon_tkn: Option<&'a Token<'a>>,
    pub return_type: Option<Node<'a>>,
    pub stmt: Option<Node<'a>>,
}

/// StmtConstList node
#[derive(Debug, Default)]
pub struct StmtConstList<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub const_tkn: Option<&'a Token<'a>>,
    pub consts: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtConstant node
#[derive(Debug, Default)]
pub struct StmtConstant<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub name: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// StmtContinue node
#[derive(Debug, Default)]
pub struct StmtContinue<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub continue_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtDeclare node
#[derive(Debug, Default)]
pub struct StmtDeclare<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub declare_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub consts: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub colon_tkn: Option<&'a Token<'a>>,
    pub stmt: Option<Node<'a>>,
    pub end_declare_tkn: Option<&'a Token<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtDefault node
#[derive(Debug, Default)]
pub struct StmtDefault<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub default_tkn: Option<&'a Token<'a>>,
    pub case_separator_tkn: Option<&'a Token<'a>>,
    pub stmts: Option<Vec<'a, Node<'a>>>,
}

/// StmtDo node
#[derive(Debug, Default)]
pub struct StmtDo<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub do_tkn: Option<&'a Token<'a>>,
    pub stmt: Option<Node<'a>>,
    pub while_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub cond: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtEcho node
#[derive(Debug, Default)]
pub struct StmtEcho<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub echo_tkn: Option<&'a Token<'a>>,
    pub exprs: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtElse node
#[derive(Debug, Default)]
pub struct StmtElse<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub else_tkn: Option<&'a Token<'a>>,
    pub colon_tkn: Option<&'a Token<'a>>,
    pub stmt: Option<Node<'a>>,
}

/// StmtElseIf node
#[derive(Debug, Default)]
pub struct StmtElseIf<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub else_if_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub cond: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub colon_tkn: Option<&'a Token<'a>>,
    pub stmt: Option<Node<'a>>,
}

/// StmtExpression node
#[derive(Debug, Default)]
pub struct StmtExpression<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub expr: Option<Node<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtFinally node
#[derive(Debug, Default)]
pub struct StmtFinally<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub finally_tkn: Option<&'a Token<'a>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub stmts: Option<Vec<'a, Node<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// StmtFor node
#[derive(Debug, Default)]
pub struct StmtFor<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub for_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub init: Option<Vec<'a, Node<'a>>>,
    pub init_separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub init_semi_colon_tkn: Option<&'a Token<'a>>,
    pub cond: Option<Vec<'a, Node<'a>>>,
    pub cond_separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub cond_semi_colon_tkn: Option<&'a Token<'a>>,
    pub r#loop: Option<Vec<'a, Node<'a>>>,
    pub loop_separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub colon_tkn: Option<&'a Token<'a>>,
    pub stmt: Option<Node<'a>>,
    pub end_for_tkn: Option<&'a Token<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtForeach node
#[derive(Debug, Default)]
pub struct StmtForeach<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub foreach_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub as_tkn: Option<&'a Token<'a>>,
    pub key: Option<Node<'a>>,
    pub double_arrow_tkn: Option<&'a Token<'a>>,
    pub ampersand_tkn: Option<&'a Token<'a>>,
    pub var: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub colon_tkn: Option<&'a Token<'a>>,
    pub stmt: Option<Node<'a>>,
    pub end_foreach_tkn: Option<&'a Token<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtFunction node
#[derive(Debug, Default)]
pub struct StmtFunction<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<'a, Node<'a>>>,
    pub function_tkn: Option<&'a Token<'a>>,
    pub ampersand_tkn: Option<&'a Token<'a>>,
    pub name: Option<Node<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub params: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub colon_tkn: Option<&'a Token<'a>>,
    pub return_type: Option<Node<'a>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub stmts: Option<Vec<'a, Node<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// StmtGlobal node
#[derive(Debug, Default)]
pub struct StmtGlobal<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub global_tkn: Option<&'a Token<'a>>,
    pub vars: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtGoto node
#[derive(Debug, Default)]
pub struct StmtGoto<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub goto_tkn: Option<&'a Token<'a>>,
    pub label: Option<Node<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtHaltCompiler node
#[derive(Debug, Default)]
pub struct StmtHaltCompiler<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub halt_compiler_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtIf node
#[derive(Debug, Default)]
pub struct StmtIf<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub if_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub cond: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub colon_tkn: Option<&'a Token<'a>>,
    pub stmt: Option<Node<'a>>,
    pub else_if: Option<Vec<'a, Node<'a>>>,
    pub r#else: Option<Node<'a>>,
    pub end_if_tkn: Option<&'a Token<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtInlineHtml node
#[derive(Debug, Default)]
pub struct StmtInlineHtml<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub inline_html_tkn: Option<&'a Token<'a>>,
    pub value: Option<Bytes<'a>>,
}

/// StmtEnum node holds an enum declaration, optionally backed by a scalar type.
#[derive(Debug, Default)]
pub struct StmtEnum<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<'a, Node<'a>>>,
    pub enum_tkn: Option<&'a Token<'a>>,
    pub name: Option<Node<'a>>,
    pub colon_tkn: Option<&'a Token<'a>>,
    pub r#type: Option<Node<'a>>,
    pub implements_tkn: Option<&'a Token<'a>>,
    pub implements: Option<Vec<'a, Node<'a>>>,
    pub implements_separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub stmts: Option<Vec<'a, Node<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// StmtEnumCase node holds one `case` of an enum, with a value when the enum is
/// backed.
#[derive(Debug, Default)]
pub struct StmtEnumCase<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<'a, Node<'a>>>,
    pub case_tkn: Option<&'a Token<'a>>,
    pub name: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtInterface node
#[derive(Debug, Default)]
pub struct StmtInterface<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<'a, Node<'a>>>,
    pub interface_tkn: Option<&'a Token<'a>>,
    pub name: Option<Node<'a>>,
    pub extends_tkn: Option<&'a Token<'a>>,
    pub extends: Option<Vec<'a, Node<'a>>>,
    pub extends_separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub stmts: Option<Vec<'a, Node<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// StmtLabel node
#[derive(Debug, Default)]
pub struct StmtLabel<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub name: Option<Node<'a>>,
    pub colon_tkn: Option<&'a Token<'a>>,
}

/// StmtNamespace node
#[derive(Debug, Default)]
pub struct StmtNamespace<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub ns_tkn: Option<&'a Token<'a>>,
    pub name: Option<Node<'a>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub stmts: Option<Vec<'a, Node<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtNop node
#[derive(Debug, Default)]
pub struct StmtNop<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtProperty node
#[derive(Debug, Default)]
pub struct StmtProperty<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// StmtPropertyList node
#[derive(Debug, Default)]
pub struct StmtPropertyList<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<'a, Node<'a>>>,
    pub modifiers: Option<Vec<'a, Node<'a>>>,
    pub r#type: Option<Node<'a>>,
    pub props: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
    /// OpenCurlyBracketTkn, Hooks and CloseCurlyBracketTkn hold the property
    /// hooks; Hooks is nil for a plain property list, which ends in SemiColonTkn.
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub hooks: Option<Vec<'a, Node<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// StmtReturn node
#[derive(Debug, Default)]
pub struct StmtReturn<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub return_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtStatic node
#[derive(Debug, Default)]
pub struct StmtStatic<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub static_tkn: Option<&'a Token<'a>>,
    pub vars: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtStaticVar node
#[derive(Debug, Default)]
pub struct StmtStaticVar<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// StmtStmtList node
#[derive(Debug, Default)]
pub struct StmtStmtList<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub stmts: Option<Vec<'a, Node<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// StmtSwitch node
#[derive(Debug, Default)]
pub struct StmtSwitch<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub switch_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub cond: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub colon_tkn: Option<&'a Token<'a>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub case_separator_tkn: Option<&'a Token<'a>>,
    pub cases: Option<Vec<'a, Node<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub end_switch_tkn: Option<&'a Token<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtThrow node
#[derive(Debug, Default)]
pub struct StmtThrow<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub throw_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtTrait node
#[derive(Debug, Default)]
pub struct StmtTrait<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<'a, Node<'a>>>,
    pub trait_tkn: Option<&'a Token<'a>>,
    pub name: Option<Node<'a>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub stmts: Option<Vec<'a, Node<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// StmtTraitUse node
#[derive(Debug, Default)]
pub struct StmtTraitUse<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub use_tkn: Option<&'a Token<'a>>,
    pub traits: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub adaptations: Option<Vec<'a, Node<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtTraitUseAlias node
#[derive(Debug, Default)]
pub struct StmtTraitUseAlias<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub r#trait: Option<Node<'a>>,
    pub double_colon_tkn: Option<&'a Token<'a>>,
    pub method: Option<Node<'a>>,
    pub as_tkn: Option<&'a Token<'a>>,
    pub modifier: Option<Node<'a>>,
    pub alias: Option<Node<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtTraitUsePrecedence node
#[derive(Debug, Default)]
pub struct StmtTraitUsePrecedence<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub r#trait: Option<Node<'a>>,
    pub double_colon_tkn: Option<&'a Token<'a>>,
    pub method: Option<Node<'a>>,
    pub insteadof_tkn: Option<&'a Token<'a>>,
    pub insteadof: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtTry node
#[derive(Debug, Default)]
pub struct StmtTry<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub try_tkn: Option<&'a Token<'a>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub stmts: Option<Vec<'a, Node<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub catches: Option<Vec<'a, Node<'a>>>,
    pub finally: Option<Node<'a>>,
}

/// StmtUnset node
#[derive(Debug, Default)]
pub struct StmtUnset<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub unset_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub vars: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtUseList node
#[derive(Debug, Default)]
pub struct StmtUseList<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub use_tkn: Option<&'a Token<'a>>,
    pub r#type: Option<Node<'a>>,
    pub uses: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtGroupUseList node
#[derive(Debug, Default)]
pub struct StmtGroupUseList<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub use_tkn: Option<&'a Token<'a>>,
    pub r#type: Option<Node<'a>>,
    pub leading_ns_separator_tkn: Option<&'a Token<'a>>,
    pub prefix: Option<Node<'a>>,
    pub ns_separator_tkn: Option<&'a Token<'a>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub uses: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// StmtUse node
#[derive(Debug, Default)]
pub struct StmtUse<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub r#type: Option<Node<'a>>,
    pub ns_separator_tkn: Option<&'a Token<'a>>,
    pub r#use: Option<Node<'a>>,
    pub as_tkn: Option<&'a Token<'a>>,
    pub alias: Option<Node<'a>>,
}

/// StmtWhile node
#[derive(Debug, Default)]
pub struct StmtWhile<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub while_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub cond: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub colon_tkn: Option<&'a Token<'a>>,
    pub stmt: Option<Node<'a>>,
    pub end_while_tkn: Option<&'a Token<'a>>,
    pub semi_colon_tkn: Option<&'a Token<'a>>,
}

/// ExprArray node
#[derive(Debug, Default)]
pub struct ExprArray<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub array_tkn: Option<&'a Token<'a>>,
    pub open_bracket_tkn: Option<&'a Token<'a>>,
    pub items: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_bracket_tkn: Option<&'a Token<'a>>,
}

/// ExprArrayDimFetch node
#[derive(Debug, Default)]
pub struct ExprArrayDimFetch<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub open_bracket_tkn: Option<&'a Token<'a>>,
    pub dim: Option<Node<'a>>,
    pub close_bracket_tkn: Option<&'a Token<'a>>,
}

/// ExprArrayItem node
#[derive(Debug, Default)]
pub struct ExprArrayItem<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub ellipsis_tkn: Option<&'a Token<'a>>,
    pub key: Option<Node<'a>>,
    pub double_arrow_tkn: Option<&'a Token<'a>>,
    pub ampersand_tkn: Option<&'a Token<'a>>,
    pub val: Option<Node<'a>>,
}

/// ExprArrowFunction node
#[derive(Debug, Default)]
pub struct ExprArrowFunction<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<'a, Node<'a>>>,
    pub static_tkn: Option<&'a Token<'a>>,
    pub fn_tkn: Option<&'a Token<'a>>,
    pub ampersand_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub params: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub colon_tkn: Option<&'a Token<'a>>,
    pub return_type: Option<Node<'a>>,
    pub double_arrow_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

#[derive(Debug, Default)]
pub struct ExprBrackets<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
}

/// ExprBitwiseNot node
#[derive(Debug, Default)]
pub struct ExprBitwiseNot<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub tilda_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprBooleanNot node
#[derive(Debug, Default)]
pub struct ExprBooleanNot<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub exclamation_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprClassConstFetch node
#[derive(Debug, Default)]
pub struct ExprClassConstFetch<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub class: Option<Node<'a>>,
    pub double_colon_tkn: Option<&'a Token<'a>>,
    /// OpenCurlyBracketTkn and CloseCurlyBracketTkn wrap a computed constant name,
    /// `Foo::{$name}` (PHP 8.3); both are nil when Const is a plain identifier.
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub r#const: Option<Node<'a>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// ExprClone node
#[derive(Debug, Default)]
pub struct ExprClone<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub clone_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprThrow node is a `throw` used in expression position, such as
/// `$value ?? throw new InvalidArgumentException()`.
#[derive(Debug, Default)]
pub struct ExprThrow<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub throw_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprClosure node
#[derive(Debug, Default)]
pub struct ExprClosure<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub attr_groups: Option<Vec<'a, Node<'a>>>,
    pub static_tkn: Option<&'a Token<'a>>,
    pub function_tkn: Option<&'a Token<'a>>,
    pub ampersand_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub params: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub use_tkn: Option<&'a Token<'a>>,
    pub use_open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub uses: Option<Vec<'a, Node<'a>>>,
    pub use_separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub use_close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub colon_tkn: Option<&'a Token<'a>>,
    pub return_type: Option<Node<'a>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub stmts: Option<Vec<'a, Node<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// ExprClosureUse node
#[derive(Debug, Default)]
pub struct ExprClosureUse<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub ampersand_tkn: Option<&'a Token<'a>>,
    pub var: Option<Node<'a>>,
}

/// ExprConstFetch node
#[derive(Debug, Default)]
pub struct ExprConstFetch<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub r#const: Option<Node<'a>>,
}

/// ExprEmpty node
#[derive(Debug, Default)]
pub struct ExprEmpty<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub empty_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
}

/// ExprErrorSuppress node
#[derive(Debug, Default)]
pub struct ExprErrorSuppress<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub at_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprEval node
#[derive(Debug, Default)]
pub struct ExprEval<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub eval_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
}

/// ExprExit node
#[derive(Debug, Default)]
pub struct ExprExit<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub exit_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
}

/// ExprFunctionCall node
#[derive(Debug, Default)]
pub struct ExprFunctionCall<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub function: Option<Node<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub args: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
}

/// ExprInclude node
#[derive(Debug, Default)]
pub struct ExprInclude<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub include_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprIncludeOnce node
#[derive(Debug, Default)]
pub struct ExprIncludeOnce<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub include_once_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprInstanceOf node
#[derive(Debug, Default)]
pub struct ExprInstanceOf<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub expr: Option<Node<'a>>,
    pub instance_of_tkn: Option<&'a Token<'a>>,
    pub class: Option<Node<'a>>,
}

/// ExprIsset node
#[derive(Debug, Default)]
pub struct ExprIsset<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub isset_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub vars: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
}

/// ExprList node
#[derive(Debug, Default)]
pub struct ExprList<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub list_tkn: Option<&'a Token<'a>>,
    pub open_bracket_tkn: Option<&'a Token<'a>>,
    pub items: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_bracket_tkn: Option<&'a Token<'a>>,
}

/// ExprMethodCall node
#[derive(Debug, Default)]
pub struct ExprMethodCall<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub object_operator_tkn: Option<&'a Token<'a>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub method: Option<Node<'a>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub args: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
}

/// ExprNullsafeMethodCall node is a `$object?->method()` call, which short-circuits
/// to null when the object is null.
#[derive(Debug, Default)]
pub struct ExprNullsafeMethodCall<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub object_operator_tkn: Option<&'a Token<'a>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub method: Option<Node<'a>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub args: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
}

/// ExprNullsafePropertyFetch node is a `$object?->property` access, which
/// short-circuits to null when the object is null.
#[derive(Debug, Default)]
pub struct ExprNullsafePropertyFetch<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub object_operator_tkn: Option<&'a Token<'a>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub prop: Option<Node<'a>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// ExprNew node
#[derive(Debug, Default)]
pub struct ExprNew<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub new_tkn: Option<&'a Token<'a>>,
    pub class: Option<Node<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub args: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
}

/// ExprPostDec node
#[derive(Debug, Default)]
pub struct ExprPostDec<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub dec_tkn: Option<&'a Token<'a>>,
}

/// ExprPostInc node
#[derive(Debug, Default)]
pub struct ExprPostInc<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub inc_tkn: Option<&'a Token<'a>>,
}

/// ExprPreDec node
#[derive(Debug, Default)]
pub struct ExprPreDec<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub dec_tkn: Option<&'a Token<'a>>,
    pub var: Option<Node<'a>>,
}

/// ExprPreInc node
#[derive(Debug, Default)]
pub struct ExprPreInc<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub inc_tkn: Option<&'a Token<'a>>,
    pub var: Option<Node<'a>>,
}

/// ExprPrint node
#[derive(Debug, Default)]
pub struct ExprPrint<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub print_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprPropertyFetch node
#[derive(Debug, Default)]
pub struct ExprPropertyFetch<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub object_operator_tkn: Option<&'a Token<'a>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub prop: Option<Node<'a>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// ExprRequire node
#[derive(Debug, Default)]
pub struct ExprRequire<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub require_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprRequireOnce node
#[derive(Debug, Default)]
pub struct ExprRequireOnce<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub require_once_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprShellExec node
#[derive(Debug, Default)]
pub struct ExprShellExec<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub open_backtick_tkn: Option<&'a Token<'a>>,
    pub parts: Option<Vec<'a, Node<'a>>>,
    pub close_backtick_tkn: Option<&'a Token<'a>>,
}

/// ExprStaticCall node
#[derive(Debug, Default)]
pub struct ExprStaticCall<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub class: Option<Node<'a>>,
    pub double_colon_tkn: Option<&'a Token<'a>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub call: Option<Node<'a>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub args: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
}

/// ExprStaticPropertyFetch node
#[derive(Debug, Default)]
pub struct ExprStaticPropertyFetch<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub class: Option<Node<'a>>,
    pub double_colon_tkn: Option<&'a Token<'a>>,
    pub prop: Option<Node<'a>>,
}

/// ExprTernary node
#[derive(Debug, Default)]
pub struct ExprTernary<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub cond: Option<Node<'a>>,
    pub question_tkn: Option<&'a Token<'a>>,
    pub if_true: Option<Node<'a>>,
    pub colon_tkn: Option<&'a Token<'a>>,
    pub if_false: Option<Node<'a>>,
}

/// ExprMatch node
#[derive(Debug, Default)]
pub struct ExprMatch<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub match_tkn: Option<&'a Token<'a>>,
    pub open_parenthesis_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
    pub close_parenthesis_tkn: Option<&'a Token<'a>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub arms: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// MatchArm node
#[derive(Debug, Default)]
pub struct MatchArm<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub default_tkn: Option<&'a Token<'a>>,
    pub exprs: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
    pub double_arrow_tkn: Option<&'a Token<'a>>,
    pub return_expr: Option<Node<'a>>,
}

/// ExprUnaryMinus node
#[derive(Debug, Default)]
pub struct ExprUnaryMinus<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub minus_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprUnaryPlus node
#[derive(Debug, Default)]
pub struct ExprUnaryPlus<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub plus_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprVariable node
#[derive(Debug, Default)]
pub struct ExprVariable<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub dollar_tkn: Option<&'a Token<'a>>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub name: Option<Node<'a>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// ExprYield node
#[derive(Debug, Default)]
pub struct ExprYield<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub yield_tkn: Option<&'a Token<'a>>,
    pub key: Option<Node<'a>>,
    pub double_arrow_tkn: Option<&'a Token<'a>>,
    pub val: Option<Node<'a>>,
}

/// ExprYieldFrom node
#[derive(Debug, Default)]
pub struct ExprYieldFrom<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub yield_from_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssign node
#[derive(Debug, Default)]
pub struct ExprAssign<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignReference node
#[derive(Debug, Default)]
pub struct ExprAssignReference<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub ampersand_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignBitwiseAnd node
#[derive(Debug, Default)]
pub struct ExprAssignBitwiseAnd<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignBitwiseOr node
#[derive(Debug, Default)]
pub struct ExprAssignBitwiseOr<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignBitwiseXor node
#[derive(Debug, Default)]
pub struct ExprAssignBitwiseXor<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignCoalesce node
#[derive(Debug, Default)]
pub struct ExprAssignCoalesce<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignConcat node
#[derive(Debug, Default)]
pub struct ExprAssignConcat<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignDiv node
#[derive(Debug, Default)]
pub struct ExprAssignDiv<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignMinus node
#[derive(Debug, Default)]
pub struct ExprAssignMinus<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignMod node
#[derive(Debug, Default)]
pub struct ExprAssignMod<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignMul node
#[derive(Debug, Default)]
pub struct ExprAssignMul<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignPlus node
#[derive(Debug, Default)]
pub struct ExprAssignPlus<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignPow node
#[derive(Debug, Default)]
pub struct ExprAssignPow<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignShiftLeft node
#[derive(Debug, Default)]
pub struct ExprAssignShiftLeft<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprAssignShiftRight node
#[derive(Debug, Default)]
pub struct ExprAssignShiftRight<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub var: Option<Node<'a>>,
    pub equal_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprBinaryBitwiseAnd node
#[derive(Debug, Default)]
pub struct ExprBinaryBitwiseAnd<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryBitwiseOr node
#[derive(Debug, Default)]
pub struct ExprBinaryBitwiseOr<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryBitwiseXor node
#[derive(Debug, Default)]
pub struct ExprBinaryBitwiseXor<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryBooleanAnd node
#[derive(Debug, Default)]
pub struct ExprBinaryBooleanAnd<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryBooleanOr node
#[derive(Debug, Default)]
pub struct ExprBinaryBooleanOr<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryCoalesce node
#[derive(Debug, Default)]
pub struct ExprBinaryCoalesce<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryPipe node, the PHP 8.5 pipe operator `$value |> callable`
#[derive(Debug, Default)]
pub struct ExprBinaryPipe<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryConcat node
#[derive(Debug, Default)]
pub struct ExprBinaryConcat<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryDiv node
#[derive(Debug, Default)]
pub struct ExprBinaryDiv<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryEqual node
#[derive(Debug, Default)]
pub struct ExprBinaryEqual<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryGreater node
#[derive(Debug, Default)]
pub struct ExprBinaryGreater<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryGreaterOrEqual node
#[derive(Debug, Default)]
pub struct ExprBinaryGreaterOrEqual<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryIdentical node
#[derive(Debug, Default)]
pub struct ExprBinaryIdentical<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryLogicalAnd node
#[derive(Debug, Default)]
pub struct ExprBinaryLogicalAnd<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryLogicalOr node
#[derive(Debug, Default)]
pub struct ExprBinaryLogicalOr<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryLogicalXor node
#[derive(Debug, Default)]
pub struct ExprBinaryLogicalXor<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryMinus node
#[derive(Debug, Default)]
pub struct ExprBinaryMinus<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryMod node
#[derive(Debug, Default)]
pub struct ExprBinaryMod<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryMul node
#[derive(Debug, Default)]
pub struct ExprBinaryMul<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryNotEqual node
#[derive(Debug, Default)]
pub struct ExprBinaryNotEqual<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryNotIdentical node
#[derive(Debug, Default)]
pub struct ExprBinaryNotIdentical<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryPlus node
#[derive(Debug, Default)]
pub struct ExprBinaryPlus<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryPow node
#[derive(Debug, Default)]
pub struct ExprBinaryPow<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryShiftLeft node
#[derive(Debug, Default)]
pub struct ExprBinaryShiftLeft<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinaryShiftRight node
#[derive(Debug, Default)]
pub struct ExprBinaryShiftRight<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinarySmaller node
#[derive(Debug, Default)]
pub struct ExprBinarySmaller<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinarySmallerOrEqual node
#[derive(Debug, Default)]
pub struct ExprBinarySmallerOrEqual<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprBinarySpaceship node
#[derive(Debug, Default)]
pub struct ExprBinarySpaceship<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub left: Option<Node<'a>>,
    pub op_tkn: Option<&'a Token<'a>>,
    pub right: Option<Node<'a>>,
}

/// ExprCastArray node
#[derive(Debug, Default)]
pub struct ExprCastArray<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub cast_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprCastBool node
#[derive(Debug, Default)]
pub struct ExprCastBool<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub cast_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprCastDouble node
#[derive(Debug, Default)]
pub struct ExprCastDouble<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub cast_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprCastInt node
#[derive(Debug, Default)]
pub struct ExprCastInt<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub cast_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprCastObject node
#[derive(Debug, Default)]
pub struct ExprCastObject<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub cast_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprCastString node
#[derive(Debug, Default)]
pub struct ExprCastString<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub cast_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprCastUnset node
#[derive(Debug, Default)]
pub struct ExprCastUnset<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub cast_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ExprCastVoid node, the PHP 8.5 `(void)` cast; it only appears as a statement
/// or a for expression.
#[derive(Debug, Default)]
pub struct ExprCastVoid<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub cast_tkn: Option<&'a Token<'a>>,
    pub expr: Option<Node<'a>>,
}

/// ScalarDnumber node
#[derive(Debug, Default)]
pub struct ScalarDnumber<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub number_tkn: Option<&'a Token<'a>>,
    pub value: Option<Bytes<'a>>,
}

/// ScalarEncapsed node
#[derive(Debug, Default)]
pub struct ScalarEncapsed<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub open_quote_tkn: Option<&'a Token<'a>>,
    pub parts: Option<Vec<'a, Node<'a>>>,
    pub close_quote_tkn: Option<&'a Token<'a>>,
}

/// ScalarEncapsedStringPart node
#[derive(Debug, Default)]
pub struct ScalarEncapsedStringPart<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub encapsed_str_tkn: Option<&'a Token<'a>>,
    pub value: Option<Bytes<'a>>,
}

/// ScalarEncapsedStringVar node
#[derive(Debug, Default)]
pub struct ScalarEncapsedStringVar<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub dollar_open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub name: Option<Node<'a>>,
    pub open_square_bracket_tkn: Option<&'a Token<'a>>,
    pub dim: Option<Node<'a>>,
    pub close_square_bracket_tkn: Option<&'a Token<'a>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// ScalarEncapsedStringVar node
#[derive(Debug, Default)]
pub struct ScalarEncapsedStringBrackets<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub open_curly_bracket_tkn: Option<&'a Token<'a>>,
    pub var: Option<Node<'a>>,
    pub close_curly_bracket_tkn: Option<&'a Token<'a>>,
}

/// ScalarHeredoc node
#[derive(Debug, Default)]
pub struct ScalarHeredoc<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub open_heredoc_tkn: Option<&'a Token<'a>>,
    pub parts: Option<Vec<'a, Node<'a>>>,
    pub close_heredoc_tkn: Option<&'a Token<'a>>,
}

/// ScalarLnumber node
#[derive(Debug, Default)]
pub struct ScalarLnumber<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub number_tkn: Option<&'a Token<'a>>,
    pub value: Option<Bytes<'a>>,
}

/// ScalarMagicConstant node
#[derive(Debug, Default)]
pub struct ScalarMagicConstant<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub magic_const_tkn: Option<&'a Token<'a>>,
    pub value: Option<Bytes<'a>>,
}

/// ScalarString node
#[derive(Debug, Default)]
pub struct ScalarString<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub minus_tkn: Option<&'a Token<'a>>,
    pub string_tkn: Option<&'a Token<'a>>,
    pub value: Option<Bytes<'a>>,
}

#[derive(Debug, Default)]
pub struct Name<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub parts: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
}

#[derive(Debug, Default)]
pub struct NameFullyQualified<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub ns_separator_tkn: Option<&'a Token<'a>>,
    pub parts: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
}

#[derive(Debug, Default)]
pub struct NameRelative<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub ns_tkn: Option<&'a Token<'a>>,
    pub ns_separator_tkn: Option<&'a Token<'a>>,
    pub parts: Option<Vec<'a, Node<'a>>>,
    pub separator_tkns: Option<Vec<'a, &'a Token<'a>>>,
}

#[derive(Debug, Default)]
pub struct NamePart<'a> {
    pub attributes: Attributes<'a>,
    pub position: Option<Position>,
    pub string_tkn: Option<&'a Token<'a>>,
    pub value: Option<Bytes<'a>>,
}

/// Any AST node. Every variant is boxed so the enum stays two words wide.
#[derive(Debug)]
pub enum Node<'a> {
    Root(&'a mut Root<'a>),
    Nullable(&'a mut Nullable<'a>),
    Union(&'a mut Union<'a>),
    Intersection(&'a mut Intersection<'a>),
    Parameter(&'a mut Parameter<'a>),
    PropertyHook(&'a mut PropertyHook<'a>),
    Identifier(&'a mut Identifier<'a>),
    Argument(&'a mut Argument<'a>),
    Attribute(&'a mut Attribute<'a>),
    AttributeGroup(&'a mut AttributeGroup<'a>),
    StmtBreak(&'a mut StmtBreak<'a>),
    StmtCase(&'a mut StmtCase<'a>),
    StmtCatch(&'a mut StmtCatch<'a>),
    StmtClass(&'a mut StmtClass<'a>),
    StmtClassConstList(&'a mut StmtClassConstList<'a>),
    StmtClassMethod(&'a mut StmtClassMethod<'a>),
    StmtConstList(&'a mut StmtConstList<'a>),
    StmtConstant(&'a mut StmtConstant<'a>),
    StmtContinue(&'a mut StmtContinue<'a>),
    StmtDeclare(&'a mut StmtDeclare<'a>),
    StmtDefault(&'a mut StmtDefault<'a>),
    StmtDo(&'a mut StmtDo<'a>),
    StmtEcho(&'a mut StmtEcho<'a>),
    StmtElse(&'a mut StmtElse<'a>),
    StmtElseIf(&'a mut StmtElseIf<'a>),
    StmtExpression(&'a mut StmtExpression<'a>),
    StmtFinally(&'a mut StmtFinally<'a>),
    StmtFor(&'a mut StmtFor<'a>),
    StmtForeach(&'a mut StmtForeach<'a>),
    StmtFunction(&'a mut StmtFunction<'a>),
    StmtGlobal(&'a mut StmtGlobal<'a>),
    StmtGoto(&'a mut StmtGoto<'a>),
    StmtHaltCompiler(&'a mut StmtHaltCompiler<'a>),
    StmtIf(&'a mut StmtIf<'a>),
    StmtInlineHtml(&'a mut StmtInlineHtml<'a>),
    StmtEnum(&'a mut StmtEnum<'a>),
    StmtEnumCase(&'a mut StmtEnumCase<'a>),
    StmtInterface(&'a mut StmtInterface<'a>),
    StmtLabel(&'a mut StmtLabel<'a>),
    StmtNamespace(&'a mut StmtNamespace<'a>),
    StmtNop(&'a mut StmtNop<'a>),
    StmtProperty(&'a mut StmtProperty<'a>),
    StmtPropertyList(&'a mut StmtPropertyList<'a>),
    StmtReturn(&'a mut StmtReturn<'a>),
    StmtStatic(&'a mut StmtStatic<'a>),
    StmtStaticVar(&'a mut StmtStaticVar<'a>),
    StmtStmtList(&'a mut StmtStmtList<'a>),
    StmtSwitch(&'a mut StmtSwitch<'a>),
    StmtThrow(&'a mut StmtThrow<'a>),
    StmtTrait(&'a mut StmtTrait<'a>),
    StmtTraitUse(&'a mut StmtTraitUse<'a>),
    StmtTraitUseAlias(&'a mut StmtTraitUseAlias<'a>),
    StmtTraitUsePrecedence(&'a mut StmtTraitUsePrecedence<'a>),
    StmtTry(&'a mut StmtTry<'a>),
    StmtUnset(&'a mut StmtUnset<'a>),
    StmtUseList(&'a mut StmtUseList<'a>),
    StmtGroupUseList(&'a mut StmtGroupUseList<'a>),
    StmtUse(&'a mut StmtUse<'a>),
    StmtWhile(&'a mut StmtWhile<'a>),
    ExprArray(&'a mut ExprArray<'a>),
    ExprArrayDimFetch(&'a mut ExprArrayDimFetch<'a>),
    ExprArrayItem(&'a mut ExprArrayItem<'a>),
    ExprArrowFunction(&'a mut ExprArrowFunction<'a>),
    ExprBrackets(&'a mut ExprBrackets<'a>),
    ExprBitwiseNot(&'a mut ExprBitwiseNot<'a>),
    ExprBooleanNot(&'a mut ExprBooleanNot<'a>),
    ExprClassConstFetch(&'a mut ExprClassConstFetch<'a>),
    ExprClone(&'a mut ExprClone<'a>),
    ExprThrow(&'a mut ExprThrow<'a>),
    ExprClosure(&'a mut ExprClosure<'a>),
    ExprClosureUse(&'a mut ExprClosureUse<'a>),
    ExprConstFetch(&'a mut ExprConstFetch<'a>),
    ExprEmpty(&'a mut ExprEmpty<'a>),
    ExprErrorSuppress(&'a mut ExprErrorSuppress<'a>),
    ExprEval(&'a mut ExprEval<'a>),
    ExprExit(&'a mut ExprExit<'a>),
    ExprFunctionCall(&'a mut ExprFunctionCall<'a>),
    ExprInclude(&'a mut ExprInclude<'a>),
    ExprIncludeOnce(&'a mut ExprIncludeOnce<'a>),
    ExprInstanceOf(&'a mut ExprInstanceOf<'a>),
    ExprIsset(&'a mut ExprIsset<'a>),
    ExprList(&'a mut ExprList<'a>),
    ExprMethodCall(&'a mut ExprMethodCall<'a>),
    ExprNullsafeMethodCall(&'a mut ExprNullsafeMethodCall<'a>),
    ExprNullsafePropertyFetch(&'a mut ExprNullsafePropertyFetch<'a>),
    ExprNew(&'a mut ExprNew<'a>),
    ExprPostDec(&'a mut ExprPostDec<'a>),
    ExprPostInc(&'a mut ExprPostInc<'a>),
    ExprPreDec(&'a mut ExprPreDec<'a>),
    ExprPreInc(&'a mut ExprPreInc<'a>),
    ExprPrint(&'a mut ExprPrint<'a>),
    ExprPropertyFetch(&'a mut ExprPropertyFetch<'a>),
    ExprRequire(&'a mut ExprRequire<'a>),
    ExprRequireOnce(&'a mut ExprRequireOnce<'a>),
    ExprShellExec(&'a mut ExprShellExec<'a>),
    ExprStaticCall(&'a mut ExprStaticCall<'a>),
    ExprStaticPropertyFetch(&'a mut ExprStaticPropertyFetch<'a>),
    ExprTernary(&'a mut ExprTernary<'a>),
    ExprMatch(&'a mut ExprMatch<'a>),
    MatchArm(&'a mut MatchArm<'a>),
    ExprUnaryMinus(&'a mut ExprUnaryMinus<'a>),
    ExprUnaryPlus(&'a mut ExprUnaryPlus<'a>),
    ExprVariable(&'a mut ExprVariable<'a>),
    ExprYield(&'a mut ExprYield<'a>),
    ExprYieldFrom(&'a mut ExprYieldFrom<'a>),
    ExprAssign(&'a mut ExprAssign<'a>),
    ExprAssignReference(&'a mut ExprAssignReference<'a>),
    ExprAssignBitwiseAnd(&'a mut ExprAssignBitwiseAnd<'a>),
    ExprAssignBitwiseOr(&'a mut ExprAssignBitwiseOr<'a>),
    ExprAssignBitwiseXor(&'a mut ExprAssignBitwiseXor<'a>),
    ExprAssignCoalesce(&'a mut ExprAssignCoalesce<'a>),
    ExprAssignConcat(&'a mut ExprAssignConcat<'a>),
    ExprAssignDiv(&'a mut ExprAssignDiv<'a>),
    ExprAssignMinus(&'a mut ExprAssignMinus<'a>),
    ExprAssignMod(&'a mut ExprAssignMod<'a>),
    ExprAssignMul(&'a mut ExprAssignMul<'a>),
    ExprAssignPlus(&'a mut ExprAssignPlus<'a>),
    ExprAssignPow(&'a mut ExprAssignPow<'a>),
    ExprAssignShiftLeft(&'a mut ExprAssignShiftLeft<'a>),
    ExprAssignShiftRight(&'a mut ExprAssignShiftRight<'a>),
    ExprBinaryBitwiseAnd(&'a mut ExprBinaryBitwiseAnd<'a>),
    ExprBinaryBitwiseOr(&'a mut ExprBinaryBitwiseOr<'a>),
    ExprBinaryBitwiseXor(&'a mut ExprBinaryBitwiseXor<'a>),
    ExprBinaryBooleanAnd(&'a mut ExprBinaryBooleanAnd<'a>),
    ExprBinaryBooleanOr(&'a mut ExprBinaryBooleanOr<'a>),
    ExprBinaryCoalesce(&'a mut ExprBinaryCoalesce<'a>),
    ExprBinaryPipe(&'a mut ExprBinaryPipe<'a>),
    ExprBinaryConcat(&'a mut ExprBinaryConcat<'a>),
    ExprBinaryDiv(&'a mut ExprBinaryDiv<'a>),
    ExprBinaryEqual(&'a mut ExprBinaryEqual<'a>),
    ExprBinaryGreater(&'a mut ExprBinaryGreater<'a>),
    ExprBinaryGreaterOrEqual(&'a mut ExprBinaryGreaterOrEqual<'a>),
    ExprBinaryIdentical(&'a mut ExprBinaryIdentical<'a>),
    ExprBinaryLogicalAnd(&'a mut ExprBinaryLogicalAnd<'a>),
    ExprBinaryLogicalOr(&'a mut ExprBinaryLogicalOr<'a>),
    ExprBinaryLogicalXor(&'a mut ExprBinaryLogicalXor<'a>),
    ExprBinaryMinus(&'a mut ExprBinaryMinus<'a>),
    ExprBinaryMod(&'a mut ExprBinaryMod<'a>),
    ExprBinaryMul(&'a mut ExprBinaryMul<'a>),
    ExprBinaryNotEqual(&'a mut ExprBinaryNotEqual<'a>),
    ExprBinaryNotIdentical(&'a mut ExprBinaryNotIdentical<'a>),
    ExprBinaryPlus(&'a mut ExprBinaryPlus<'a>),
    ExprBinaryPow(&'a mut ExprBinaryPow<'a>),
    ExprBinaryShiftLeft(&'a mut ExprBinaryShiftLeft<'a>),
    ExprBinaryShiftRight(&'a mut ExprBinaryShiftRight<'a>),
    ExprBinarySmaller(&'a mut ExprBinarySmaller<'a>),
    ExprBinarySmallerOrEqual(&'a mut ExprBinarySmallerOrEqual<'a>),
    ExprBinarySpaceship(&'a mut ExprBinarySpaceship<'a>),
    ExprCastArray(&'a mut ExprCastArray<'a>),
    ExprCastBool(&'a mut ExprCastBool<'a>),
    ExprCastDouble(&'a mut ExprCastDouble<'a>),
    ExprCastInt(&'a mut ExprCastInt<'a>),
    ExprCastObject(&'a mut ExprCastObject<'a>),
    ExprCastString(&'a mut ExprCastString<'a>),
    ExprCastUnset(&'a mut ExprCastUnset<'a>),
    ExprCastVoid(&'a mut ExprCastVoid<'a>),
    ScalarDnumber(&'a mut ScalarDnumber<'a>),
    ScalarEncapsed(&'a mut ScalarEncapsed<'a>),
    ScalarEncapsedStringPart(&'a mut ScalarEncapsedStringPart<'a>),
    ScalarEncapsedStringVar(&'a mut ScalarEncapsedStringVar<'a>),
    ScalarEncapsedStringBrackets(&'a mut ScalarEncapsedStringBrackets<'a>),
    ScalarHeredoc(&'a mut ScalarHeredoc<'a>),
    ScalarLnumber(&'a mut ScalarLnumber<'a>),
    ScalarMagicConstant(&'a mut ScalarMagicConstant<'a>),
    ScalarString(&'a mut ScalarString<'a>),
    Name(&'a mut Name<'a>),
    NameFullyQualified(&'a mut NameFullyQualified<'a>),
    NameRelative(&'a mut NameRelative<'a>),
    NamePart(&'a mut NamePart<'a>),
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
    pub fn attributes(&self) -> &Attributes<'a> {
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
    pub fn attributes_mut(&mut self) -> &mut Attributes<'a> {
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

impl<'a> IntoNode<'a> for Root<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::Root(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for Nullable<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::Nullable(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for Union<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::Union(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for Intersection<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::Intersection(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for Parameter<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::Parameter(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for PropertyHook<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::PropertyHook(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for Identifier<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::Identifier(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for Argument<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::Argument(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for Attribute<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::Attribute(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for AttributeGroup<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::AttributeGroup(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtBreak<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtBreak(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtCase<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtCase(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtCatch<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtCatch(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtClass<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtClass(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtClassConstList<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtClassConstList(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtClassMethod<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtClassMethod(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtConstList<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtConstList(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtConstant<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtConstant(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtContinue<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtContinue(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtDeclare<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtDeclare(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtDefault<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtDefault(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtDo<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtDo(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtEcho<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtEcho(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtElse<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtElse(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtElseIf<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtElseIf(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtExpression<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtExpression(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtFinally<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtFinally(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtFor<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtFor(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtForeach<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtForeach(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtFunction<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtFunction(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtGlobal<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtGlobal(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtGoto<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtGoto(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtHaltCompiler<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtHaltCompiler(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtIf<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtIf(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtInlineHtml<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtInlineHtml(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtEnum<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtEnum(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtEnumCase<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtEnumCase(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtInterface<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtInterface(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtLabel<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtLabel(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtNamespace<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtNamespace(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtNop<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtNop(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtProperty<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtProperty(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtPropertyList<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtPropertyList(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtReturn<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtReturn(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtStatic<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtStatic(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtStaticVar<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtStaticVar(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtStmtList<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtStmtList(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtSwitch<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtSwitch(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtThrow<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtThrow(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtTrait<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtTrait(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtTraitUse<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtTraitUse(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtTraitUseAlias<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtTraitUseAlias(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtTraitUsePrecedence<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtTraitUsePrecedence(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtTry<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtTry(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtUnset<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtUnset(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtUseList<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtUseList(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtGroupUseList<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtGroupUseList(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtUse<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtUse(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for StmtWhile<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::StmtWhile(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprArray<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprArray(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprArrayDimFetch<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprArrayDimFetch(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprArrayItem<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprArrayItem(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprArrowFunction<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprArrowFunction(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBrackets<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBrackets(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBitwiseNot<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBitwiseNot(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBooleanNot<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBooleanNot(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprClassConstFetch<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprClassConstFetch(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprClone<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprClone(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprThrow<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprThrow(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprClosure<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprClosure(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprClosureUse<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprClosureUse(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprConstFetch<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprConstFetch(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprEmpty<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprEmpty(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprErrorSuppress<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprErrorSuppress(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprEval<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprEval(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprExit<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprExit(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprFunctionCall<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprFunctionCall(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprInclude<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprInclude(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprIncludeOnce<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprIncludeOnce(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprInstanceOf<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprInstanceOf(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprIsset<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprIsset(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprList<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprList(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprMethodCall<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprMethodCall(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprNullsafeMethodCall<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprNullsafeMethodCall(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprNullsafePropertyFetch<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprNullsafePropertyFetch(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprNew<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprNew(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprPostDec<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprPostDec(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprPostInc<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprPostInc(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprPreDec<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprPreDec(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprPreInc<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprPreInc(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprPrint<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprPrint(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprPropertyFetch<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprPropertyFetch(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprRequire<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprRequire(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprRequireOnce<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprRequireOnce(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprShellExec<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprShellExec(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprStaticCall<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprStaticCall(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprStaticPropertyFetch<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprStaticPropertyFetch(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprTernary<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprTernary(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprMatch<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprMatch(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for MatchArm<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::MatchArm(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprUnaryMinus<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprUnaryMinus(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprUnaryPlus<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprUnaryPlus(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprVariable<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprVariable(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprYield<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprYield(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprYieldFrom<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprYieldFrom(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprAssign<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprAssign(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprAssignReference<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprAssignReference(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprAssignBitwiseAnd<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprAssignBitwiseAnd(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprAssignBitwiseOr<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprAssignBitwiseOr(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprAssignBitwiseXor<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprAssignBitwiseXor(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprAssignCoalesce<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprAssignCoalesce(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprAssignConcat<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprAssignConcat(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprAssignDiv<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprAssignDiv(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprAssignMinus<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprAssignMinus(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprAssignMod<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprAssignMod(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprAssignMul<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprAssignMul(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprAssignPlus<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprAssignPlus(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprAssignPow<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprAssignPow(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprAssignShiftLeft<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprAssignShiftLeft(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprAssignShiftRight<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprAssignShiftRight(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryBitwiseAnd<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryBitwiseAnd(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryBitwiseOr<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryBitwiseOr(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryBitwiseXor<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryBitwiseXor(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryBooleanAnd<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryBooleanAnd(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryBooleanOr<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryBooleanOr(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryCoalesce<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryCoalesce(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryPipe<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryPipe(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryConcat<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryConcat(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryDiv<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryDiv(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryEqual<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryEqual(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryGreater<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryGreater(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryGreaterOrEqual<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryGreaterOrEqual(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryIdentical<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryIdentical(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryLogicalAnd<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryLogicalAnd(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryLogicalOr<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryLogicalOr(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryLogicalXor<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryLogicalXor(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryMinus<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryMinus(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryMod<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryMod(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryMul<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryMul(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryNotEqual<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryNotEqual(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryNotIdentical<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryNotIdentical(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryPlus<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryPlus(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryPow<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryPow(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryShiftLeft<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryShiftLeft(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinaryShiftRight<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinaryShiftRight(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinarySmaller<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinarySmaller(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinarySmallerOrEqual<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinarySmallerOrEqual(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprBinarySpaceship<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprBinarySpaceship(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprCastArray<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprCastArray(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprCastBool<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprCastBool(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprCastDouble<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprCastDouble(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprCastInt<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprCastInt(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprCastObject<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprCastObject(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprCastString<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprCastString(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprCastUnset<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprCastUnset(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ExprCastVoid<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ExprCastVoid(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ScalarDnumber<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ScalarDnumber(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ScalarEncapsed<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ScalarEncapsed(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ScalarEncapsedStringPart<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ScalarEncapsedStringPart(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ScalarEncapsedStringVar<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ScalarEncapsedStringVar(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ScalarEncapsedStringBrackets<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ScalarEncapsedStringBrackets(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ScalarHeredoc<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ScalarHeredoc(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ScalarLnumber<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ScalarLnumber(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ScalarMagicConstant<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ScalarMagicConstant(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for ScalarString<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::ScalarString(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for Name<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::Name(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for NameFullyQualified<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::NameFullyQualified(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for NameRelative<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::NameRelative(arena.alloc(self))
    }
}

impl<'a> IntoNode<'a> for NamePart<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a> {
        Node::NamePart(arena.alloc(self))
    }
}
