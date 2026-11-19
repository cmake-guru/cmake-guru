use crate::ast::CmakeScript;
use crate::diagnostic::Diagnostic;
use crate::event::Event;
use crate::event::process_events;
use crate::syntax_kind::SyntaxKind;
use crate::syntax_kind::Token;
use crate::text_range::TextRange;

pub fn parse(tokens: &[Token]) -> (CmakeScript, Vec<Diagnostic>) {
    let (events, diags) = Parser::new(tokens).parse();
    let cmake_file = process_events(&events);
    (cmake_file, diags)
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    events: Vec<Event>,
    diags: Vec<Diagnostic>,
}

impl<'a> Parser<'a> {
    fn new(tokens: &'a [Token]) -> Parser<'a> {
        Self { tokens, pos: 0, events: Vec::default(), diags: Vec::default() }
    }

    fn parse(mut self) -> (Vec<Event>, Vec<Diagnostic>) {
        while !self.is_eof() {
            self.parse_node_or_token();
        }
        (self.events, self.diags)
    }

    fn parse_node_or_token(&mut self) {
        let token = &self.tokens[self.pos];
        match token.kind() {
            SyntaxKind::Identifier => self.parse_command_invokcation(),
            SyntaxKind::LineComment | SyntaxKind::BracketComment => {
                self.push_token(token.to_owned());
            }
            _ => {
                let message = format!("Expected command name, found `{}`", token.text());
                self.report_diag(message, token.offset());

                self.push_token(token.to_owned());
            }
        }
    }

    fn parse_command_invokcation(&mut self) {
        let command = &self.tokens[self.pos];
        self.events.push(Event::StartCommand(command.to_owned()));
        self.pos += 1;

        // Report and recover when comment is between command name and open paren
        if self.is(SyntaxKind::LineComment) || self.is(SyntaxKind::BracketComment) {
            let message = "Comments are not allowed between command name and `(`";
            self.report_diag(message, command.offset());
            self.pos += 1;
        }

        if !self.expect(SyntaxKind::OpenParen) {
            self.report_diag("Expects `(` after command name", command.offset());
            self.events.push(Event::EndCommand);
            return;
        }

        self.parse_arguments_or_tokens();

        if !self.expect(SyntaxKind::CloseParen) {
            self.report_diag("Expects `)` at end of command invocation", command.offset());
            self.events.push(Event::EndCommand);
            return;
        }

        self.events.push(Event::EndCommand);
    }

    fn parse_arguments_or_tokens(&mut self) {
        while !self.is_eof() && !self.is(SyntaxKind::CloseParen) {
            let token = &self.tokens[self.pos];
            match token.kind() {
                SyntaxKind::Identifier
                | SyntaxKind::QuotedArgument
                | SyntaxKind::UnqoutedArgument
                | SyntaxKind::BracketArgument => {
                    self.events.push(Event::SingleArg(token.to_owned()));
                    self.pos += 1;
                }
                SyntaxKind::OpenParen => {
                    self.events.push(Event::ParenArgStart);
                    self.push_token(token.to_owned());

                    while !self.is_eof() && !self.is(SyntaxKind::CloseParen) {
                        self.parse_arguments_or_tokens();
                    }

                    self.events.push(Event::ParenArgEnd);
                    if self.is_eof() {
                        let message = "unterminated parenthesized argument";
                        self.report_diag(message, token.offset());
                        return;
                    }
                    self.pos += 1;
                }
                SyntaxKind::LineComment | SyntaxKind::BracketComment => {
                    self.push_token(token.to_owned());
                }
                _ => {
                    let message = format!("unexpected command argument `{}`", token.text());
                    self.report_diag(&message, token.offset());

                    self.push_token(token.to_owned());
                }
            }
        }
    }

    #[inline]
    fn expect(&mut self, kind: SyntaxKind) -> bool {
        if let Some(token) = self.tokens.get(self.pos) {
            if token.kind() == kind {
                self.push_token(token.to_owned());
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
    fn push_token(&mut self, token: Token) {
        self.events.push(Event::Token(token));
        self.pos += 1;
    }

    #[inline]
    fn report_diag(&mut self, message: impl Into<String>, loc: impl Into<TextRange>) {
        self.diags.push(Diagnostic::new(message, loc));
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
        assert_eq!(cmake_script.elements().len(), 0);
    }

    #[test]
    fn test_only_non_comment_token() {
        let input = ";";
        let (_, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 1);
        assert_str_eq!(diags[0].message, "Expected command name, found `;`");
    }

    #[test]
    fn test_quoted_argument() {
        let input = "\"QuotedArgument\"";
        let (_, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].text_range.start(), TextSize::from(0).into());
        assert_eq!(diags[0].text_range.end(), TextSize::from(0).into());
        assert_str_eq!(diags[0].message, "Expected command name, found `\"QuotedArgument\"`");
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
            let (_cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 1);
            assert_eq!(diags[0].message, "Comments are not allowed between command name and `(`");
        }
    }

    #[test]
    fn test_command_missing_open_paren() {
        let input = "command";
        let (_cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].message, "Expects `(` after command name")
    }

    #[test]
    fn test_command_missing_close_paren() {
        let input = "command(";
        let (_cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].message, "Expects `)` at end of command invocation")
    }

    #[test]
    fn test_token_then_valid_command() {
        let input = "token command()";
        let (_cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("Expects `(` after command name"))
    }

    #[test]
    fn test_token_then_valid_command_then_token() {
        let input = "before command() after";
        let (_cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 2);
        assert!(diags[0].message.contains("Expects `(` after command name"));
        assert!(diags[1].message.contains("Expects `(` after command name"));
    }
}
