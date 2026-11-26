mod ast;
mod error;
mod interpreter;
mod lexer;
mod parser;
mod token;

use error::PriteError;
use interpreter::Interpreter;
use lexer::tokenize;
use parser::Parser;
use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage();
        process::exit(2);
    }
    match args[1].as_str() {
        "run" => {
            if args.len() < 3 {
                eprintln!("Error: missing file. Solution: run 'prite run file.prite'.");
                process::exit(2);
            }
            run_file(&args[2]);
        }
        "version" | "--version" | "-v" => {
            println!("PRiTE 0.1.0");
        }
        "help" | "--help" | "-h" => print_usage(),
        other => {
            // allow `prite file.prite` shorthand
            if other.ends_with(".prite") {
                run_file(other);
            } else {
                eprintln!("Error: unknown command '{}'. Solution: use 'prite run <file.prite>'.", other);
                process::exit(2);
            }
        }
    }
}

fn run_file(path: &str) {
    let src = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(_) => {
            eprintln!("Error: cannot read '{}'. Solution: check the path and file name.", path);
            process::exit(1);
        }
    };
    if let Err(e) = run_source(&src) {
        eprintln!("{}", e);
        process::exit(1);
    }
}

fn run_source(src: &str) -> Result<(), PriteError> {
    let tokens = tokenize(src)?;
    let mut parser = Parser::new(tokens);
    let stmts = parser.parse()?;
    let mut interp = Interpreter::new();
    interp.run(&stmts)?;
    Ok(())
}

fn print_usage() {
    println!("PRiTE - strong like C++, light like Python");
    println!("Usage:");
    println!("  prite run <file.prite>   Run a PRiTE program");
    println!("  prite <file.prite>       Run a PRiTE program");
    println!("  prite version            Show version");
}
