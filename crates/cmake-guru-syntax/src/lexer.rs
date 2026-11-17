use std::iter::Peekable;
use std::str::CharIndices;

use crate::diagnostic::Diagnostic;
use crate::syntax_kind::Position;
use crate::syntax_kind::SourceLoc;
use crate::syntax_kind::SyntaxKind;
use crate::syntax_kind::Token;

pub fn tokenize(pattern: &str) -> Result<Vec<Token>, Diagnostic> {
    Lexer::new(pattern).tokenize()
}

struct Lexer<'a> {
    pattern: &'a str,
    chars: Peekable<CharIndices<'a>>,
    line: u32,
    column: u32,
}

impl<'a> Lexer<'a> {
    fn new(pattern: &'a str) -> Lexer<'a> {
        Lexer { pattern, chars: pattern.char_indices().peekable(), line: 0, column: 0 }
    }

    fn tokenize(&mut self) -> Result<Vec<Token>, Diagnostic> {
        let mut tokens: Vec<Token> = vec![];
        while let Some(&(_, c)) = self.chars.peek() {
            match c {
                '\n' | '\t' | '\r' | ' ' => {
                    self.next_char();
                }

                '[' => {
                    tokens.push(self.consume_bracket_or_unquoted_argument()?);
                }

                '(' => {
                    let token =
                        Token::new(SyntaxKind::OpenParen, "(".to_string(), self.current_loc());
                    tokens.push(token);
                    self.next_char();
                }

                ')' => {
                    let token =
                        Token::new(SyntaxKind::CloseParen, ")".to_string(), self.current_loc());
                    tokens.push(token);
                    self.next_char();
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
                    let message = &format!("unexpected character `{}`", c);
                    return Err(Diagnostic::new(message, self.current_loc()));
                }
            }
        }
        Ok(tokens)
    }

    fn next_char(&mut self) -> Option<(usize, char)> {
        let next = self.chars.next();
        if let Some((_, ch)) = next {
            if ch == '\n' {
                self.line += 1;
                self.column = 0;
            } else {
                self.column += ch.len_utf8() as u32;
            }
        }
        next
    }

    fn consume_quoted_argument(&mut self) -> Result<Token, Diagnostic> {
        let offset_start = self.chars.peek().unwrap().0;
        let start_pos = self.current_position();
        let mut offset_end = offset_start;

        // Consume "
        self.chars.next();

        let mut terminated = false;
        while let Some(&(position, ch)) = self.chars.peek() {
            offset_end = position;

            if ch == '"' {
                self.next_char();
                terminated = true;
                break;
            }

            if ch == '\\' {
                self.next_char();
                self.next_char();
                continue;
            }

            self.next_char();
        }

        if !terminated {
            let end_pos = self.current_position();
            let loc = SourceLoc::new(start_pos, end_pos);
            return Err(Diagnostic::new("unterminated quoted argument", loc));
        }

        let end_pos = self.current_position();
        let loc = SourceLoc::new(start_pos, end_pos);
        let text = self.pattern[offset_start + 1..offset_end].to_string();
        Ok(Token::new(SyntaxKind::QuotedArgument, text, loc))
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
        offset_start: usize,
        equsls_count: usize,
    ) -> Result<Token, Diagnostic> {
        let start_loc = self.current_position();
        let mut offset_end = offset_start;
        let mut terminated = false;
        while let Some((position, _)) = self.next_char() {
            offset_end = position;
            if self.is_corresponding_bracket_close(equsls_count) {
                offset_end += 3 + equsls_count;
                self.column += 2 + equsls_count as u32;
                terminated = true;
                break;
            }
        }

        if !terminated {
            let loc = SourceLoc::from(start_loc);
            return Err(Diagnostic::new("unterminated bracket argument", loc));
        }

        let end_loc = self.current_position();
        let loc = SourceLoc::new(start_loc, end_loc);
        let text = self.pattern[offset_start..offset_end].to_string();
        let kind = SyntaxKind::BracketArgument;
        Ok(Token::new(kind, text, loc))
    }

    /// Consume identifier or unquoted argument
    ///
    /// identifier        ::= <match '[A-Za-z_][A-Za-z0-9_]*'>
    ///
    /// unquoted_argument ::= unquoted_element+ | unquoted_legacy
    /// unquoted_element  ::= <any character except whitespace or one of '()#"\'> |
    ///                       escape_sequence
    /// unquoted_legacy   ::= <see note in text>
    fn consume_identifier_or_unquoted_argument(&mut self) -> Result<Token, Diagnostic> {
        let start_loc = self.current_position();
        let &(start_offset, ch) = self.chars.peek().unwrap();
        let mut end_offset = start_offset;
        let mut is_identifier = self.is_identifier_char(ch);

        while self.chars.peek().is_some() {
            if self.consume_identifier_element() {
                is_identifier &= true;
                end_offset += 1;
                continue;
            }

            let (is_unquoted_element, len) = self.consume_unquoted_argument_element();
            if is_unquoted_element {
                is_identifier = false;
                end_offset += len;
                continue;
            }

            break;
        }

        let text = self.pattern[start_offset..end_offset].to_string();
        let kind =
            if is_identifier { SyntaxKind::Identifier } else { SyntaxKind::UnqoutedArgument };
        let end_loc = self.current_position();
        let loc = SourceLoc::new(start_loc, end_loc);
        Ok(Token::new(kind, text, loc))
    }

    fn consume_bracket_or_unquoted_argument(&mut self) -> Result<Token, Diagnostic> {
        let start_pos = self.chars.peek().unwrap().0;
        if let Some(count) = self.is_bracket_open() {
            return self.consume_bracket_argument(start_pos, count);
        }
        self.consume_identifier_or_unquoted_argument()
    }

    fn consume_line_or_bracket_comment(&mut self) -> Result<Token, Diagnostic> {
        // Consume `#`
        let start_loc = self.current_position();
        let start_offset = self.chars.peek().unwrap().0;
        self.next_char();
        if let Some(count) = self.is_bracket_open() {
            return self.consume_bracket_comment(start_loc, start_offset, count);
        }
        self.consume_line_comment(start_loc, start_offset)
    }

    /// Line comment:
    ///   A `#` not immediately followed by a bracket_open forms a line comment that runs until the end of the line
    fn consume_line_comment(
        &mut self,
        start_loc: Position,
        start_offset: usize,
    ) -> Result<Token, Diagnostic> {
        let mut end_offset = start_offset;
        while let Some((position, ch)) = self.next_char() {
            end_offset = position;
            if ch == '\n' {
                break;
            }
        }
        let end_loc = self.current_position();
        let loc = SourceLoc::new(start_loc, end_loc);
        let text = self.pattern[start_offset..end_offset].to_string();
        Ok(Token::new(SyntaxKind::LineComment, text, loc))
    }

    /// Bracket Comment:
    ///   A `#` immediately followed by a bracket_open forms a bracket comment consisting of the entire bracket enclosure
    fn consume_bracket_comment(
        &mut self,
        start_loc: Position,
        start_offset: usize,
        equsls_count: usize,
    ) -> Result<Token, Diagnostic> {
        let mut end_offset = start_offset;
        let mut terminated = false;
        while let Some((position, _)) = self.next_char() {
            end_offset = position;
            if self.is_corresponding_bracket_close(equsls_count) {
                end_offset += 3 + equsls_count;
                self.column += 2 + equsls_count as u32;
                terminated = true;
                break;
            }
        }

        if !terminated {
            let loc = SourceLoc::from(start_loc);
            return Err(Diagnostic::new("unterminated bracket comment", loc));
        }

        let end_loc = self.current_position();
        let loc = SourceLoc::new(start_loc, end_loc);
        let text = self.pattern[start_offset..end_offset].to_string();
        Ok(Token::new(SyntaxKind::BracketComment, text, loc))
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
            let mut actual_equalss_count = 0;
            while self.chars.next_if(|(_, c)| '='.eq(c)).is_some() {
                actual_equalss_count += 1;
            }

            if actual_equalss_count != equsls_count {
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

    fn consume_identifier_element(&mut self) -> bool {
        if let Some(&(_, ch)) = self.chars.peek()
            && self.is_identifier_char(ch)
        {
            self.next_char();
            return true;
        }
        false
    }

    /// unquoted_element:
    ///     <any character except whitespace or one of '()#"\'> | escape_sequence
    ///
    /// escape_sequence:
    ///     escape_identity  ::= '\' <match '[^A-Za-z0-9;]'>
    ///     escape_encoded   ::= '\t' | '\r' | '\n'
    ///     escape_semicolon ::= '\;
    fn consume_unquoted_argument_element(&mut self) -> (bool, usize) {
        if let Some(&(_, ch)) = self.chars.peek() {
            if ch == '\\' {
                self.next_char();

                if let Some(&(_, next)) = self.chars.peek() {
                    // escape_identity  ::= '\' <match '[^A-Za-z0-9;]'>
                    // escape_encoded   ::= '\t' | '\r' | '\n'
                    // escape_semicolon ::= '\;
                    if !next.is_alphanumeric() || matches!(next, 't' | 'c' | 'n' | ';') {
                        self.next_char();
                        return (true, ch.len_utf8() + next.len_utf8());
                    }
                }

                // escape_identity  ::= '\' <match '[^A-Za-z0-9;]'>
                return (true, ch.len_utf8());
            }

            if self.is_unqouted_char(ch) {
                self.next_char();
                return (true, ch.len_utf8());
            }
        }

        (false, 0)
    }

    fn is_identifier_char(&self, c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }

    fn is_unqouted_char(&self, c: char) -> bool {
        !matches!(c, ' ' | '(' | ')' | '#' | '"' | '\t' | '\r' | '\n')
    }

    fn current_position(&self) -> Position {
        Position::new(self.line, self.column)
    }

    fn current_loc(&self) -> SourceLoc {
        SourceLoc::new(self.current_position(), self.current_position())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_identifiers() {
        let inputs = vec!["include", "add_custom_target", "DEFINED", "COMMAND", "add_dependencies"];
        for input in inputs {
            let lexer_result = tokenize(input);
            assert!(lexer_result.is_ok());
            let tokens = lexer_result.unwrap();
            assert_eq!(tokens.len(), 1);
            assert_eq!(tokens[0].kind(), SyntaxKind::Identifier);
            assert_eq!(tokens[0].text(), input);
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
            assert_eq!(tokens[0].kind(), SyntaxKind::QuotedArgument);
        }
    }

    #[test]
    fn test_valid_unquoted_argument() {
        let inputs = vec![
            "${options}",
            "github/cmake-guru",
            "[abc",
            "[abc]",
            "Escaped\\ Space",
            "This;Divides;Into;Five;Arguments",
            "Escaped\\;Semicolon",
            "simple-name",
            "main.cpp",
            "/usr/local/bin",
            "../relative/path",
            "C:\\Program\\Files",
            "${CMAKE_SOURCE_DIR}",
            "${options}",
            "$ENV{HOME}",
            "$<TARGET_FILE:my_target>",
            "Escaped\\;Semicolon",
            "Escaped\\#Hash",
            "Escaped\\(Parenthesis",
            "Escaped\\)Parenthesis",
            "Escaped\\*Asterisk",
            "Escaped\\$Dollar",
            "Escaped\\[Bracket",
            "Escaped\\]Bracket",
            "Escaped\\=Equals",
            "Escaped\\,Comma",
            "Escaped\\:Colon",
            "Escaped\\'Quote",
            "Escaped\\`Backtick",
            "Escaped\\~Tilde",
            "Escaped\\!Exclamation",
            "Escaped\\?Question",
            "Escaped\\&Ampersand",
            "Escaped\\|Pipe",
            "Escaped\\{Brace",
            "Escaped\\}Brace",
            "Escaped\\%Percent",
            "Escaped\\^Caret",
            "Escaped\\+Plus",
            "Escaped\\-Minus",
            "Escaped\\.Dot",
            "Escaped\\/Slash",
            "Escaped\\\\Backslash",
            "This;Divides;Into;Multiple;Arguments",
            "Hello😅",
            "😅",
            "Start😅Then😅Then😅End",
            "\\😅",
        ];
        for input in inputs {
            let lexer_result = tokenize(input);
            assert!(lexer_result.is_ok());
            let tokens = lexer_result.unwrap();
            assert_eq!(tokens.len(), 1);
            assert_eq!(tokens[0].kind(), SyntaxKind::UnqoutedArgument);
            assert_eq!(tokens[0].text(), input);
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
            assert_eq!(tokens[0].kind(), SyntaxKind::BracketArgument);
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
            assert_eq!(tokens[0].kind(), SyntaxKind::LineComment);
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
            assert_eq!(tokens[0].kind(), SyntaxKind::BracketComment);
        }
    }

    #[test]
    fn test_valid_source_loc_range() {
        let inputs = vec!["include", "#[[Cmake guru]]", "[[Cmake guru]]", "${options}"];
        for input in inputs {
            let lexer_result = tokenize(input);
            assert!(lexer_result.is_ok());
            let tokens = lexer_result.unwrap();
            assert_eq!(tokens.len(), 1);
            assert_eq!(tokens[0].text(), input);

            let source_loc = tokens[0].loc();
            let input_len = input.len() as u32;
            let expected_loc = SourceLoc::new(Position::new(0, 0), Position::new(0, input_len));
            assert_eq!(source_loc, expected_loc)
        }
    }
}
