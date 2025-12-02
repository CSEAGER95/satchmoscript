use crate::token_type::token_type;
#[derive(Clone, Debug)]
#[allow(non_camel_case_types)]
pub struct token {
    pub token_type: token_type,
    pub lexeme: String,
    pub literal: Option<String>,
    pub line: usize,
}

impl token {
    pub fn new(token_type: token_type, 
               lexeme: String,
               literal: Option<String>,
               line: usize) -> Self 
               {
                   Self { token_type, lexeme, literal, line }
               }
}

#[allow(dead_code)]
fn to_string() -> String {
    return " ".to_string();
}