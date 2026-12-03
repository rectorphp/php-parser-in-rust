// Generated from the Go dumper; do not edit by hand.

use crate::ast::*;
use crate::visitor::dumper::Dumper;

impl Dumper {
    pub(crate) fn dump_node(&mut self, node: &Node<'_>) {
        match node {
            Node::Root(n) => {
                self.print(0, "&ast.Root{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("Stmts", n.stmts.as_deref());
                self.dump_token("EndTkn", n.end_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::Nullable(n) => {
                self.print(0, "&ast.Nullable{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("QuestionTkn", n.question_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::Union(n) => {
                self.print(0, "&ast.Union{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("Types", n.types.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::Intersection(n) => {
                self.print(0, "&ast.Intersection{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("Types", n.types.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::Parameter(n) => {
                self.print(0, "&ast.Parameter{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("AttrGroups", n.attr_groups.as_deref());
                self.dump_vertex_list("Modifiers", n.modifiers.as_deref());
                self.dump_vertex("Type", n.r#type.as_ref());
                self.dump_token("AmpersandTkn", n.ampersand_tkn.as_ref());
                self.dump_token("VariadicTkn", n.variadic_tkn.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("DefaultValue", n.default_value.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Hooks", n.hooks.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::PropertyHook(n) => {
                self.print(0, "&ast.PropertyHook{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("AttrGroups", n.attr_groups.as_deref());
                self.dump_vertex_list("Modifiers", n.modifiers.as_deref());
                self.dump_token("AmpersandTkn", n.ampersand_tkn.as_ref());
                self.dump_vertex("Name", n.name.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Params", n.params.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("DoubleArrowTkn", n.double_arrow_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.dump_vertex("Stmt", n.stmt.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::Identifier(n) => {
                self.print(0, "&ast.Identifier{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("IdentifierTkn", n.identifier_tkn.as_ref());
                self.dump_value("Value", n.value.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::Argument(n) => {
                self.print(0, "&ast.Argument{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Name", n.name.as_ref());
                self.dump_token("ColonTkn", n.colon_tkn.as_ref());
                self.dump_token("AmpersandTkn", n.ampersand_tkn.as_ref());
                self.dump_token("VariadicTkn", n.variadic_tkn.as_ref());
                self.dump_token("PlaceholderTkn", n.placeholder_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::Attribute(n) => {
                self.print(0, "&ast.Attribute{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Name", n.name.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Args", n.args.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::AttributeGroup(n) => {
                self.print(0, "&ast.AttributeGroup{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("OpenAttributeTkn", n.open_attribute_tkn.as_ref());
                self.dump_vertex_list("Attrs", n.attrs.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseAttributeTkn", n.close_attribute_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtBreak(n) => {
                self.print(0, "&ast.StmtBreak{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("BreakTkn", n.break_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtCase(n) => {
                self.print(0, "&ast.StmtCase{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("CaseTkn", n.case_tkn.as_ref());
                self.dump_vertex("Cond", n.cond.as_ref());
                self.dump_token("CaseSeparatorTkn", n.case_separator_tkn.as_ref());
                self.dump_vertex_list("Stmts", n.stmts.as_deref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtCatch(n) => {
                self.print(0, "&ast.StmtCatch{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("CatchTkn", n.catch_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Types", n.types.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Stmts", n.stmts.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtClass(n) => {
                self.print(0, "&ast.StmtClass{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("AttrGroups", n.attr_groups.as_deref());
                self.dump_vertex_list("Modifiers", n.modifiers.as_deref());
                self.dump_token("ClassTkn", n.class_tkn.as_ref());
                self.dump_vertex("Name", n.name.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Args", n.args.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("ExtendsTkn", n.extends_tkn.as_ref());
                self.dump_vertex("Extends", n.extends.as_ref());
                self.dump_token("ImplementsTkn", n.implements_tkn.as_ref());
                self.dump_vertex_list("Implements", n.implements.as_deref());
                self.dump_token_list(
                    "ImplementsSeparatorTkns",
                    n.implements_separator_tkns.as_deref(),
                );
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Stmts", n.stmts.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtClassConstList(n) => {
                self.print(0, "&ast.StmtClassConstList{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("AttrGroups", n.attr_groups.as_deref());
                self.dump_vertex_list("Modifiers", n.modifiers.as_deref());
                self.dump_token("ConstTkn", n.const_tkn.as_ref());
                self.dump_vertex("Type", n.r#type.as_ref());
                self.dump_vertex_list("Consts", n.consts.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtClassMethod(n) => {
                self.print(0, "&ast.StmtClassMethod{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("AttrGroups", n.attr_groups.as_deref());
                self.dump_vertex_list("Modifiers", n.modifiers.as_deref());
                self.dump_token("FunctionTkn", n.function_tkn.as_ref());
                self.dump_token("AmpersandTkn", n.ampersand_tkn.as_ref());
                self.dump_vertex("Name", n.name.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Params", n.params.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("ColonTkn", n.colon_tkn.as_ref());
                self.dump_vertex("ReturnType", n.return_type.as_ref());
                self.dump_vertex("Stmt", n.stmt.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtConstList(n) => {
                self.print(0, "&ast.StmtConstList{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("ConstTkn", n.const_tkn.as_ref());
                self.dump_vertex_list("Consts", n.consts.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtConstant(n) => {
                self.print(0, "&ast.StmtConstant{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Name", n.name.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtContinue(n) => {
                self.print(0, "&ast.StmtContinue{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("ContinueTkn", n.continue_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtDeclare(n) => {
                self.print(0, "&ast.StmtDeclare{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("DeclareTkn", n.declare_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Consts", n.consts.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("ColonTkn", n.colon_tkn.as_ref());
                self.dump_vertex("Stmt", n.stmt.as_ref());
                self.dump_token("EndDeclareTkn", n.end_declare_tkn.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtDefault(n) => {
                self.print(0, "&ast.StmtDefault{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("DefaultTkn", n.default_tkn.as_ref());
                self.dump_token("CaseSeparatorTkn", n.case_separator_tkn.as_ref());
                self.dump_vertex_list("Stmts", n.stmts.as_deref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtDo(n) => {
                self.print(0, "&ast.StmtDo{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("DoTkn", n.do_tkn.as_ref());
                self.dump_vertex("Stmt", n.stmt.as_ref());
                self.dump_token("WhileTkn", n.while_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex("Cond", n.cond.as_ref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtEcho(n) => {
                self.print(0, "&ast.StmtEcho{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("EchoTkn", n.echo_tkn.as_ref());
                self.dump_vertex_list("Exprs", n.exprs.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtElse(n) => {
                self.print(0, "&ast.StmtElse{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("ElseTkn", n.else_tkn.as_ref());
                self.dump_token("ColonTkn", n.colon_tkn.as_ref());
                self.dump_vertex("Stmt", n.stmt.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtElseIf(n) => {
                self.print(0, "&ast.StmtElseIf{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("ElseIfTkn", n.else_if_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex("Cond", n.cond.as_ref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("ColonTkn", n.colon_tkn.as_ref());
                self.dump_vertex("Stmt", n.stmt.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtExpression(n) => {
                self.print(0, "&ast.StmtExpression{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtFinally(n) => {
                self.print(0, "&ast.StmtFinally{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("FinallyTkn", n.finally_tkn.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Stmts", n.stmts.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtFor(n) => {
                self.print(0, "&ast.StmtFor{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("ForTkn", n.for_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Init", n.init.as_deref());
                self.dump_token_list("InitSeparatorTkns", n.init_separator_tkns.as_deref());
                self.dump_token("InitSemiColonTkn", n.init_semi_colon_tkn.as_ref());
                self.dump_vertex_list("Cond", n.cond.as_deref());
                self.dump_token_list("CondSeparatorTkns", n.cond_separator_tkns.as_deref());
                self.dump_token("CondSemiColonTkn", n.cond_semi_colon_tkn.as_ref());
                self.dump_vertex_list("Loop", n.r#loop.as_deref());
                self.dump_token_list("LoopSeparatorTkns", n.loop_separator_tkns.as_deref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("ColonTkn", n.colon_tkn.as_ref());
                self.dump_vertex("Stmt", n.stmt.as_ref());
                self.dump_token("EndForTkn", n.end_for_tkn.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtForeach(n) => {
                self.print(0, "&ast.StmtForeach{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("ForeachTkn", n.foreach_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.dump_token("AsTkn", n.as_tkn.as_ref());
                self.dump_vertex("Key", n.key.as_ref());
                self.dump_token("DoubleArrowTkn", n.double_arrow_tkn.as_ref());
                self.dump_token("AmpersandTkn", n.ampersand_tkn.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("ColonTkn", n.colon_tkn.as_ref());
                self.dump_vertex("Stmt", n.stmt.as_ref());
                self.dump_token("EndForeachTkn", n.end_foreach_tkn.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtFunction(n) => {
                self.print(0, "&ast.StmtFunction{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("AttrGroups", n.attr_groups.as_deref());
                self.dump_token("FunctionTkn", n.function_tkn.as_ref());
                self.dump_token("AmpersandTkn", n.ampersand_tkn.as_ref());
                self.dump_vertex("Name", n.name.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Params", n.params.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("ColonTkn", n.colon_tkn.as_ref());
                self.dump_vertex("ReturnType", n.return_type.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Stmts", n.stmts.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtGlobal(n) => {
                self.print(0, "&ast.StmtGlobal{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("GlobalTkn", n.global_tkn.as_ref());
                self.dump_vertex_list("Vars", n.vars.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtGoto(n) => {
                self.print(0, "&ast.StmtGoto{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("GotoTkn", n.goto_tkn.as_ref());
                self.dump_vertex("Label", n.label.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtHaltCompiler(n) => {
                self.print(0, "&ast.StmtHaltCompiler{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("HaltCompilerTkn", n.halt_compiler_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtIf(n) => {
                self.print(0, "&ast.StmtIf{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("IfTkn", n.if_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex("Cond", n.cond.as_ref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("ColonTkn", n.colon_tkn.as_ref());
                self.dump_vertex("Stmt", n.stmt.as_ref());
                self.dump_vertex_list("ElseIf", n.else_if.as_deref());
                self.dump_vertex("Else", n.r#else.as_ref());
                self.dump_token("EndIfTkn", n.end_if_tkn.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtInlineHtml(n) => {
                self.print(0, "&ast.StmtInlineHtml{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("InlineHtmlTkn", n.inline_html_tkn.as_ref());
                self.dump_value("Value", n.value.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtEnum(n) => {
                self.print(0, "&ast.StmtEnum{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("AttrGroups", n.attr_groups.as_deref());
                self.dump_token("EnumTkn", n.enum_tkn.as_ref());
                self.dump_vertex("Name", n.name.as_ref());
                self.dump_token("ColonTkn", n.colon_tkn.as_ref());
                self.dump_vertex("Type", n.r#type.as_ref());
                self.dump_token("ImplementsTkn", n.implements_tkn.as_ref());
                self.dump_vertex_list("Implements", n.implements.as_deref());
                self.dump_token_list(
                    "ImplementsSeparatorTkns",
                    n.implements_separator_tkns.as_deref(),
                );
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Stmts", n.stmts.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtEnumCase(n) => {
                self.print(0, "&ast.StmtEnumCase{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("AttrGroups", n.attr_groups.as_deref());
                self.dump_token("CaseTkn", n.case_tkn.as_ref());
                self.dump_vertex("Name", n.name.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtInterface(n) => {
                self.print(0, "&ast.StmtInterface{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("AttrGroups", n.attr_groups.as_deref());
                self.dump_token("InterfaceTkn", n.interface_tkn.as_ref());
                self.dump_vertex("Name", n.name.as_ref());
                self.dump_token("ExtendsTkn", n.extends_tkn.as_ref());
                self.dump_vertex_list("Extends", n.extends.as_deref());
                self.dump_token_list("ExtendsSeparatorTkns", n.extends_separator_tkns.as_deref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Stmts", n.stmts.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtLabel(n) => {
                self.print(0, "&ast.StmtLabel{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Name", n.name.as_ref());
                self.dump_token("ColonTkn", n.colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtNamespace(n) => {
                self.print(0, "&ast.StmtNamespace{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("NsTkn", n.ns_tkn.as_ref());
                self.dump_vertex("Name", n.name.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Stmts", n.stmts.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtNop(n) => {
                self.print(0, "&ast.StmtNop{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtProperty(n) => {
                self.print(0, "&ast.StmtProperty{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtPropertyList(n) => {
                self.print(0, "&ast.StmtPropertyList{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("AttrGroups", n.attr_groups.as_deref());
                self.dump_vertex_list("Modifiers", n.modifiers.as_deref());
                self.dump_vertex("Type", n.r#type.as_ref());
                self.dump_vertex_list("Props", n.props.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Hooks", n.hooks.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtReturn(n) => {
                self.print(0, "&ast.StmtReturn{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("ReturnTkn", n.return_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtStatic(n) => {
                self.print(0, "&ast.StmtStatic{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("StaticTkn", n.static_tkn.as_ref());
                self.dump_vertex_list("Vars", n.vars.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtStaticVar(n) => {
                self.print(0, "&ast.StmtStaticVar{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtStmtList(n) => {
                self.print(0, "&ast.StmtStmtList{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Stmts", n.stmts.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtSwitch(n) => {
                self.print(0, "&ast.StmtSwitch{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("SwitchTkn", n.switch_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex("Cond", n.cond.as_ref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("ColonTkn", n.colon_tkn.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_token("CaseSeparatorTkn", n.case_separator_tkn.as_ref());
                self.dump_vertex_list("Cases", n.cases.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.dump_token("EndSwitchTkn", n.end_switch_tkn.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtThrow(n) => {
                self.print(0, "&ast.StmtThrow{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("ThrowTkn", n.throw_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtTrait(n) => {
                self.print(0, "&ast.StmtTrait{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("AttrGroups", n.attr_groups.as_deref());
                self.dump_token("TraitTkn", n.trait_tkn.as_ref());
                self.dump_vertex("Name", n.name.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Stmts", n.stmts.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtTraitUse(n) => {
                self.print(0, "&ast.StmtTraitUse{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("UseTkn", n.use_tkn.as_ref());
                self.dump_vertex_list("Traits", n.traits.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Adaptations", n.adaptations.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtTraitUseAlias(n) => {
                self.print(0, "&ast.StmtTraitUseAlias{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Trait", n.r#trait.as_ref());
                self.dump_token("DoubleColonTkn", n.double_colon_tkn.as_ref());
                self.dump_vertex("Method", n.method.as_ref());
                self.dump_token("AsTkn", n.as_tkn.as_ref());
                self.dump_vertex("Modifier", n.modifier.as_ref());
                self.dump_vertex("Alias", n.alias.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtTraitUsePrecedence(n) => {
                self.print(0, "&ast.StmtTraitUsePrecedence{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Trait", n.r#trait.as_ref());
                self.dump_token("DoubleColonTkn", n.double_colon_tkn.as_ref());
                self.dump_vertex("Method", n.method.as_ref());
                self.dump_token("InsteadofTkn", n.insteadof_tkn.as_ref());
                self.dump_vertex_list("Insteadof", n.insteadof.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtTry(n) => {
                self.print(0, "&ast.StmtTry{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("TryTkn", n.try_tkn.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Stmts", n.stmts.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Catches", n.catches.as_deref());
                self.dump_vertex("Finally", n.finally.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtUnset(n) => {
                self.print(0, "&ast.StmtUnset{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("UnsetTkn", n.unset_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Vars", n.vars.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtUseList(n) => {
                self.print(0, "&ast.StmtUseList{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("UseTkn", n.use_tkn.as_ref());
                self.dump_vertex("Type", n.r#type.as_ref());
                self.dump_vertex_list("Uses", n.uses.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtGroupUseList(n) => {
                self.print(0, "&ast.StmtGroupUseList{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("UseTkn", n.use_tkn.as_ref());
                self.dump_vertex("Type", n.r#type.as_ref());
                self.dump_token("LeadingNsSeparatorTkn", n.leading_ns_separator_tkn.as_ref());
                self.dump_vertex("Prefix", n.prefix.as_ref());
                self.dump_token("NsSeparatorTkn", n.ns_separator_tkn.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Uses", n.uses.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtUse(n) => {
                self.print(0, "&ast.StmtUse{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Type", n.r#type.as_ref());
                self.dump_token("NsSeparatorTkn", n.ns_separator_tkn.as_ref());
                self.dump_vertex("Uses", n.r#use.as_ref());
                self.dump_token("AsTkn", n.as_tkn.as_ref());
                self.dump_vertex("Alias", n.alias.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::StmtWhile(n) => {
                self.print(0, "&ast.StmtWhile{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("WhileTkn", n.while_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex("Cond", n.cond.as_ref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("ColonTkn", n.colon_tkn.as_ref());
                self.dump_vertex("Stmt", n.stmt.as_ref());
                self.dump_token("EndWhileTkn", n.end_while_tkn.as_ref());
                self.dump_token("SemiColonTkn", n.semi_colon_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprArray(n) => {
                self.print(0, "&ast.ExprArray{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("ArrayTkn", n.array_tkn.as_ref());
                self.dump_token("OpenBracketTkn", n.open_bracket_tkn.as_ref());
                self.dump_vertex_list("Items", n.items.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseBracketTkn", n.close_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprArrayDimFetch(n) => {
                self.print(0, "&ast.ExprArrayDimFetch{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("OpenBracketTkn", n.open_bracket_tkn.as_ref());
                self.dump_vertex("Dim", n.dim.as_ref());
                self.dump_token("CloseBracketTkn", n.close_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprArrayItem(n) => {
                self.print(0, "&ast.ExprArrayItem{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("EllipsisTkn", n.ellipsis_tkn.as_ref());
                self.dump_vertex("Key", n.key.as_ref());
                self.dump_token("DoubleArrowTkn", n.double_arrow_tkn.as_ref());
                self.dump_token("AmpersandTkn", n.ampersand_tkn.as_ref());
                self.dump_vertex("Val", n.val.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprArrowFunction(n) => {
                self.print(0, "&ast.ExprArrowFunction{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("AttrGroups", n.attr_groups.as_deref());
                self.dump_token("StaticTkn", n.static_tkn.as_ref());
                self.dump_token("FnTkn", n.fn_tkn.as_ref());
                self.dump_token("AmpersandTkn", n.ampersand_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Params", n.params.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("ColonTkn", n.colon_tkn.as_ref());
                self.dump_vertex("ReturnType", n.return_type.as_ref());
                self.dump_token("DoubleArrowTkn", n.double_arrow_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBrackets(n) => {
                self.print(0, "&ast.ExprBrackets{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBitwiseNot(n) => {
                self.print(0, "&ast.ExprBitwiseNot{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("TildaTkn", n.tilda_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBooleanNot(n) => {
                self.print(0, "&ast.ExprBooleanNot{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("ExclamationTkn", n.exclamation_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprClassConstFetch(n) => {
                self.print(0, "&ast.ExprClassConstFetch{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Class", n.class.as_ref());
                self.dump_token("DoubleColonTkn", n.double_colon_tkn.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex("Const", n.r#const.as_ref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprClone(n) => {
                self.print(0, "&ast.ExprClone{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("CloneTkn", n.clone_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprThrow(n) => {
                self.print(0, "&ast.ExprThrow{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("ThrowTkn", n.throw_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprClosure(n) => {
                self.print(0, "&ast.ExprClosure{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("AttrGroups", n.attr_groups.as_deref());
                self.dump_token("StaticTkn", n.static_tkn.as_ref());
                self.dump_token("FunctionTkn", n.function_tkn.as_ref());
                self.dump_token("AmpersandTkn", n.ampersand_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Params", n.params.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("UseTkn", n.use_tkn.as_ref());
                self.dump_token("UseOpenParenthesisTkn", n.use_open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Uses", n.uses.as_deref());
                self.dump_token_list("UseSeparatorTkns", n.use_separator_tkns.as_deref());
                self.dump_token(
                    "UseCloseParenthesisTkn",
                    n.use_close_parenthesis_tkn.as_ref(),
                );
                self.dump_token("ColonTkn", n.colon_tkn.as_ref());
                self.dump_vertex("ReturnType", n.return_type.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Stmts", n.stmts.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprClosureUse(n) => {
                self.print(0, "&ast.ExprClosureUse{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("AmpersandTkn", n.ampersand_tkn.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprConstFetch(n) => {
                self.print(0, "&ast.ExprConstFetch{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Const", n.r#const.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprEmpty(n) => {
                self.print(0, "&ast.ExprEmpty{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("EmptyTkn", n.empty_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprErrorSuppress(n) => {
                self.print(0, "&ast.ExprErrorSuppress{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("AtTkn", n.at_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprEval(n) => {
                self.print(0, "&ast.ExprEval{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("EvalTkn", n.eval_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprExit(n) => {
                self.print(0, "&ast.ExprExit{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("ExitTkn", n.exit_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprFunctionCall(n) => {
                self.print(0, "&ast.ExprFunctionCall{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Function", n.function.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Args", n.args.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprInclude(n) => {
                self.print(0, "&ast.ExprInclude{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("IncludeOnceTkn", n.include_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprIncludeOnce(n) => {
                self.print(0, "&ast.ExprIncludeOnce{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("IncludeOnceTkn", n.include_once_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprInstanceOf(n) => {
                self.print(0, "&ast.ExprInstanceOf{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.dump_token("InstanceOfTkn", n.instance_of_tkn.as_ref());
                self.dump_vertex("Class", n.class.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprIsset(n) => {
                self.print(0, "&ast.ExprIsset{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("IssetTkn", n.isset_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Vars", n.vars.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprList(n) => {
                self.print(0, "&ast.ExprList{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("ListTkn", n.list_tkn.as_ref());
                self.dump_token("OpenBracketTkn", n.open_bracket_tkn.as_ref());
                self.dump_vertex_list("Items", n.items.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseBracketTkn", n.close_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprMethodCall(n) => {
                self.print(0, "&ast.ExprMethodCall{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("ObjectOperatorTkn", n.object_operator_tkn.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex("Method", n.method.as_ref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Args", n.args.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprNullsafeMethodCall(n) => {
                self.print(0, "&ast.ExprNullsafeMethodCall{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("ObjectOperatorTkn", n.object_operator_tkn.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex("Method", n.method.as_ref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Args", n.args.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprNullsafePropertyFetch(n) => {
                self.print(0, "&ast.ExprNullsafePropertyFetch{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("ObjectOperatorTkn", n.object_operator_tkn.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex("Prop", n.prop.as_ref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprNew(n) => {
                self.print(0, "&ast.ExprNew{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("NewTkn", n.new_tkn.as_ref());
                self.dump_vertex("Class", n.class.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Args", n.args.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprPostDec(n) => {
                self.print(0, "&ast.ExprPostDec{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("DecTkn", n.dec_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprPostInc(n) => {
                self.print(0, "&ast.ExprPostInc{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("IncTkn", n.inc_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprPreDec(n) => {
                self.print(0, "&ast.ExprPreDec{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("DecTkn", n.dec_tkn.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprPreInc(n) => {
                self.print(0, "&ast.ExprPreInc{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("IncTkn", n.inc_tkn.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprPrint(n) => {
                self.print(0, "&ast.ExprPrint{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("PrintTkn", n.print_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprPropertyFetch(n) => {
                self.print(0, "&ast.ExprPropertyFetch{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("ObjectOperatorTkn", n.object_operator_tkn.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex("Prop", n.prop.as_ref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprRequire(n) => {
                self.print(0, "&ast.ExprRequire{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("RequireTkn", n.require_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprRequireOnce(n) => {
                self.print(0, "&ast.ExprRequireOnce{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("RequireOnceTkn", n.require_once_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprShellExec(n) => {
                self.print(0, "&ast.ExprShellExec{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("OpenBacktickTkn", n.open_backtick_tkn.as_ref());
                self.dump_vertex_list("Parts", n.parts.as_deref());
                self.dump_token("CloseBacktickTkn", n.close_backtick_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprStaticCall(n) => {
                self.print(0, "&ast.ExprStaticCall{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Class", n.class.as_ref());
                self.dump_token("DoubleColonTkn", n.double_colon_tkn.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex("Call", n.call.as_ref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex_list("Args", n.args.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprStaticPropertyFetch(n) => {
                self.print(0, "&ast.ExprStaticPropertyFetch{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Class", n.class.as_ref());
                self.dump_token("DoubleColonTkn", n.double_colon_tkn.as_ref());
                self.dump_vertex("Prop", n.prop.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprTernary(n) => {
                self.print(0, "&ast.ExprTernary{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Cond", n.cond.as_ref());
                self.dump_token("QuestionTkn", n.question_tkn.as_ref());
                self.dump_vertex("IfTrue", n.if_true.as_ref());
                self.dump_token("ColonTkn", n.colon_tkn.as_ref());
                self.dump_vertex("IfFalse", n.if_false.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprMatch(n) => {
                self.print(0, "&ast.ExprMatch{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("MatchTkn", n.match_tkn.as_ref());
                self.dump_token("OpenParenthesisTkn", n.open_parenthesis_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.dump_token("CloseParenthesisTkn", n.close_parenthesis_tkn.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex_list("Arms", n.arms.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::MatchArm(n) => {
                self.print(0, "&ast.MatchArm{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("DefaultTkn", n.default_tkn.as_ref());
                self.dump_vertex_list("Exprs", n.exprs.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.dump_token("DoubleArrowTkn", n.double_arrow_tkn.as_ref());
                self.dump_vertex("ReturnExpr", n.return_expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprUnaryMinus(n) => {
                self.print(0, "&ast.ExprUnaryMinus{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("MinusTkn", n.minus_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprUnaryPlus(n) => {
                self.print(0, "&ast.ExprUnaryPlus{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("PlusTkn", n.plus_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprVariable(n) => {
                self.print(0, "&ast.ExprVariable{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("DollarTkn", n.dollar_tkn.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex("Name", n.name.as_ref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprYield(n) => {
                self.print(0, "&ast.ExprYield{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("YieldTkn", n.yield_tkn.as_ref());
                self.dump_vertex("Key", n.key.as_ref());
                self.dump_token("DoubleArrowTkn", n.double_arrow_tkn.as_ref());
                self.dump_vertex("Val", n.val.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprYieldFrom(n) => {
                self.print(0, "&ast.ExprYieldFrom{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("YieldFromTkn", n.yield_from_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprAssign(n) => {
                self.print(0, "&ast.ExprAssign{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprAssignReference(n) => {
                self.print(0, "&ast.ExprAssignReference{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_token("AmpersandTkn", n.ampersand_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprAssignBitwiseAnd(n) => {
                self.print(0, "&ast.ExprAssignBitwiseAnd{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprAssignBitwiseOr(n) => {
                self.print(0, "&ast.ExprAssignBitwiseOr{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprAssignBitwiseXor(n) => {
                self.print(0, "&ast.ExprAssignBitwiseXor{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprAssignCoalesce(n) => {
                self.print(0, "&ast.ExprAssignCoalesce{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprAssignConcat(n) => {
                self.print(0, "&ast.ExprAssignConcat{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprAssignDiv(n) => {
                self.print(0, "&ast.ExprAssignDiv{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprAssignMinus(n) => {
                self.print(0, "&ast.ExprAssignMinus{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprAssignMod(n) => {
                self.print(0, "&ast.ExprAssignMod{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprAssignMul(n) => {
                self.print(0, "&ast.ExprAssignMul{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprAssignPlus(n) => {
                self.print(0, "&ast.ExprAssignPlus{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprAssignPow(n) => {
                self.print(0, "&ast.ExprAssignPow{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprAssignShiftLeft(n) => {
                self.print(0, "&ast.ExprAssignShiftLeft{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprAssignShiftRight(n) => {
                self.print(0, "&ast.ExprAssignShiftRight{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("EqualTkn", n.equal_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryBitwiseAnd(n) => {
                self.print(0, "&ast.ExprBinaryBitwiseAnd{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryBitwiseOr(n) => {
                self.print(0, "&ast.ExprBinaryBitwiseOr{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryBitwiseXor(n) => {
                self.print(0, "&ast.ExprBinaryBitwiseXor{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryBooleanAnd(n) => {
                self.print(0, "&ast.ExprBinaryBooleanAnd{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryBooleanOr(n) => {
                self.print(0, "&ast.ExprBinaryBooleanOr{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryCoalesce(n) => {
                self.print(0, "&ast.ExprBinaryCoalesce{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryPipe(n) => {
                self.print(0, "&ast.ExprBinaryPipe{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryConcat(n) => {
                self.print(0, "&ast.ExprBinaryConcat{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryDiv(n) => {
                self.print(0, "&ast.ExprBinaryDiv{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryEqual(n) => {
                self.print(0, "&ast.ExprBinaryEqual{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryGreater(n) => {
                self.print(0, "&ast.ExprBinaryGreater{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryGreaterOrEqual(n) => {
                self.print(0, "&ast.ExprBinaryGreaterOrEqual{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryIdentical(n) => {
                self.print(0, "&ast.ExprBinaryIdentical{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryLogicalAnd(n) => {
                self.print(0, "&ast.ExprBinaryLogicalAnd{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryLogicalOr(n) => {
                self.print(0, "&ast.ExprBinaryLogicalOr{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryLogicalXor(n) => {
                self.print(0, "&ast.ExprBinaryLogicalXor{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryMinus(n) => {
                self.print(0, "&ast.ExprBinaryMinus{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryMod(n) => {
                self.print(0, "&ast.ExprBinaryMod{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryMul(n) => {
                self.print(0, "&ast.ExprBinaryMul{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryNotEqual(n) => {
                self.print(0, "&ast.ExprBinaryNotEqual{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryNotIdentical(n) => {
                self.print(0, "&ast.ExprBinaryNotIdentical{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryPlus(n) => {
                self.print(0, "&ast.ExprBinaryPlus{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryPow(n) => {
                self.print(0, "&ast.ExprBinaryPow{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryShiftLeft(n) => {
                self.print(0, "&ast.ExprBinaryShiftLeft{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinaryShiftRight(n) => {
                self.print(0, "&ast.ExprBinaryShiftRight{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinarySmaller(n) => {
                self.print(0, "&ast.ExprBinarySmaller{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinarySmallerOrEqual(n) => {
                self.print(0, "&ast.ExprBinarySmallerOrEqual{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprBinarySpaceship(n) => {
                self.print(0, "&ast.ExprBinarySpaceship{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex("Left", n.left.as_ref());
                self.dump_token("OpTkn", n.op_tkn.as_ref());
                self.dump_vertex("Right", n.right.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprCastArray(n) => {
                self.print(0, "&ast.ExprCastArray{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("CastTkn", n.cast_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprCastBool(n) => {
                self.print(0, "&ast.ExprCastBool{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("CastTkn", n.cast_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprCastDouble(n) => {
                self.print(0, "&ast.ExprCastDouble{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("CastTkn", n.cast_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprCastInt(n) => {
                self.print(0, "&ast.ExprCastInt{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("CastTkn", n.cast_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprCastObject(n) => {
                self.print(0, "&ast.ExprCastObject{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("CastTkn", n.cast_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprCastString(n) => {
                self.print(0, "&ast.ExprCastString{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("CastTkn", n.cast_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprCastUnset(n) => {
                self.print(0, "&ast.ExprCastUnset{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("CastTkn", n.cast_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ExprCastVoid(n) => {
                self.print(0, "&ast.ExprCastVoid{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("CastTkn", n.cast_tkn.as_ref());
                self.dump_vertex("Expr", n.expr.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ScalarDnumber(n) => {
                self.print(0, "&ast.ScalarDnumber{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("NumberTkn", n.number_tkn.as_ref());
                self.dump_value("Value", n.value.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ScalarEncapsed(n) => {
                self.print(0, "&ast.ScalarEncapsed{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("OpenQuoteTkn", n.open_quote_tkn.as_ref());
                self.dump_vertex_list("Parts", n.parts.as_deref());
                self.dump_token("CloseQuoteTkn", n.close_quote_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ScalarEncapsedStringPart(n) => {
                self.print(0, "&ast.ScalarEncapsedStringPart{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("EncapsedStrTkn", n.encapsed_str_tkn.as_ref());
                self.dump_value("Value", n.value.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ScalarEncapsedStringVar(n) => {
                self.print(0, "&ast.ScalarEncapsedStringVar{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token(
                    "DollarOpenCurlyBracketTkn",
                    n.dollar_open_curly_bracket_tkn.as_ref(),
                );
                self.dump_vertex("Name", n.name.as_ref());
                self.dump_token("OpenSquareBracketTkn", n.open_square_bracket_tkn.as_ref());
                self.dump_vertex("Dim", n.dim.as_ref());
                self.dump_token("CloseSquareBracketTkn", n.close_square_bracket_tkn.as_ref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ScalarEncapsedStringBrackets(n) => {
                self.print(0, "&ast.ScalarEncapsedStringBrackets{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("OpenCurlyBracketTkn", n.open_curly_bracket_tkn.as_ref());
                self.dump_vertex("Var", n.var.as_ref());
                self.dump_token("CloseCurlyBracketTkn", n.close_curly_bracket_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ScalarHeredoc(n) => {
                self.print(0, "&ast.ScalarHeredoc{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("OpenHeredocTkn", n.open_heredoc_tkn.as_ref());
                self.dump_vertex_list("Parts", n.parts.as_deref());
                self.dump_token("CloseHeredocTkn", n.close_heredoc_tkn.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ScalarLnumber(n) => {
                self.print(0, "&ast.ScalarLnumber{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("NumberTkn", n.number_tkn.as_ref());
                self.dump_value("Value", n.value.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ScalarMagicConstant(n) => {
                self.print(0, "&ast.ScalarMagicConstant{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("MagicConstTkn", n.magic_const_tkn.as_ref());
                self.dump_value("Value", n.value.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::ScalarString(n) => {
                self.print(0, "&ast.ScalarString{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("MinusTkn", n.minus_tkn.as_ref());
                self.dump_token("StringTkn", n.string_tkn.as_ref());
                self.dump_value("Value", n.value.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::Name(n) => {
                self.print(0, "&ast.Name{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_vertex_list("Parts", n.parts.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::NameFullyQualified(n) => {
                self.print(0, "&ast.NameFullyQualified{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("NsSeparatorTkn", n.ns_separator_tkn.as_ref());
                self.dump_vertex_list("Parts", n.parts.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::NameRelative(n) => {
                self.print(0, "&ast.NameRelative{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("NsTkn", n.ns_tkn.as_ref());
                self.dump_token("NsSeparatorTkn", n.ns_separator_tkn.as_ref());
                self.dump_vertex_list("Parts", n.parts.as_deref());
                self.dump_token_list("SeparatorTkns", n.separator_tkns.as_deref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
            Node::NamePart(n) => {
                self.print(0, "&ast.NamePart{\n");
                self.indent += 1;
                self.dump_position(n.position.as_ref());
                self.dump_token("StringTkn", n.string_tkn.as_ref());
                self.dump_value("Value", n.value.as_ref());
                self.indent -= 1;
                self.print(self.indent, "},\n");
            }
        }
    }
}
