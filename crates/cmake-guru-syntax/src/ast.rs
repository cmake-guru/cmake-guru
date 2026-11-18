use crate::node::NodeOrToken;
use crate::syntax_kind::Token;
use crate::text_range::TextRange;
use crate::text_range::TextSize;

#[derive(Debug)]
pub struct CmakeScript {
    elements: Vec<CommandOrToken>,
}

impl CmakeScript {
    pub fn new(elements: Vec<CommandOrToken>) -> Self {
        Self { elements }
    }

    pub fn commands(&self) -> impl Iterator<Item = &Command> + '_ {
        self.elements().iter().filter_map(|e| e.into_node())
    }

    pub fn elements(&self) -> &[CommandOrToken] {
        &self.elements
    }
}

pub type CommandOrToken = NodeOrToken<Command, Token>;

#[derive(Debug)]
pub struct Command {
    name: Token,
    children: Vec<ArgumentOrToken>,
}

impl Command {
    pub fn new(name: Token, children: Vec<ArgumentOrToken>) -> Self {
        Self { name, children }
    }

    pub fn name(&self) -> &Token {
        &self.name
    }

    pub fn children(&self) -> &[ArgumentOrToken] {
        &self.children
    }

    pub fn arguments(&self) -> impl Iterator<Item = &Argument> + '_ {
        self.children().iter().filter_map(|e| e.into_node())
    }

    pub fn start_loc(&self) -> TextSize {
        self.name.offset()
    }

    pub fn end_loc(&self) -> TextSize {
        if self.children.is_empty() {
            self.start_loc()
        } else {
            self.children.last().unwrap().loc().end().into()
        }
    }
}

pub type ArgumentOrToken = NodeOrToken<Argument, Token>;

impl ArgumentOrToken {
    pub fn loc(&self) -> TextRange {
        match self {
            NodeOrToken::Node(arg) => arg.loc(),
            NodeOrToken::Token(token) => token.offset().into(),
        }
    }
}

#[derive(Debug)]
pub enum Argument {
    SingleArg(Token),
    ParenArg(Vec<ArgumentOrToken>),
}

impl Argument {
    pub fn loc(&self) -> TextRange {
        match self {
            Argument::SingleArg(token) => token.offset().into(),
            Argument::ParenArg(node_or_tokens) => {
                let start = node_or_tokens[0].loc();
                let end = node_or_tokens.last().unwrap().loc();
                TextRange::new(start.start(), end.end())
            }
        }
    }
}
