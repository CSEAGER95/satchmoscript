use crate::ss_class::ss_class;
use crate::ast_printer::LiteralValue;
use crate::token::token;
use crate::runtime_error::RuntimeError;
use std::collections::HashMap;

#[derive(Debug, Clone)]
#[allow(non_camel_case_types)]
pub struct ss_instance {
    klass: ss_class,
    fields: HashMap<String, LiteralValue>,
}

impl ss_instance {
    pub fn new(klass: ss_class) -> Self {
        ss_instance { 
            klass,
            fields: HashMap::new(),
        }
    }

    pub fn get(&self, name: &token) -> Result<LiteralValue, RuntimeError> {
        if let Some(value) = self.fields.get(&name.lexeme) {
            Ok(value.clone())
        } else {
            // Look for methods in the class
            if let Some(method) = self.klass.find_method(&name.lexeme) {
                Ok(method)
            } else {
                Err(RuntimeError::new(name.clone(), 
                    format!("Undefined property '{}'.", name.lexeme)))
            }
        }
    }

    pub fn set(&mut self, name: token, value: LiteralValue) {
        self.fields.insert(name.lexeme, value);
    }
}

impl std::fmt::Display for ss_instance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} instance", self.klass.name)
    }
}
