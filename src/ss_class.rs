use crate::ss_callable::SSCallable;
use crate::ss_instance::ss_instance;
use crate::ast_printer::LiteralValue;
use crate::runtime_error::RuntimeError;
use crate::interpreter::Interpreter;
use std::collections::HashMap;

#[derive(Debug, Clone)]
#[allow(non_camel_case_types)]
pub struct ss_class {
    pub name: String,
    pub superclass: Option<Box<ss_class>>,
    methods: HashMap<String, LiteralValue>,
}

impl ss_class {
    #[allow(dead_code)]
    pub fn new(name: String) -> Self {
        ss_class { 
            name,
            superclass: None,
            methods: HashMap::new(),
        }
    }

    pub fn new_with_methods(name: String, methods: HashMap<String, LiteralValue>) -> Self {
        ss_class { 
            name, 
            superclass: None,
            methods 
        }
    }

    pub fn new_with_superclass(name: String, superclass: ss_class, methods: HashMap<String, LiteralValue>) -> Self {
        ss_class { 
            name, 
            superclass: Some(Box::new(superclass)),
            methods 
        }
    }

    pub fn find_method(&self, name: &str) -> Option<LiteralValue> {
        if let Some(method) = self.methods.get(name) {
            Some(method.clone())
        } else if let Some(superclass) = &self.superclass {
            superclass.find_method(name)
        } else {
            None
        }
    }
}

impl SSCallable for ss_class {
    fn call(&self, interpreter: &mut Interpreter, arguments: Vec<LiteralValue>) -> Result<LiteralValue, RuntimeError> {
        let instance = ss_instance::new(self.clone());
        
        // Call the init method if it exists
        if let Some(LiteralValue::Function(init_fn)) = self.find_method("init") {
            // TODO: We need to bind 'this' to the instance in the init method
            // For now, we'll call it without proper 'this' binding
            let _ = init_fn.as_ref().call(interpreter, arguments)?;
        }
        
        Ok(LiteralValue::Instance(instance))
    }

    fn arity(&self) -> usize {
        // Check if there's an init method and return its arity
        if let Some(LiteralValue::Function(init_fn)) = self.find_method("init") {
            init_fn.as_ref().arity()
        } else {
            0
        }
    }
}

impl std::fmt::Display for ss_class {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}
