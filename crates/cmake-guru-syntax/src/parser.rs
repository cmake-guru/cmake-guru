use crate::ast::CmakeArgument;
use crate::ast::CmakeArgumentNode;
use crate::ast::CmakeCommand;
use crate::ast::CmakeCommandNode;
use crate::ast::CmakeComment;
use crate::ast::CmakeModule;
use crate::diagnostic::Diagnostic;
use crate::syntax_kind::SourceLoc;
use crate::syntax_kind::SyntaxKind;
use crate::syntax_kind::Token;

pub fn parse<'a>(tokens: &'a [Token<'a>]) -> Result<CmakeModule, Diagnostic> {
    Parser::new(tokens).parse()
}

struct Parser<'a> {
    tokens: &'a [Token<'a>],
    position: usize,
}

impl<'a> Parser<'a> {
    fn new(tokens: &'a [Token]) -> Parser<'a> {
        Parser { tokens, position: 0 }
    }

    fn parse(&mut self) -> Result<CmakeModule, Diagnostic> {
        let mut command_nodes = vec![];
        while !self.is_eof() {
            command_nodes.push(self.parse_command_node()?);
        }
        Ok(CmakeModule::new(command_nodes))
    }

    fn parse_command_node(&mut self) -> Result<CmakeCommandNode, Diagnostic> {
        let token = &self.tokens[self.position];
        match token.kind {
            SyntaxKind::LineComment => {
                self.position += 1;
                let comment = CmakeComment::line(token.text.to_string(), token.loc);
                Ok(CmakeCommandNode::Comment(comment))
            }
            SyntaxKind::BracketComment => {
                self.position += 1;
                let comment = CmakeComment::bracket(token.text.to_string(), token.loc);
                Ok(CmakeCommandNode::Comment(comment))
            }
            SyntaxKind::Identifier => Ok(CmakeCommandNode::Command(self.parse_command()?)),
            _ => {
                let message = format!("Expected command name, found `{:?}`", token.kind);
                Err(Diagnostic::new(&message, token.loc))
            }
        }
    }

    fn parse_command(&mut self) -> Result<CmakeCommand, Diagnostic> {
        self.parse_command_invokcation()
    }

    /// Command is <name> `(` <arguments> `)``
    fn parse_command_invokcation(&mut self) -> Result<CmakeCommand, Diagnostic> {
        let command_name = &self.tokens[self.position];
        self.advance();

        if self.consume(SyntaxKind::OpenParen).is_none() {
            let loc = self.safe_current_source_loc();
            return Err(Diagnostic::new("Expected `(` after command name", loc));
        }

        let args = self.parse_command_arguments()?;

        let close_paren_result = self.consume(SyntaxKind::CloseParen);
        if close_paren_result.is_none() {
            let loc = self.safe_current_source_loc();
            return Err(Diagnostic::new("Expected `)` after command arguments", loc));
        }

        let close_paren_loc = close_paren_result.unwrap().loc;
        let invoke = CmakeCommand::new(
            command_name.text.to_string(),
            args,
            command_name.loc,
            close_paren_loc,
        );

        Ok(invoke)
    }

    fn parse_command_arguments(&mut self) -> Result<Vec<CmakeArgumentNode>, Diagnostic> {
        let mut args = vec![];
        while !self.is_peek(SyntaxKind::CloseParen) {
            args.push(self.parse_command_argument_node()?);
        }
        Ok(args)
    }

    fn parse_command_argument_node(&mut self) -> Result<CmakeArgumentNode, Diagnostic> {
        if let Some(arg_token) = self.consume_if(|tok| tok.kind.is_argument()) {
            let argument = CmakeArgument::Argument(arg_token.text.to_string(), arg_token.loc);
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
            let comment = CmakeComment::line(comment.text.to_string(), comment.loc);
            return Ok(CmakeArgumentNode::Comment(comment));
        }

        if let Some(comment) = self.consume(SyntaxKind::BracketComment) {
            let comment = CmakeComment::bracket(comment.text.to_string(), comment.loc);
            return Ok(CmakeArgumentNode::Comment(comment));
        }

        let loc = self.safe_current_source_loc();
        Err(Diagnostic::new("unexpected command argument", loc))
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

    fn safe_current_source_loc(&mut self) -> SourceLoc {
        if self.is_eof() {
            return self.tokens.last().unwrap().loc;
        }
        self.tokens[self.position].loc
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

#[cfg(test)]
mod tests {
    use crate::lexer::tokenize;

    use super::*;

    #[test]
    fn test_parse_single_command() {
        let inputs = vec!["command()", "command(A B C)"];
        for input in inputs {
            let lexer_result = tokenize(input);
            assert!(lexer_result.is_ok());
            let tokens = lexer_result.unwrap();
            let parser_result = parse(&tokens);
            assert!(parser_result.is_ok());
            let cmake_module = parser_result.unwrap();
            assert_eq!(cmake_module.nodes.len(), 1);
            assert!(matches!(cmake_module.nodes[0], CmakeCommandNode::Command(_)));
        }
    }
}
