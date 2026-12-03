//! First token of a subtree, generated from the node definitions: fields are
//! declared in source order, so the first token in field order is the first
//! one printed. Separator token lists are never first and are left out.

use crate::ast::Node;
use crate::token::Token;

/// First token of the subtree, the one carrying its leading whitespace and
/// comments, or `None` when the subtree holds no token.
pub fn leading_token<'a>(node: &Node<'a>) -> Option<&'a Token<'a>> {
    match node {
        Node::Root(n) => {
            for child in n.stmts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.end_tkn {
                return Some(token);
            }
            None
        }
        Node::Nullable(n) => {
            if let Some(token) = n.question_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::Union(n) => {
            for child in n.types.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            None
        }
        Node::Intersection(n) => {
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.types.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            None
        }
        Node::Parameter(n) => {
            for child in n.attr_groups.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            for child in n.modifiers.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.r#type.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn {
                return Some(token);
            }
            if let Some(token) = n.variadic_tkn {
                return Some(token);
            }
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.default_value.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.hooks.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::PropertyHook(n) => {
            for child in n.attr_groups.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            for child in n.modifiers.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.ampersand_tkn {
                return Some(token);
            }
            if let Some(token) = n.name.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.params.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.double_arrow_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::Identifier(n) => {
            if let Some(token) = n.identifier_tkn {
                return Some(token);
            }
            None
        }
        Node::Argument(n) => {
            if let Some(token) = n.name.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.variadic_tkn {
                return Some(token);
            }
            if let Some(token) = n.placeholder_tkn {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::Attribute(n) => {
            if let Some(token) = n.name.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.args.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            None
        }
        Node::AttributeGroup(n) => {
            if let Some(token) = n.open_attribute_tkn {
                return Some(token);
            }
            for child in n.attrs.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_attribute_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtBreak(n) => {
            if let Some(token) = n.break_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtCase(n) => {
            if let Some(token) = n.case_tkn {
                return Some(token);
            }
            if let Some(token) = n.cond.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.case_separator_tkn {
                return Some(token);
            }
            for child in n.stmts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            None
        }
        Node::StmtCatch(n) => {
            if let Some(token) = n.catch_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.types.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.stmts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtClass(n) => {
            for child in n.attr_groups.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            for child in n.modifiers.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.class_tkn {
                return Some(token);
            }
            if let Some(token) = n.name.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.args.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.extends_tkn {
                return Some(token);
            }
            if let Some(token) = n.extends.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.implements_tkn {
                return Some(token);
            }
            for child in n.implements.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.stmts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtClassConstList(n) => {
            for child in n.attr_groups.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            for child in n.modifiers.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.const_tkn {
                return Some(token);
            }
            if let Some(token) = n.r#type.as_ref().and_then(leading_token) {
                return Some(token);
            }
            for child in n.consts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtClassMethod(n) => {
            for child in n.attr_groups.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            for child in n.modifiers.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.function_tkn {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn {
                return Some(token);
            }
            if let Some(token) = n.name.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.params.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.return_type.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::StmtConstList(n) => {
            if let Some(token) = n.const_tkn {
                return Some(token);
            }
            for child in n.consts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtConstant(n) => {
            if let Some(token) = n.name.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::StmtContinue(n) => {
            if let Some(token) = n.continue_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtDeclare(n) => {
            if let Some(token) = n.declare_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.consts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.end_declare_tkn {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtDefault(n) => {
            if let Some(token) = n.default_tkn {
                return Some(token);
            }
            if let Some(token) = n.case_separator_tkn {
                return Some(token);
            }
            for child in n.stmts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            None
        }
        Node::StmtDo(n) => {
            if let Some(token) = n.do_tkn {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.while_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.cond.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtEcho(n) => {
            if let Some(token) = n.echo_tkn {
                return Some(token);
            }
            for child in n.exprs.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtElse(n) => {
            if let Some(token) = n.else_tkn {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::StmtElseIf(n) => {
            if let Some(token) = n.else_if_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.cond.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::StmtExpression(n) => {
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtFinally(n) => {
            if let Some(token) = n.finally_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.stmts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtFor(n) => {
            if let Some(token) = n.for_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.init.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.init_semi_colon_tkn {
                return Some(token);
            }
            for child in n.cond.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.cond_semi_colon_tkn {
                return Some(token);
            }
            for child in n.r#loop.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.end_for_tkn {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtForeach(n) => {
            if let Some(token) = n.foreach_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.as_tkn {
                return Some(token);
            }
            if let Some(token) = n.key.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.double_arrow_tkn {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn {
                return Some(token);
            }
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.end_foreach_tkn {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtFunction(n) => {
            for child in n.attr_groups.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.function_tkn {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn {
                return Some(token);
            }
            if let Some(token) = n.name.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.params.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.return_type.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.stmts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtGlobal(n) => {
            if let Some(token) = n.global_tkn {
                return Some(token);
            }
            for child in n.vars.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtGoto(n) => {
            if let Some(token) = n.goto_tkn {
                return Some(token);
            }
            if let Some(token) = n.label.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtHaltCompiler(n) => {
            if let Some(token) = n.halt_compiler_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtIf(n) => {
            if let Some(token) = n.if_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.cond.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_ref().and_then(leading_token) {
                return Some(token);
            }
            for child in n.else_if.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.r#else.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.end_if_tkn {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtInlineHtml(n) => {
            if let Some(token) = n.inline_html_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtEnum(n) => {
            for child in n.attr_groups.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.enum_tkn {
                return Some(token);
            }
            if let Some(token) = n.name.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.r#type.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.implements_tkn {
                return Some(token);
            }
            for child in n.implements.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.stmts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtEnumCase(n) => {
            for child in n.attr_groups.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.case_tkn {
                return Some(token);
            }
            if let Some(token) = n.name.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtInterface(n) => {
            for child in n.attr_groups.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.interface_tkn {
                return Some(token);
            }
            if let Some(token) = n.name.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.extends_tkn {
                return Some(token);
            }
            for child in n.extends.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.stmts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtLabel(n) => {
            if let Some(token) = n.name.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtNamespace(n) => {
            if let Some(token) = n.ns_tkn {
                return Some(token);
            }
            if let Some(token) = n.name.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.stmts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtNop(n) => {
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtProperty(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::StmtPropertyList(n) => {
            for child in n.attr_groups.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            for child in n.modifiers.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.r#type.as_ref().and_then(leading_token) {
                return Some(token);
            }
            for child in n.props.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.hooks.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtReturn(n) => {
            if let Some(token) = n.return_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtStatic(n) => {
            if let Some(token) = n.static_tkn {
                return Some(token);
            }
            for child in n.vars.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtStaticVar(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::StmtStmtList(n) => {
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.stmts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtSwitch(n) => {
            if let Some(token) = n.switch_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.cond.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.case_separator_tkn {
                return Some(token);
            }
            for child in n.cases.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.end_switch_tkn {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtThrow(n) => {
            if let Some(token) = n.throw_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtTrait(n) => {
            for child in n.attr_groups.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.trait_tkn {
                return Some(token);
            }
            if let Some(token) = n.name.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.stmts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtTraitUse(n) => {
            if let Some(token) = n.use_tkn {
                return Some(token);
            }
            for child in n.traits.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.adaptations.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtTraitUseAlias(n) => {
            if let Some(token) = n.r#trait.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.double_colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.method.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.as_tkn {
                return Some(token);
            }
            if let Some(token) = n.modifier.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.alias.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtTraitUsePrecedence(n) => {
            if let Some(token) = n.r#trait.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.double_colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.method.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.insteadof_tkn {
                return Some(token);
            }
            for child in n.insteadof.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtTry(n) => {
            if let Some(token) = n.try_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.stmts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.catches.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.finally.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::StmtUnset(n) => {
            if let Some(token) = n.unset_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.vars.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtUseList(n) => {
            if let Some(token) = n.use_tkn {
                return Some(token);
            }
            if let Some(token) = n.r#type.as_ref().and_then(leading_token) {
                return Some(token);
            }
            for child in n.uses.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtGroupUseList(n) => {
            if let Some(token) = n.use_tkn {
                return Some(token);
            }
            if let Some(token) = n.r#type.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.leading_ns_separator_tkn {
                return Some(token);
            }
            if let Some(token) = n.prefix.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.ns_separator_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.uses.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::StmtUse(n) => {
            if let Some(token) = n.r#type.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.ns_separator_tkn {
                return Some(token);
            }
            if let Some(token) = n.r#use.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.as_tkn {
                return Some(token);
            }
            if let Some(token) = n.alias.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::StmtWhile(n) => {
            if let Some(token) = n.while_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.cond.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.end_while_tkn {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprArray(n) => {
            if let Some(token) = n.array_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_bracket_tkn {
                return Some(token);
            }
            for child in n.items.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprArrayDimFetch(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.open_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.dim.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprArrayItem(n) => {
            if let Some(token) = n.ellipsis_tkn {
                return Some(token);
            }
            if let Some(token) = n.key.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.double_arrow_tkn {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn {
                return Some(token);
            }
            if let Some(token) = n.val.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprArrowFunction(n) => {
            for child in n.attr_groups.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.static_tkn {
                return Some(token);
            }
            if let Some(token) = n.fn_tkn {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.params.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.return_type.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.double_arrow_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBrackets(n) => {
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprBitwiseNot(n) => {
            if let Some(token) = n.tilda_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBooleanNot(n) => {
            if let Some(token) = n.exclamation_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprClassConstFetch(n) => {
            if let Some(token) = n.class.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.double_colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.r#const.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprClone(n) => {
            if let Some(token) = n.clone_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprThrow(n) => {
            if let Some(token) = n.throw_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprClosure(n) => {
            for child in n.attr_groups.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.static_tkn {
                return Some(token);
            }
            if let Some(token) = n.function_tkn {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.params.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.use_tkn {
                return Some(token);
            }
            if let Some(token) = n.use_open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.uses.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.use_close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.return_type.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.stmts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprClosureUse(n) => {
            if let Some(token) = n.ampersand_tkn {
                return Some(token);
            }
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprConstFetch(n) => {
            if let Some(token) = n.r#const.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprEmpty(n) => {
            if let Some(token) = n.empty_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprErrorSuppress(n) => {
            if let Some(token) = n.at_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprEval(n) => {
            if let Some(token) = n.eval_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprExit(n) => {
            if let Some(token) = n.exit_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprFunctionCall(n) => {
            if let Some(token) = n.function.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.args.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprInclude(n) => {
            if let Some(token) = n.include_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprIncludeOnce(n) => {
            if let Some(token) = n.include_once_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprInstanceOf(n) => {
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.instance_of_tkn {
                return Some(token);
            }
            if let Some(token) = n.class.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprIsset(n) => {
            if let Some(token) = n.isset_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.vars.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprList(n) => {
            if let Some(token) = n.list_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_bracket_tkn {
                return Some(token);
            }
            for child in n.items.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprMethodCall(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.object_operator_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.method.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.args.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprNullsafeMethodCall(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.object_operator_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.method.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.args.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprNullsafePropertyFetch(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.object_operator_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.prop.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprNew(n) => {
            if let Some(token) = n.new_tkn {
                return Some(token);
            }
            if let Some(token) = n.class.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.args.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprPostDec(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.dec_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprPostInc(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.inc_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprPreDec(n) => {
            if let Some(token) = n.dec_tkn {
                return Some(token);
            }
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprPreInc(n) => {
            if let Some(token) = n.inc_tkn {
                return Some(token);
            }
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprPrint(n) => {
            if let Some(token) = n.print_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprPropertyFetch(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.object_operator_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.prop.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprRequire(n) => {
            if let Some(token) = n.require_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprRequireOnce(n) => {
            if let Some(token) = n.require_once_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprShellExec(n) => {
            if let Some(token) = n.open_backtick_tkn {
                return Some(token);
            }
            for child in n.parts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_backtick_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprStaticCall(n) => {
            if let Some(token) = n.class.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.double_colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.call.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            for child in n.args.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprStaticPropertyFetch(n) => {
            if let Some(token) = n.class.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.double_colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.prop.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprTernary(n) => {
            if let Some(token) = n.cond.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.question_tkn {
                return Some(token);
            }
            if let Some(token) = n.if_true.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn {
                return Some(token);
            }
            if let Some(token) = n.if_false.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprMatch(n) => {
            if let Some(token) = n.match_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            for child in n.arms.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::MatchArm(n) => {
            if let Some(token) = n.default_tkn {
                return Some(token);
            }
            for child in n.exprs.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.double_arrow_tkn {
                return Some(token);
            }
            if let Some(token) = n.return_expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprUnaryMinus(n) => {
            if let Some(token) = n.minus_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprUnaryPlus(n) => {
            if let Some(token) = n.plus_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprVariable(n) => {
            if let Some(token) = n.dollar_tkn {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.name.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::ExprYield(n) => {
            if let Some(token) = n.yield_tkn {
                return Some(token);
            }
            if let Some(token) = n.key.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.double_arrow_tkn {
                return Some(token);
            }
            if let Some(token) = n.val.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprYieldFrom(n) => {
            if let Some(token) = n.yield_from_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprAssign(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignReference(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignBitwiseAnd(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignBitwiseOr(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignBitwiseXor(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignCoalesce(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignConcat(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignDiv(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignMinus(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignMod(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignMul(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignPlus(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignPow(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignShiftLeft(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignShiftRight(n) => {
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryBitwiseAnd(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryBitwiseOr(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryBitwiseXor(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryBooleanAnd(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryBooleanOr(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryCoalesce(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryPipe(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryConcat(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryDiv(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryEqual(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryGreater(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryGreaterOrEqual(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryIdentical(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryLogicalAnd(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryLogicalOr(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryLogicalXor(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryMinus(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryMod(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryMul(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryNotEqual(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryNotIdentical(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryPlus(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryPow(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryShiftLeft(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryShiftRight(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinarySmaller(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinarySmallerOrEqual(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprBinarySpaceship(n) => {
            if let Some(token) = n.left.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn {
                return Some(token);
            }
            if let Some(token) = n.right.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprCastArray(n) => {
            if let Some(token) = n.cast_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprCastBool(n) => {
            if let Some(token) = n.cast_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprCastDouble(n) => {
            if let Some(token) = n.cast_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprCastInt(n) => {
            if let Some(token) = n.cast_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprCastObject(n) => {
            if let Some(token) = n.cast_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprCastString(n) => {
            if let Some(token) = n.cast_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprCastUnset(n) => {
            if let Some(token) = n.cast_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ExprCastVoid(n) => {
            if let Some(token) = n.cast_tkn {
                return Some(token);
            }
            if let Some(token) = n.expr.as_ref().and_then(leading_token) {
                return Some(token);
            }
            None
        }
        Node::ScalarDnumber(n) => {
            if let Some(token) = n.number_tkn {
                return Some(token);
            }
            None
        }
        Node::ScalarEncapsed(n) => {
            if let Some(token) = n.open_quote_tkn {
                return Some(token);
            }
            for child in n.parts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_quote_tkn {
                return Some(token);
            }
            None
        }
        Node::ScalarEncapsedStringPart(n) => {
            if let Some(token) = n.encapsed_str_tkn {
                return Some(token);
            }
            None
        }
        Node::ScalarEncapsedStringVar(n) => {
            if let Some(token) = n.dollar_open_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.name.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.open_square_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.dim.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_square_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::ScalarEncapsedStringBrackets(n) => {
            if let Some(token) = n.open_curly_bracket_tkn {
                return Some(token);
            }
            if let Some(token) = n.var.as_ref().and_then(leading_token) {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn {
                return Some(token);
            }
            None
        }
        Node::ScalarHeredoc(n) => {
            if let Some(token) = n.open_heredoc_tkn {
                return Some(token);
            }
            for child in n.parts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_heredoc_tkn {
                return Some(token);
            }
            None
        }
        Node::ScalarLnumber(n) => {
            if let Some(token) = n.number_tkn {
                return Some(token);
            }
            None
        }
        Node::ScalarMagicConstant(n) => {
            if let Some(token) = n.magic_const_tkn {
                return Some(token);
            }
            None
        }
        Node::ScalarString(n) => {
            if let Some(token) = n.minus_tkn {
                return Some(token);
            }
            if let Some(token) = n.string_tkn {
                return Some(token);
            }
            None
        }
        Node::Name(n) => {
            for child in n.parts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            None
        }
        Node::NameFullyQualified(n) => {
            if let Some(token) = n.ns_separator_tkn {
                return Some(token);
            }
            for child in n.parts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            None
        }
        Node::NameRelative(n) => {
            if let Some(token) = n.ns_tkn {
                return Some(token);
            }
            if let Some(token) = n.ns_separator_tkn {
                return Some(token);
            }
            for child in n.parts.iter().flatten() {
                if let Some(token) = leading_token(child) {
                    return Some(token);
                }
            }
            None
        }
        Node::NamePart(n) => {
            if let Some(token) = n.string_tkn {
                return Some(token);
            }
            None
        }
    }
}

/// Slot holding the first token of the subtree, to swap it for another one.
pub fn leading_token_mut<'t, 'a>(node: &'t mut Node<'a>) -> Option<&'t mut &'a Token<'a>> {
    match node {
        Node::Root(n) => {
            for child in n.stmts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.end_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::Nullable(n) => {
            if let Some(token) = n.question_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::Union(n) => {
            for child in n.types.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            None
        }
        Node::Intersection(n) => {
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.types.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::Parameter(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            for child in n.modifiers.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.r#type.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.variadic_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.default_value.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.hooks.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::PropertyHook(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            for child in n.modifiers.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.ampersand_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.name.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.params.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.double_arrow_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::Identifier(n) => {
            if let Some(token) = n.identifier_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::Argument(n) => {
            if let Some(token) = n.name.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.variadic_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.placeholder_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::Attribute(n) => {
            if let Some(token) = n.name.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.args.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::AttributeGroup(n) => {
            if let Some(token) = n.open_attribute_tkn.as_mut() {
                return Some(token);
            }
            for child in n.attrs.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_attribute_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtBreak(n) => {
            if let Some(token) = n.break_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtCase(n) => {
            if let Some(token) = n.case_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.cond.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.case_separator_tkn.as_mut() {
                return Some(token);
            }
            for child in n.stmts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            None
        }
        Node::StmtCatch(n) => {
            if let Some(token) = n.catch_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.types.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.stmts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtClass(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            for child in n.modifiers.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.class_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.name.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.args.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.extends_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.extends.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.implements_tkn.as_mut() {
                return Some(token);
            }
            for child in n.implements.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.stmts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtClassConstList(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            for child in n.modifiers.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.const_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.r#type.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            for child in n.consts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtClassMethod(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            for child in n.modifiers.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.function_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.name.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.params.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.return_type.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::StmtConstList(n) => {
            if let Some(token) = n.const_tkn.as_mut() {
                return Some(token);
            }
            for child in n.consts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtConstant(n) => {
            if let Some(token) = n.name.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::StmtContinue(n) => {
            if let Some(token) = n.continue_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtDeclare(n) => {
            if let Some(token) = n.declare_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.consts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.end_declare_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtDefault(n) => {
            if let Some(token) = n.default_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.case_separator_tkn.as_mut() {
                return Some(token);
            }
            for child in n.stmts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            None
        }
        Node::StmtDo(n) => {
            if let Some(token) = n.do_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.while_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.cond.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtEcho(n) => {
            if let Some(token) = n.echo_tkn.as_mut() {
                return Some(token);
            }
            for child in n.exprs.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtElse(n) => {
            if let Some(token) = n.else_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::StmtElseIf(n) => {
            if let Some(token) = n.else_if_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.cond.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::StmtExpression(n) => {
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtFinally(n) => {
            if let Some(token) = n.finally_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.stmts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtFor(n) => {
            if let Some(token) = n.for_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.init.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.init_semi_colon_tkn.as_mut() {
                return Some(token);
            }
            for child in n.cond.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.cond_semi_colon_tkn.as_mut() {
                return Some(token);
            }
            for child in n.r#loop.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.end_for_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtForeach(n) => {
            if let Some(token) = n.foreach_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.as_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.key.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.double_arrow_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.end_foreach_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtFunction(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.function_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.name.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.params.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.return_type.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.stmts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtGlobal(n) => {
            if let Some(token) = n.global_tkn.as_mut() {
                return Some(token);
            }
            for child in n.vars.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtGoto(n) => {
            if let Some(token) = n.goto_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.label.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtHaltCompiler(n) => {
            if let Some(token) = n.halt_compiler_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtIf(n) => {
            if let Some(token) = n.if_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.cond.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            for child in n.else_if.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.r#else.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.end_if_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtInlineHtml(n) => {
            if let Some(token) = n.inline_html_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtEnum(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.enum_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.name.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.r#type.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.implements_tkn.as_mut() {
                return Some(token);
            }
            for child in n.implements.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.stmts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtEnumCase(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.case_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.name.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtInterface(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.interface_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.name.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.extends_tkn.as_mut() {
                return Some(token);
            }
            for child in n.extends.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.stmts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtLabel(n) => {
            if let Some(token) = n.name.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtNamespace(n) => {
            if let Some(token) = n.ns_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.name.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.stmts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtNop(n) => {
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtProperty(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::StmtPropertyList(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            for child in n.modifiers.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.r#type.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            for child in n.props.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.hooks.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtReturn(n) => {
            if let Some(token) = n.return_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtStatic(n) => {
            if let Some(token) = n.static_tkn.as_mut() {
                return Some(token);
            }
            for child in n.vars.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtStaticVar(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::StmtStmtList(n) => {
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.stmts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtSwitch(n) => {
            if let Some(token) = n.switch_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.cond.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.case_separator_tkn.as_mut() {
                return Some(token);
            }
            for child in n.cases.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.end_switch_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtThrow(n) => {
            if let Some(token) = n.throw_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtTrait(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.trait_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.name.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.stmts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtTraitUse(n) => {
            if let Some(token) = n.use_tkn.as_mut() {
                return Some(token);
            }
            for child in n.traits.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.adaptations.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtTraitUseAlias(n) => {
            if let Some(token) = n.r#trait.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.double_colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.method.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.as_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.modifier.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.alias.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtTraitUsePrecedence(n) => {
            if let Some(token) = n.r#trait.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.double_colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.method.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.insteadof_tkn.as_mut() {
                return Some(token);
            }
            for child in n.insteadof.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtTry(n) => {
            if let Some(token) = n.try_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.stmts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.catches.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.finally.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::StmtUnset(n) => {
            if let Some(token) = n.unset_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.vars.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtUseList(n) => {
            if let Some(token) = n.use_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.r#type.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            for child in n.uses.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtGroupUseList(n) => {
            if let Some(token) = n.use_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.r#type.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.leading_ns_separator_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.prefix.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.ns_separator_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.uses.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::StmtUse(n) => {
            if let Some(token) = n.r#type.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.ns_separator_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.r#use.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.as_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.alias.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::StmtWhile(n) => {
            if let Some(token) = n.while_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.cond.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.stmt.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.end_while_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.semi_colon_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprArray(n) => {
            if let Some(token) = n.array_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.items.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprArrayDimFetch(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.open_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.dim.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprArrayItem(n) => {
            if let Some(token) = n.ellipsis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.key.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.double_arrow_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.val.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprArrowFunction(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.static_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.fn_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.params.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.return_type.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.double_arrow_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBrackets(n) => {
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprBitwiseNot(n) => {
            if let Some(token) = n.tilda_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBooleanNot(n) => {
            if let Some(token) = n.exclamation_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprClassConstFetch(n) => {
            if let Some(token) = n.class.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.double_colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.r#const.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprClone(n) => {
            if let Some(token) = n.clone_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprThrow(n) => {
            if let Some(token) = n.throw_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprClosure(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.static_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.function_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.params.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.use_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.use_open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.uses.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.use_close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.return_type.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.stmts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprClosureUse(n) => {
            if let Some(token) = n.ampersand_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprConstFetch(n) => {
            if let Some(token) = n.r#const.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprEmpty(n) => {
            if let Some(token) = n.empty_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprErrorSuppress(n) => {
            if let Some(token) = n.at_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprEval(n) => {
            if let Some(token) = n.eval_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprExit(n) => {
            if let Some(token) = n.exit_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprFunctionCall(n) => {
            if let Some(token) = n.function.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.args.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprInclude(n) => {
            if let Some(token) = n.include_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprIncludeOnce(n) => {
            if let Some(token) = n.include_once_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprInstanceOf(n) => {
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.instance_of_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.class.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprIsset(n) => {
            if let Some(token) = n.isset_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.vars.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprList(n) => {
            if let Some(token) = n.list_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.items.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprMethodCall(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.object_operator_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.method.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.args.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprNullsafeMethodCall(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.object_operator_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.method.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.args.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprNullsafePropertyFetch(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.object_operator_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.prop.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprNew(n) => {
            if let Some(token) = n.new_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.class.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.args.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprPostDec(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.dec_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprPostInc(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.inc_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprPreDec(n) => {
            if let Some(token) = n.dec_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprPreInc(n) => {
            if let Some(token) = n.inc_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprPrint(n) => {
            if let Some(token) = n.print_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprPropertyFetch(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.object_operator_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.prop.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprRequire(n) => {
            if let Some(token) = n.require_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprRequireOnce(n) => {
            if let Some(token) = n.require_once_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprShellExec(n) => {
            if let Some(token) = n.open_backtick_tkn.as_mut() {
                return Some(token);
            }
            for child in n.parts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_backtick_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprStaticCall(n) => {
            if let Some(token) = n.class.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.double_colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.call.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            for child in n.args.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprStaticPropertyFetch(n) => {
            if let Some(token) = n.class.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.double_colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.prop.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprTernary(n) => {
            if let Some(token) = n.cond.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.question_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.if_true.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.colon_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.if_false.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprMatch(n) => {
            if let Some(token) = n.match_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_parenthesis_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            for child in n.arms.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::MatchArm(n) => {
            if let Some(token) = n.default_tkn.as_mut() {
                return Some(token);
            }
            for child in n.exprs.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.double_arrow_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.return_expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprUnaryMinus(n) => {
            if let Some(token) = n.minus_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprUnaryPlus(n) => {
            if let Some(token) = n.plus_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprVariable(n) => {
            if let Some(token) = n.dollar_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.name.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ExprYield(n) => {
            if let Some(token) = n.yield_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.key.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.double_arrow_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.val.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprYieldFrom(n) => {
            if let Some(token) = n.yield_from_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprAssign(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignReference(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.ampersand_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignBitwiseAnd(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignBitwiseOr(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignBitwiseXor(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignCoalesce(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignConcat(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignDiv(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignMinus(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignMod(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignMul(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignPlus(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignPow(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignShiftLeft(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprAssignShiftRight(n) => {
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.equal_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryBitwiseAnd(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryBitwiseOr(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryBitwiseXor(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryBooleanAnd(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryBooleanOr(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryCoalesce(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryPipe(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryConcat(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryDiv(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryEqual(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryGreater(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryGreaterOrEqual(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryIdentical(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryLogicalAnd(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryLogicalOr(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryLogicalXor(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryMinus(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryMod(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryMul(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryNotEqual(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryNotIdentical(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryPlus(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryPow(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryShiftLeft(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinaryShiftRight(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinarySmaller(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinarySmallerOrEqual(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprBinarySpaceship(n) => {
            if let Some(token) = n.left.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.op_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.right.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprCastArray(n) => {
            if let Some(token) = n.cast_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprCastBool(n) => {
            if let Some(token) = n.cast_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprCastDouble(n) => {
            if let Some(token) = n.cast_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprCastInt(n) => {
            if let Some(token) = n.cast_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprCastObject(n) => {
            if let Some(token) = n.cast_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprCastString(n) => {
            if let Some(token) = n.cast_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprCastUnset(n) => {
            if let Some(token) = n.cast_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ExprCastVoid(n) => {
            if let Some(token) = n.cast_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.expr.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            None
        }
        Node::ScalarDnumber(n) => {
            if let Some(token) = n.number_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ScalarEncapsed(n) => {
            if let Some(token) = n.open_quote_tkn.as_mut() {
                return Some(token);
            }
            for child in n.parts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_quote_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ScalarEncapsedStringPart(n) => {
            if let Some(token) = n.encapsed_str_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ScalarEncapsedStringVar(n) => {
            if let Some(token) = n.dollar_open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.name.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.open_square_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.dim.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_square_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ScalarEncapsedStringBrackets(n) => {
            if let Some(token) = n.open_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.var.as_mut().and_then(leading_token_mut) {
                return Some(token);
            }
            if let Some(token) = n.close_curly_bracket_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ScalarHeredoc(n) => {
            if let Some(token) = n.open_heredoc_tkn.as_mut() {
                return Some(token);
            }
            for child in n.parts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            if let Some(token) = n.close_heredoc_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ScalarLnumber(n) => {
            if let Some(token) = n.number_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ScalarMagicConstant(n) => {
            if let Some(token) = n.magic_const_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::ScalarString(n) => {
            if let Some(token) = n.minus_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.string_tkn.as_mut() {
                return Some(token);
            }
            None
        }
        Node::Name(n) => {
            for child in n.parts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            None
        }
        Node::NameFullyQualified(n) => {
            if let Some(token) = n.ns_separator_tkn.as_mut() {
                return Some(token);
            }
            for child in n.parts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            None
        }
        Node::NameRelative(n) => {
            if let Some(token) = n.ns_tkn.as_mut() {
                return Some(token);
            }
            if let Some(token) = n.ns_separator_tkn.as_mut() {
                return Some(token);
            }
            for child in n.parts.iter_mut().flatten() {
                if let Some(token) = leading_token_mut(child) {
                    return Some(token);
                }
            }
            None
        }
        Node::NamePart(n) => {
            if let Some(token) = n.string_tkn.as_mut() {
                return Some(token);
            }
            None
        }
    }
}
