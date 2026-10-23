use std::env;
use std::error::Error;
use std::fs;
use std::path::Path;

use cmake_guru_syntax::lexer;
use cmake_guru_syntax::parser;

fn main() -> std::result::Result<(), Box<dyn Error + Sync + Send>> {
    let args: Vec<String> = env::args().collect();
    let argc = args.len();
    if argc < 2 {
        println!("NYI: Start language-server-protocol");
        return Ok(());
    }

    let command = &args[1];
    if command.eq("check") {
        let file_path = Path::new(&args[2]);
        if !file_path.exists() {
            println!("File `{}` doesn't exists", args[2]);
            return Ok(());
        }
        let content = fs::read_to_string(file_path)?;
        let tokens = lexer::tokenize(&content)?;
        let cmake_module = parser::parse(&tokens)?;
        for node in cmake_module.nodes.iter() {
            println!("{:?}", node);
        }
        return Ok(());
    }

    println!("Unknown command {}", command);
    Ok(())
}
