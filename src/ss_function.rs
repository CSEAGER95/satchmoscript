use crate::ss_callable::SSCallable;
use crate::stmt::stmt;
use crate::ast_printer::LiteralValue;
use crate::runtime_error::RuntimeError;
use crate::environment::Environment;
use crate::interpreter::Interpreter;
use crate::token::token;
use crate::token_type::token_type;

#[derive(Debug, Clone)]
#[allow(non_camel_case_types)]
pub struct ss_function {
    declaration: stmt,
    closure: Environment,
}

impl ss_function {
    pub fn new(declaration: stmt, closure: Environment) -> Self {
        ss_function { declaration, closure }
    }
}

impl SSCallable for ss_function {
    fn arity(&self) -> usize {
        match &self.declaration {
            stmt::Function { params, .. } => params.len(),
            _ => 0,
        }
    }

    fn call(&self, interpreter: &mut Interpreter, arguments: Vec<LiteralValue>) -> Result<LiteralValue, RuntimeError> {
        match &self.declaration {
            stmt::Function { name: _, params, body } => {
                let mut environment = Environment::new_with_enclosing(self.closure.clone());
                
                for (i, param) in params.iter().enumerate() {
                    environment.define(param.lexeme.clone(), Some(arguments[i].clone()));
                }

                // Use std::panic::catch_unwind to catch return panics
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    interpreter.execute_block(body, environment);
                }));

                match result {
                    Ok(_) => Ok(LiteralValue::Nil), // Normal execution, no return
                    Err(panic_info) => {
                        // Try to extract return value from panic
                        if let Some(return_msg) = panic_info.downcast_ref::<String>() {
                            if return_msg.starts_with("Return exception: ") {
                                // Parse the return value from the panic message
                                // This is a simplified approach - in a real implementation,
                                // we'd want a more robust error handling system
                                if return_msg.contains("Number(") {
                                    if let Some(start) = return_msg.find("Number(") {
                                        if let Some(end) = return_msg[start..].find(')') {
                                            let num_str = &return_msg[start + 7..start + end];
                                            if let Ok(num) = num_str.parse::<f64>() {
                                                return Ok(LiteralValue::Number(num));
                                            }
                                        }
                                    }
                                } else if return_msg.contains("Nil") {
                                    return Ok(LiteralValue::Nil);
                                } else if return_msg.contains("String(\"") {
                                    if let Some(start) = return_msg.find("String(\"") {
                                        if let Some(end) = return_msg[start + 8..].find("\")") {
                                            let str_val = &return_msg[start + 8..start + 8 + end];
                                            return Ok(LiteralValue::String(str_val.to_string()));
                                        }
                                    }
                                } else if return_msg.contains("Bool(") {
                                    if return_msg.contains("Bool(true)") {
                                        return Ok(LiteralValue::Bool(true));
                                    } else if return_msg.contains("Bool(false)") {
                                        return Ok(LiteralValue::Bool(false));
                                    }
                                }
                            }
                        }
                        // If we can't parse the return value, re-panic
                        std::panic::resume_unwind(panic_info);
                    }
                }
            }
            _ => Err(RuntimeError::new(
                token::new(token_type::Eof, "".to_string(), None, 0),
                "Invalid function declaration".to_string(),
            ))
        }
    }
}

impl std::fmt::Display for ss_function {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.declaration {
            stmt::Function { name, .. } => write!(f, "<fn {}>", name.lexeme),
            _ => write!(f, "<invalid function>"),
        }
    }
}
