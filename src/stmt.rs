// Auto-generated AST definitions

use crate::expr::expr;

#[derive(Debug, Clone)]
#[allow(non_camel_case_types)]
pub enum stmt {
    Block {
        statements: Vec<stmt>,
    },
    Class {
        name: crate::token::token,
        superclass: Option<expr>,
        methods: Vec<stmt>,
    },
    Expression {
        expression: expr,
    },
    Function {
        name: crate::token::token,
        params: Vec<crate::token::token>,
        body: Vec<stmt>,
    },
    If {
        condition: expr,
        then_branch: Box<stmt>,
        else_branch: Option<Box<stmt>>,
    },
    Print {
        expression: expr,
    },
    Return {
        keyword: crate::token::token,
        value: Option<expr>,
    },
    Var {
        name: crate::token::token,
        initializer: Option<expr>,
    },
    While {
        condition: expr,
        body: Box<stmt>,
    },
}

#[allow(dead_code)]
pub trait StmtVisitor<R> {
    fn visit_block_stmt(&self, statements: &Vec<stmt>) -> R;
    fn visit_class_stmt(&self, name: &crate::token::token, superclass: &Option<expr>, methods: &Vec<stmt>) -> R;
    fn visit_expression_stmt(&self, expression: &expr) -> R;
    fn visit_function_stmt(&self, name: &crate::token::token, params: &Vec<crate::token::token>, body: &Vec<stmt>) -> R;
    fn visit_if_stmt(&self, condition: &expr, then_branch: &stmt, else_branch: &Option<Box<stmt>>) -> R;
    fn visit_print_stmt(&self, expression: &expr) -> R;
    fn visit_return_stmt(&self, keyword: &crate::token::token, value: &Option<expr>) -> R;
    fn visit_var_stmt(&self, name: &crate::token::token, initializer: &Option<expr>) -> R;
    fn visit_while_stmt(&self, condition: &expr, body: &stmt) -> R;
}

impl stmt {
    #[allow(dead_code)]
    pub fn accept<R>(&self, visitor: &dyn StmtVisitor<R>) -> R {
        match self {
            stmt::Block { statements } => {
                visitor.visit_block_stmt(statements)
            }
            stmt::Class { name, superclass, methods } => {
                visitor.visit_class_stmt(name, superclass, methods)
            }
            stmt::Expression { expression } => {
                visitor.visit_expression_stmt(expression)
            }
            stmt::Function { name, params, body } => {
                visitor.visit_function_stmt(name, params, body)
            }
            stmt::If { condition, then_branch, else_branch } => {
                visitor.visit_if_stmt(condition, then_branch, else_branch)
            }
            stmt::Print { expression } => {
                visitor.visit_print_stmt(expression)
            }
            stmt::Return { keyword, value } => {
                visitor.visit_return_stmt(keyword, value)
            }
            stmt::Var { name, initializer } => {
                visitor.visit_var_stmt(name, initializer)
            }
            stmt::While { condition, body } => {
                visitor.visit_while_stmt(condition, body)
            }
        }
    }
}
