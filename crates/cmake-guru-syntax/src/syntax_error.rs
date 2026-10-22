use thiserror::Error;

use crate::syntax_kind::Span;

#[derive(Debug, Error)]
pub enum SyntaxError {
    #[error("unexpected character `{0}`")]
    UnexpectedCharacter(char, Span),

    #[error("unterminated quoted argument")]
    UnterminatedQuotedArgument(Span),

    #[error("unterminated command name")]
    UnexpectedCommand(Span),

    #[error("unterminated bracket comment")]
    UnexpectedBracketComment(Span),

    #[error("unexpected argument")]
    UnexpectedArgument(Span),

    #[error("missing `(` after command name")]
    MissingOpenParentAfterCommandName(Span),

    #[error("missing `)` at the end of command")]
    MissingCloseParentAtEndOfCommand(Span),
}
