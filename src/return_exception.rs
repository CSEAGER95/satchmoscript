use crate::ast_printer::LiteralValue;

#[derive(Debug)]
pub struct Return {
    pub value: LiteralValue,
}

impl Return {
    #[allow(dead_code)]
    pub fn new(value: LiteralValue) -> Self {
        Return { value }
    }
}

impl std::fmt::Display for Return {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Return: {}", match &self.value {
            LiteralValue::Nil => "nil".to_string(),
            LiteralValue::Number(n) => n.to_string(),
            LiteralValue::String(s) => s.clone(),
            LiteralValue::Bool(b) => b.to_string(),
            LiteralValue::Class(class) => format!("{}", class),
            LiteralValue::Instance(instance) => format!("{}", instance),
            LiteralValue::Function(function) => format!("{}", function),
        })
    }
}

impl std::error::Error for Return {}
