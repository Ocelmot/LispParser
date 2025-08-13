use std::{env, fs::read_to_string};

use crate::{parser::Parser, tokenizer::TokenStream};

mod parser;
mod tokenizer;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Some(filename) = env::args().skip(1).next() else {
        println!("Usage lisp_parser <filename>");
        println!("Filename not provided");
        return Ok(());
    };

    let text = read_to_string(&filename)?;

    let tokens = TokenStream::new(text.as_str());

    // for token in tokens {
    //     let token = token?;
    //     println!("{:?} Token: '{}' at {:?}",token.token_type(), token, token.pos());
    // }

    let expressions = Parser::new(tokens);
    for expression in expressions {
        match expression {
            Ok(expression) => {
                println!("{}", expression);
                println!();
            }
            Err(err) => {
                println!("Encountered {}", err);
                return Err(Box::new(err));
            }
        }
    }

    Ok(())
}
