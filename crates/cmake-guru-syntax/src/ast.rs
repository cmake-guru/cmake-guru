use crate::syntax_kind::Span;
use crate::syntax_kind::Token;

#[derive(Debug)]
pub struct CmakeModule<'a> {
    pub nodes: Vec<CmakeCommandNode<'a>>,
}

impl<'a> CmakeModule<'a> {
    pub fn new(nodes: Vec<CmakeCommandNode<'a>>) -> Self {
        CmakeModule { nodes }
    }
}

#[derive(Debug)]
pub enum CmakeCommandNode<'a> {
    Command(CmakeCommand<'a>),
    Comment(CmakeComment<'a>),
}

#[derive(Debug)]
pub enum CmakeCommand<'a> {
    Command(CmakeCommandInvoke<'a>),
}

#[derive(Debug)]
pub struct CmakeCommandInvoke<'a> {
    pub name: &'a str,
    pub args: Vec<CmakeArgumentNode<'a>>,
    pub start: Span,
    pub end: Span,
}

impl<'a> CmakeCommandInvoke<'a> {
    pub fn new(name: &'a str, args: Vec<CmakeArgumentNode<'a>>, start: Span, end: Span) -> Self {
        CmakeCommandInvoke {
            name,
            args,
            start,
            end,
        }
    }
}

#[derive(Debug)]
pub enum CmakeArgumentNode<'a> {
    Argument(CmakeArgument<'a>),
    Comment(CmakeComment<'a>),
}

#[derive(Debug)]
pub enum CmakeArgument<'a> {
    Argument(Token<'a>),
    Group(Vec<CmakeArgumentNode<'a>>),
}

#[derive(Debug)]
pub struct CmakeComment<'a> {
    pub text: &'a str,
    pub span: Span,
    pub is_bracket: bool,
}

impl<'a> CmakeComment<'a> {
    pub fn line(text: &'a str, span: Span) -> Self {
        CmakeComment {
            text,
            span,
            is_bracket: false,
        }
    }

    pub fn bracket(text: &'a str, span: Span) -> Self {
        CmakeComment {
            text,
            span,
            is_bracket: true,
        }
    }
}
