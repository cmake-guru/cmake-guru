#[derive(Debug)]
pub enum NodeOrToken<N, T> {
    Node(N),
    Token(T),
}

impl<N, T> NodeOrToken<N, T> {
    pub fn node(node: N) -> NodeOrToken<N, T> {
        NodeOrToken::Node(node)
    }

    pub fn token(token: T) -> NodeOrToken<N, T> {
        NodeOrToken::Token(token)
    }

    pub fn into_node(&self) -> Option<&N> {
        match self {
            NodeOrToken::Node(it) => Some(it),
            NodeOrToken::Token(_) => None,
        }
    }

    pub fn into_token(&self) -> Option<&T> {
        match self {
            NodeOrToken::Node(_) => None,
            NodeOrToken::Token(it) => Some(it),
        }
    }
}
