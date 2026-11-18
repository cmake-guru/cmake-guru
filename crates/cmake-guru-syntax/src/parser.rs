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

        if !self.expect(SyntaxKind::OpenParen) {
            self.report_diag("Expects `(` after command name", command.offset());
            self.events.push(Event::EndCommand);
            return;
        }

        self.parse_arguments_or_tokens();

        if !self.expect(SyntaxKind::CloseParen) {
            self.report_diag("Expects `)` at end of command invokcation", command.offset());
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

    fn is(&mut self, kind: SyntaxKind) -> bool {
        if let Some(token) = self.tokens.get(self.pos) {
            return token.kind() == kind;
        }
        false
    }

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
    use crate::lexer::tokenize;

    use super::*;

    #[test]
    fn test_parse_empty_cmake_script() {
        let input = "";
        let lexer_result = tokenize(input);
        assert!(lexer_result.is_ok());
        let tokens = lexer_result.unwrap();
        let (events, diags) = Parser::new(&tokens).parse();
        assert!(diags.is_empty());
        assert!(events.is_empty());
    }

    #[test]
    fn test_parse_only_non_comment_token() {
        let input = ";";
        let lexer_result = tokenize(input);
        assert!(lexer_result.is_ok());
        let tokens = lexer_result.unwrap();
        let (events, diags) = Parser::new(&tokens).parse();
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.eq("Expected command name, found `;`"));

        assert_eq!(events.len(), 1);
        assert!(matches!(events[0], Event::Token(_)));
    }

    #[test]
    fn test_parse_single_command() {
        let input = "command()";
        let lexer_result = tokenize(input);
        assert!(lexer_result.is_ok());
        let tokens = lexer_result.unwrap();
        let (events, diags) = Parser::new(&tokens).parse();
        assert!(diags.is_empty());
        assert_eq!(events.len(), 4);
        assert!(matches!(events[0], Event::StartCommand(_)));
        assert!(matches!(events[1], Event::Token(_)));
        assert!(matches!(events[2], Event::Token(_)));
        assert!(matches!(events[3], Event::EndCommand));
    }

    #[test]
    fn test_parse_token_then_valid_command() {
        let input = "token command()";
        let lexer_result = tokenize(input);
        assert!(lexer_result.is_ok());
        let tokens = lexer_result.unwrap();
        let (events, diags) = Parser::new(&tokens).parse();
        assert!(diags.len() == 1);
        assert_eq!(events.len(), 6);

        // token
        assert!(matches!(events[0], Event::StartCommand(_)));
        assert!(matches!(events[1], Event::EndCommand));

        // command()
        assert!(matches!(events[2], Event::StartCommand(_)));
        assert!(matches!(events[3], Event::Token(_)));
        assert!(matches!(events[4], Event::Token(_)));
        assert!(matches!(events[5], Event::EndCommand));
    }

    #[test]
    fn test_parse_token_then_valid_command_then_token() {
        let input = "before command() after";
        let lexer_result = tokenize(input);
        assert!(lexer_result.is_ok());
        let tokens = lexer_result.unwrap();
        let (events, diags) = Parser::new(&tokens).parse();
        assert!(diags.len() == 2);
        assert_eq!(events.len(), 8);

        // before
        assert!(matches!(events[0], Event::StartCommand(_)));
        assert!(matches!(events[1], Event::EndCommand));

        // command()
        assert!(matches!(events[2], Event::StartCommand(_)));
        assert!(matches!(events[3], Event::Token(_)));
        assert!(matches!(events[4], Event::Token(_)));
        assert!(matches!(events[5], Event::EndCommand));

        // after
        assert!(matches!(events[6], Event::StartCommand(_)));
        assert!(matches!(events[7], Event::EndCommand));
    }
}
