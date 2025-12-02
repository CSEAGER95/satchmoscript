use crate::expr::{expr, ExprVisitor};
use crate::ast_printer::LiteralValue;
use crate::stmt::stmt;
use crate::token::token;
use crate::token_type::token_type;
use crate::runtime_error::RuntimeError;
use crate::environment::Environment;
use crate::ss_callable::SSCallable;
use std::time::{SystemTime, UNIX_EPOCH};
use std::collections::HashMap;

struct ClockNative;

impl SSCallable for ClockNative {
    fn arity(&self) -> usize {
        0
    }

    fn call(&self, _interpreter: &mut Interpreter, _arguments: Vec<LiteralValue>) -> Result<LiteralValue, RuntimeError> {
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(duration) => Ok(LiteralValue::Number(duration.as_secs_f64())),
            Err(_) => Ok(LiteralValue::Number(0.0)),
        }
    }
}

impl std::fmt::Display for ClockNative {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<native fn>")
    }
}

pub struct Interpreter {
    pub globals: Environment,
    environment: Environment,
    locals: HashMap<String, usize>,
}

impl Interpreter {
    pub fn new() -> Self {
        let mut globals = Environment::new();
        globals.define("clock".to_string(), Some(LiteralValue::String("<native fn>".to_string())));
        let environment = globals.clone();
        
        Interpreter {
            globals,
            environment,
            locals: HashMap::new(),
        }
    }

    pub fn interpret(&mut self, statements: &[stmt]) {
        for statement in statements {
            self.execute(statement);
        }
    }

    fn evaluate(&mut self, expr: &expr) -> Result<LiteralValue, RuntimeError> {
        expr.accept(self)
    }

    fn execute(&mut self, stmt: &stmt) {
        match stmt {
            stmt::Block { statements } => {
                self.visit_block_stmt(statements);
            }
            stmt::Class { name, superclass, methods } => {
                self.visit_class_stmt(name, superclass, methods);
            }
            stmt::Expression { expression } => {
                self.visit_expression_stmt(expression);
            }
            stmt::Function { name, params, body } => {
                self.visit_function_stmt(name, params, body);
            }
            stmt::If { condition, then_branch, else_branch } => {
                self.visit_if_stmt(condition, then_branch, else_branch);
            }
            stmt::Print { expression } => {
                self.visit_print_stmt(expression);
            }
            stmt::Return { keyword: _, value } => {
                self.visit_return_stmt(value);
            }
            stmt::Var { name, initializer } => {
                self.visit_var_stmt(name, initializer);
            }
            stmt::While { condition, body } => {
                self.visit_while_stmt(condition, body);
            }
        }
    }

    #[allow(dead_code)]
    pub fn resolve(&mut self, expr: &expr, depth: usize) {
        let key = match expr {
            expr::Variable { name } => format!("var_{}", name.lexeme),
            expr::Assign { name, .. } => format!("assign_{}", name.lexeme),
            _ => format!("expr_{:p}", expr as *const _),
        };
        self.locals.insert(key, depth);
    }

    fn visit_expression_stmt(&mut self, expression: &expr) {
        let _ = self.evaluate(expression);
    }

    fn visit_print_stmt(&mut self, expression: &expr) {
        match self.evaluate(expression) {
            Ok(value) => println!("{}", self.stringify(&value)),
            Err(error) => crate::runtime_error(&error),
        }
    }

    fn visit_return_stmt(&mut self, value: &Option<expr>) {
        let return_value = if let Some(expr) = value {
            match self.evaluate(expr) {
                Ok(val) => val,
                Err(error) => {
                    crate::runtime_error(&error);
                    return;
                }
            }
        } else {
            LiteralValue::Nil
        };
        panic!("Return exception: {:?}", return_value);
    }

    fn visit_var_stmt(&mut self, name: &token, initializer: &Option<expr>) {
        let value = if let Some(init_expr) = initializer {
            match self.evaluate(init_expr) {
                Ok(val) => Some(val),
                Err(error) => {
                    crate::runtime_error(&error);
                    return;
                }
            }
        } else {
            None
        };
        self.environment.define(name.lexeme.clone(), value.clone());
        self.globals.define(name.lexeme.clone(), value);
    }

    fn visit_block_stmt(&mut self, statements: &Vec<stmt>) {
        let new_environment = Environment::new_with_enclosing(self.environment.clone());
        self.execute_block(statements, new_environment);
    }

    fn visit_if_stmt(&mut self, condition: &expr, then_branch: &stmt, else_branch: &Option<Box<stmt>>) {
        if let Ok(value) = self.evaluate(condition) {
            if self.is_truthy(&value) {
                self.execute(then_branch);
            } else if let Some(else_stmt) = else_branch {
                self.execute(else_stmt);
            }
        }
    }

    fn visit_while_stmt(&mut self, condition: &expr, body: &stmt) {
        loop {
            match self.evaluate(condition) {
                Ok(value) => {
                    if self.is_truthy(&value) {
                        self.execute(body);
                    } else {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    }

    fn visit_function_stmt(&mut self, name: &token, params: &Vec<token>, body: &Vec<stmt>) {
        use crate::ss_function::ss_function;
        
        let function_stmt = stmt::Function {
            name: name.clone(),
            params: params.clone(),
            body: body.clone(),
        };
        
        let function = ss_function::new(function_stmt, self.environment.clone());
        let function_value = LiteralValue::Function(Box::new(function));
        
        self.environment.define(name.lexeme.clone(), Some(function_value.clone()));
        self.globals.define(name.lexeme.clone(), Some(function_value));
    }

    fn visit_class_stmt(&mut self, name: &token, superclass: &Option<expr>, methods: &Vec<stmt>) {
        use crate::ss_class::ss_class;
        use std::collections::HashMap;
        
        let mut superclass_value = None;
        if let Some(superclass_expr) = superclass {
            match self.evaluate(superclass_expr) {
                Ok(LiteralValue::Class(superclass_class)) => {
                    superclass_value = Some(superclass_class);
                }
                Ok(_) => {
                    if let expr::Variable { name: superclass_name } = superclass_expr {
                        println!("Runtime error at line {}: Superclass must be a class.", superclass_name.line);
                        return;
                    } else {
                        println!("Runtime error: Superclass must be a class.");
                        return;
                    }
                }
                Err(e) => {
                    println!("Runtime error while evaluating superclass: {}", e.message);
                    return;
                }
            }
        }

        self.environment.define(name.lexeme.clone(), None);
        
        let previous_environment = if let Some(ref superclass_class) = superclass_value {
            let mut new_env = Environment::new_with_enclosing(self.environment.clone());
            new_env.define("super".to_string(), Some(LiteralValue::Class(superclass_class.clone())));
            let prev = std::mem::replace(&mut self.environment, new_env);
            Some(prev)
        } else {
            None
        };
        
        let mut method_map = HashMap::new();
        for method in methods {
            if let stmt::Function { name: method_name, params: _, body: _ } = method {
                use crate::ss_function::ss_function;
                let function = ss_function::new(method.clone(), self.environment.clone());
                method_map.insert(method_name.lexeme.clone(), LiteralValue::Function(Box::new(function)));
            }
        }
        
        let klass = if let Some(parent_class) = superclass_value {
            ss_class::new_with_superclass(name.lexeme.clone(), parent_class, method_map)
        } else {
            ss_class::new_with_methods(name.lexeme.clone(), method_map)
        };
        
        if let Some(prev_env) = previous_environment {
            self.environment = prev_env;
        }
        
        let class_value = Some(LiteralValue::Class(klass));
        self.environment.assign(name, class_value.clone()).unwrap_or_else(|_| {
            self.environment.define(name.lexeme.clone(), class_value.clone());
        });
        self.globals.define(name.lexeme.clone(), class_value);
    }

    pub fn execute_block(&mut self, statements: &Vec<stmt>, environment: Environment) {
        let previous = std::mem::replace(&mut self.environment, environment);
        for statement in statements {
            self.execute(statement);
        }
        self.environment = previous;
    }

    fn is_truthy(&self, object: &LiteralValue) -> bool {
        match object {
            LiteralValue::Nil => false,
            LiteralValue::Bool(b) => *b,
            _ => true,
        }
    }

    fn is_equal(&self, a: &LiteralValue, b: &LiteralValue) -> bool {
        match (a, b) {
            (LiteralValue::Nil, LiteralValue::Nil) => true,
            (LiteralValue::Number(n1), LiteralValue::Number(n2)) => n1 == n2,
            (LiteralValue::String(s1), LiteralValue::String(s2)) => s1 == s2,
            (LiteralValue::Bool(b1), LiteralValue::Bool(b2)) => b1 == b2,
            _ => false,
        }
    }

    fn stringify(&self, object: &LiteralValue) -> String {
        match object {
            LiteralValue::Nil => "nil".to_string(),
            LiteralValue::Number(n) => {
                let text = n.to_string();
                if text.ends_with(".0") {
                    text[..text.len() - 2].to_string()
                } else {
                    text
                }
            }
            LiteralValue::String(s) => s.clone(),
            LiteralValue::Bool(b) => b.to_string(),
            LiteralValue::Class(class) => format!("{}", class),
            LiteralValue::Instance(instance) => format!("{}", instance),
            LiteralValue::Function(function) => format!("{}", function),
        }
    }

    fn check_number_operand(&self, operator: &token, operand: &LiteralValue) -> Result<f64, RuntimeError> {
        match operand {
            LiteralValue::Number(n) => Ok(*n),
            _ => Err(RuntimeError::new(operator.clone(), "Operand must be a number.".to_string())),
        }
    }

    fn check_number_operands(&self, operator: &token, left: &LiteralValue, right: &LiteralValue) -> Result<(f64, f64), RuntimeError> {
        match (left, right) {
            (LiteralValue::Number(l), LiteralValue::Number(r)) => Ok((*l, *r)),
            _ => Err(RuntimeError::new(operator.clone(), "Operands must be numbers.".to_string())),
        }
    }

    fn look_up_variable(&self, name: &token, expr: &expr) -> Result<LiteralValue, RuntimeError> {
        let key = match expr {
            expr::Variable { name } => format!("var_{}", name.lexeme),
            expr::Assign { name, .. } => format!("assign_{}", name.lexeme),
            _ => format!("expr_{:p}", expr as *const _),
        };

        if let Some(&distance) = self.locals.get(&key) {
            if let Some(value) = self.environment.get_at(distance, &name.lexeme) {
                Ok(value)
            } else {
                Ok(LiteralValue::Nil)
            }
        } else {
            match self.globals.get(name)? {
                Some(value) => Ok(value),
                None => Ok(LiteralValue::Nil),
            }
        }
    }
}

impl ExprVisitor<Result<LiteralValue, RuntimeError>> for Interpreter {
    fn visit_literal_expr(&self, value: &Option<LiteralValue>) -> Result<LiteralValue, RuntimeError> {
        Ok(value.clone().unwrap_or(LiteralValue::Nil))
    }

    fn visit_grouping_expr(&mut self, expression: &expr) -> Result<LiteralValue, RuntimeError> {
        self.evaluate(expression)
    }

    fn visit_unary_expr(&mut self, operator: &token, right: &expr) -> Result<LiteralValue, RuntimeError> {
        let right_val = self.evaluate(right)?;
        
        match operator.token_type {
            token_type::Bang => Ok(LiteralValue::Bool(!self.is_truthy(&right_val))),
            token_type::Minus => {
                let num = self.check_number_operand(operator, &right_val)?;
                Ok(LiteralValue::Number(-num))
            }
            _ => Ok(LiteralValue::Nil),
        }
    }

    fn visit_variable_expr(&self, name: &token) -> Result<LiteralValue, RuntimeError> {
        let expr = expr::Variable { name: name.clone() };
        self.look_up_variable(name, &expr)
    }

    fn visit_logical_expr(&mut self, left: &expr, operator: &token, right: &expr) -> Result<LiteralValue, RuntimeError> {
        let left_val = self.evaluate(left)?;

        match operator.token_type {
            token_type::Or => {
                if self.is_truthy(&left_val) {
                    return Ok(left_val);
                }
            }
            token_type::And => {
                if !self.is_truthy(&left_val) {
                    return Ok(left_val);
                }
            }
            _ => {}
        }

        self.evaluate(right)
    }

    fn visit_assign_expr(&mut self, name: &token, value: &expr) -> Result<LiteralValue, RuntimeError> {
        let val = self.evaluate(value)?;
        
        let assign_expr = expr::Assign { name: name.clone(), value: Box::new(value.clone()) };
        
        let key = match &assign_expr {
            expr::Assign { name, .. } => format!("assign_{}", name.lexeme),
            _ => format!("expr_{:p}", &assign_expr as *const _),
        };

        if let Some(&distance) = self.locals.get(&key) {
            self.environment.assign_at(distance, name, Some(val.clone()));
        } else {
            self.globals.assign(name, Some(val.clone()))?;
        }
        
        Ok(val)
    }
    
    fn visit_binary_expr(&mut self, left: &expr, operator: &token, right: &expr) -> Result<LiteralValue, RuntimeError> {
        let left_val = self.evaluate(left)?;
        let right_val = self.evaluate(right)?;
        
        match operator.token_type {
            token_type::Greater => {
                let (l, r) = self.check_number_operands(operator, &left_val, &right_val)?;
                Ok(LiteralValue::Bool(l > r))
            }
            token_type::GreaterEqual => {
                let (l, r) = self.check_number_operands(operator, &left_val, &right_val)?;
                Ok(LiteralValue::Bool(l >= r))
            }
            token_type::Less => {
                let (l, r) = self.check_number_operands(operator, &left_val, &right_val)?;
                Ok(LiteralValue::Bool(l < r))
            }
            token_type::LessEqual => {
                let (l, r) = self.check_number_operands(operator, &left_val, &right_val)?;
                Ok(LiteralValue::Bool(l >= r))
            }
            token_type::BangEqual => Ok(LiteralValue::Bool(!self.is_equal(&left_val, &right_val))),
            token_type::EqualEqual => Ok(LiteralValue::Bool(self.is_equal(&left_val, &right_val))),
            token_type::Minus => {
                let (l, r) = self.check_number_operands(operator, &left_val, &right_val)?;
                Ok(LiteralValue::Number(l - r))
            }
            token_type::Plus => {
                match (&left_val, &right_val) {
                    (LiteralValue::Number(l), LiteralValue::Number(r)) => Ok(LiteralValue::Number(l + r)),
                    (LiteralValue::String(l), LiteralValue::String(r)) => Ok(LiteralValue::String(format!("{}{}", l, r))),
                    _ => Err(RuntimeError::new(operator.clone(), "Operands must be two numbers or two strings.".to_string())),
                }
            }
            token_type::Slash => {
                let (l, r) = self.check_number_operands(operator, &left_val, &right_val)?;
                Ok(LiteralValue::Number(l / r))
            }
            token_type::Star => {
                let (l, r) = self.check_number_operands(operator, &left_val, &right_val)?;
                Ok(LiteralValue::Number(l * r))
            }
            _ => Ok(LiteralValue::Nil),
        }
    }

    fn visit_call_expr(&mut self, callee: &expr, paren: &token, arguments: &Vec<expr>) -> Result<LiteralValue, RuntimeError> {
        let callee_value = self.evaluate(callee)?;
        
        let mut argument_values = Vec::new();
        for argument in arguments {
            argument_values.push(self.evaluate(argument)?);
        }

        match &callee_value {
            LiteralValue::Function(function) => {
                if argument_values.len() != function.arity() {
                    return Err(RuntimeError::new(paren.clone(),
                        format!("Expected {} arguments but got {}.",
                            function.arity(), argument_values.len())));
                }
                function.as_ref().call(self, argument_values)
            }
            
            LiteralValue::Class(class) => {
                if argument_values.len() != class.arity() {
                    return Err(RuntimeError::new(paren.clone(),
                        format!("Expected {} arguments but got {}.",
                            class.arity(), argument_values.len())));
                }
                class.call(self, argument_values)
            }
            
            LiteralValue::String(name) => {
                if name == "<native fn>" {
                    if let expr::Variable { name: var_name } = callee {
                        if var_name.lexeme == "clock" {
                            let clock_fn = ClockNative;
                            if argument_values.len() != clock_fn.arity() {
                                return Err(RuntimeError::new(paren.clone(),
                                    format!("Expected {} arguments but got {}.",
                                        clock_fn.arity(), argument_values.len())));
                            }
                            return clock_fn.call(self, argument_values);
                        }
                    }
                }
                Err(RuntimeError::new(paren.clone(), "Can only call functions and classes.".to_string()))
            }
            
            _ => Err(RuntimeError::new(paren.clone(), "Can only call functions and classes.".to_string()))
        }
    }

    fn visit_get_expr(&mut self, object: &expr, name: &token) -> Result<LiteralValue, RuntimeError> {
        let object_value = self.evaluate(object)?;
        
        match object_value {
            LiteralValue::Instance(instance) => {
                instance.get(name)
            }
            _ => Err(RuntimeError::new(name.clone(), "Only instances have properties.".to_string()))
        }
    }

    fn visit_set_expr(&mut self, object: &expr, name: &token, value: &expr) -> Result<LiteralValue, RuntimeError> {
        let object_value = self.evaluate(object)?;
        
        match object_value {
            LiteralValue::Instance(mut instance) => {
                let val = self.evaluate(value)?;
                instance.set(name.clone(), val.clone());
                Ok(val)
            }
            _ => Err(RuntimeError::new(name.clone(), "Only instances have fields.".to_string()))
        }
    }

    fn visit_super_expr(&self, keyword: &token, method: &token) -> Result<LiteralValue, RuntimeError> {
        let expr_key = format!("super.{}", method.lexeme);
        
        if let Some(&distance) = self.locals.get(&expr_key) {
            if let Some(superclass_value) = self.environment.get_at(distance, "super") {
                match superclass_value {
                    LiteralValue::Class(superclass) => {
                        if let Some(this_value) = self.environment.get_at(distance - 1, "this") {
                            match this_value {
                                LiteralValue::Instance(_instance) => {
                                    if let Some(method_value) = superclass.find_method(&method.lexeme) {
                                        match method_value {
                                            LiteralValue::Function(method_function) => {
                                                Ok(LiteralValue::Function(method_function))
                                            }
                                            _ => Err(RuntimeError::new(method.clone(), "Method is not a function.".to_string()))
                                        }
                                    } else {
                                        Err(RuntimeError::new(method.clone(),
                                            format!("Undefined property '{}'.", method.lexeme)))
                                    }
                                }
                                _ => Err(RuntimeError::new(keyword.clone(), "This is not an instance.".to_string()))
                            }
                        } else {
                            Err(RuntimeError::new(keyword.clone(), "Undefined this.".to_string()))
                        }
                    }
                    _ => Err(RuntimeError::new(keyword.clone(), "Super is not a class.".to_string()))
                }
            } else {
                Err(RuntimeError::new(keyword.clone(), "Undefined super.".to_string()))
            }
        } else {
            Err(RuntimeError::new(keyword.clone(), "Unresolved super expression.".to_string()))
        }
    }

    fn visit_this_expr(&self, keyword: &token) -> Result<LiteralValue, RuntimeError> {
        Err(RuntimeError::new(keyword.clone(), "This not yet implemented.".to_string()))
    }
}
