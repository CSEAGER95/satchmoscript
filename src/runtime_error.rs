use crate::token::token;
use std::fmt;

#[derive(Debug, Clone)]
pub struct RuntimeError {
    pub token: token,
    pub message: String,
}

impl RuntimeError {
    pub fn new(token: token, message: String) -> Self {
        RuntimeError { token, message }
    }
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for RuntimeError {}
