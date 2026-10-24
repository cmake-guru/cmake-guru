use std::iter::Peekable;
use std::str::CharIndices;

use crate::syntax_error::SyntaxError;
use crate::syntax_kind::Span;
use crate::syntax_kind::SyntaxKind;
use crate::syntax_kind::Token;

pub fn tokenize<'a>(pattern: &'a str) -> Result<Vec<Token<'a>>, SyntaxError> {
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
                    tokens.push(self.consume_bracket_or_unquoted_argument()?);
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

                '#' => {
                    tokens.push(self.consume_line_or_bracket_comment()?);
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

    /// A bracket argument, inspired by Lua long bracket syntax,
    /// encloses content between opening and closing "brackets"
    /// of the same length:
    ///
    /// bracket_argument ::= bracket_open bracket_content bracket_close
    /// bracket_open     ::= '[' '='* '['
    /// bracket_content  ::= <any text not containing a bracket_close with
    ///                      the same number of '=' as the bracket_open>
    /// bracket_close    ::= ']' '='* ']'
    fn consume_bracket_argument(
        &mut self,
        start_pos: usize,
        equsls_count: usize,
    ) -> Result<Token<'a>, SyntaxError> {
        let mut end_pos = start_pos;
        let mut terminated = false;
        while let Some((position, _)) = self.chars.next() {
            end_pos = position;
            if self.is_corresponding_bracket_close(equsls_count) {
                end_pos += 3 + equsls_count;
                terminated = true;
                break;
            }
        }

        if !terminated {
            let span = Span::new(start_pos, end_pos);
            return Err(SyntaxError::UnexpectedBracketArgument(span));
        }

        let span = Span::new(start_pos, end_pos);
        let text = &self.pattern[start_pos..end_pos];
        let kind = SyntaxKind::BracketArgument;
        Ok(Token::new_with_text(kind, text, span))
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
        let mut is_identifier = self.is_identifier_char(ch);

        while let Some(&(_, ch)) = self.chars.peek() {
            if self.is_identifier_char(ch) {
                is_identifier &= true;
                self.chars.next();
                end_pos += 1;
                continue;
            }

            if self.is_unqouted_char(ch) {
                is_identifier = false;
                self.chars.next();
                end_pos += 1;
                continue;
            }

            break;
        }

        let span = Span::new(start_pos, end_pos);
        let text = &self.pattern[start_pos..end_pos];
        let kind = if is_identifier {
            SyntaxKind::Identifier
        } else {
            SyntaxKind::UnqoutedArgument
        };
        Ok(Token::new_with_text(kind, text, span))
    }

    fn consume_bracket_or_unquoted_argument(&mut self) -> Result<Token<'a>, SyntaxError> {
        let start_pos = self.chars.peek().unwrap().0;
        if let Some(count) = self.is_bracket_open() {
            return self.consume_bracket_argument(start_pos, count);
        }
        self.consume_identifier_or_unquoted_argument()
    }

    fn consume_line_or_bracket_comment(&mut self) -> Result<Token<'a>, SyntaxError> {
        // Consume `#`
        let start_pos = self.chars.peek().unwrap().0;
        self.chars.next();
        if let Some(count) = self.is_bracket_open() {
            return self.consume_bracket_comment(start_pos, count);
        }
        self.consume_line_comment(start_pos)
    }

    /// Line comment:
    ///   A `#` not immediately followed by a bracket_open forms a line comment that runs until the end of the line
    fn consume_line_comment(&mut self, start_pos: usize) -> Result<Token<'a>, SyntaxError> {
        let mut end_pos = start_pos;
        for (position, ch) in self.chars.by_ref() {
            end_pos = position;
            if ch == '\n' {
                break;
            }
        }
        let span = Span::new(start_pos, end_pos);
        let text = &self.pattern[start_pos..end_pos];
        Ok(Token::new_with_text(SyntaxKind::LineComment, text, span))
    }

    /// Bracket Comment:
    ///   A `#` immediately followed by a bracket_open forms a bracket comment consisting of the entire bracket enclosure
    fn consume_bracket_comment(
        &mut self,
        start_pos: usize,
        equsls_count: usize,
    ) -> Result<Token<'a>, SyntaxError> {
        let mut end_pos = start_pos;
        let mut terminated = false;
        while let Some((position, _)) = self.chars.next() {
            end_pos = position;
            if self.is_corresponding_bracket_close(equsls_count) {
                end_pos += 3 + equsls_count;
                terminated = true;
                break;
            }
        }

        if !terminated {
            let span = Span::new(start_pos, end_pos);
            return Err(SyntaxError::UnexpectedBracketComment(span));
        }

        let span = Span::new(start_pos, end_pos);
        let text = &self.pattern[start_pos..end_pos];
        Ok(Token::new_with_text(SyntaxKind::BracketComment, text, span))
    }

    /// bracket_open  ::= '[' '='* '['
    fn is_bracket_open(&mut self) -> Option<usize> {
        let mut count = 0;
        let save_point = self.chars.clone();
        if self.chars.next_if(|&(_, ch)| ch == '[').is_some() {
            // Iterate over 0 or more `=`
            while self.chars.next_if(|(_, c)| '='.eq(c)).is_some() {
                count += 1;
            }

            // If there is no `[` after the zero or more equals, it's not bracket comment
            if let Some(&(_, ch)) = self.chars.peek()
                && ch != '['
            {
                self.chars = save_point;
                return None;
            }

            self.chars = save_point;
            return Some(count);
        }

        None
    }

    /// bracket_close ::= ']' '='* ']'
    fn is_corresponding_bracket_close(&mut self, equsls_count: usize) -> bool {
        let save_point = self.chars.clone();
        if self.chars.next_if(|&(_, ch)| ch == ']').is_some() {
            let mut actual_zeros_count = 0;
            while self.chars.next_if(|(_, c)| '='.eq(c)).is_some() {
                actual_zeros_count += 1;
            }

            if actual_zeros_count != equsls_count {
                self.chars = save_point;
                return false;
            }

            if self.chars.next_if(|&(_, ch)| ch == ']').is_none() {
                self.chars = save_point;
                return false;
            }

            return true;
        }
        false
    }

    fn is_identifier_char(&self, c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }

    fn is_unqouted_char(&self, c: char) -> bool {
        !matches!(c, ' ' | '(' | ')' | '#' | '\\')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_identifiers() {
        let inputs = vec![
            "include",
            "add_custom_target",
            "DEFINED",
            "COMMAND",
            "add_dependencies",
        ];
        for input in inputs {
            let lexer_result = tokenize(input);
            assert!(lexer_result.is_ok());
            let tokens = lexer_result.unwrap();
            assert_eq!(tokens.len(), 1);
            assert_eq!(tokens[0].kind, SyntaxKind::Identifier);
            assert_eq!(tokens[0].text, input);
        }
    }

    #[test]
    fn test_valid_quoted_argument() {
        let inputs = vec!["\"${options}\"", "\"ld.lld\"", "\"clang\""];
        for input in inputs {
            let lexer_result = tokenize(input);
            assert!(lexer_result.is_ok());
            let tokens = lexer_result.unwrap();
            assert_eq!(tokens.len(), 1);
            assert_eq!(tokens[0].kind, SyntaxKind::QuotedArgument);
        }
    }

    #[test]
    fn test_valid_unquoted_argument() {
        let inputs = vec!["${options}", "github/cmake-guru", "[abc", "[abc]"];
        for input in inputs {
            let lexer_result = tokenize(input);
            assert!(lexer_result.is_ok());
            let tokens = lexer_result.unwrap();
            assert_eq!(tokens.len(), 1);
            assert_eq!(tokens[0].kind, SyntaxKind::UnqoutedArgument);
            assert_eq!(tokens[0].text, input);
        }
    }

    #[test]
    fn test_valid_bracket_argument() {
        let inputs = vec![
            "[[Cmake guru]]",
            "[=[Cmake guru]=]",
            "[==[Cmake guru]==]",
            "[===[Cmake guru]===]",
            "[===[Cmake \n guru]===]",
            "[===[Cmake \n\n\n guru]===]",
            "[===[Cmake \n\n\n guru ]==] ]===]",
        ];
        for input in inputs {
            let lexer_result = tokenize(input);
            assert!(lexer_result.is_ok());
            let tokens = lexer_result.unwrap();
            assert_eq!(tokens.len(), 1);
            assert_eq!(tokens[0].kind, SyntaxKind::BracketArgument);
        }
    }

    #[test]
    fn test_valid_line_comment() {
        let inputs = vec![
            "# Cmake guru",
            "# [[ Line Comment",
            "# [=[ Line Comment",
            "# ${variables_in_line_comment}",
        ];
        for input in inputs {
            let lexer_result = tokenize(input);
            assert!(lexer_result.is_ok());
            let tokens = lexer_result.unwrap();
            assert_eq!(tokens.len(), 1);
            assert_eq!(tokens[0].kind, SyntaxKind::LineComment);
        }
    }

    #[test]
    fn test_valid_bracket_comment() {
        let inputs = vec![
            "#[[Cmake guru]]",
            "#[=[Cmake guru]=]",
            "#[==[Cmake guru]==]",
            "#[===[Cmake guru]===]",
            "#[===[Cmake \n guru]===]",
            "#[===[Cmake \n\n\n guru]===]",
            "#[===[Cmake \n\n\n guru ]==] ]===]",
        ];
        for input in inputs {
            let lexer_result = tokenize(input);
            assert!(lexer_result.is_ok());
            let tokens = lexer_result.unwrap();
            assert_eq!(tokens.len(), 1);
            assert_eq!(tokens[0].kind, SyntaxKind::BracketComment);
        }
    }
}
