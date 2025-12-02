// Auto-generated AST definitions

use crate::token::token;
use crate::ast_printer::LiteralValue;

#[derive(Debug, Clone)]
#[allow(non_camel_case_types)]
pub enum expr {
    Assign {
        name: token,
        value: Box<expr>,
    },
    Binary {
        left: Box<expr>,
        operator: token,
        right: Box<expr>,
    },
    Call {
        callee: Box<expr>,
        paren: token,
        arguments: Vec<expr>,
    },
    Get {
        object: Box<expr>,
        name: token,
    },
    Grouping {
        expression: Box<expr>,
    },
    Set {
        object: Box<expr>,
        name: token,
        value: Box<expr>,
    },
    Literal {
        value: Option<LiteralValue>,
    },
    Logical {
        left: Box<expr>,
        operator: token,
        right: Box<expr>,
    },
    Super {
        keyword: token,
        method: token,
    },
    This {
        keyword: token,
    },
    Unary {
        operator: token,
        right: Box<expr>,
    },
    Variable {
        name: token,
    },
}

pub trait ExprVisitor<R> {
    fn visit_assign_expr(&mut self, name: &token, value: &expr) -> R;
    fn visit_binary_expr(&mut self, left: &expr, operator: &token, right: &expr) -> R;
    fn visit_call_expr(&mut self, callee: &expr, paren: &token, arguments: &Vec<expr>) -> R;
    fn visit_get_expr(&mut self, object: &expr, name: &token) -> R;
    fn visit_grouping_expr(&mut self, expression: &expr) -> R;
    fn visit_set_expr(&mut self, object: &expr, name: &token, value: &expr) -> R;
    fn visit_super_expr(&self, keyword: &token, method: &token) -> R;
    fn visit_this_expr(&self, keyword: &token) -> R;
    fn visit_literal_expr(&self, value: &Option<LiteralValue>) -> R;
    fn visit_logical_expr(&mut self, left: &expr, operator: &token, right: &expr) -> R;
    fn visit_unary_expr(&mut self, operator: &token, right: &expr) -> R;
    fn visit_variable_expr(&self, name: &token) -> R;
}

impl expr {
    pub fn accept<R>(&self, visitor: &mut dyn ExprVisitor<R>) -> R {
        match self {
            expr::Assign { name, value } => {
                visitor.visit_assign_expr(name, value)
            }
            expr::Binary { left, operator, right } => {
                visitor.visit_binary_expr(left, operator, right)
            }
            expr::Call { callee, paren, arguments } => {
                visitor.visit_call_expr(callee, paren, arguments)
            }
            expr::Get { object, name } => {
                visitor.visit_get_expr(object, name)
            }
            expr::Grouping { expression } => {
                visitor.visit_grouping_expr(expression)
            }
            expr::Set { object, name, value } => {
                visitor.visit_set_expr(object, name, value)
            }
            expr::Super { keyword, method } => {
                visitor.visit_super_expr(keyword, method)
            }
            expr::This { keyword } => {
                visitor.visit_this_expr(keyword)
            }
            expr::Literal { value } => {
                visitor.visit_literal_expr(value)
            }
            expr::Logical { left, operator, right } => {
                visitor.visit_logical_expr(left, operator, right)
            }
            expr::Unary { operator, right } => {
                visitor.visit_unary_expr(operator, right)
            }
            expr::Variable { name } => {
                visitor.visit_variable_expr(name)
            }
        }
    }
}
