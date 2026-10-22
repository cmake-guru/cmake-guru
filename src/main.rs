use std::env;
use std::fs;
use std::path::Path;

use cmake_guru_syntax::lexer;
use cmake_guru_syntax::parser;

use anyhow::Result;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Expected at least one arguments <file_path>");
        return Ok(());
    }
    let file_path = Path::new(&args[1]);
    let content = fs::read_to_string(file_path)?;
    let tokens = lexer::tokenize(&content)?;
    let cmake_module = parser::parse(&tokens)?;
    for stmt in cmake_module.statements.iter() {
        println!("{:?}", stmt);
    }

    Ok(())
}
