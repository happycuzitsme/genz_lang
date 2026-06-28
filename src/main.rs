mod token;
mod lexer;
mod ast;
mod parser;
mod interpreter;

use std::io::{self, Write};
use lexer::Lexer;
use parser::Parser;
use interpreter::Interpreter;

fn run_file(filename: &str) -> Result<(), Box<dyn std::error::Error>>{
    let source= std::fs::read_to_string(filename)?;
    let mut interpreter = Interpreter::new();
    run(&source, &mut interpreter)?;
    Ok(())
}
fn run(source: &str, interpreter: &mut Interpreter)-> Result<(), Box<dyn std::error::Error>>{
    let mut lexer= Lexer::new(source);
    let mut tokens= Vec::new();

    loop{
        let token= lexer.next_token();
        if token== crate::token::Token::EOF{
            break;
        }
        tokens.push(token);
    }
    let mut parser= Parser::new(tokens);
    let statements= parser.parse_program();

    for stmt in statements{
        interpreter.execute(&stmt);
    }

    Ok(())
}

fn run_repl() -> Result<(), Box<dyn std::error::Error>>{
    println!(" Gen-Z Lang REPL v0.1.0");
    println!("Type your code fam! Use 'exit' to quit.");
    println!();

    let mut input= String::new();
    let mut interpreter = Interpreter::new();

    loop{
        print!(">>> ");
        io::stdout().flush()?;

        input.clear();
        io::stdin().read_line(&mut input)?;

        let input= input.trim();
        if input== "exit"{
            break;
        }
        if input.is_empty(){
            continue;
        }
        if let Err(e)= run(input, &mut interpreter){
            println!("Error: {}", e);
        }
    }

    Ok(())
}

fn main()-> Result<(), Box<dyn std::error::Error>>{
    let args: Vec<String> = std::env::args().collect();

    match args.len(){
        1=> run_repl(),
        2=> {
            let filename= &args[1];
            if filename== "--help" || filename == "-h"{
                println!("Usage: genz-lang [filename]");
                println!("       genz-lang(for REPL)");
                Ok(())
            }else{
                run_file(filename)
            }
        }
        _=> {
            eprintln!("Usage: genz-lang [filename]");
            std::process::exit(1);
        }
    }
}




