//! Mutable walk over a tree, generated from the read-only walk; keep the
//! child order in sync.

use crate::ast::Node;

/// Call `f` for every direct child of `node`, in traverser order.
pub fn for_each_child_mut<'a>(node: &mut Node<'a>, f: &mut dyn FnMut(&mut Node<'a>)) {
    match node {
        Node::Root(n) => {
            for child in n.stmts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::Nullable(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::Union(n) => {
            for child in n.types.iter_mut().flatten() {
                f(child);
            }
        }
        Node::Intersection(n) => {
            for child in n.types.iter_mut().flatten() {
                f(child);
            }
        }
        Node::Parameter(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                f(child);
            }
            for child in n.modifiers.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.r#type {
                f(child);
            }
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.default_value {
                f(child);
            }
            for child in n.hooks.iter_mut().flatten() {
                f(child);
            }
        }
        Node::PropertyHook(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                f(child);
            }
            for child in n.modifiers.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.name {
                f(child);
            }
            for child in n.params.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
            if let Some(child) = &mut n.stmt {
                f(child);
            }
        }
        Node::Argument(n) => {
            if let Some(child) = &mut n.name {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::Attribute(n) => {
            if let Some(child) = &mut n.name {
                f(child);
            }
            for child in n.args.iter_mut().flatten() {
                f(child);
            }
        }
        Node::AttributeGroup(n) => {
            for child in n.attrs.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtBreak(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::StmtCase(n) => {
            if let Some(child) = &mut n.cond {
                f(child);
            }
            for child in n.stmts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtCatch(n) => {
            for child in n.types.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.var {
                f(child);
            }
            for child in n.stmts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtClass(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                f(child);
            }
            for child in n.modifiers.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.name {
                f(child);
            }
            for child in n.args.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.extends {
                f(child);
            }
            for child in n.implements.iter_mut().flatten() {
                f(child);
            }
            for child in n.stmts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtClassConstList(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                f(child);
            }
            for child in n.modifiers.iter_mut().flatten() {
                f(child);
            }
            for child in n.consts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtClassMethod(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                f(child);
            }
            for child in n.modifiers.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.name {
                f(child);
            }
            for child in n.params.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.return_type {
                f(child);
            }
            if let Some(child) = &mut n.stmt {
                f(child);
            }
        }
        Node::StmtConstList(n) => {
            for child in n.consts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtConstant(n) => {
            if let Some(child) = &mut n.name {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::StmtContinue(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::StmtDeclare(n) => {
            for child in n.consts.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.stmt {
                f(child);
            }
        }
        Node::StmtDefault(n) => {
            for child in n.stmts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtDo(n) => {
            if let Some(child) = &mut n.stmt {
                f(child);
            }
            if let Some(child) = &mut n.cond {
                f(child);
            }
        }
        Node::StmtEcho(n) => {
            for child in n.exprs.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtElse(n) => {
            if let Some(child) = &mut n.stmt {
                f(child);
            }
        }
        Node::StmtElseIf(n) => {
            if let Some(child) = &mut n.cond {
                f(child);
            }
            if let Some(child) = &mut n.stmt {
                f(child);
            }
        }
        Node::StmtExpression(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::StmtFinally(n) => {
            for child in n.stmts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtFor(n) => {
            for child in n.init.iter_mut().flatten() {
                f(child);
            }
            for child in n.cond.iter_mut().flatten() {
                f(child);
            }
            for child in n.r#loop.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.stmt {
                f(child);
            }
        }
        Node::StmtForeach(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
            if let Some(child) = &mut n.key {
                f(child);
            }
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.stmt {
                f(child);
            }
        }
        Node::StmtFunction(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.name {
                f(child);
            }
            for child in n.params.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.return_type {
                f(child);
            }
            for child in n.stmts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtGlobal(n) => {
            for child in n.vars.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtGoto(n) => {
            if let Some(child) = &mut n.label {
                f(child);
            }
        }
        Node::StmtIf(n) => {
            if let Some(child) = &mut n.cond {
                f(child);
            }
            if let Some(child) = &mut n.stmt {
                f(child);
            }
            for child in n.else_if.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.r#else {
                f(child);
            }
        }
        Node::StmtEnum(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.name {
                f(child);
            }
            if let Some(child) = &mut n.r#type {
                f(child);
            }
            for child in n.implements.iter_mut().flatten() {
                f(child);
            }
            for child in n.stmts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtEnumCase(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.name {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::StmtInterface(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.name {
                f(child);
            }
            for child in n.extends.iter_mut().flatten() {
                f(child);
            }
            for child in n.stmts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtLabel(n) => {
            if let Some(child) = &mut n.name {
                f(child);
            }
        }
        Node::StmtNamespace(n) => {
            if let Some(child) = &mut n.name {
                f(child);
            }
            for child in n.stmts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtProperty(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::StmtPropertyList(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                f(child);
            }
            for child in n.modifiers.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.r#type {
                f(child);
            }
            for child in n.props.iter_mut().flatten() {
                f(child);
            }
            for child in n.hooks.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtReturn(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::StmtStatic(n) => {
            for child in n.vars.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtStaticVar(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::StmtStmtList(n) => {
            for child in n.stmts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtSwitch(n) => {
            if let Some(child) = &mut n.cond {
                f(child);
            }
            for child in n.cases.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtThrow(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::StmtTrait(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.name {
                f(child);
            }
            for child in n.stmts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtTraitUse(n) => {
            for child in n.traits.iter_mut().flatten() {
                f(child);
            }
            for child in n.adaptations.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtTraitUseAlias(n) => {
            if let Some(child) = &mut n.r#trait {
                f(child);
            }
            if let Some(child) = &mut n.method {
                f(child);
            }
            if let Some(child) = &mut n.modifier {
                f(child);
            }
            if let Some(child) = &mut n.alias {
                f(child);
            }
        }
        Node::StmtTraitUsePrecedence(n) => {
            if let Some(child) = &mut n.r#trait {
                f(child);
            }
            if let Some(child) = &mut n.method {
                f(child);
            }
            for child in n.insteadof.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtTry(n) => {
            for child in n.stmts.iter_mut().flatten() {
                f(child);
            }
            for child in n.catches.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.finally {
                f(child);
            }
        }
        Node::StmtUnset(n) => {
            for child in n.vars.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtUseList(n) => {
            if let Some(child) = &mut n.r#type {
                f(child);
            }
            for child in n.uses.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtGroupUseList(n) => {
            if let Some(child) = &mut n.r#type {
                f(child);
            }
            if let Some(child) = &mut n.prefix {
                f(child);
            }
            for child in n.uses.iter_mut().flatten() {
                f(child);
            }
        }
        Node::StmtUse(n) => {
            if let Some(child) = &mut n.r#type {
                f(child);
            }
            if let Some(child) = &mut n.r#use {
                f(child);
            }
            if let Some(child) = &mut n.alias {
                f(child);
            }
        }
        Node::StmtWhile(n) => {
            if let Some(child) = &mut n.cond {
                f(child);
            }
            if let Some(child) = &mut n.stmt {
                f(child);
            }
        }
        Node::ExprArray(n) => {
            for child in n.items.iter_mut().flatten() {
                f(child);
            }
        }
        Node::ExprArrayDimFetch(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.dim {
                f(child);
            }
        }
        Node::ExprArrayItem(n) => {
            if let Some(child) = &mut n.key {
                f(child);
            }
            if let Some(child) = &mut n.val {
                f(child);
            }
        }
        Node::ExprArrowFunction(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                f(child);
            }
            for child in n.params.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.return_type {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprBrackets(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprBitwiseNot(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprBooleanNot(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprClassConstFetch(n) => {
            if let Some(child) = &mut n.class {
                f(child);
            }
            if let Some(child) = &mut n.r#const {
                f(child);
            }
        }
        Node::ExprClone(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprThrow(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprClosure(n) => {
            for child in n.attr_groups.iter_mut().flatten() {
                f(child);
            }
            for child in n.params.iter_mut().flatten() {
                f(child);
            }
            for child in n.uses.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.return_type {
                f(child);
            }
            for child in n.stmts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::ExprClosureUse(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
        }
        Node::ExprConstFetch(n) => {
            if let Some(child) = &mut n.r#const {
                f(child);
            }
        }
        Node::ExprEmpty(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprErrorSuppress(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprEval(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprExit(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprFunctionCall(n) => {
            if let Some(child) = &mut n.function {
                f(child);
            }
            for child in n.args.iter_mut().flatten() {
                f(child);
            }
        }
        Node::ExprInclude(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprIncludeOnce(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprInstanceOf(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
            if let Some(child) = &mut n.class {
                f(child);
            }
        }
        Node::ExprIsset(n) => {
            for child in n.vars.iter_mut().flatten() {
                f(child);
            }
        }
        Node::ExprList(n) => {
            for child in n.items.iter_mut().flatten() {
                f(child);
            }
        }
        Node::ExprMethodCall(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.method {
                f(child);
            }
            for child in n.args.iter_mut().flatten() {
                f(child);
            }
        }
        Node::ExprNullsafeMethodCall(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.method {
                f(child);
            }
            for child in n.args.iter_mut().flatten() {
                f(child);
            }
        }
        Node::ExprNullsafePropertyFetch(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.prop {
                f(child);
            }
        }
        Node::ExprNew(n) => {
            if let Some(child) = &mut n.class {
                f(child);
            }
            for child in n.args.iter_mut().flatten() {
                f(child);
            }
        }
        Node::ExprPostDec(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
        }
        Node::ExprPostInc(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
        }
        Node::ExprPreDec(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
        }
        Node::ExprPreInc(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
        }
        Node::ExprPrint(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprPropertyFetch(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.prop {
                f(child);
            }
        }
        Node::ExprRequire(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprRequireOnce(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprShellExec(n) => {
            for child in n.parts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::ExprStaticCall(n) => {
            if let Some(child) = &mut n.class {
                f(child);
            }
            if let Some(child) = &mut n.call {
                f(child);
            }
            for child in n.args.iter_mut().flatten() {
                f(child);
            }
        }
        Node::ExprStaticPropertyFetch(n) => {
            if let Some(child) = &mut n.class {
                f(child);
            }
            if let Some(child) = &mut n.prop {
                f(child);
            }
        }
        Node::ExprTernary(n) => {
            if let Some(child) = &mut n.cond {
                f(child);
            }
            if let Some(child) = &mut n.if_true {
                f(child);
            }
            if let Some(child) = &mut n.if_false {
                f(child);
            }
        }
        Node::ExprMatch(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
            for child in n.arms.iter_mut().flatten() {
                f(child);
            }
        }
        Node::MatchArm(n) => {
            for child in n.exprs.iter_mut().flatten() {
                f(child);
            }
            if let Some(child) = &mut n.return_expr {
                f(child);
            }
        }
        Node::ExprUnaryMinus(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprUnaryPlus(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprVariable(n) => {
            if let Some(child) = &mut n.name {
                f(child);
            }
        }
        Node::ExprYield(n) => {
            if let Some(child) = &mut n.key {
                f(child);
            }
            if let Some(child) = &mut n.val {
                f(child);
            }
        }
        Node::ExprYieldFrom(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprAssign(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprAssignReference(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprAssignBitwiseAnd(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprAssignBitwiseOr(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprAssignBitwiseXor(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprAssignCoalesce(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprAssignConcat(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprAssignDiv(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprAssignMinus(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprAssignMod(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprAssignMul(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprAssignPlus(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprAssignPow(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprAssignShiftLeft(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprAssignShiftRight(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprBinaryBitwiseAnd(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryBitwiseOr(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryBitwiseXor(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryBooleanAnd(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryBooleanOr(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryCoalesce(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryPipe(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryConcat(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryDiv(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryEqual(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryGreater(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryGreaterOrEqual(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryIdentical(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryLogicalAnd(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryLogicalOr(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryLogicalXor(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryMinus(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryMod(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryMul(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryNotEqual(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryNotIdentical(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryPlus(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryPow(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryShiftLeft(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinaryShiftRight(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinarySmaller(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinarySmallerOrEqual(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprBinarySpaceship(n) => {
            if let Some(child) = &mut n.left {
                f(child);
            }
            if let Some(child) = &mut n.right {
                f(child);
            }
        }
        Node::ExprCastArray(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprCastBool(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprCastDouble(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprCastInt(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprCastObject(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprCastString(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprCastUnset(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ExprCastVoid(n) => {
            if let Some(child) = &mut n.expr {
                f(child);
            }
        }
        Node::ScalarEncapsed(n) => {
            for child in n.parts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::ScalarEncapsedStringVar(n) => {
            if let Some(child) = &mut n.name {
                f(child);
            }
            if let Some(child) = &mut n.dim {
                f(child);
            }
        }
        Node::ScalarEncapsedStringBrackets(n) => {
            if let Some(child) = &mut n.var {
                f(child);
            }
        }
        Node::ScalarHeredoc(n) => {
            for child in n.parts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::Name(n) => {
            for child in n.parts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::NameFullyQualified(n) => {
            for child in n.parts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::NameRelative(n) => {
            for child in n.parts.iter_mut().flatten() {
                f(child);
            }
        }
        Node::Identifier(_)
        | Node::StmtHaltCompiler(_)
        | Node::StmtInlineHtml(_)
        | Node::StmtNop(_)
        | Node::ScalarDnumber(_)
        | Node::ScalarEncapsedStringPart(_)
        | Node::ScalarLnumber(_)
        | Node::ScalarMagicConstant(_)
        | Node::ScalarString(_)
        | Node::NamePart(_) => {}
    }
}

/// Call `f` for `node` and every node below it, parents before children. A
/// node `f` replaces is walked in its new form.
pub fn walk_mut<'a>(node: &mut Node<'a>, f: &mut dyn FnMut(&mut Node<'a>)) {
    f(node);
    for_each_child_mut(node, &mut |child| walk_mut(child, f));
}
