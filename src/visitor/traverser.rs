// Generated from the Go traverser; do not edit by hand.

use crate::ast::Node;
use crate::visitor::Visitor;

/// Depth-first walk: calls the visitor for a node, then walks its children.
pub struct Traverser<'v, V: ?Sized> {
    visitor: &'v mut V,
}

impl<'v, 'a, V: Visitor<'a> + ?Sized> Traverser<'v, V> {
    pub fn new(visitor: &'v mut V) -> Self {
        Traverser { visitor }
    }

    pub fn traverse(&mut self, node: &mut Node<'a>) {
        traverse(self.visitor, node);
    }
}

/// Walk `node` and its subtree with `visitor`, parents before children.
pub fn traverse<'a, V: Visitor<'a> + ?Sized>(visitor: &mut V, node: &mut Node<'a>) {
    match node {
        Node::Root(n) => {
            visitor.root(n);
            if let Some(list) = &mut n.stmts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::Nullable(n) => {
            visitor.nullable(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::Union(n) => {
            visitor.union(n);
            if let Some(list) = &mut n.types {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::Intersection(n) => {
            visitor.intersection(n);
            if let Some(list) = &mut n.types {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::Parameter(n) => {
            visitor.parameter(n);
            if let Some(list) = &mut n.attr_groups {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.modifiers {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.r#type {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.default_value {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.hooks {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::PropertyHook(n) => {
            visitor.property_hook(n);
            if let Some(list) = &mut n.attr_groups {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.modifiers {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.name {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.params {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.stmt {
                traverse(visitor, child);
            }
        }
        Node::Identifier(n) => {
            visitor.identifier(n);
        }
        Node::Argument(n) => {
            visitor.argument(n);
            if let Some(child) = &mut n.name {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::Attribute(n) => {
            visitor.attribute(n);
            if let Some(child) = &mut n.name {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.args {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::AttributeGroup(n) => {
            visitor.attribute_group(n);
            if let Some(list) = &mut n.attrs {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtBreak(n) => {
            visitor.stmt_break(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::StmtCase(n) => {
            visitor.stmt_case(n);
            if let Some(child) = &mut n.cond {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.stmts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtCatch(n) => {
            visitor.stmt_catch(n);
            if let Some(list) = &mut n.types {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.stmts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtClass(n) => {
            visitor.stmt_class(n);
            if let Some(list) = &mut n.attr_groups {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.modifiers {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.name {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.args {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.extends {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.implements {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.stmts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtClassConstList(n) => {
            visitor.stmt_class_const_list(n);
            if let Some(list) = &mut n.attr_groups {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.modifiers {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.consts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtClassMethod(n) => {
            visitor.stmt_class_method(n);
            if let Some(list) = &mut n.attr_groups {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.modifiers {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.name {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.params {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.return_type {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.stmt {
                traverse(visitor, child);
            }
        }
        Node::StmtConstList(n) => {
            visitor.stmt_const_list(n);
            if let Some(list) = &mut n.consts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtConstant(n) => {
            visitor.stmt_constant(n);
            if let Some(child) = &mut n.name {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::StmtContinue(n) => {
            visitor.stmt_continue(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::StmtDeclare(n) => {
            visitor.stmt_declare(n);
            if let Some(list) = &mut n.consts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.stmt {
                traverse(visitor, child);
            }
        }
        Node::StmtDefault(n) => {
            visitor.stmt_default(n);
            if let Some(list) = &mut n.stmts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtDo(n) => {
            visitor.stmt_do(n);
            if let Some(child) = &mut n.stmt {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.cond {
                traverse(visitor, child);
            }
        }
        Node::StmtEcho(n) => {
            visitor.stmt_echo(n);
            if let Some(list) = &mut n.exprs {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtElse(n) => {
            visitor.stmt_else(n);
            if let Some(child) = &mut n.stmt {
                traverse(visitor, child);
            }
        }
        Node::StmtElseIf(n) => {
            visitor.stmt_else_if(n);
            if let Some(child) = &mut n.cond {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.stmt {
                traverse(visitor, child);
            }
        }
        Node::StmtExpression(n) => {
            visitor.stmt_expression(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::StmtFinally(n) => {
            visitor.stmt_finally(n);
            if let Some(list) = &mut n.stmts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtFor(n) => {
            visitor.stmt_for(n);
            if let Some(list) = &mut n.init {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.cond {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.r#loop {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.stmt {
                traverse(visitor, child);
            }
        }
        Node::StmtForeach(n) => {
            visitor.stmt_foreach(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.key {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.stmt {
                traverse(visitor, child);
            }
        }
        Node::StmtFunction(n) => {
            visitor.stmt_function(n);
            if let Some(list) = &mut n.attr_groups {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.name {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.params {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.return_type {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.stmts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtGlobal(n) => {
            visitor.stmt_global(n);
            if let Some(list) = &mut n.vars {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtGoto(n) => {
            visitor.stmt_goto(n);
            if let Some(child) = &mut n.label {
                traverse(visitor, child);
            }
        }
        Node::StmtHaltCompiler(n) => {
            visitor.stmt_halt_compiler(n);
        }
        Node::StmtIf(n) => {
            visitor.stmt_if(n);
            if let Some(child) = &mut n.cond {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.stmt {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.else_if {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.r#else {
                traverse(visitor, child);
            }
        }
        Node::StmtInlineHtml(n) => {
            visitor.stmt_inline_html(n);
        }
        Node::StmtEnum(n) => {
            visitor.stmt_enum(n);
            if let Some(list) = &mut n.attr_groups {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.name {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.r#type {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.implements {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.stmts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtEnumCase(n) => {
            visitor.stmt_enum_case(n);
            if let Some(list) = &mut n.attr_groups {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.name {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::StmtInterface(n) => {
            visitor.stmt_interface(n);
            if let Some(list) = &mut n.attr_groups {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.name {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.extends {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.stmts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtLabel(n) => {
            visitor.stmt_label(n);
            if let Some(child) = &mut n.name {
                traverse(visitor, child);
            }
        }
        Node::StmtNamespace(n) => {
            visitor.stmt_namespace(n);
            if let Some(child) = &mut n.name {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.stmts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtNop(n) => {
            visitor.stmt_nop(n);
        }
        Node::StmtProperty(n) => {
            visitor.stmt_property(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::StmtPropertyList(n) => {
            visitor.stmt_property_list(n);
            if let Some(list) = &mut n.attr_groups {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.modifiers {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.r#type {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.props {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtReturn(n) => {
            visitor.stmt_return(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::StmtStatic(n) => {
            visitor.stmt_static(n);
            if let Some(list) = &mut n.vars {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtStaticVar(n) => {
            visitor.stmt_static_var(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::StmtStmtList(n) => {
            visitor.stmt_stmt_list(n);
            if let Some(list) = &mut n.stmts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtSwitch(n) => {
            visitor.stmt_switch(n);
            if let Some(child) = &mut n.cond {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.cases {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtThrow(n) => {
            visitor.stmt_throw(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::StmtTrait(n) => {
            visitor.stmt_trait(n);
            if let Some(list) = &mut n.attr_groups {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.name {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.stmts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtTraitUse(n) => {
            visitor.stmt_trait_use(n);
            if let Some(list) = &mut n.traits {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.adaptations {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtTraitUseAlias(n) => {
            visitor.stmt_trait_use_alias(n);
            if let Some(child) = &mut n.r#trait {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.method {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.modifier {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.alias {
                traverse(visitor, child);
            }
        }
        Node::StmtTraitUsePrecedence(n) => {
            visitor.stmt_trait_use_precedence(n);
            if let Some(child) = &mut n.r#trait {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.method {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.insteadof {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtTry(n) => {
            visitor.stmt_try(n);
            if let Some(list) = &mut n.stmts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.catches {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.finally {
                traverse(visitor, child);
            }
        }
        Node::StmtUnset(n) => {
            visitor.stmt_unset(n);
            if let Some(list) = &mut n.vars {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtUseList(n) => {
            visitor.stmt_use(n);
            if let Some(child) = &mut n.r#type {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.uses {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtGroupUseList(n) => {
            visitor.stmt_group_use(n);
            if let Some(child) = &mut n.r#type {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.prefix {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.uses {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::StmtUse(n) => {
            visitor.stmt_use_declaration(n);
            if let Some(child) = &mut n.r#type {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.r#use {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.alias {
                traverse(visitor, child);
            }
        }
        Node::StmtWhile(n) => {
            visitor.stmt_while(n);
            if let Some(child) = &mut n.cond {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.stmt {
                traverse(visitor, child);
            }
        }
        Node::ExprArray(n) => {
            visitor.expr_array(n);
            if let Some(list) = &mut n.items {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::ExprArrayDimFetch(n) => {
            visitor.expr_array_dim_fetch(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.dim {
                traverse(visitor, child);
            }
        }
        Node::ExprArrayItem(n) => {
            visitor.expr_array_item(n);
            if let Some(child) = &mut n.key {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.val {
                traverse(visitor, child);
            }
        }
        Node::ExprArrowFunction(n) => {
            visitor.expr_arrow_function(n);
            if let Some(list) = &mut n.attr_groups {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.params {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.return_type {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprBrackets(n) => {
            visitor.expr_brackets(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprBitwiseNot(n) => {
            visitor.expr_bitwise_not(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprBooleanNot(n) => {
            visitor.expr_boolean_not(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprClassConstFetch(n) => {
            visitor.expr_class_const_fetch(n);
            if let Some(child) = &mut n.class {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.r#const {
                traverse(visitor, child);
            }
        }
        Node::ExprClone(n) => {
            visitor.expr_clone(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprThrow(n) => {
            visitor.expr_throw(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprClosure(n) => {
            visitor.expr_closure(n);
            if let Some(list) = &mut n.attr_groups {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.params {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(list) = &mut n.uses {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.return_type {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.stmts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::ExprClosureUse(n) => {
            visitor.expr_closure_use(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
        }
        Node::ExprConstFetch(n) => {
            visitor.expr_const_fetch(n);
            if let Some(child) = &mut n.r#const {
                traverse(visitor, child);
            }
        }
        Node::ExprEmpty(n) => {
            visitor.expr_empty(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprErrorSuppress(n) => {
            visitor.expr_error_suppress(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprEval(n) => {
            visitor.expr_eval(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprExit(n) => {
            visitor.expr_exit(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprFunctionCall(n) => {
            visitor.expr_function_call(n);
            if let Some(child) = &mut n.function {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.args {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::ExprInclude(n) => {
            visitor.expr_include(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprIncludeOnce(n) => {
            visitor.expr_include_once(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprInstanceOf(n) => {
            visitor.expr_instance_of(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.class {
                traverse(visitor, child);
            }
        }
        Node::ExprIsset(n) => {
            visitor.expr_isset(n);
            if let Some(list) = &mut n.vars {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::ExprList(n) => {
            visitor.expr_list(n);
            if let Some(list) = &mut n.items {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::ExprMethodCall(n) => {
            visitor.expr_method_call(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.method {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.args {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::ExprNullsafeMethodCall(n) => {
            visitor.expr_nullsafe_method_call(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.method {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.args {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::ExprNullsafePropertyFetch(n) => {
            visitor.expr_nullsafe_property_fetch(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.prop {
                traverse(visitor, child);
            }
        }
        Node::ExprNew(n) => {
            visitor.expr_new(n);
            if let Some(child) = &mut n.class {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.args {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::ExprPostDec(n) => {
            visitor.expr_post_dec(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
        }
        Node::ExprPostInc(n) => {
            visitor.expr_post_inc(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
        }
        Node::ExprPreDec(n) => {
            visitor.expr_pre_dec(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
        }
        Node::ExprPreInc(n) => {
            visitor.expr_pre_inc(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
        }
        Node::ExprPrint(n) => {
            visitor.expr_print(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprPropertyFetch(n) => {
            visitor.expr_property_fetch(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.prop {
                traverse(visitor, child);
            }
        }
        Node::ExprRequire(n) => {
            visitor.expr_require(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprRequireOnce(n) => {
            visitor.expr_require_once(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprShellExec(n) => {
            visitor.expr_shell_exec(n);
            if let Some(list) = &mut n.parts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::ExprStaticCall(n) => {
            visitor.expr_static_call(n);
            if let Some(child) = &mut n.class {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.call {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.args {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::ExprStaticPropertyFetch(n) => {
            visitor.expr_static_property_fetch(n);
            if let Some(child) = &mut n.class {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.prop {
                traverse(visitor, child);
            }
        }
        Node::ExprTernary(n) => {
            visitor.expr_ternary(n);
            if let Some(child) = &mut n.cond {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.if_true {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.if_false {
                traverse(visitor, child);
            }
        }
        Node::ExprMatch(n) => {
            visitor.expr_match(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
            if let Some(list) = &mut n.arms {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::MatchArm(n) => {
            visitor.match_arm(n);
            if let Some(list) = &mut n.exprs {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
            if let Some(child) = &mut n.return_expr {
                traverse(visitor, child);
            }
        }
        Node::ExprUnaryMinus(n) => {
            visitor.expr_unary_minus(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprUnaryPlus(n) => {
            visitor.expr_unary_plus(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprVariable(n) => {
            visitor.expr_variable(n);
            if let Some(child) = &mut n.name {
                traverse(visitor, child);
            }
        }
        Node::ExprYield(n) => {
            visitor.expr_yield(n);
            if let Some(child) = &mut n.key {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.val {
                traverse(visitor, child);
            }
        }
        Node::ExprYieldFrom(n) => {
            visitor.expr_yield_from(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprAssign(n) => {
            visitor.expr_assign(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprAssignReference(n) => {
            visitor.expr_assign_reference(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprAssignBitwiseAnd(n) => {
            visitor.expr_assign_bitwise_and(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprAssignBitwiseOr(n) => {
            visitor.expr_assign_bitwise_or(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprAssignBitwiseXor(n) => {
            visitor.expr_assign_bitwise_xor(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprAssignCoalesce(n) => {
            visitor.expr_assign_coalesce(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprAssignConcat(n) => {
            visitor.expr_assign_concat(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprAssignDiv(n) => {
            visitor.expr_assign_div(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprAssignMinus(n) => {
            visitor.expr_assign_minus(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprAssignMod(n) => {
            visitor.expr_assign_mod(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprAssignMul(n) => {
            visitor.expr_assign_mul(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprAssignPlus(n) => {
            visitor.expr_assign_plus(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprAssignPow(n) => {
            visitor.expr_assign_pow(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprAssignShiftLeft(n) => {
            visitor.expr_assign_shift_left(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprAssignShiftRight(n) => {
            visitor.expr_assign_shift_right(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryBitwiseAnd(n) => {
            visitor.expr_binary_bitwise_and(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryBitwiseOr(n) => {
            visitor.expr_binary_bitwise_or(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryBitwiseXor(n) => {
            visitor.expr_binary_bitwise_xor(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryBooleanAnd(n) => {
            visitor.expr_binary_boolean_and(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryBooleanOr(n) => {
            visitor.expr_binary_boolean_or(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryCoalesce(n) => {
            visitor.expr_binary_coalesce(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryPipe(n) => {
            visitor.expr_binary_pipe(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryConcat(n) => {
            visitor.expr_binary_concat(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryDiv(n) => {
            visitor.expr_binary_div(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryEqual(n) => {
            visitor.expr_binary_equal(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryGreater(n) => {
            visitor.expr_binary_greater(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryGreaterOrEqual(n) => {
            visitor.expr_binary_greater_or_equal(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryIdentical(n) => {
            visitor.expr_binary_identical(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryLogicalAnd(n) => {
            visitor.expr_binary_logical_and(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryLogicalOr(n) => {
            visitor.expr_binary_logical_or(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryLogicalXor(n) => {
            visitor.expr_binary_logical_xor(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryMinus(n) => {
            visitor.expr_binary_minus(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryMod(n) => {
            visitor.expr_binary_mod(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryMul(n) => {
            visitor.expr_binary_mul(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryNotEqual(n) => {
            visitor.expr_binary_not_equal(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryNotIdentical(n) => {
            visitor.expr_binary_not_identical(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryPlus(n) => {
            visitor.expr_binary_plus(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryPow(n) => {
            visitor.expr_binary_pow(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryShiftLeft(n) => {
            visitor.expr_binary_shift_left(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinaryShiftRight(n) => {
            visitor.expr_binary_shift_right(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinarySmaller(n) => {
            visitor.expr_binary_smaller(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinarySmallerOrEqual(n) => {
            visitor.expr_binary_smaller_or_equal(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprBinarySpaceship(n) => {
            visitor.expr_binary_spaceship(n);
            if let Some(child) = &mut n.left {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.right {
                traverse(visitor, child);
            }
        }
        Node::ExprCastArray(n) => {
            visitor.expr_cast_array(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprCastBool(n) => {
            visitor.expr_cast_bool(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprCastDouble(n) => {
            visitor.expr_cast_double(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprCastInt(n) => {
            visitor.expr_cast_int(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprCastObject(n) => {
            visitor.expr_cast_object(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprCastString(n) => {
            visitor.expr_cast_string(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprCastUnset(n) => {
            visitor.expr_cast_unset(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ExprCastVoid(n) => {
            visitor.expr_cast_void(n);
            if let Some(child) = &mut n.expr {
                traverse(visitor, child);
            }
        }
        Node::ScalarDnumber(n) => {
            visitor.scalar_dnumber(n);
        }
        Node::ScalarEncapsed(n) => {
            visitor.scalar_encapsed(n);
            if let Some(list) = &mut n.parts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::ScalarEncapsedStringPart(n) => {
            visitor.scalar_encapsed_string_part(n);
        }
        Node::ScalarEncapsedStringVar(n) => {
            visitor.scalar_encapsed_string_var(n);
            if let Some(child) = &mut n.name {
                traverse(visitor, child);
            }
            if let Some(child) = &mut n.dim {
                traverse(visitor, child);
            }
        }
        Node::ScalarEncapsedStringBrackets(n) => {
            visitor.scalar_encapsed_string_brackets(n);
            if let Some(child) = &mut n.var {
                traverse(visitor, child);
            }
        }
        Node::ScalarHeredoc(n) => {
            visitor.scalar_heredoc(n);
            if let Some(list) = &mut n.parts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::ScalarLnumber(n) => {
            visitor.scalar_lnumber(n);
        }
        Node::ScalarMagicConstant(n) => {
            visitor.scalar_magic_constant(n);
        }
        Node::ScalarString(n) => {
            visitor.scalar_string(n);
        }
        Node::Name(n) => {
            visitor.name_name(n);
            if let Some(list) = &mut n.parts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::NameFullyQualified(n) => {
            visitor.name_fully_qualified(n);
            if let Some(list) = &mut n.parts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::NameRelative(n) => {
            visitor.name_relative(n);
            if let Some(list) = &mut n.parts {
                for child in list.iter_mut() {
                    traverse(visitor, child);
                }
            }
        }
        Node::NamePart(n) => {
            visitor.name_name_part(n);
        }
    }
}
