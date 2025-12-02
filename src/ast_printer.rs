use crate::token::token;
use crate::expr::{expr, ExprVisitor};

/*
 * ╔════════════════════════════════════════╗
 * ║ we use a BOX pointer which moves the   ║
 * ║ data to the heap allowing for a        ║
 * ║ recursive data structure.              ║
 * ║                                        ║
 * ║ this is the fastest and most efficient ║
 * ║ tool we can use in rust memory         ║
 * ║ allocation when dealing with recursive ║
 * ║ data structures like an AST.           ║
 * ║ a slower and simpler alternative might ║
 * ║ be to use a vector which would create a║
 * ║ a virtual table of expressions.        ║
 * ╚════════════════════════════════════════╝
 *

*
 * ╔════════════════════════════════════════╗
 * ║ literal values are represented using   ║
 * ║ this enum which can hold different     ║
 * ║ types of values.                       ║
 * ║                                        ║
 * ║ a number f64, string, boolean, or nil  ║
 * ║                                        ║
 * ║ class and instance literals reference  ║
 * ║ their respective structures to allow   ║
 * ║ for object oriented programming.       ║
 * ╚════════════════════════════════════════╝
 */
#[derive(Clone, Debug)]
pub enum LiteralValue {
    Number(f64),
    String(String),
    Bool(bool),
    Nil,
    Class(crate::ss_class::ss_class),
    Instance(crate::ss_instance::ss_instance),
    Function(Box<crate::ss_function::ss_function>),
}

impl LiteralValue {
    /*
     * ╔════════════════════════════════════════╗
     * ║ converts the literal value to a string ║
     * ║ representation for printing or         ║
     * ║ debugging purposes.                    ║
     * ╚════════════════════════════════════════╝
     */
    pub fn to_string(&self) -> String {
        match self {
            LiteralValue::Number(n) => n.to_string(),
            LiteralValue::String(s) => s.clone(),
            LiteralValue::Bool(b) => b.to_string(),
            LiteralValue::Nil => "nil".to_string(),
            LiteralValue::Class(class) => class.to_string(),
            LiteralValue::Instance(instance) => instance.to_string(),
            LiteralValue::Function(function) => function.to_string(),
        }
    }
}

/*
 * ╔════════════════════════════════════════╗
 * ║ implements the visitor pattern for     ║
 * ║ expressions allowing different actions ║
 * ║ to be performed on each expression type║
 * ║ such as printing or interpreting.      ║
 * ╚════════════════════════════════════════╝
*/

pub struct AstPrinter;

impl AstPrinter {
    #[allow(dead_code)]
    pub fn new() -> Self {
        AstPrinter {}
    }

    #[allow(dead_code)]
    /*
     * ╔════════════════════════════════════════╗
     * ║ prints the AST by accepting an         ║
     * ║ expression and calling its accept      ║
     * ║ method                                 ║
     * ╚════════════════════════════════════════╝
     */
    pub fn print(&mut self, expr: &expr) -> String {
        expr.accept(self)
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parenthesizes an expression by its     ║
     * ║ name and sub-expressions for printing  ║
     * ║ the AST structure.                     ║
     * ╚════════════════════════════════════════╝
     */
    fn parenthesize(&mut self, name: &str, exprs: &[&expr]) -> String {
        let mut builder = String::new();
        builder.push('(');
        builder.push_str(name);
        for expr in exprs {
            builder.push(' ');
            builder.push_str(&expr.accept(self));
        }
        builder.push(')');
        builder
    }
}

/*
 * ╔════════════════════════════════════════╗
 * ║ implements the visitor pattern for     ║
 * ║ expressions allowing different actions ║
 * ║ to be performed on each expression type║
 * ║ such as printing or interpreting.      ║
 * ╚════════════════════════════════════════╝
 */
impl ExprVisitor<String> for AstPrinter {
    fn visit_assign_expr(&mut self, name: &token, value: &expr) -> String {
        format!("(assign {} {})", name.lexeme, value.accept(self))
    }
    fn visit_binary_expr(&mut self, left: &expr, operator: &token, right: &expr) -> String {
        self.parenthesize(&operator.lexeme, &[left, right])
    }

    fn visit_call_expr(&mut self, callee: &expr, _paren: &token, arguments: &Vec<expr>) -> String {
        let args: Vec<String> = arguments.iter().map(|arg| arg.accept(self)).collect();
        format!("(call {} {})", callee.accept(self), args.join(" "))
    }

    fn visit_get_expr(&mut self, object: &expr, name: &token) -> String {
        format!("(get {} {})", object.accept(self), name.lexeme)
    }

    fn visit_grouping_expr(&mut self, expression: &expr) -> String {
        self.parenthesize("group", &[expression])
    }

    fn visit_literal_expr(&self, value: &Option<LiteralValue>) -> String {
        match value {
            Some(lit) => lit.to_string(),
            None => "nil".to_string(),
        }
    }

    fn visit_logical_expr(&mut self, left: &expr, operator: &token, right: &expr) -> String {
        format!("(set {} {} {})", operator.lexeme, left.accept(self), right.accept(self))
    }

    fn visit_set_expr(&mut self, object: &expr, name: &token, value: &expr) -> String {
        format!("(set {} {} {})", object.accept(self), name.lexeme, value.accept(self))
    }

    fn visit_super_expr(&self, keyword: &token, method: &token) -> String {
        format!("(super {}.{})", keyword.lexeme, method.lexeme)
    }

    fn visit_this_expr(&self, keyword: &token) -> String {
        keyword.lexeme.clone()
    }

    fn visit_unary_expr(&mut self, operator: &token, right: &expr) -> String {
        self.parenthesize(&operator.lexeme, &[right])
    }

    fn visit_variable_expr(&self, name: &token) -> String {
        name.lexeme.clone()
    }
}