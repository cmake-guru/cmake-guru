use crate::cursor::Cursor;
use crate::diagnostic::Diagnostic;
use crate::syntax_kind::SyntaxKind;
use crate::syntax_kind::Token;

pub fn tokenize(input: &str) -> (Vec<Token>, Vec<Diagnostic>) {
    Lexer::new(input).tokenize()
}

struct Lexer<'a> {
    cursor: Cursor<'a>,
    diags: Vec<Diagnostic>,
}

impl<'a> Lexer<'a> {
    fn new(input: &'a str) -> Lexer<'a> {
        Lexer { cursor: Cursor::new(input), diags: Vec::default() }
    }

    fn tokenize(mut self) -> (Vec<Token>, Vec<Diagnostic>) {
        let mut tokens: Vec<Token> = vec![];
        while let Some(c) = self.cursor.peek() {
            match c {
                '[' => {
                    tokens.push(self.consume_bracket_or_unquoted_argument());
                }

                '(' => {
                    tokens.push(Token::new(SyntaxKind::L_PAREN, "(", self.cursor.text_size()));
                    self.cursor.next();
                }

                ')' => {
                    tokens.push(Token::new(SyntaxKind::R_PAREN, ")", self.cursor.text_size()));
                    self.cursor.next();
                }

                '"' => {
                    tokens.push(self.consume_quoted_argument());
                }

                '#' => {
                    tokens.push(self.consume_line_or_bracket_comment());
                }

                c if self.is_identifier_char(c) || self.is_unqouted_char(c) => {
                    tokens.push(self.consume_identifier_or_unquoted_argument());
                }

                ' ' | '\t' => {
                    let token =
                        Token::new(SyntaxKind::WHITESPACE, c.to_string(), self.cursor.text_size());
                    tokens.push(token);
                    self.cursor.next();
                }

                '\r' => {
                    self.cursor.next();
                    let text_size = self.cursor.text_size();
                    let (trivia_kind, text) = if self.cursor.is_peek('\n') {
                        self.cursor.next();
                        (SyntaxKind::NEW_LINE, "\r\n")
                    } else {
                        (SyntaxKind::WHITESPACE, "\r")
                    };
                    tokens.push(Token::new(trivia_kind, text, text_size));
                }

                '\n' => {
                    let token = Token::new(SyntaxKind::NEW_LINE, "\n", self.cursor.text_size());
                    tokens.push(token);
                    self.cursor.next();
                }

                _ => {
                    let message = &format!("unexpected character `{}`", c);
                    let loc = self.cursor.text_range();
                    self.diags.push(Diagnostic::simple(message, loc));
                    self.cursor.next();
                }
            }
        }

        (tokens, self.diags)
    }

    fn consume_quoted_argument(&mut self) -> Token {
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
            self.diags
                .push(Diagnostic::simple("unterminated quoted argument", self.cursor.text_range()));
        }

        let end_offset = self.cursor.pos();
        let text = self.cursor.slice(start_offset, end_offset);
        Token::new(SyntaxKind::QUOTED_ARGUMENT, text, start_offset)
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
    fn consume_bracket_argument(&mut self, start_offset: usize, equsls_count: usize) -> Token {
        let mut terminated = false;
        while self.cursor.next().is_some() {
            if self.is_corresponding_bracket_close(equsls_count) {
                terminated = true;
                break;
            }
        }

        if !terminated {
            self.diags.push(Diagnostic::simple(
                "unterminated bracket argument",
                self.cursor.text_range(),
            ));
        }

        let end_offset = self.cursor.pos();
        let text = self.cursor.slice(start_offset, end_offset);
        Token::new(SyntaxKind::BRACKET_ARGUMENT, text, start_offset)
    }

    /// Consume identifier or unquoted argument
    ///
    /// identifier        ::= <match '[A-Za-z_][A-Za-z0-9_]*'>
    ///
    /// unquoted_argument ::= unquoted_element+ | unquoted_legacy
    /// unquoted_element  ::= <any character except whitespace or one of '()#"\'> |
    ///                       escape_sequence
    /// unquoted_legacy   ::= <see note in text>
    fn consume_identifier_or_unquoted_argument(&mut self) -> Token {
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
        let kind = if is_identifier { SyntaxKind::IDENT } else { SyntaxKind::UNQUOTED_ARGUMENT };
        Token::new(kind, text, start_offset)
    }

    fn consume_bracket_or_unquoted_argument(&mut self) -> Token {
        let start_pos = self.cursor.pos();
        if let Some(count) = self.is_bracket_open() {
            return self.consume_bracket_argument(start_pos, count);
        }
        self.consume_identifier_or_unquoted_argument()
    }

    fn consume_line_or_bracket_comment(&mut self) -> Token {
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
    fn consume_line_comment(&mut self, start_offset: usize) -> Token {
        while let Some(ch) = self.cursor.peek() {
            if ch == '\n' {
                break;
            }
            self.cursor.next();
        }
        let end_offset = self.cursor.pos();
        let text = self.cursor.slice(start_offset, end_offset);
        Token::new(SyntaxKind::LINE_COMMENT, text, start_offset)
    }

    /// Bracket Comment:
    ///   A `#` immediately followed by a bracket_open forms a bracket comment consisting of the entire bracket enclosure
    fn consume_bracket_comment(&mut self, start_offset: usize, equsls_count: usize) -> Token {
        let mut terminated = false;
        while self.cursor.next().is_some() {
            if self.is_corresponding_bracket_close(equsls_count) {
                terminated = true;
                break;
            }
        }

        if !terminated {
            self.diags
                .push(Diagnostic::simple("unterminated bracket comment", self.cursor.text_range()));
        }

        let end_offset = self.cursor.pos();
        let text = self.cursor.slice(start_offset, end_offset);
        Token::new(SyntaxKind::BRACKET_COMMENT, text, start_offset)
    }

    /// bracket_open  ::= '[' '='* '['
    fn is_bracket_open(&mut self) -> Option<usize> {
        let mut lookahead_count = 0;
        if self.cursor.is_peek('[') {
            lookahead_count += 1;
            let mut actual_equales_count = 0;
            while self.cursor.is_peek_nth(lookahead_count, '=') {
                lookahead_count += 1;
                actual_equales_count += 1;
            }

            if self.cursor.is_peek_nth(lookahead_count, '[') {
                return Some(actual_equales_count);
            }
        }
        None
    }

    /// bracket_close ::= ']' '='* ']'
    fn is_corresponding_bracket_close(&mut self, equsls_count: usize) -> bool {
        let mut lookahead_count = 0;
        if self.cursor.is_peek(']') {
            lookahead_count += 1;
            let mut actual_equales_count = 0;
            while self.cursor.is_peek_nth(lookahead_count, '=') {
                lookahead_count += 1;
                actual_equales_count += 1;
            }

            if actual_equales_count != equsls_count {
                return false;
            }

            if self.cursor.is_peek_nth(lookahead_count, ']') {
                lookahead_count += 1;
                self.cursor.advance_by(lookahead_count);
                return true;
            }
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
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_empty_input() {
        let input = "";
        let (tokens, diags) = tokenize(input);
        assert_eq!(diags.len(), 0);
        assert_eq!(tokens.len(), 0);
    }

    #[test]
    fn test_valid_identifiers() {
        let inputs = vec!["include", "add_custom_target", "DEFINED", "COMMAND", "add_dependencies"];
        for input in inputs {
            let (tokens, diags) = tokenize(input);
            assert_eq!(diags.len(), 0);
            assert_eq!(tokens.len(), 1);
            assert_eq!(tokens[0].kind(), SyntaxKind::IDENT);
            assert_eq!(tokens[0].text(), input);
        }
    }

    #[test]
    fn test_valid_quoted_argument() {
        let inputs = vec!["\"${options}\"", "\"ld.lld\"", "\"clang\""];
        for input in inputs {
            let (tokens, diags) = tokenize(input);
            assert_eq!(diags.len(), 0);
            assert_eq!(tokens.len(), 1);
            assert_eq!(tokens[0].kind(), SyntaxKind::QUOTED_ARGUMENT);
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
            let (tokens, diags) = tokenize(input);
            assert_eq!(diags.len(), 0);
            assert_eq!(tokens.len(), 1);
            assert_eq!(tokens[0].kind(), SyntaxKind::UNQUOTED_ARGUMENT);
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
            let (tokens, diags) = tokenize(input);
            assert_eq!(diags.len(), 0);
            assert_eq!(tokens.len(), 1);
            assert_eq!(tokens[0].kind(), SyntaxKind::BRACKET_ARGUMENT);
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
            let (tokens, diags) = tokenize(input);
            assert_eq!(diags.len(), 0);
            assert_eq!(tokens.len(), 1);
            assert_eq!(tokens[0].kind(), SyntaxKind::LINE_COMMENT);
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
            let (tokens, diags) = tokenize(input);
            assert_eq!(diags.len(), 0);
            assert_eq!(tokens.len(), 1);
            assert_eq!(tokens[0].kind(), SyntaxKind::BRACKET_COMMENT);
        }
    }

    #[test]
    fn test_unterminated_quotes() {
        let inputs = vec!["\"", "\" Comment start"];
        for input in inputs {
            let (tokens, diags) = tokenize(input);
            assert_eq!(diags.len(), 1);
            assert_str_eq!(diags[0].message(), "unterminated quoted argument");
            assert_eq!(tokens.len(), 1);
            assert_str_eq!(tokens[0].text(), input);
        }
    }

    #[test]
    fn test_unterminated_bracket_argument() {
        let inputs = vec![
            "[[ Comment",
            "[[ Comment ]",
            "[[ Comment ]=]",
            "[=[ Comment ]]",
            "[=[ Comment ]==]",
        ];
        for input in inputs {
            let (tokens, diags) = tokenize(input);
            assert_eq!(diags.len(), 1);
            assert_str_eq!(diags[0].message(), "unterminated bracket argument");
            assert_eq!(tokens.len(), 1);
            assert_str_eq!(tokens[0].text(), input);
        }
    }

    #[test]
    fn test_unterminated_bracket_comment() {
        let inputs = vec!["#[[ Comment", "#[[ Comment ]", "#[=[ Comment ]]"];
        for input in inputs {
            let (tokens, diags) = tokenize(input);
            assert_eq!(diags.len(), 1);
            assert_str_eq!(diags[0].message(), "unterminated bracket comment");
            assert_eq!(tokens.len(), 1);
            assert_str_eq!(tokens[0].text(), input);
        }
    }
}
