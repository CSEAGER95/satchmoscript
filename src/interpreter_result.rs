use crate::ast_printer::LiteralValue;
use crate::runtime_error::RuntimeError;

#[derive(Debug)]
#[allow(dead_code)]
pub enum InterpreterResult {
    Ok,
    Return(LiteralValue),
    Error(RuntimeError),
}

impl InterpreterResult {
    #[allow(dead_code)]
    pub fn is_return(&self) -> bool {
        matches!(self, InterpreterResult::Return(_))
    }
    
    #[allow(dead_code)]
    pub fn unwrap_return(self) -> LiteralValue {
        match self {
            InterpreterResult::Return(value) => value,
            _ => panic!("Called unwrap_return on non-return result"),
        }
    }
}
