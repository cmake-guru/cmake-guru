use crate::ast::CmakeArgument;
use crate::ast::CmakeArgumentNode;
use crate::ast::CmakeCommand;
use crate::ast::CmakeCommandInvoke;
use crate::ast::CmakeCommandNode;
use crate::ast::CmakeComment;
use crate::ast::CmakeModule;
use crate::syntax_error::SyntaxError;
use crate::syntax_kind::Span;
use crate::syntax_kind::SyntaxKind;
use crate::syntax_kind::Token;

pub fn parse<'a>(tokens: &'a [Token<'a>]) -> Result<CmakeModule, SyntaxError> {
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

    fn parse(&mut self) -> Result<CmakeModule, SyntaxError> {
        let mut command_nodes = vec![];
        while !self.is_eof() {
            command_nodes.push(self.parse_command_node()?);
        }
        Ok(CmakeModule::new(command_nodes))
    }

    fn parse_command_node(&mut self) -> Result<CmakeCommandNode, SyntaxError> {
        let token = self.tokens[self.position];
        match token.kind {
            SyntaxKind::LineComment => {
                self.position += 1;
                let comment = CmakeComment::line(token.text.to_string(), token.span);
                Ok(CmakeCommandNode::Comment(comment))
            }
            SyntaxKind::BracketComment => {
                self.position += 1;
                let comment = CmakeComment::bracket(token.text.to_string(), token.span);
                Ok(CmakeCommandNode::Comment(comment))
            }
            SyntaxKind::Identifier => Ok(CmakeCommandNode::Command(self.parse_command()?)),
            _ => Err(SyntaxError::UnexpectedCommand(token.span)),
        }
    }

    fn parse_command(&mut self) -> Result<CmakeCommand, SyntaxError> {
        self.parse_command_invokcation()
    }

    /// Command is <name> `(` <arguments> `)``
    fn parse_command_invokcation(&mut self) -> Result<CmakeCommand, SyntaxError> {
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

        let invoke = CmakeCommandInvoke::new(
            command.text.to_string(),
            args,
            command.span,
            self.safe_peek_span(),
        );

        Ok(CmakeCommand::Command(invoke))
    }

    fn parse_command_arguments(&mut self) -> Result<Vec<CmakeArgumentNode>, SyntaxError> {
        let mut args = vec![];
        while !self.is_peek(SyntaxKind::CloseParen) {
            args.push(self.parse_command_argument_node()?);
        }
        Ok(args)
    }

    fn parse_command_argument_node(&mut self) -> Result<CmakeArgumentNode, SyntaxError> {
        if let Some(arg_token) = self.consume_if(|tok| tok.kind.is_argument()) {
            let argument = CmakeArgument::Argument(arg_token.text.to_string(), arg_token.span);
            return Ok(CmakeArgumentNode::Argument(argument));
        }

        if self.consume(SyntaxKind::OpenParen).is_some() {
            let mut arguments = vec![];
            while self.consume(SyntaxKind::CloseParen).is_none() {
                arguments.push(self.parse_command_argument_node()?);
            }
            let group = CmakeArgument::Group(arguments);
            return Ok(CmakeArgumentNode::Argument(group));
        }

        if let Some(comment) = self.consume(SyntaxKind::LineComment) {
            let comment = CmakeComment::line(comment.text.to_string(), comment.span);
            return Ok(CmakeArgumentNode::Comment(comment));
        }

        if let Some(comment) = self.consume(SyntaxKind::BracketComment) {
            let comment = CmakeComment::bracket(comment.text.to_string(), comment.span);
            return Ok(CmakeArgumentNode::Comment(comment));
        }

        Err(SyntaxError::UnexpectedArgument(self.safe_peek_span()))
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
