use crate::SyntaxNode;
use crate::syntax_kind::SyntaxKind;
use crate::syntax_kind::SyntaxKind::ARGUMENT;
use crate::syntax_kind::SyntaxKind::COMMAND;
use crate::syntax_kind::SyntaxKind::SCRIPT;
use crate::syntax_node::SyntaxNodeOrToken;
use crate::syntax_node::SyntaxToken;

macro_rules! ast_node {
    ($ast:ident, $kind:ident) => {
        #[derive(PartialEq, Eq, Hash)]
        #[repr(transparent)]
        pub struct $ast(SyntaxNode);
        impl $ast {
            pub fn cast(node: SyntaxNode) -> Option<Self> {
                if node.kind() == $kind { Some(Self(node)) } else { None }
            }

            pub fn text(&self) -> String {
                self.0.text().to_string()
            }

            pub fn text_range(&self) -> rowan::TextRange {
                self.syntax().text_range()
            }

            pub fn syntax(&self) -> &SyntaxNode {
                &self.0
            }
        }
    };
}

ast_node!(CmakeScript, SCRIPT);
ast_node!(CmakeCommand, COMMAND);
ast_node!(CmakeArgument, ARGUMENT);

impl CmakeScript {
    pub fn commands(&self) -> impl Iterator<Item = CmakeCommand> {
        self.0.children().filter_map(CmakeCommand::cast)
    }

    pub fn commands_or_tokens(&self) -> impl Iterator<Item = SyntaxNodeOrToken> {
        self.0.children_with_tokens()
    }

    pub fn tokens_with_same_kind(&self, kind: &SyntaxKind) -> impl Iterator<Item = SyntaxToken> {
        self.0
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
            .filter(|token| token.kind().eq(kind))
    }
}

impl CmakeCommand {
    pub fn name(&self) -> SyntaxToken {
        self.0
            .children_with_tokens()
            .filter_map(|node| node.into_token())
            .find(|token| token.kind() == SyntaxKind::IDENT)
            .unwrap()
    }

    pub fn name_str(&self) -> String {
        self.name().to_string()
    }

    pub fn args(&self) -> impl Iterator<Item = CmakeArgument> {
        self.0.children().filter_map(CmakeArgument::cast)
    }

    pub fn first_arg(&self) -> Option<CmakeArgument> {
        self.0.children().find_map(CmakeArgument::cast)
    }

    pub fn args_count(&self) -> usize {
        self.0.children().filter(|child| child.kind() == SyntaxKind::ARGUMENT).count()
    }

    pub fn is_function(&self) -> bool {
        self.name().to_string().eq_ignore_ascii_case("function")
    }

    pub fn is_macro(&self) -> bool {
        self.name().to_string().eq_ignore_ascii_case("macro")
    }

    pub fn is_function_or_macro(&self) -> bool {
        self.is_function() || self.is_macro()
    }
}

impl CmakeArgument {
    pub fn name(&self) -> Option<SyntaxToken> {
        self.0
            .children_with_tokens()
            .filter_map(|node| node.into_token())
            .find(|token| token.kind().is_argument())
    }

    pub fn name_str(&self) -> Option<String> {
        self.name().map(|token| token.text().to_string())
    }

    pub fn command(&self) -> Option<CmakeCommand> {
        let parent_node =
            self.syntax().ancestors().find(|node| node.kind() == SyntaxKind::COMMAND)?;
        CmakeCommand::cast(parent_node)
    }

    #[allow(unused)]
    pub fn index(&self) -> usize {
        let syntax_node = self.syntax();
        syntax_node
            .parent()
            .unwrap()
            .children()
            .filter(|node| node.kind() == SyntaxKind::ARGUMENT)
            .position(|node| node == *syntax_node)
            .unwrap()
    }

    pub fn is_paren_arg(&self) -> bool {
        self.0.children().count() != 0
    }
}
