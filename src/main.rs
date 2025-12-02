    use std::env;
    use std::fs;
    use std::io::{self, BufRead, BufReader, Write};
    use std::process;

    mod scanner;
    mod token;
    mod token_type;
    mod ast_printer;
    mod expr;
    mod stmt;
    mod parser;
    mod runtime_error;
    mod interpreter;
    mod environment;
    mod ss_callable;
    mod ss_function;
    mod ss_class;
    mod ss_instance;
    mod return_exception;
    mod interpreter_result;
    mod resolver;

    static mut HAD_ERROR: bool = false;
    static mut HAD_RUNTIME_ERROR: bool = false;
/*
 * ╔════════════════════════════════════════╗
 * ║ the rust compiler accepts              ║
 * ║ either a file from the terminal        ║
 * ║ or runs an an interpreter.             ║
 * ╚════════════════════════════════════════╝
 */
fn main() {
    let args: Vec<String> = env::args().collect();
    match args.len() {
        1 => run_prompt(),
        2 => run_file(&args[1]).unwrap(),
        _ => {
            eprintln!("Usage: satchmoscript [script]");
            process::exit(64);
        }
    }
}
/*
 * ╔════════════════════════════════════════╗
 * ║ when a file is given alongside the     ║
 * ║ command, this function reads the file  ║
 * ║ and converts the contents to a         ║
 * ║ utf_lossy string which removes invalid ║
 * ║ utf8 characters before passing it to   ║
 * ║ the run function.                      ║
 * ║ the ok result indicates successful     ║
 * ╚════════════════════════════════════════╝
 */
fn run_file(path: &str) -> io::Result<()> {
    let bytes = fs::read(path)?;
    let contents = String::from_utf8_lossy(&bytes);
    run(&contents);
    unsafe {
        if HAD_ERROR {
            process::exit(65);
            }
        if HAD_RUNTIME_ERROR {
            process::exit(70);
            }
    }

    Ok(())
}
/*
 * ╔════════════════════════════════════════╗
 * ║ here the repl is run, reading input    ║
 * ║      -stdout flush -> line             ║
 * ║ evaluating each line                   ║
 * ║      -run(line)                        ║
 * ║ printing the results                   ║
 * ║ and looping back                       ║
 * ╚════════════════════════════════════════╝
 */
fn run_prompt() {
    let stdin = io::stdin();
    let mut reader = BufReader::new(stdin.lock());

    loop {
        print!(r"      \    /\n       )  ( ')\n      (  /  )\n       \(__)|");
        io::stdout().flush().unwrap();
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => break, // EOF
            Ok(_) => {
                    let line = line.trim();
                    run(line);
                    unsafe {HAD_ERROR = false;}
                }
            Err(error) => {
                eprintln!("Error reading input: {}", error);
                break;
            }
        }
    }
}
/*
 * ╔════════════════════════════════════════╗
 * ║ here we access the SCANNER class  to   ║
 * ║ scan the source code into TOKENS, then ║
 * ║ pass those TOKENS to the PARSER to get ║
 * ║ an AST of STATEMENTS, which are then   ║
 * ║ interpreted by the INTERPRETER.        ║
 * ║ the RESOLVER checks for errors         ║
 * ║ and finally the INTERPRETER runs       ║
 * ║ the STATEMENTS.                        ║
 * ╚════════════════════════════════════════╝
 */
fn run(source: &str) {
    let mut scanner = scanner::scanner::new(source.to_string());
    let tokens = scanner.scan_tokens();
    let mut parser = parser::Parser::new(tokens);
    let statements = parser.parse();
    unsafe {
        if HAD_ERROR {
            return;
        }
    }
    let mut interpreter = interpreter::Interpreter::new();
    let resolver = resolver::Resolver::new(&mut interpreter);
    resolver.resolve(&statements);
    unsafe {
        if HAD_ERROR {
            return;
        }
    }
    interpreter.interpret(&statements);
}
/*
 * ╔════════════════════════════════════════╗
 * ║ this function reports errors with a    ║
 * ║ line number, location, and message.    ║
 * ║ at its current state it simply calls   ║
 * ║ report with an empty location string   ║
 * ╚════════════════════════════════════════╝
 */
#[allow(dead_code)]
fn error(line:u8, message:String) {
    report(line, "", message);
}
/*
 * ╔════════════════════════════════════════╗
 * ║ this function reports errors with a    ║
 * ║ line number, location, and message.    ║
 * ║ if the location is empty, it indicates ║
 * ║ a general error on that line.          ║
 * ╚════════════════════════════════════════╝
 */
fn report(line:u8, location:&str, message:String) {
    eprintln!("[line {}] Error{}: {}", line, location, message);
    unsafe {
        HAD_ERROR = true;
    }
}
/*
 * ╔════════════════════════════════════════╗
 * ║ this function reports errors related   ║
 * ║ to a specific TOKEN, extracting its    ║
 * ║ LEXEME and LINE to provide context in  ║
 * ║ the error message.                     ║
 * ╚════════════════════════════════════════╝
 */
pub fn error_token(token: &token::token, message: &str) {
    if matches!(token.token_type, token_type::token_type::Eof) {
        report(token.line as u8, " at end", message.to_string());
    } else {
        let location = format!(" at '{}'", token.lexeme);
        report(token.line as u8, &location, message.to_string());
    }
}
/*
 * ╔════════════════════════════════════════╗
 * ║ this function reports runtime errors   ║
 * ║ that occur during interpretation,      ║
 * ║ providing the error message and line   ║
 * ║ number from the associated TOKEN.      ║
 * ╚════════════════════════════════════════╝
 */
pub fn runtime_error(error: &runtime_error::RuntimeError) {
    eprintln!("{}\n[line {}]", error.message, error.token.line);
    unsafe {
        HAD_RUNTIME_ERROR = true;
    }
}