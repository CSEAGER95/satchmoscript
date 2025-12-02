use crate::token::token;
use crate::token_type::token_type;
use std::collections::HashMap;

#[allow(non_camel_case_types)]
pub struct scanner {
    pub source: String,
    pub tokens: Vec<token>,
    pub start: usize,
    pub current: usize,
    pub line: usize,
    pub keywords: HashMap<String, token_type>,
}

impl scanner {
    pub fn new(source: String) -> Self {
        let mut keywords = HashMap::new();
        keywords.insert("and".to_string(), token_type::And);
        keywords.insert("class".to_string(), token_type::Class);
        keywords.insert("else".to_string(), token_type::Else);
        keywords.insert("false".to_string(), token_type::False);
        keywords.insert("for".to_string(), token_type::For);
        keywords.insert("fun".to_string(), token_type::Fun);
        keywords.insert("if".to_string(), token_type::If);
        keywords.insert("nil".to_string(), token_type::Nil);
        keywords.insert("or".to_string(), token_type::Or);
        keywords.insert("print".to_string(), token_type::Print);
        keywords.insert("return".to_string(), token_type::Return);
        keywords.insert("super".to_string(), token_type::Super);
        keywords.insert("this".to_string(), token_type::This);
        keywords.insert("true".to_string(), token_type::True);
        keywords.insert("var".to_string(), token_type::Var);
        keywords.insert("while".to_string(), token_type::While);

        Self {
            source,
            tokens: Vec::new(),
            start: 0,
            current: 0,
            line: 1,
            keywords,
        }
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ START and CURRENT are offsets that     ║
     * ║ into a string, they mark the beginning ║
     * ║ and end of the current lexeme being    ║
     * ║ scanned.                               ║
     * ║                                        ║
     * ║ CURRENT points to the char currently   ║
     * ║ being considered.                      ║
     * ║                                        ║
     * ║ SCAN_TOKEN is a similarly named method ║
     * ║ whos job it is to scan the a single    ║
     * ║ token from the source code.            ║
     * ╚════════════════════════════════════════╝
     */
    pub fn scan_tokens(&mut self) -> Vec<token> {
        while !self.is_at_end() {
            self.start = self.current;
            self.scan_token();
        }
        self.tokens.push(token::new(
            token_type::Eof,
            "".to_string(),
            None,
            self.line,
        )); // appends the EOF token to the list of tokens
        self.tokens.clone() // return the list of tokens
    }
    pub fn scan_token(&mut self) {
        let c = self.advance();
        match c {
            '(' => self.add_token(token_type::LeftParen),
            ')' => self.add_token(token_type::RightParen),
            '{' => self.add_token(token_type::LeftBrace),
            '}' => self.add_token(token_type::RightBrace),
            ',' => self.add_token(token_type::Comma),
            '.' => self.add_token(token_type::Dot),
            '-' => self.add_token(token_type::Minus),
            '+' => self.add_token(token_type::Plus),
            ';' => self.add_token(token_type::Semicolon),
            '*' => self.add_token(token_type::Star),
            '!' => {
                let token_type = if self.match_char('=') {
                    token_type::BangEqual
                } else {
                    token_type::Bang
                };
                self.add_token(token_type);
            }
            '=' => {
                let token_type = if self.match_char('=') {
                    token_type::EqualEqual
                } else {
                    token_type::Equal
                };
                self.add_token(token_type);
            }
            '<' => {
                let token_type = if self.match_char('=') {
                    token_type::LessEqual
                } else {
                    token_type::Less
                };
                self.add_token(token_type);
            }
            '>' => {
                let token_type = if self.match_char('=') {
                    token_type::GreaterEqual
                } else {
                    token_type::Greater
                };
                self.add_token(token_type);
            }
            '/' => {
                if self.match_char('/') {
                    // A comment goes until the end of the line.
                    while self.peek() != '\n' && !self.is_at_end() {
                        self.advance();
                    }
                } else {
                    self.add_token(token_type::Slash);
                }
            }
            ' ' | '\r' | '\t' => {
                // Ignore whitespace.
            }
            '\n' => {
                self.line += 1;
            }
            '"' => self.string(),
            _ => {
                if self.is_digit(c) {
                    self.number();
                } else if self.is_alpha(c) {
                    self.identifier();
                } else {
                    eprintln!("Unexpected character '{}' at line {}", c, self.line);
                }
            }
        }
    }


    /*
    * ╔════════════════════════════════════════╗
    * ║ this function is used in the scan_token║
    * ║ method to identify special keywords    ║
    * ║ by consuming alphanumeric characters   ║
    * ║ until a non-alphanumeric char is found.║
    * ║ the extracted text is then checked     ║
    * ║ against a list of reserved keywords to ║
    * ║ determine the appropriate token type.  ║
    * ║                                        ║
    * ║ .chars() creates an iterator over the  ║
    * ║ characters in the source string.       ║
    * ║                                        ║
    * ║ .skip(self.start) skips characters     ║
    * ║ until the start index of the current   ║
    * ║ identifier is reached.                 ║
    * ║                                        ║
    * ║ .take(self.current - self.start)       ║
    * ║ collects characters from the start to  ║
    * ║ the current position, effectively      ║
    * ║ extracting the full identifier text.   ║
    * ║                                        ║
    * ║ .collect() gathers the characters into ║
    * ║ a new String, which is then used to    ║
    * ║ determine the token type.              ║
    * ║                                        ║
    * ║                                        ║
    * ║ .get(&text) looks up the extracted     ║
    * ║ identifier text in the keywords map.   ║
    * ║                                        ║
    * ║ .cloned() creates a copy of the token  ║
    * ║ type found in the map, since the map   ║
    * ║ holds references to the token types.   ║
    * ║                                        ║
    * ║ .unwrap_or(token_type::Identifier)     ║
    * ║ returns the found token type if the    ║
    * ║ identifier is a reserved keyword;      ║
    * ║ otherwise, it defaults to the generic  ║
    * ║ Identifier token type.                 ║
    * ╚════════════════════════════════════════╝
    */
    fn identifier(&mut self) {
        while self.is_alpha_numeric(self.peek()) {
            self.advance();
        }
        let text = self.source
            .chars()
            .skip(self.start)
            .take(self.current - self.start)
            .collect::<String>();
        let token_type = self.keywords
            .get(&text)
            .cloned()
            .unwrap_or(token_type::Identifier);
        self.add_token(token_type);
    }

    /*
        * ╔════════════════════════════════════════╗
        * ║ this function detects numbers and      ║
        * ║ handles both integer and floating-point║
        * ║ formats.                               ║
        * ║                                        ║
        * ║ uses chars().skip().take().collect() to║
        * ║ extract the full numeric text from the ║
        * ║ number string.                         ║
        * ╚════════════════════════════════════════╝
        */

    fn number(&mut self) {
        while self.is_digit(self.peek()) {
            self.advance();
        }
        if self.peek() == '.' && self.is_digit(self.peek_next()) {
            self.advance(); // consume the "."
            while self.is_digit(self.peek()) {
                self.advance();
            }
        }
        let value = self.source
            .chars()
            .skip(self.start)
            .take(self.current - self.start)
            .collect::<String>();
        self.add_token_with_literal(token_type::Number, Some(value));
    }

    /*
    * ╔════════════════════════════════════════╗
    * ║ this function handles string literals  ║
    * ║ by consuming characters until a closing║
    * ║ quotation mark is found. It also       ║
    * ║ manages multi-line strings by          ║
    * ║ incrementing the line counter when     ║
    * ║ newline characters are encountered.    ║
    * ║                                        ║
    * ║ uses chars().skip().take().collect() to║
    * ║ extract the full string content from   ║
    * ║ the source code, excluding the         ║
    * ║ surrounding quotation marks.           ║
    * ╚════════════════════════════════════════╝
    */
    fn string(&mut self) {
        while self.peek() != '"' && !self.is_at_end() {
            if self.peek() == '\n' {
                self.line += 1;
            }
            self.advance();
        }
        if self.is_at_end() {
            eprintln!("Unterminated string at line {}", self.line);
            return;
        }
        self.advance(); // The closing ".
        let value = self.source
            .chars()
            .skip(self.start + 1)
            .take(self.current - self.start - 2)
            .collect::<String>();
        self.add_token_with_literal(token_type::String, Some(value));
    }
    /*
    * ╔════════════════════════════════════════╗
    * ║ this function checks if the next char  ║
    * ║ in the source matches an expected char.║
    * ║ if it does, it consumes the char by    ║
    * ║ advancing the current position and     ║
    * ║ returns true. if not, it leaves the    ║
    * ║ current position unchanged and returns ║
    * ║ false.                                 ║
    * ║ this function is used in the scan_token║
    * ║ function for two character tokens.     ║
    * ╚════════════════════════════════════════╝
    */
    fn match_char(&mut self, expected: char) -> bool {
        if self.is_at_end() {
            return false;
        }
        let chars: Vec<char> = self.source.chars().collect();
        if chars[self.current] != expected {
            return false;
        }
        self.current += 1;
        true
    }

    /*
    * ╔════════════════════════════════════════╗
    * ║ simply checks the next char without    ║
    * ║ consuming it. if at the end of the     ║
    * ║ source, it returns the null character. ║
    * ╚════════════════════════════════════════╝
    */
    fn peek(&self) -> char {
        if self.is_at_end() {
            return '\0'; //null character
        }
        self.source.chars().nth(self.current).unwrap_or('\0')
    }

    /*
    * ╔════════════════════════════════════════╗
    * ║ this function looks ahead two chars   ║
    * ║ without consuming them. if at the end  ║
    * ║ of the source, it returns the null     ║
    * ║ character.                             ║
    * ╚════════════════════════════════════════╝
    */
    fn peek_next(&self) -> char {
        if self.current + 1 >= self.source.len() {
            return '\0'; // null character
        }
        self.source.chars().nth(self.current + 1).unwrap_or('\0')
    }

    /*
    * ╔════════════════════════════════════════╗
    * ║ this function checks if a character    ║
    * ║ is n alphabetic character or underscore║
    * ╚════════════════════════════════════════╝
    */
    fn is_alpha(&self, c: char) -> bool {
        c.is_ascii_alphabetic() || c == '_'
    }

    /*
    * ╔════════════════════════════════════════╗
    * ║ this function checks if a character    ║
    * ║ is an alphabetic character or an       ║
    * ║ underscore or a digit.                 ║
    * ╚════════════════════════════════════════╝
    */
    fn is_alpha_numeric(&self, c: char) -> bool {
        self.is_alpha(c) || self.is_digit(c)
    }

    /*
    * ╔════════════════════════════════════════╗
    * ║ this function checks if a character    ║
    * ║ is a digit.                            ║
    * ╚════════════════════════════════════════╝
    */
    fn is_digit(&self, c: char) -> bool {
        c.is_ascii_digit()
    }

    /* 
    * ╔════════════════════════════════════════╗
    * ║ this function checks if the current    ║
    * ║ position is at the end of the source.  ║
    * ╚════════════════════════════════════════╝
    */
    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }

    /*
    * ╔════════════════════════════════════════╗
    * ║ this function consumes the current     ║
    * ║ character and advances the current     ║
    * ║ position by one.                       ║
    * ╚════════════════════════════════════════╝
    */
    fn advance(&mut self) -> char {
        let chars: Vec<char> = self.source.chars().collect();
        if self.current >= chars.len() {
            return '\0';
        }
        let c = chars[self.current];
        self.current += 1;
        c
    }

    /*
    * ╔════════════════════════════════════════╗
    * ║ this function creates a new token      ║
    * ║ without a literal value and adds it to ║
    * ║ the tokens list.                       ║
    * ╚════════════════════════════════════════╝
    */
    fn add_token(&mut self, token_type: token_type) {
        self.add_token_with_literal(token_type, None);
    }

    /*
    * ╔════════════════════════════════════════╗
    * ║ this function creates a new token     ║
    * ║ with an optional literal value and     ║
    * ║ adds it to the tokens list.            ║
    * ║                                        ║
    * ║ uses chars().skip().take().collect() to║
    * ║ extract the lexeme text from the       ║
    * ║ source code based on the start and     ║
    * ║ current positions.                     ║
    * ╚════════════════════════════════════════╝
    */
    fn add_token_with_literal(&mut self, token_type: token_type, literal: Option<String>) {
        let text = self
            .source
            .chars()
            .skip(self.start)
            .take(self.current - self.start)
            .collect::<String>();
        self.tokens.push(token::new(
            token_type,
            text,
            literal,
            self.line,
        ));
    }
}