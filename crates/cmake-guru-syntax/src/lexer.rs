use crate::cursor::Cursor;
use crate::diagnostic::Diagnostic;
use crate::syntax_kind::SyntaxKind;
use crate::syntax_kind::Token;

pub fn tokenize(input: &str) -> Result<Vec<Token>, Diagnostic> {
    Lexer::new(input).tokenize()
}

struct Lexer<'a> {
    cursor: Cursor<'a>,
}

impl<'a> Lexer<'a> {
    fn new(input: &'a str) -> Lexer<'a> {
        Lexer { cursor: Cursor::new(input) }
    }

    fn tokenize(&mut self) -> Result<Vec<Token>, Diagnostic> {
        let mut tokens: Vec<Token> = vec![];
        while let Some(c) = self.cursor.peek() {
            match c {
                '\n' | '\t' | '\r' | ' ' => {
                    self.cursor.next();
                }

                '[' => {
                    tokens.push(self.consume_bracket_or_unquoted_argument()?);
                }

                '(' => {
                    tokens.push(Token::new(SyntaxKind::OpenParen, "(", self.cursor.text_size()));
                    self.cursor.next();
                }

                ')' => {
                    tokens.push(Token::new(SyntaxKind::CloseParen, ")", self.cursor.text_size()));
                    self.cursor.next();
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
                    let loc = self.cursor.text_range();
                    return Err(Diagnostic::new(message, loc));
                }
            }
        }
        Ok(tokens)
    }

    fn consume_quoted_argument(&mut self) -> Result<Token, Diagnostic> {
        let start_offset = self.cursor.pos();

        // Consume "
        self.cursor.next();

        let mut terminated = false;
        while let Some(ch) = self.cursor.peek() {
            if ch == '"' {
                self.cursor.next();
                terminated = true;
                break;
            }

            if ch == '\\' {
                self.cursor.next();
                self.cursor.next();
                continue;
            }

            self.cursor.next();
        }

        if !terminated {
            return Err(Diagnostic::new("unterminated quoted argument", self.cursor.text_range()));
        }

        let end_offset = self.cursor.pos();
        let text = self.cursor.slice(start_offset, end_offset);
        Ok(Token::new(SyntaxKind::QuotedArgument, text, self.cursor.text_size()))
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
        start_offset: usize,
        equsls_count: usize,
    ) -> Result<Token, Diagnostic> {
        let mut terminated = false;
        while self.cursor.next().is_some() {
            if self.is_corresponding_bracket_close(equsls_count) {
                terminated = true;
                break;
            }
        }

        if !terminated {
            return Err(Diagnostic::new("unterminated bracket argument", self.cursor.text_range()));
        }

        let end_offset = self.cursor.pos();
        let text = self.cursor.slice(start_offset, end_offset);
        Ok(Token::new(SyntaxKind::BracketArgument, text, self.cursor.text_size()))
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
        let start_offset = self.cursor.pos();
        let ch = self.cursor.peek().unwrap();
        let mut is_identifier = self.is_identifier_char(ch);
        while self.cursor.peek().is_some() {
            if self.consume_identifier_element() {
                is_identifier &= true;
                continue;
            }

            let is_unquoted_element = self.consume_unquoted_argument_element();
            if is_unquoted_element {
                is_identifier = false;
                continue;
            }

            break;
        }

        let end_offset = self.cursor.pos();
        let text = self.cursor.slice(start_offset, end_offset);
        let kind =
            if is_identifier { SyntaxKind::Identifier } else { SyntaxKind::UnqoutedArgument };
        Ok(Token::new(kind, text, start_offset.into()))
    }

    fn consume_bracket_or_unquoted_argument(&mut self) -> Result<Token, Diagnostic> {
        let start_pos = self.cursor.pos();
        if let Some(count) = self.is_bracket_open() {
            return self.consume_bracket_argument(start_pos, count);
        }
        self.consume_identifier_or_unquoted_argument()
    }

    fn consume_line_or_bracket_comment(&mut self) -> Result<Token, Diagnostic> {
        // Consume `#`
        let start_offset = self.cursor.pos();
        self.cursor.next();
        if let Some(count) = self.is_bracket_open() {
            return self.consume_bracket_comment(start_offset, count);
        }
        self.consume_line_comment(start_offset)
    }

    /// Line comment:
    ///   A `#` not immediately followed by a bracket_open forms a line comment that runs until the end of the line
    fn consume_line_comment(&mut self, start_offset: usize) -> Result<Token, Diagnostic> {
        while let Some(ch) = self.cursor.peek() {
            if ch == '\n' {
                break;
            }
            self.cursor.next();
        }
        let end_offset = self.cursor.pos();
        let text = self.cursor.slice(start_offset, end_offset);
        Ok(Token::new(SyntaxKind::LineComment, text, self.cursor.text_size()))
    }

    /// Bracket Comment:
    ///   A `#` immediately followed by a bracket_open forms a bracket comment consisting of the entire bracket enclosure
    fn consume_bracket_comment(
        &mut self,
        start_offset: usize,
        equsls_count: usize,
    ) -> Result<Token, Diagnostic> {
        let mut terminated = false;
        while self.cursor.next().is_some() {
            if self.is_corresponding_bracket_close(equsls_count) {
                terminated = true;
                break;
            }
        }

        if !terminated {
            return Err(Diagnostic::new("unterminated bracket comment", self.cursor.text_range()));
        }

        let end_offset = self.cursor.pos();
        let text = self.cursor.slice(start_offset, end_offset);
        Ok(Token::new(SyntaxKind::BracketComment, text, start_offset.into()))
    }

    /// bracket_open  ::= '[' '='* '['
    fn is_bracket_open(&mut self) -> Option<usize> {
        let mut lookahead_count = 0;
        if let Some(ch) = self.cursor.peek()
            && ch == '['
        {
            lookahead_count += 1;
            let mut actual_equales_count = 0;
            while let Some(next) = self.cursor.peek_nth(lookahead_count)
                && next == '='
            {
                lookahead_count += 1;
                actual_equales_count += 1;
            }

            if let Some(ch) = self.cursor.peek_nth(lookahead_count)
                && ch != '['
            {
                return None;
            }

            return Some(actual_equales_count);
        }
        None
    }

    /// bracket_close ::= ']' '='* ']'
    fn is_corresponding_bracket_close(&mut self, equsls_count: usize) -> bool {
        let mut lookahead_count = 0;
        if let Some(ch) = self.cursor.peek()
            && ch == ']'
        {
            lookahead_count += 1;
            let mut actual_equales_count = 0;
            while let Some(next) = self.cursor.peek_nth(lookahead_count)
                && next == '='
            {
                lookahead_count += 1;
                actual_equales_count += 1;
            }

            if actual_equales_count != equsls_count {
                return false;
            }

            if let Some(ch) = self.cursor.peek_nth(lookahead_count)
                && ch != ']'
            {
                return false;
            }

            lookahead_count += 1;
            self.cursor.advance_by(lookahead_count);
            return true;
        }
        false
    }

    fn consume_identifier_element(&mut self) -> bool {
        if let Some(ch) = self.cursor.peek()
            && self.is_identifier_char(ch)
        {
            self.cursor.next();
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
    fn consume_unquoted_argument_element(&mut self) -> bool {
        if let Some(ch) = self.cursor.peek() {
            if ch == '\\' {
                self.cursor.next();
                if let Some(next) = self.cursor.peek() {
                    // escape_identity  ::= '\' <match '[^A-Za-z0-9;]'>
                    // escape_encoded   ::= '\t' | '\r' | '\n'
                    // escape_semicolon ::= '\;
                    if !next.is_alphanumeric() || matches!(next, 't' | 'c' | 'n' | ';') {
                        self.cursor.next();
                        return true;
                    }
                }
                // escape_identity  ::= '\' <match '[^A-Za-z0-9;]'>
                return true;
            }

            if self.is_unqouted_char(ch) {
                self.cursor.next();
                return true;
            }
        }

        false
    }

    fn is_identifier_char(&self, c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }

    fn is_unqouted_char(&self, c: char) -> bool {
        !matches!(c, ' ' | '(' | ')' | '#' | '"' | '\t' | '\r' | '\n')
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
            "#",
            "# ",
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
}
