use crate::syntax_kind::Span;

#[derive(Debug)]
pub struct CmakeModule {
    pub nodes: Vec<CmakeCommandNode>,
}

impl CmakeModule {
    pub fn new(nodes: Vec<CmakeCommandNode>) -> Self {
        CmakeModule { nodes }
    }
}

#[derive(Debug)]
pub enum CmakeCommandNode {
    Command(CmakeCommand),
    Comment(CmakeComment),
}

#[derive(Debug)]
pub enum CmakeCommand {
    Command(CmakeCommandInvoke),
}

#[derive(Debug)]
pub struct CmakeCommandInvoke {
    pub name: String,
    pub args: Vec<CmakeArgumentNode>,
    pub start: Span,
    pub end: Span,
}

impl CmakeCommandInvoke {
    pub fn new(name: String, args: Vec<CmakeArgumentNode>, start: Span, end: Span) -> Self {
        CmakeCommandInvoke {
            name,
            args,
            start,
            end,
        }
    }
}

#[derive(Debug)]
pub enum CmakeArgumentNode {
    Argument(CmakeArgument),
    Comment(CmakeComment),
}

#[derive(Debug)]
pub enum CmakeArgument {
    Argument(String, Span),
    Group(Vec<CmakeArgumentNode>),
}

#[derive(Debug)]
pub struct CmakeComment {
    pub text: String,
    pub span: Span,
    pub is_bracket: bool,
}

impl CmakeComment {
    pub fn line(text: String, span: Span) -> Self {
        CmakeComment {
            text,
            span,
            is_bracket: false,
        }
    }

    pub fn bracket(text: String, span: Span) -> Self {
        CmakeComment {
            text,
            span,
            is_bracket: true,
        }
    }
}
