use std::iter::Peekable;
use std::str::CharIndices;

use crate::syntax_error::SyntaxError;
use crate::syntax_kind::Span;
use crate::syntax_kind::SyntaxKind;
use crate::syntax_kind::Token;

pub fn tokenize(pattern: &str) -> Result<Vec<Token<'_>>, SyntaxError> {
    Lexer::new(pattern).tokenize()
}

struct Lexer<'a> {
    pattern: &'a str,
    chars: Peekable<CharIndices<'a>>,
}

impl<'a> Lexer<'a> {
    fn new(pattern: &'a str) -> Lexer<'a> {
        Lexer {
            pattern,
            chars: pattern.char_indices().peekable(),
        }
    }

    fn tokenize(&mut self) -> Result<Vec<Token<'a>>, SyntaxError> {
        let mut tokens: Vec<Token> = vec![];
        while let Some(&(position, c)) = self.chars.peek() {
            match c {
                '\n' | ' ' => {
                    self.chars.next();
                }
                '[' => {
                    self.chars.next();
                    let is_double_open_bracket = self
                        .chars
                        .next_if(|(_, next_char)| '['.eq(next_char))
                        .is_some();

                    let (kind, span) = if is_double_open_bracket {
                        (
                            SyntaxKind::DoubleOpenBracket,
                            Span::new(position, position + 1),
                        )
                    } else {
                        (SyntaxKind::OpenBracket, Span::point(position))
                    };

                    tokens.push(Token::new(kind, span))
                }

                ']' => {
                    self.chars.next();
                    let is_double_close_bracket = self
                        .chars
                        .next_if(|(_, next_char)| ']'.eq(next_char))
                        .is_some();

                    let (kind, span) = if is_double_close_bracket {
                        (
                            SyntaxKind::DoubleCloseBracket,
                            Span::new(position, position + 1),
                        )
                    } else {
                        (SyntaxKind::CloseBracket, Span::point(position))
                    };

                    tokens.push(Token::new(kind, span))
                }

                '(' => {
                    self.chars.next();
                    tokens.push(Token::new(SyntaxKind::OpenParen, Span::point(position)))
                }

                ')' => {
                    self.chars.next();
                    tokens.push(Token::new(SyntaxKind::CloseParen, Span::point(position)))
                }

                '"' => {
                    tokens.push(self.consume_quoted_argument()?);
                }

                c if self.is_identifier_char(c) || self.is_unqouted_char(c) => {
                    tokens.push(self.consume_identifier_or_unquoted_argument()?);
                }

                _ => {
                    let err = SyntaxError::UnexpectedCharacter(c, Span::point(position));
                    return Err(err);
                }
            }
        }
        Ok(tokens)
    }

    fn consume_quoted_argument(&mut self) -> Result<Token<'a>, SyntaxError> {
        let start_pos = self.chars.peek().unwrap().0;
        let mut end_pos = start_pos;

        // Consume "
        self.chars.next();

        let mut terminated = false;
        while let Some(&(position, ch)) = self.chars.peek() {
            end_pos = position;

            if ch == '"' {
                self.chars.next();
                terminated = true;
                break;
            }

            if ch == '\\' {
                self.chars.next();
                if self.chars.peek().is_some() {
                    self.chars.next();
                }
                continue;
            }

            self.chars.next();
        }

        if !terminated {
            let pos = Span::new(start_pos, end_pos);
            return Err(SyntaxError::UnterminatedQuotedArgument(pos));
        }

        let span = Span::new(start_pos, end_pos);
        let text = &self.pattern[start_pos + 1..end_pos];
        Ok(Token::new_with_text(SyntaxKind::QuotedArgument, text, span))
    }

    /// Consume identifier or unquoted argument
    ///
    /// identifier        ::= <match '[A-Za-z_][A-Za-z0-9_]*'>
    ///
    /// unquoted_argument ::= unquoted_element+ | unquoted_legacy
    /// unquoted_element  ::= <any character except whitespace or one of '()#"\'> |
    ///                       escape_sequence
    /// unquoted_legacy   ::= <see note in text>
    fn consume_identifier_or_unquoted_argument(&mut self) -> Result<Token<'a>, SyntaxError> {
        let &(start_pos, ch) = self.chars.peek().unwrap();
        let mut end_pos = start_pos;
        let mut is_pure_identifier = self.is_identifier_char(ch);

        while let Some(&(position, ch)) = self.chars.peek() {
            end_pos = position;

            if self.is_identifier_char(ch) {
                is_pure_identifier |= true;
                self.chars.next();
                continue;
            }

            if self.is_unqouted_char(ch) {
                is_pure_identifier = false;
                self.chars.next();
                continue;
            }

            break;
        }

        let span = Span::new(start_pos, end_pos);
        let text = &self.pattern[start_pos..end_pos];
        let kind = if is_pure_identifier {
            SyntaxKind::Identifier
        } else {
            SyntaxKind::UnqoutedArgument
        };
        Ok(Token::new_with_text(kind, text, span))
    }

    fn is_identifier_char(&self, c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }

    fn is_unqouted_char(&self, c: char) -> bool {
        !matches!(c, ' ' | '(' | ')' | '#' | '\\')
    }
}
