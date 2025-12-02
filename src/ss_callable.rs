use crate::interpreter::Interpreter;
use crate::ast_printer::LiteralValue;
use crate::runtime_error::RuntimeError;
pub trait SSCallable {
    fn arity(&self) -> usize;
    fn call(&self, interpreter: &mut Interpreter, arguments: Vec<LiteralValue>) -> Result<LiteralValue, RuntimeError>;
}
