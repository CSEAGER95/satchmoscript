use crate::expr::{expr, ExprVisitor};
use crate::stmt::{stmt, StmtVisitor};
use crate::interpreter::Interpreter;
use std::collections::HashMap;
use std::cell::RefCell;

#[derive(Clone, Copy, PartialEq)]
enum FunctionType {
    None,
    Function,
}

#[derive(Clone, Copy, PartialEq)]
enum ClassType {
    None,
    Class,
    Subclass,
}

#[allow(dead_code)]
pub struct Resolver<'a> {
    interpreter: &'a mut Interpreter,
    scopes: RefCell<Vec<HashMap<String, bool>>>,
    current_function: RefCell<FunctionType>,
    current_class: RefCell<ClassType>,
}

impl<'a> Resolver<'a> {
    #[allow(dead_code)]
    pub fn new(interpreter: &'a mut Interpreter) -> Self {
        Resolver {
            interpreter,
            scopes: RefCell::new(Vec::new()),
            current_function: RefCell::new(FunctionType::None),
            current_class: RefCell::new(ClassType::None),
        }
    }

    fn error(&self, token: &crate::token::token, message: &str) {
        crate::error_token(token, message);
    }

    #[allow(dead_code)]
    pub fn resolve(&self, statements: &[stmt]) {
        for statement in statements {
            self.resolve_stmt(statement);
        }
    }

    #[allow(dead_code)]
    fn resolve_stmt(&self, stmt: &stmt) {
        match stmt {
            stmt::Block { statements } => self.visit_block_stmt(statements),
            stmt::Class { name, superclass, methods } => self.visit_class_stmt(name, superclass, methods),
            stmt::Expression { expression } => self.visit_expression_stmt(expression),
            stmt::Function { name, params, body } => self.visit_function_stmt(name, params, body),
            stmt::If { condition, then_branch, else_branch } => self.visit_if_stmt(condition, then_branch, else_branch),
            stmt::Print { expression } => self.visit_print_stmt(expression),
            stmt::Return { keyword, value } => self.visit_return_stmt(keyword, value),
            stmt::Var { name, initializer } => self.visit_var_stmt(name, initializer),
            stmt::While { condition, body } => self.visit_while_stmt(condition, body),
        }
    }

    #[allow(dead_code)]
    fn resolve_expr(&self, expr: &expr) {
        match expr {
            expr::Assign { name, value } => {
                self.resolve_expr(value);
                self.resolve_local(value, name);
            },
            expr::Binary { left, right, .. } => {
                self.resolve_expr(left);
                self.resolve_expr(right);
            },
            expr::Call { callee, arguments, .. } => {
                self.resolve_expr(callee);
                for argument in arguments {
                    self.resolve_expr(argument);
                }
            },
            expr::Grouping { expression } => {
                self.resolve_expr(expression);
            },
            expr::Literal { .. } => {
                // Literals don't need resolution
            },
            expr::Logical { left, right, .. } => {
                self.resolve_expr(left);
                self.resolve_expr(right);
            },
            expr::Unary { right, .. } => {
                self.resolve_expr(right);
            },
            expr::Variable { name } => {
                if !self.scopes.borrow().is_empty() {
                    if let Some(scope) = self.scopes.borrow().last() {
                        if let Some(&false) = scope.get(&name.lexeme) {
                            println!("Error: Can't read local variable '{}' in its own initializer.", name.lexeme);
                        }
                    }
                }
                self.resolve_local(expr, name);
            },
            expr::Get { object, .. } => {
                self.resolve_expr(object);
            },
            expr::Set { object, value, .. } => {
                self.resolve_expr(object);
                self.resolve_expr(value);
            },
            expr::Super { keyword, method } => {
                self.visit_super_expr(keyword, method);
            },
            expr::This { .. } => {
                // For now, no resolution needed - this implementation will come later
            },
        }
    }

    #[allow(dead_code)]
    fn begin_scope(&self) {
        self.scopes.borrow_mut().push(HashMap::new());
    }

    #[allow(dead_code)]
    fn end_scope(&self) {
        self.scopes.borrow_mut().pop();
    }

    #[allow(dead_code)]
    fn declare(&self, name: &crate::token::token) {
        if !self.scopes.borrow().is_empty() {
            let mut scopes = self.scopes.borrow_mut();
            if let Some(scope) = scopes.last_mut() {
                if scope.contains_key(&name.lexeme) {
                    crate::error_token(name, "Already a variable with this name in this scope.");
                }
                scope.insert(name.lexeme.clone(), false);
            }
        }
    }

    #[allow(dead_code)]
    fn define(&self, name: &crate::token::token) {
        if !self.scopes.borrow().is_empty() {
            if let Some(scope) = self.scopes.borrow_mut().last_mut() {
                scope.insert(name.lexeme.clone(), true);
            }
        }
    }

    #[allow(dead_code)]
    fn resolve_local(&self, _expr: &expr, name: &crate::token::token) {
        let scopes = self.scopes.borrow();
        for i in (0..scopes.len()).rev() {
            if scopes[i].contains_key(&name.lexeme) {
                let depth = scopes.len() - 1 - i;
                println!("Resolved local variable '{}' at depth {}", name.lexeme, depth);
                return;
            }
        }
    }

    #[allow(dead_code)]
    fn resolve_function(&self, function: &stmt, function_type: FunctionType) {
        if let stmt::Function { params, body, .. } = function {
            let enclosing_function = *self.current_function.borrow();
            *self.current_function.borrow_mut() = function_type;
            
            self.begin_scope();
            for param in params {
                self.declare(param);
                self.define(param);
            }
            self.resolve(body);
            self.end_scope();

            *self.current_function.borrow_mut() = enclosing_function;
        }
    }
}

// Implementation of ExprVisitor trait
impl<'a> ExprVisitor<()> for Resolver<'a> {
    fn visit_assign_expr(&mut self, name: &crate::token::token, value: &expr) -> () {
        self.resolve_expr(value);
        self.resolve_local(value, name);
    }

    fn visit_binary_expr(&mut self, left: &expr, _operator: &crate::token::token, right: &expr) -> () {
        self.resolve_expr(left);
        self.resolve_expr(right);
    }

    fn visit_call_expr(&mut self, callee: &expr, _paren: &crate::token::token, arguments: &Vec<expr>) -> () {
        self.resolve_expr(callee);
        for argument in arguments {
            self.resolve_expr(argument);
        }
    }

    fn visit_grouping_expr(&mut self, expression: &expr) -> () {
        self.resolve_expr(expression);
    }

    fn visit_literal_expr(&self, _value: &Option<crate::ast_printer::LiteralValue>) -> () {
        // Literals don't need resolution
    }

    fn visit_logical_expr(&mut self, left: &expr, _operator: &crate::token::token, right: &expr) -> () {
        self.resolve_expr(left);
        self.resolve_expr(right);
    }

    fn visit_unary_expr(&mut self, _operator: &crate::token::token, right: &expr) -> () {
        self.resolve_expr(right);
    }

    fn visit_variable_expr(&self, name: &crate::token::token) -> () {
        if !self.scopes.borrow().is_empty() {
            if let Some(scope) = self.scopes.borrow().last() {
                if let Some(&false) = scope.get(&name.lexeme) {
                    println!("Error: Can't read local variable '{}' in its own initializer.", name.lexeme);
                }
            }
        }
        self.resolve_local(&expr::Variable { name: name.clone() }, name);
    }

    fn visit_get_expr(&mut self, object: &expr, _name: &crate::token::token) -> () {
        self.resolve_expr(object);
    }

    fn visit_set_expr(&mut self, object: &expr, _name: &crate::token::token, value: &expr) -> () {
        self.resolve_expr(object);
        self.resolve_expr(value);
    }

    fn visit_super_expr(&self, keyword: &crate::token::token, _method: &crate::token::token) -> () {
        let current_class = *self.current_class.borrow();
        if current_class == ClassType::None {
            self.error(keyword, "Can't use 'super' outside of a class.");
        } else if current_class != ClassType::Subclass {
            self.error(keyword, "Can't use 'super' in a class with no superclass.");
        }

        let super_expr = expr::Super { 
            keyword: keyword.clone(), 
            method: _method.clone() 
        };
        self.resolve_local(&super_expr, keyword);
    }

    fn visit_this_expr(&self, _keyword: &crate::token::token) -> () {
        // For now, no resolution needed - this implementation will come later
    }
}

// Implementation of StmtVisitor trait
impl<'a> StmtVisitor<()> for Resolver<'a> {
    fn visit_block_stmt(&self, statements: &Vec<stmt>) -> () {
        self.begin_scope();
        self.resolve(statements);
        self.end_scope();
    }

    fn visit_class_stmt(&self, name: &crate::token::token, superclass: &Option<expr>, methods: &Vec<stmt>) -> () {
        let enclosing_class = self.current_class.replace(ClassType::Class);
        
        self.declare(name);
        self.define(name);
        
        if let Some(superclass_expr) = superclass {
            *self.current_class.borrow_mut() = ClassType::Subclass;
            if let expr::Variable { name: superclass_name } = superclass_expr {
                if name.lexeme == superclass_name.lexeme {
                    self.error(superclass_name, "A class can't inherit from itself.");
                }
            }
            self.resolve_expr(superclass_expr);
        }
        
        if superclass.is_some() {
            self.begin_scope();
            self.scopes.borrow_mut().last_mut().unwrap().insert("super".to_string(), true);
        }
        
        self.begin_scope();
        
        for method in methods {
            self.resolve_stmt(method);
        }
        
        self.end_scope();
        
        if superclass.is_some() {
            self.end_scope();
        }
        
        *self.current_class.borrow_mut() = enclosing_class;
    }

    fn visit_expression_stmt(&self, expression: &expr) -> () {
        self.resolve_expr(expression);
    }

    fn visit_function_stmt(&self, name: &crate::token::token, _params: &Vec<crate::token::token>, body: &Vec<stmt>) -> () {
        self.declare(name);
        self.define(name);

        let function_stmt = stmt::Function {
            name: name.clone(),
            params: _params.clone(),
            body: body.clone(),
        };
        self.resolve_function(&function_stmt, FunctionType::Function);
    }

    fn visit_if_stmt(&self, condition: &expr, then_branch: &stmt, else_branch: &Option<Box<stmt>>) -> () {
        self.resolve_expr(condition);
        self.resolve_stmt(then_branch);
        if let Some(else_stmt) = else_branch {
            self.resolve_stmt(else_stmt);
        }
    }

    fn visit_print_stmt(&self, expression: &expr) -> () {
        self.resolve_expr(expression);
    }

    fn visit_return_stmt(&self, keyword: &crate::token::token, value: &Option<expr>) -> () {
        if *self.current_function.borrow() == FunctionType::None {
            crate::error_token(keyword, "Can't return from top-level code.");
        }

        if let Some(return_value) = value {
            self.resolve_expr(return_value);
        }
    }

    fn visit_var_stmt(&self, name: &crate::token::token, initializer: &Option<expr>) -> () {
        self.declare(name);
        if let Some(init_expr) = initializer {
            self.resolve_expr(init_expr);
        }
        self.define(name);
    }

    fn visit_while_stmt(&self, condition: &expr, body: &stmt) -> () {
        self.resolve_expr(condition);
        self.resolve_stmt(body);
    }
}
