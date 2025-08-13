use std::{
    error::Error,
    fmt::{Debug, Display},
};

type Result<T> = std::result::Result<T, TokenizerError>;

#[derive(Debug)]
pub struct TokenizerError {
    msg: String,
    line: u32,
    col: u32,
}

impl TokenizerError {
    pub fn msg(&self) -> &String {
        &self.msg
    }

    pub fn line(&self) -> u32 {
        self.line
    }

    pub fn col(&self) -> u32 {
        self.col
    }
}

impl Display for TokenizerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Tokenization error \"{}\" at {}:{}", self.msg, self.line, self.col)
    }
}

impl Error for TokenizerError {}

#[derive(Clone, Copy)]
pub struct Token<'t> {
    text: &'t str,
    line: u32,
    col: u32,
    token_type: TokenType,
}

impl Token<'_> {
    pub fn pos(&self) -> (u32, u32) {
        return (self.line, self.col);
    }

    pub fn token_type(&self) -> &TokenType {
        &self.token_type
    }
}

impl Display for Token<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.text)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum TokenType {
    OpenParen,
    Identifier,
    StringLiteral,
    NumericLiteral,
    BooleanLiteral,
    CloseParen,
}

pub struct TokenStream<'t> {
    text: &'t str,
    next: usize,
    line: u32,
    col: u32,
}

impl<'t> TokenStream<'t> {
    pub fn new(text: &'t str) -> Self {
        Self {
            text,
            next: 0,
            line: 0,
            col: 0,
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.text[self.next..].chars().next()
    }

    fn skip_whitespace(&mut self) -> Option<()> {
        let mut iter = self.text[self.next..].chars();
        loop {
            let next = iter.next()?;
            if next == ' ' || next == '\t' {
                self.next += 1;
                self.col += 1;
            } else if next == '\n' {
                self.next += 1;
                self.col = 0;
                self.line += 1;
            } else {
                break;
            }
        }
        Some(())
    }

    fn pop_open_paren(&mut self) -> Option<Result<Token<'t>>> {
        let col = self.col;
        self.col += 1;
        let start_index = self.next;
        self.next += 1;

        Some(Ok(Token {
            text: &self.text[start_index..start_index + 1],
            line: self.line,
            col,
            token_type: TokenType::OpenParen,
        }))
    }

    fn pop_close_paren(&mut self) -> Option<Result<Token<'t>>> {
        let col = self.col;
        self.col += 1;
        let start_index = self.next;
        self.next += 1;

        Some(Ok(Token {
            text: &self.text[start_index..start_index + 1],
            line: self.line,
            col,
            token_type: TokenType::CloseParen,
        }))
    }

    fn pop_identifier(&mut self) -> Option<Result<Token<'t>>> {
        let end_offset = self.text[self.next..]
            .char_indices()
            .map_while(|(index, char)| {
                if !('A'..='Z').contains(&char)
                    && !('a'..='z').contains(&char)
                    && !('0'..='9').contains(&char)
                    && char != '+'
                    && char != '-'
                    && char != '*'
                    && char != '/'
                {
                    None
                } else {
                    Some(index)
                }
            })
            .last()
            .unwrap_or(0)
            + 1;

        let start_index = self.next;
        self.next += end_offset;
        let col = self.col;
        self.col += end_offset as u32;

        Some(Ok(Token {
            text: &self.text[start_index..start_index + end_offset],
            line: self.line,
            col,
            token_type: TokenType::Identifier,
        }))
    }

    fn pop_numeric_literal(&mut self) -> Option<Result<Token<'t>>> {
        let end_offset = self.text[self.next..]
            .char_indices()
            .map_while(|(index, char)| {
                if ('0'..='9').contains(&char) {
                    Some(index)
                } else {
                    None
                }
            })
            .last()
            .unwrap_or(0)
            + 1;

        let start_index = self.next;
        self.next += end_offset;
        let col = self.col;
        self.col += end_offset as u32;

        Some(Ok(Token {
            text: &self.text[start_index..start_index + end_offset],
            line: self.line,
            col,
            token_type: TokenType::NumericLiteral,
        }))
    }

    fn pop_string_literal(&mut self) -> Option<Result<Token<'t>>> {
        let col = self.col;
        let line = self.line;
        let start_index = self.next + 1;
        let end_offset = self.text[start_index..]
            .char_indices()
            .map_while(|(index, char)| {
                if char != '"' {
                    self.col += 1;
                    if char == '\n' {
                        self.line += 1;
                        self.col = 0;
                    }
                    Some(index)
                } else {
                    None
                }
            })
            .last()
            .unwrap_or(0)
            + 1;

        if !self
            .text
            .get(self.next + end_offset + 1..)
            .expect("")
            .starts_with("\"")
        {
            return Some(Err(TokenizerError {
                msg: "String literal not closed before EOF".to_owned(),
                line,
                col,
            }));
        }

        // Start and close quotes were not counted previously
        self.next += end_offset + 2;
        self.col += 2;

        return Some(Ok(Token {
            text: &self.text[start_index..start_index + end_offset],
            line,
            col,
            token_type: TokenType::StringLiteral,
        }));
    }
}

impl<'t> Iterator for TokenStream<'t> {
    type Item = Result<Token<'t>>;

    fn next(&mut self) -> Option<Self::Item> {
        // skip whitespace
        self.skip_whitespace()?;

        match self.peek()? {
            // Parens
            '(' => self.pop_open_paren(),
            ')' => self.pop_close_paren(),

            'A'..='Z' | 'a'..='z' | '+' | '-' | '*' | '/' => {
                let mut ident = self.pop_identifier();

                // Special case for boolean literals
                if let Some(Ok(tok)) = &mut ident {
                    if tok.text == "true" || tok.text == "false" {
                        tok.token_type = TokenType::BooleanLiteral;
                    }
                }

                ident
            }

            // Literals
            '0'..'9' => self.pop_numeric_literal(),

            '"' => self.pop_string_literal(),

            _ => Some(Err(TokenizerError {
                msg: format!("Unexpected character '{}'", self.peek()?),
                line: self.line,
                col: self.col,
            })),
        }
    }
}
