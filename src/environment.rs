use std::collections::HashMap;
use crate::token::token;
use crate::runtime_error::RuntimeError;
use crate::ast_printer::LiteralValue;

#[derive(Debug, Clone)]
pub struct Environment {
    enclosing: Option<Box<Environment>>,
    values: HashMap<String, Option<LiteralValue>>,
}

impl Environment {
    pub fn new() -> Self {
        Environment {
            enclosing: None,
            values: HashMap::new(),
        }
    }

    pub fn new_with_enclosing(enclosing: Environment) -> Self {
        Environment {
            enclosing: Some(Box::new(enclosing)),
            values: HashMap::new(),
        }
    }

    pub fn define(&mut self, name: String, value: Option<LiteralValue>) {
        self.values.insert(name, value);
    }

    pub fn get(&self, name: &token) -> Result<Option<LiteralValue>, RuntimeError> {
        if let Some(value) = self.values.get(&name.lexeme) {
            return Ok(value.clone());
        }

        if let Some(enclosing) = &self.enclosing {
            return enclosing.get(name);
        }

        Err(RuntimeError::new(
            name.clone(),
            format!("Undefined variable '{}'.", name.lexeme.clone()),
        ))
    }

    pub fn assign(&mut self, name: &token, value: Option<LiteralValue>) -> Result<(), RuntimeError> {
        if self.values.contains_key(&name.lexeme) {
            self.values.insert(name.lexeme.clone(), value);
            return Ok(());
        }

        if let Some(enclosing) = &mut self.enclosing {
            enclosing.assign(name, value)?;
            return Ok(());
        }

        Err(RuntimeError::new(
            name.clone(),
            format!("Undefined variable '{}'.", name.lexeme.clone()),
        ))
    }

    pub fn get_at(&self, distance: usize, name: &str) -> Option<LiteralValue> {
        self.ancestor(distance).and_then(|env| env.values.get(name).cloned().flatten())
    }

    pub fn assign_at(&mut self, distance: usize, name: &token, value: Option<LiteralValue>) {
        if let Some(env) = self.ancestor_mut(distance) {
            env.values.insert(name.lexeme.clone(), value);
        }
    }

    fn ancestor(&self, distance: usize) -> Option<&Environment> {
        let mut current = self;
        for _ in 0..distance {
            current = current.enclosing.as_ref()?.as_ref();
        }
        Some(current)
    }

    fn ancestor_mut(&mut self, distance: usize) -> Option<&mut Environment> {
        let mut current = self;
        for _ in 0..distance {
            current = current.enclosing.as_mut()?.as_mut();
        }
        Some(current)
    }
}
