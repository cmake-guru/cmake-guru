use crate::syntax_kind::Span;

#[derive(Debug)]
pub struct CmakeModule<'a> {
    pub statements: Vec<CmakeStmt<'a>>,
}

impl<'a> CmakeModule<'a> {
    pub fn new(statements: Vec<CmakeStmt<'a>>) -> Self {
        CmakeModule { statements }
    }
}

#[derive(Debug)]
pub enum CmakeStmt<'a> {
    Command(CmakeCommand<'a>),
}

#[derive(Debug)]
pub struct CmakeCommand<'a> {
    pub name: &'a str,
    pub args: Vec<Argument<'a>>,
    pub start: Span,
    pub end: Span,
}

impl<'a> CmakeCommand<'a> {
    pub fn new(name: &'a str, args: Vec<Argument<'a>>, start: Span, end: Span) -> Self {
        CmakeCommand {
            name,
            args,
            start,
            end,
        }
    }
}

#[derive(Debug)]
pub struct Argument<'a> {
    pub text: &'a str,
    pub position: Span,
}

impl<'a> Argument<'a> {
    pub fn new(text: &'a str, position: Span) -> Self {
        Argument { text, position }
    }
}
