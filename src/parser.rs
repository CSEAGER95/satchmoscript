use crate::ast_printer::LiteralValue;
use crate::expr::expr;
use crate::stmt::stmt;
use crate::token::token;
use crate::token_type::token_type;

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct ParseError {
    pub message: String,
    pub token: token,
}

pub struct Parser {
    pub tokens: Vec<token>,
    pub current: usize,
}

impl Parser {
    /*
    * ╔════════════════════════════════════════╗
    * ║ creates a new parser instance with     ║
    * ║ the provided list of tokens to parse.  ║
    * ╚════════════════════════════════════════╝
     */
    pub fn new(tokens: Vec<token>) -> Self {
        Parser {
            tokens,
            current: 0,
        }
    }
    /*
    * ╔════════════════════════════════════════╗
    * ║ parses the list of tokens into a vector║
    * ║ of statements.                         ║
    * ║ the DECLARATION method is defined later║
    * ║ in the class and handles the parsing of║
    * ║ different kinds of statements.         ║
    * ╚════════════════════════════════════════╝
     */
    pub fn parse(&mut self) -> Vec<stmt> {
        let mut statements = Vec::new();
        while !self.is_at_end() {
            statements.push(self.declaration());
        }
        statements
    }
    /*
     * ╔════════════════════════════════════════╗
     * ║ parses an expression by calling the    ║
     * ║ assignment method which handles the    ║
     * ║ parsing of assignment expressions.     ║
     * ╚════════════════════════════════════════╝
     */
    fn expression(&mut self) -> Result<expr, ParseError> {
        self.assignment()
    }
    /*
     * ╔════════════════════════════════════════╗
     * ║ this function is used when assigning a ║
     * ║ value to a variable. it first parses an║
     * ║ expression on the left-hand side. if an║
     * ║ equal sign is found, it recursively    ║
     * ║ calls itself to parse the right-hand   ║
     * ║ side expression. if the left-hand side ║
     * ║ is a variable, it constructs an        ║
     * ║ assignment expression node. otherwise, ║
     * ║ it reports an error indicating an      ║
     * ║ invalid assignment target.             ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like <expr> = <expr>             ║
     * ║ where the left <expr> must be a        ║
     * ║ variable for the assignment to be valid║
     * ╚════════════════════════════════════════╝
     */
    fn assignment(&mut self) -> Result<expr, ParseError> {
        let expr = self.or()?;
        
        if self.match_types(&[token_type::Equal]) {
            let equals = self.previous().clone();
            let value = self.assignment()?;
            
            match expr {
                expr::Variable { name } => {
                    return Ok(expr::Assign {
                        name: name.clone(),
                        value: Box::new(value),
                    });
                }
                expr::Get { object, name } => {
                    return Ok(expr::Set {
                        object: object.clone(),
                        name: name.clone(),
                        value: Box::new(value),
                    });
                }
                _ => {}
            }

            return Err(self.error(equals, "Invalid assignment target."));
        }

        Ok(expr)
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a logical OR expression.        ║
     * ║ it first parses an AND expression to   ║
     * ║ handle logical operations. if an       ║
     * ║ OR operator is found, it continues     ║
     * ║ parsing the right-hand side AND        ║
     * ║ expression and constructs a logical    ║
     * ║ expression node.                       ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like <expr> OR <expr>            ║
     * ╚════════════════════════════════════════╝
     */
    fn or(&mut self) -> Result<expr, ParseError> {
        let mut expr = self.and()?;

        while self.match_types(&[token_type::Or]) {
            let operator = self.previous().clone();
            let right = self.and()?;
            expr = expr::Logical {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a logical AND expression.       ║
     * ║ it first parses an equality expression ║
     * ║ to handle comparison operations. if an ║
     * ║ AND operator is found, it continues    ║
     * ║ parsing the right-hand side equality   ║
     * ║ expression and constructs a logical    ║
     * ║ expression node.                       ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like <expr> AND <expr>           ║
     * ╚════════════════════════════════════════╝
     */
    fn and(&mut self) -> Result<expr, ParseError> {
        let mut expr = self.equality()?;

        while self.match_types(&[token_type::And]) {
            let operator = self.previous().clone();
            let right = self.equality()?;
            expr = expr::Logical {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a declaration which can be a    ║
     * ║ class, function, or variable           ║
     * ║ declaration. it checks the next token  ║
     * ║ to determine the type of declaration   ║
     * ║ and calls the appropriate method to    ║
     * ║ handle the parsing. if none of the     ║
     * ║ declaration types match, it falls back ║
     * ║ to parsing a statement.                ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like one of the following:       ║
     * ║ class <name> { ... }                   ║
     * ║ fun <name>(...) { ... }                ║
     * ║ var <name> = <expr>;                   ║
     * ╚════════════════════════════════════════╝
     */
    fn declaration(&mut self) -> stmt {
        if self.match_types(&[token_type::Class]) {
            return self.class_declaration()
        }

        if self.match_types(&[token_type::Fun]) {
            return self.function("function");
        }

        if self.match_types(&[token_type::Var]) {
            return self.var_declaration();
        }

        self.statement()
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a class declaration.            ║
     * ║ it expects the class name, a left      ║
     * ║ brace, and then parses the class body. ║
     * ║ the CONSUME method is defined later and║
     * ║ is used to ensure the expected tokens  ║
     * ║ are present. after parsing the methods,║
     * ║ it expects a right brace to close the  ║
     * ║ class body and constructs a class      ║
     * ║ declaration statement node.            ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like:                            ║
     * ║ class <name> { ... }                   ║
     * ╚════════════════════════════════════════╝
     */
    fn class_declaration(&mut self) -> stmt {
        let name = self.consume(token_type::Identifier, "Expect class name.").unwrap();
        let superclass = if self.match_types(&[token_type::Less]) {
            let _ = self.consume(token_type::Identifier, "Expect superclass name.");
            Some(expr::Variable{name: self.previous().clone()})
        } else {
            None
        };

        self.consume(token_type::LeftBrace, "Expect '{' before class body.").unwrap();
        let mut methods = Vec::new();
        while !self.check(token_type::RightBrace) && !self.is_at_end() {
            methods.push(self.function("method"));
        }

        self.consume(token_type::RightBrace, "Expect '}' after class body.").unwrap();
        stmt::Class {name, superclass, methods}
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a statement by checking for     ║
     * ║ various statement types such as for,   ║
     * ║ if, print, return, while, and block.   ║
     * ║ if none of these match, it falls back  ║
     * ║ to parsing an expression statement.    ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like one of the following:       ║
     * ║ for (...) { ... }                      ║
     * ║ if (...) ... [else ...]                ║
     * ║ print ...;                             ║
     * ║ return ...;                            ║
     * ║ while (...) ...                        ║
     * ║ { ... }                                ║
     * ║ <expr>;                                ║
     * ╚════════════════════════════════════════╝
     */
    fn statement(&mut self) -> stmt {
        if self.match_types(&[token_type::For]) {
            return self.for_statement();
        }
        if self.match_types(&[token_type::If]) {
            return self.if_statement();
        }
        if self.match_types(&[token_type::Print]) {
            return self.print_statement();
        }
        if self.match_types(&[token_type::Return]) {
            return self.return_statement();
        }
        if self.match_types(&[token_type::While]) {
            return self.while_statement();
        }
        if self.match_types(&[token_type::LeftBrace]) {
            return stmt::Block {statements: self.block()};
        }
        self.expression_statement()
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses an if statement. it expects a   ║
     * ║ left parenthesis, followed by the      ║
     * ║ condition expression, a right paren    ║
     * ║ and then the then-branch statement. if ║
     * ║ an else keyword is found, it parses the║
     * ║ else-branch statement. it constructs an║
     * ║ if statement node.                     ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like:                            ║
     * ║ if (...) ... [else ...]                ║
     * ║ although the else branch is optional.  ║
     * ╚════════════════════════════════════════╝
     */
    fn if_statement(&mut self) -> stmt {
        self.consume(token_type::LeftParen, "Expect '(' after 'if'.").unwrap();
        let condition = self.expression().unwrap();
        self.consume(token_type::RightParen, "Expect ')' after if condition.").unwrap();

        let then_branch = Box::new(self.statement());
        let else_branch = if self.match_types(&[token_type::Else]) {
            Some(Box::new(self.statement()))
        } else {
            None
        };

        stmt::If {
            condition,
            then_branch,
            else_branch,
        }
    }
    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a print statement. it expects   ║
     * ║ an expression followed by a semicolon. ║
     * ║ it constructs a print statement node.  ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like:                            ║
     * ║ print ...;                             ║
     * ╚════════════════════════════════════════╝
     */
    fn print_statement(&mut self) -> stmt {
        let value = self.expression().unwrap();
        self.consume(token_type::Semicolon, "Expect ';' after value.").unwrap();
        stmt::Print {expression: value}
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a return statement. it expects  ║
     * ║ an optional expression followed by a   ║
     * ║ semicolon. it constructs a return      ║
     * ║ statement node.                        ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like:                            ║
     * ║ return ...;                            ║
     * ╚════════════════════════════════════════╝
     */
    fn return_statement(&mut self) -> stmt {
        let keyword = self.previous().clone();
        let value = if !self.check(token_type::Semicolon) {
            Some(self.expression().unwrap())
        } else {
            None
        };
        self.consume(token_type::Semicolon, "Expect ';' after return value.").unwrap();
        stmt::Return {keyword, value}
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a variable declaration. it      ║
     * ║ expects the variable name, an optional ║
     * ║ initializer expression after an equal  ║
     * ║ sign, and a semicolon. it constructs a ║
     * ║ variable declaration statement node.   ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like:                            ║
     * ║ var <name> = <expr>;                   ║
     * ╚════════════════════════════════════════╝
     */
    fn var_declaration(&mut self) -> stmt {
        let name = self.consume(token_type::Identifier, "Expect variable name.").unwrap();

        let initializer = if self.match_types(&[token_type::Equal]) {
            Some(self.expression().unwrap())
        } else {
            None
        };

        self.consume(token_type::Semicolon, "Expect ';' after variable declaration.").unwrap();
        stmt::Var {name, initializer}
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a while statement. it expects a ║
     * ║ left parenthesis, followed by the      ║
     * ║ condition expression, a right paren    ║
     * ║ and then the body statement. it        ║
     * ║ constructs a while statement node.     ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like:                            ║
     * ║ while (...) ...                        ║
     * ╚════════════════════════════════════════╝
     */
    fn while_statement(&mut self) -> stmt {
        self.consume(token_type::LeftParen, "Expect '(' after 'while'.").unwrap();
        let condition = self.expression().unwrap();
        self.consume(token_type::RightParen, "Expect ')' after condition.").unwrap();
        let body = Box::new(self.statement());

        stmt::While {condition, body}
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a for statement. it expects a   ║
     * ║ left parenthesis, followed by an       ║
     * ║ optional initializer                   ║
     * ║ a semicolon, an optional condition     ║
     * ║ expression, a semicolon, an optional   ║
     * ║ increment expression, a right paren,   ║
     * ║ and then the body statement. it        ║
     * ║ desugars the for loop into a while     ║
     * ║ loop by constructing the equivalent    ║
     * ║ statements and returns the resulting   ║
     * ║ statement node.                        ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like:                            ║
     * ║ for (...) { ... }                      ║
     * ╚════════════════════════════════════════╝
     */
    fn for_statement(&mut self) -> stmt {
        self.consume(token_type::LeftParen, "Expect '(' after 'for'.").unwrap();

        let initializer = if self.match_types(&[token_type::Semicolon]) {
            None
        } else if self.match_types(&[token_type::Var]) {
            Some(self.var_declaration())
        } else {
            Some(self.expression_statement())
        };

        let mut condition = if !self.check(token_type::Semicolon) {
            Some(self.expression().unwrap())
        } else {
            None
        };
        self.consume(token_type::Semicolon, "Expect ';' after loop condition.").unwrap();

        let increment = if !self.check(token_type::RightParen) {
            Some(self.expression().unwrap())
        } else {
            None
        };
        self.consume(token_type::RightParen, "Expect ')' after for clauses.").unwrap();

        // turning the for loop into a while loop
        let mut body = self.statement();
        if let Some(inc) = increment {
            body = stmt::Block {
                statements: vec![
                    body,
                    stmt::Expression {expression: inc},
                ],
            };
        }
        if condition.is_none() {
            condition = Some(expr::Literal {
                value: Some(crate::ast_printer::LiteralValue::Bool(true)),
            });
        }

        body = stmt::While {
            condition: condition.unwrap(),
            body: Box::new(body),
        };

        if let Some(init) = initializer {
            body = stmt::Block {
                statements: vec![
                    init,
                    body,
                ],
            };
        }
        // return the for loop as a while loop
        body
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses an expression statement. it     ║
     * ║ expects an expression followed by a    ║
     * ║ semicolon. it constructs an expression ║
     * ║ statement node.                        ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like:                            ║
     * ║ <expr>;                                ║
     * ╚════════════════════════════════════════╝
     */
    fn expression_statement(&mut self) -> stmt {
        let expr = self.expression().unwrap();
        self.consume(token_type::Semicolon, "Expect ';' after expression.").unwrap();
        stmt::Expression {expression: expr}
    }

    /*
    * ╔════════════════════════════════════════╗
    * ║ parses a function declaration. it      ║
    * ║ expects the function name, a left      ║
    * ║ parenthesis, a list of parameters      ║
    * ║ separated by commas, a right paren     ║
    * ║ and then the function body enclosed in ║
    * ║ braces. it constructs a function       ║
    * ║ declaration statement node.            ║
    * ║                                        ║
    * ║ this function is called when the stack ║
    * ║ looks like:                            ║
    * ║ fun <name>(...) { ... }                ║
    * ╚════════════════════════════════════════╝
    */
    fn function(&mut self, kind: &str) -> stmt {
        let name = self.consume(token_type::Identifier, &format!("Expect {} name.", kind)).unwrap();
        self.consume(token_type::LeftParen, &format!("Expect '(' after {} name.", kind)).unwrap();
        let mut parameters = Vec::new();
        if !self.check(token_type::RightParen) {
            loop {
                if parameters.len() >= 255 {
                    self.error(self.peek().clone(), "can't have more than 255 parameters.");
                }
                parameters.push(self.consume(token_type::Identifier, "Expect parameter name.").unwrap());
                if !self.match_types(&[token_type::Comma]) {
                    break;
                }
            }
        }
        self.consume(token_type::RightParen, "Expect ')' after parameters.").unwrap();
        self.consume(token_type::LeftBrace, &format!("Expect '{{' before {} body.", kind)).unwrap();
        let body = self.block();
        stmt::Function {name, params: parameters, body}
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a block of statements enclosed  ║
     * ║ in braces. it repeatedly calls the     ║
     * ║ declaration method to parse each       ║
     * ║ statement until a right brace is found ║
     * ║ or the end of the token list is reached║
     * ║ it constructs a vector of statements   ║
     * ║ representing the block.                ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like:                            ║
     * ║ { ... }                                ║
     * ╚════════════════════════════════════════╝
     */
    fn block(&mut self) -> Vec<stmt> {
        let mut statements = Vec::new();

        while !self.check(token_type::RightBrace) && !self.is_at_end() {
            statements.push(self.declaration());
        }

        self.consume(token_type::RightBrace, "Expect '}' after block.").unwrap();
        statements
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses an equality expression.         ║
     * ║ it first parses a comparison expression║
     * ║ to handle relational operations. if an ║
     * ║ equality operator is found, it         ║
     * ║ continues parsing the right-hand side  ║
     * ║ comparison expression and constructs a ║
     * ║ binary expression node.                ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like <expr> == <expr> or         ║
     * ║ <expr> != <expr>                       ║
     * ╚════════════════════════════════════════╝
     */
    fn equality(&mut self) -> Result<expr, ParseError> {
        let mut expr = self.comparison()?;

        while self.match_types(&[token_type::BangEqual, token_type::EqualEqual]) {
            let operator = self.previous().clone();
            let right = self.comparison()?;
            expr = expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a comparison expression.        ║
     * ║ it first parses a term expression to   ║
     * ║ handle addition and subtraction. if a  ║
     * ║ comparison operator is found, it       ║
     * ║ continues parsing the right hand side  ║
     * ║ term expression and constructs a       ║
     * ║ binary expression node.                ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like <expr> > <expr>,            ║
     * ║ <expr> >= <expr>, <expr> < <expr>, or  ║
     * ║ <expr> <= <expr>                       ║
     * ╚════════════════════════════════════════╝
     */
    fn comparison(&mut self) -> Result<expr, ParseError> {
        let mut expr = self.term()?;

        while self.match_types(&[
            token_type::Greater,
            token_type::GreaterEqual,
            token_type::Less,
            token_type::LessEqual,
        ]) {
            let operator = self.previous().clone();
            let right = self.term()?;
            expr = expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a term expression.              ║
     * ║ it first parses a factor expression to ║
     * ║ handle multiplication and division. if ║
     * ║ an addition or subtraction operator is  ║
     * ║ found, it continues parsing the        ║
     * ║ right-hand side factor expression and  ║
     * ║ constructs a binary expression node.   ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like <expr> + <expr> or          ║
     * ║ <expr> - <expr>                       ║
     * ╚════════════════════════════════════════╝
     */
    fn term(&mut self) -> Result<expr, ParseError> {
        let mut expr = self.factor()?;

        while self.match_types(&[token_type::Minus, token_type::Plus]) {
            let operator = self.previous().clone();
            let right = self.factor()?;
            expr = expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a factor expression.            ║
     * ║ it first parses a unary expression to  ║
     * ║ handle unary operations. if a          ║
     * ║ multiplication or division operator is ║
     * ║ found, it continues parsing the        ║
     * ║ right-hand side unary expression and   ║
     * ║ constructs a binary expression node.   ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like <expr> * <expr> or          ║
     * ║ <expr> / <expr>                        ║
     * ╚════════════════════════════════════════╝
     */
    fn factor(&mut self) -> Result<expr, ParseError> {
        let mut expr = self.unary()?;

        while self.match_types(&[token_type::Slash, token_type::Star]) {
            let operator = self.previous().clone();
            let right = self.unary()?;
            expr = expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a unary expression. if a unary  ║
     * ║ operator is found, it recursively      ║
     * ║ calls itself to parse the right-hand   ║
     * ║ side unary expression and constructs a ║
     * ║ unary expression node. if no unary     ║
     * ║ operator is found, it falls back to    ║
     * ║ parsing a call expression.             ║
     * ║                                        ║
     * ║ this function is called when the stack ║
     * ║ looks like !<expr> or -<expr>          ║
     * ╚════════════════════════════════════════╝
     */
    fn unary(&mut self) -> Result<expr, ParseError> {
        if self.match_types(&[token_type::Bang, token_type::Minus]) {
            let operator = self.previous().clone();
            let right = self.unary()?;
            return Ok(expr::Unary {
                operator,
                right: Box::new(right),
            });
        }
        self.call()
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a call expression. it first     ║
     * ║ parses a primary expression to handle  ║
     * ║ function calls. if a left parenthesis  ║
     * ║ is found, it continues parsing the     ║
     * ║ arguments and constructs a call        ║
     * ║ expression node.                       ║
     * ╚════════════════════════════════════════╝
     */
    fn call(&mut self) -> Result<expr, ParseError> {
        let mut expr = self.primary()?;

        loop {
            if self.match_types(&[token_type::LeftParen]) {
                expr = self.finish_call(expr)?;
            } else if self.match_types(&[token_type::Dot]) {
                let name = self.consume(token_type::Identifier, "Expect property name after '.'.")?;
                expr = expr::Get {object: Box::new(expr), name};
            } else {
                break;
            }
        }

        Ok(expr)
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ completes the parsing of a call        ║
     * ║ expression. it expects a list of       ║
     * ║ arguments separated by commas and a    ║
     * ║ right parenthesis. it constructs a     ║
     * ║ call expression node with the callee   ║
     * ║ and the list of arguments.             ║
     * ╚════════════════════════════════════════╝
     */
    fn finish_call(&mut self, callee: expr) -> Result<expr, ParseError> {
        let mut arguments = Vec::new();
        if !self.check(token_type::RightParen) {
            loop {
                if arguments.len() >= 255 {
                    return Err(self.error(self.peek().clone(), "can't have more than 255 arguments."));
                }
                arguments.push(self.expression()?);
                if !self.match_types(&[token_type::Comma]) {
                    break;
                }
            }
        }
        let paren = self.consume(token_type::RightParen, "Expect ')' after arguments.").unwrap();
        Ok(expr::Call {
            callee: Box::new(callee),
            paren,
            arguments,
        })
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ parses a primary expression. it checks ║
     * ║ for literals like true, false, nil,    ║
     * ║ numbers, and strings. it also handles  ║
     * ║ variable references and grouped        ║
     * ║ expressions enclosed in parentheses.   ║
     * ╚════════════════════════════════════════╝
     */
    fn primary(&mut self) -> Result<expr, ParseError> {
        if self.match_types(&[token_type::False]) {
            return Ok(expr::Literal {
                value: Some(LiteralValue::Bool(false)),
            });
        }
        if self.match_types(&[token_type::True]) {
            return Ok(expr::Literal {
                value: Some(LiteralValue::Bool(true)),
            });
        }
        if self.match_types(&[token_type::Nil]) {
            return Ok(expr::Literal {
                value: Some(LiteralValue::Nil),
            });
        }
        if self.match_types(&[token_type::Number, token_type::String]) {
            let literal = self.previous().literal.clone();
            return Ok(expr::Literal {
                value: literal.map(|s| {
                    if let Ok(num) = s.parse::<f64>() {
                        LiteralValue::Number(num)
                    } else {
                        LiteralValue::String(s)
                    }
                })
            });
        }

        if self.match_types(&[token_type::Super]) {
            let keyword = self.previous().clone();
            self.consume(token_type::Dot, "Expect '.' after 'super'.")?;
            let method = self.consume(token_type::Identifier, "Expect superclass method name.")?;
            return Ok(expr::Super {keyword, method});
        }

        if self.match_types(&[token_type::This]) {
            return Ok(expr::This {
                keyword: self.previous().clone()
            });
        }

        if self.match_types(&[token_type::Identifier]) {
            return Ok(expr::Variable { name: self.previous().clone() });
        }
        if self.match_types(&[token_type::LeftParen]) {
            let expr = self.expression()?;
            self.consume(token_type::RightParen, "Expect ')' after expression.")?;
            return Ok(expr::Grouping {
                expression: Box::new(expr),
            });
        }

        Err(self.error(self.peek().clone(), "Expect expression."))
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ checks if the current token matches    ║
     * ║ any of the provided types.             ║
     * ╚════════════════════════════════════════╝
     */
    fn match_types(&mut self, types: &[token_type]) -> bool {
        for token_type in types {
            if self.check(*token_type) {
                self.advance();
                return true;
            }
        }
        false
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ consumes the current token if it       ║
     * ║ matches the expected type. otherwise,  ║
     * ║ it reports a parsing error with the    ║
     * ║ provided message.                      ║
     * ╚════════════════════════════════════════╝
     */
    fn consume(&mut self, token_type: token_type, message: &str) -> Result<token, ParseError> {
        if self.check(token_type) {
            return Ok(self.advance());
        }
        Err(self.error(self.peek().clone(), message))
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ checks if the current token matches    ║
     * ║ the expected type without consuming it.║
     * ╚════════════════════════════════════════╝
     */
    fn check(&self, token_type: token_type) -> bool {
        if self.is_at_end() {
            return false;
        }
        std::mem::discriminant(&self.peek().token_type) == std::mem::discriminant(&token_type)
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ advances the parser to the next token. ║
     * ╚════════════════════════════════════════╝
     */
    fn advance(&mut self) -> token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous().clone()
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ checks if the parser has reached the   ║
     * ║ end of the token list.                 ║
     * ╚════════════════════════════════════════╝
     */
    fn is_at_end(&self) -> bool {
        matches!(
            self.peek().token_type,
            token_type::Eof
        )
    }

    /*
    * ╔════════════════════════════════════════╗
    * ║ returns a reference to the current     ║
    * ║ token without consuming it.            ║
    * ╚════════════════════════════════════════╝
    */
    fn peek(&self) -> &token {
        &self.tokens[self.current]
    }

    /*
    * ╔════════════════════════════════════════╗
    * ║ returns a reference to the previous    ║
    * ║ token that was just consumed.          ║
    * ╚════════════════════════════════════════╝
    */
    fn previous(&self) -> &token {
        &self.tokens[self.current - 1]
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ creates a parsing error with the       ║
     * ║ provided token and message.            ║
     * ╚════════════════════════════════════════╝
     */
    fn error(&self, token: token, message: &str) -> ParseError {
        crate::error_token(&token, message);
        ParseError {
            message: message.to_string(),
            token,
        }
    }

    /*
     * ╔════════════════════════════════════════╗
     * ║ error recovery method. it advances the ║
     * ║ parser until it finds a suitable point ║
     * ║ to resume parsing after an error. it   ║
     * ║ looks for statement boundaries like    ║
     * ║ semicolons or keywords that indicate   ║
     * ║ the start of a new statement.          ║
     * ╚════════════════════════════════════════╝
     */
    #[allow(dead_code)]
    fn synchronize(&mut self) {
        self.advance();
        while !self.is_at_end() {
            if matches!(self.previous().token_type, token_type::Semicolon) {
                return;
            }
            match self.peek().token_type {
                token_type::Class
                | token_type::Fun
                | token_type::Var
                | token_type::For
                | token_type::If
                | token_type::While
                | token_type::Print
                | token_type::Return => return,
                _ => {}
            }
            self.advance();
        }
    }
}