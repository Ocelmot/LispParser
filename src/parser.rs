use std::{error::Error, fmt::Display};

use crate::tokenizer::{Token, TokenStream, TokenType, TokenizerError};

type Result<T> = std::result::Result<T, ParserError>;

#[derive(Debug)]
pub struct ParserError {
    msg: String,
    line: u32,
    col: u32,
}

impl Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Parse error \"{}\" at {}:{}",
            self.msg, self.line, self.col
        )
    }
}

impl Error for ParserError {}

impl From<TokenizerError> for ParserError {
    fn from(value: TokenizerError) -> Self {
        ParserError {
            msg: value.msg().clone(),
            line: value.line(),
            col: value.col(),
        }
    }
}

pub enum Expression<'t> {
    Token(Token<'t>),
    List(Vec<Expression<'t>>),
}

impl<'t> Expression<'t> {}

impl<'t> Display for Expression<'t> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if f.alternate() {
        write!(f, "---")
        } else {
            match self {
                Expression::Token(token) => write!(f, "{}", token),
                Expression::List(expressions) => {
                    write!(f, "(")?;
                    for (index, expression) in expressions.iter().enumerate() {
                        if index != 0 {
                            write!(f, " ")?;
                        }
                        write!(f, "{}", expression)?;
                    }
                    write!(f, ")")
                },
            }
        }
    }
}

pub struct Parser<'t> {
    token_stream: TokenStream<'t>,
}

impl<'t> Parser<'t> {
    pub fn new(token_stream: TokenStream<'t>) -> Self {
        Self { token_stream }
    }
}

impl<'t> Iterator for Parser<'t> {
    type Item = Result<Expression<'t>>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut stack: Vec<((u32, u32), Vec<Expression>)> = Vec::new();

        let mut item = self.token_stream.next()?;
        loop {
            let tok = match item {
                Ok(tok) => tok,
                Err(e) => return Some(Err(e.into())),
            };

            match tok.token_type() {
                TokenType::OpenParen => {
                    stack.push((tok.pos(), Vec::new()));
                }
                TokenType::Identifier
                | TokenType::StringLiteral
                | TokenType::NumericLiteral
                | TokenType::BooleanLiteral => match stack.last_mut() {
                    Some((_, top)) => {
                        top.push(Expression::Token(tok));
                    }
                    None => return Some(Ok(Expression::Token(tok))),
                },
                TokenType::CloseParen => {
                    let (_, elements) = stack
                        .pop()
                        .expect("Function should return when it pops the stack empty");
                    let expression = Expression::List(elements);

                    match stack.last_mut() {
                        Some((_, partial)) => partial.push(expression),
                        None => return Some(Ok(expression)),
                    }
                }
            }

            match self.token_stream.next() {
                Some(next_item) => item = next_item,
                None => {
                    let (pos, _) = stack
                        .pop()
                        .expect("Function should return when it pops the stack empty");
                    return Some(Err(ParserError {
                        msg: "Unexpected end of file".into(),
                        line: pos.0,
                        col: pos.1,
                    }));
                }
            }
        }
    }
}
