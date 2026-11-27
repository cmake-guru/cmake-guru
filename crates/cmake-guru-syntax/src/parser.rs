use rowan::GreenNode;

use crate::diagnostic::Diagnostic;
use crate::syntax_kind::SyntaxKind;
use crate::syntax_kind::Token;
use crate::syntax_node::SyntaxTreeBuilder;

pub fn parse(tokens: &[Token]) -> (GreenNode, Vec<Diagnostic>) {
    let (events, diags) = Parser::new(tokens).parse_source_file();
    (events, diags)
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    builder: SyntaxTreeBuilder,
}

impl<'a> Parser<'a> {
    fn new(tokens: &'a [Token]) -> Parser<'a> {
        Parser { tokens, pos: 0, builder: SyntaxTreeBuilder::default() }
    }

    fn parse_source_file(mut self) -> (GreenNode, Vec<Diagnostic>) {
        self.builder.start_node(SyntaxKind::SCRIPT);
        while !self.is_eof() {
            self.parse_command_or_token()
        }
        self.builder.finish_node();
        self.builder.finish()
    }

    fn parse_command_or_token(&mut self) {
        let token = &self.tokens[self.pos];
        match token.kind() {
            SyntaxKind::IDENT => self.parse_command_invocation(),
            kind if kind.is_comment() => {
                self.builder.token(token);
                self.pos += 1;
            }
            kind if kind.is_line_or_whitespace() => {
                self.builder.token(token);
                self.pos += 1;
            }
            _ => {
                let error = format!("Expected command name, found `{}`", token.text());
                self.builder.error(error, token.offset());

                self.builder.token(token);
                self.pos += 1;
            }
        }
    }

    fn parse_command_invocation(&mut self) {
        self.builder.start_node(SyntaxKind::COMMAND);

        let command = &self.tokens[self.pos];
        self.builder.token(command);
        self.pos += 1;

        self.skip_lines_and_whitespaces();

        // Report and recover when comment is between command name and open paren
        if self.is(SyntaxKind::LINE_COMMENT) || self.is(SyntaxKind::BRACKET_COMMENT) {
            let comment = &self.tokens[self.pos];
            let error = "Comments are not allowed between command name and `(`";
            self.builder.error(error, comment.offset());

            self.builder.token(comment);
            self.pos += 1;
        }

        self.skip_lines_and_whitespaces();

        if !self.expect(SyntaxKind::L_PAREN) {
            self.builder.error("Expects `(` after command name", command.offset());
            self.builder.finish_node();
            return;
        }

        self.parse_arguments_or_tokens();

        if !self.expect(SyntaxKind::R_PAREN) {
            self.builder.error("Expects `)` at end of command invocation", command.offset());
            self.builder.finish_node();
            return;
        }

        self.builder.finish_node();
    }

    fn parse_arguments_or_tokens(&mut self) {
        while !self.is_eof() && !self.is(SyntaxKind::R_PAREN) {
            let token = &self.tokens[self.pos];
            match token.kind() {
                kind if kind.is_argument() => {
                    self.builder.start_node(SyntaxKind::ARGUMENT);
                    self.builder.token(token);
                    self.builder.finish_node();
                    self.pos += 1;
                }
                SyntaxKind::L_PAREN => {
                    self.builder.start_node(SyntaxKind::ARGUMENT);

                    // (
                    self.builder.token(token);
                    self.pos += 1;

                    while !self.is_eof() && !self.is(SyntaxKind::R_PAREN) {
                        self.parse_arguments_or_tokens();
                    }

                    if self.is_eof() {
                        let message = "unterminated parenthesized argument";
                        self.builder.error(message, token.offset());
                        self.builder.finish_node();
                        return;
                    }

                    // )
                    let left_paren = &self.tokens[self.pos];
                    self.builder.token(left_paren);
                    self.pos += 1;

                    self.builder.finish_node();
                }
                kind if kind.is_comment() => {
                    self.builder.token(token);
                    self.pos += 1;
                }
                kind if kind.is_line_or_whitespace() => {
                    self.builder.token(token);
                    self.pos += 1;
                }
                _ => {
                    let message = format!("unexpected command argument `{}`", token.text());
                    self.builder.error(message, token.offset());

                    self.builder.token(token);
                    self.pos += 1;
                }
            }
        }
    }

    #[inline]
    pub fn skip_lines_and_whitespaces(&mut self) {
        let skipped =
            self.tokens[self.pos..].iter().take_while(|token| token.kind().is_line_or_whitespace());
        for token in skipped {
            self.builder.token(token);
            self.pos += 1;
        }
    }

    #[inline]
    fn expect(&mut self, kind: SyntaxKind) -> bool {
        if let Some(token) = self.tokens.get(self.pos) {
            if token.kind() == kind {
                self.builder.token(token);
                self.pos += 1;
                return true;
            }
            return false;
        }
        false
    }

    #[inline]
    fn is(&mut self, kind: SyntaxKind) -> bool {
        if let Some(token) = self.tokens.get(self.pos) {
            return token.kind() == kind;
        }
        false
    }

    #[inline]
    fn is_eof(&self) -> bool {
        self.pos >= self.tokens.len()
    }
}

#[cfg(test)]
mod tests {

    use crate::parse_cmake_text;
    use crate::text_range::TextSize;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_empty_cmake_script() {
        let input = "";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 0);
        assert_eq!(cmake_script.syntax().children_with_tokens().count(), 0);
    }

    #[test]
    fn test_only_non_comment_token() {
        let input = ";";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 1);
        assert_str_eq!(diags[0].message(), "Expected command name, found `;`");
        assert_eq!(input, cmake_script.text());
    }

    #[test]
    fn test_quoted_argument() {
        let input = "\"QuotedArgument\"";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].text_range().start(), TextSize::from(0).into());
        assert_eq!(diags[0].text_range().end(), TextSize::from(0).into());
        assert_str_eq!(diags[0].message(), "Expected command name, found `\"QuotedArgument\"`");
        assert_eq!(input, cmake_script.text());
    }

    #[test]
    fn test_valid_single_command() {
        let input = "command()";
        let (_, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 0);
    }

    #[test]
    fn test_command_with_comment_before_open_paren() {
        let inputs = vec!["command #[[Comment]] ()", "command \n # comment \n ()"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 1);
            assert_eq!(diags[0].message(), "Comments are not allowed between command name and `(`");
            assert_eq!(input, cmake_script.text());
        }
    }

    #[test]
    fn test_command_missing_open_paren() {
        let input = "command";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].message(), "Expects `(` after command name");
        assert_eq!(input, cmake_script.text());
    }

    #[test]
    fn test_command_missing_close_paren() {
        let input = "command(";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].message(), "Expects `)` at end of command invocation");
        assert_eq!(input, cmake_script.text());
    }

    #[test]
    fn test_token_then_valid_command() {
        let input = "token command()";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message().contains("Expects `(` after command name"));
        assert_eq!(input, cmake_script.text());
    }

    #[test]
    fn test_token_then_valid_command_then_token() {
        let input = "before command() after";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 2);
        assert!(diags[0].message().contains("Expects `(` after command name"));
        assert!(diags[1].message().contains("Expects `(` after command name"));
        assert_eq!(input, cmake_script.text());
    }
}
