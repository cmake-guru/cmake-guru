use crate::ast::Argument;
use crate::ast::CmakeCommand;
use crate::ast::CmakeComment;
use crate::ast::CmakeModule;
use crate::ast::CmakeStmt;
use crate::syntax_error::SyntaxError;
use crate::syntax_kind::Span;
use crate::syntax_kind::SyntaxKind;
use crate::syntax_kind::Token;

pub fn parse<'a>(tokens: &'a [Token<'a>]) -> Result<CmakeModule<'a>, SyntaxError> {
    Parser::new(tokens).parse()
}

struct Parser<'a> {
    tokens: &'a [Token<'a>],
    position: usize,
}

impl<'a> Parser<'a> {
    fn new(tokens: &'a [Token]) -> Parser<'a> {
        Parser {
            tokens,
            position: 0,
        }
    }

    fn parse(&mut self) -> Result<CmakeModule<'a>, SyntaxError> {
        let mut statements = vec![];
        while !self.is_eof() {
            if let Some(token) = self.tokens.get(self.position) {
                match token.kind {
                    SyntaxKind::LineComment => {
                        self.position += 1;
                        let comment = CmakeComment::line(token.text, token.span);
                        statements.push(CmakeStmt::Comment(comment));
                    }
                    SyntaxKind::BracketComment => {
                        self.position += 1;
                        let comment = CmakeComment::bracket(token.text, token.span);
                        statements.push(CmakeStmt::Comment(comment));
                    }
                    SyntaxKind::Identifier => {
                        statements.push(self.parse_statement()?);
                    }
                    _ => {
                        let err = SyntaxError::UnexpectedCommand(token.span);
                        return Err(err);
                    }
                }
            }
        }
        Ok(CmakeModule::new(statements))
    }

    fn parse_statement(&mut self) -> Result<CmakeStmt<'a>, SyntaxError> {
        self.parse_command_statement()
    }

    /// Command is <name> `(` <arguments> `)``
    fn parse_command_statement(&mut self) -> Result<CmakeStmt<'a>, SyntaxError> {
        let command = &self.tokens[self.position];
        self.advance();

        if self.consume(SyntaxKind::OpenParen).is_none() {
            let span = self.safe_peek_span();
            return Err(SyntaxError::MissingOpenParentAfterCommandName(span));
        }

        let args = self.parse_command_arguments()?;
        if self.consume(SyntaxKind::CloseParen).is_none() {
            let span = self.safe_peek_span();
            return Err(SyntaxError::MissingCloseParentAtEndOfCommand(span));
        }

        Ok(CmakeStmt::Command(CmakeCommand::new(
            command.text,
            args,
            command.span,
            self.safe_peek_span(),
        )))
    }

    fn parse_command_arguments(&mut self) -> Result<Vec<Argument<'a>>, SyntaxError> {
        let mut args = vec![];
        while !self.is_peek(SyntaxKind::CloseParen) {
            if let Some(arg_token) = self.consume_if(|tok| tok.kind.is_argument()) {
                args.push(Argument::new(arg_token.text, arg_token.span));
                continue;
            }
            return Err(SyntaxError::UnexpectedArgument(self.safe_peek_span()));
        }
        Ok(args)
    }

    #[inline]
    fn consume(&mut self, syntax_kind: SyntaxKind) -> Option<&Token<'a>> {
        if let Some(token) = self.tokens.get(self.position)
            && token.kind == syntax_kind
        {
            self.advance();
            return Some(token);
        }
        None
    }

    #[inline]
    fn consume_if(&mut self, predicate: fn(&Token<'a>) -> bool) -> Option<&Token<'a>> {
        if let Some(token) = self.tokens.get(self.position)
            && predicate(token)
        {
            self.advance();
            return Some(token);
        }
        None
    }

    fn safe_peek_span(&mut self) -> Span {
        if self.is_eof() {
            return self.tokens.last().unwrap().span;
        }
        self.tokens[self.position].span
    }

    #[inline]
    fn advance(&mut self) {
        self.position += 1;
    }

    #[inline]
    fn is_peek(&self, syntax_kind: SyntaxKind) -> bool {
        !self.is_eof() && self.tokens[self.position].kind == syntax_kind
    }

    #[inline]
    fn is_eof(&self) -> bool {
        self.position >= self.tokens.len()
    }
}
