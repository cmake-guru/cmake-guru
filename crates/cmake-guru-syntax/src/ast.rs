use crate::syntax_kind::SourceLoc;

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
pub struct CmakeCommand {
    pub name: String,
    pub args: Vec<CmakeArgumentNode>,
    pub start_loc: SourceLoc,
    pub end_loc: SourceLoc,
}

impl CmakeCommand {
    pub fn new(
        name: String,
        args: Vec<CmakeArgumentNode>,
        start_loc: SourceLoc,
        end_loc: SourceLoc,
    ) -> Self {
        CmakeCommand {
            name,
            args,
            start_loc,
            end_loc,
        }
    }

    pub fn non_comment_arg(&self, index: usize) -> Option<&CmakeArgumentNode> {
        self.args
            .iter()
            .filter(|node| node.is_argument())
            .nth(index)
    }

    pub fn non_comment_args_count(&self) -> usize {
        self.args.iter().filter(|node| node.is_argument()).count()
    }
}

#[derive(Debug)]
pub enum CmakeArgumentNode {
    Argument(CmakeArgument),
    Comment(CmakeComment),
}

impl CmakeArgumentNode {
    pub fn is_argument(&self) -> bool {
        matches!(self, CmakeArgumentNode::Argument(_))
    }
}

#[derive(Debug)]
pub enum CmakeArgument {
    Argument(String, SourceLoc),
    Group(Vec<CmakeArgumentNode>),
}

#[derive(Debug)]
pub struct CmakeComment {
    pub text: String,
    pub loc: SourceLoc,
    pub is_bracket: bool,
}

impl CmakeComment {
    pub fn line(text: String, loc: SourceLoc) -> Self {
        CmakeComment {
            text,
            loc,
            is_bracket: false,
        }
    }

    pub fn bracket(text: String, loc: SourceLoc) -> Self {
        CmakeComment {
            text,
            loc,
            is_bracket: true,
        }
    }
}
