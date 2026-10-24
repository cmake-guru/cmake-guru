use thiserror::Error;

use crate::syntax_kind::Span;

#[derive(Debug, Error)]
pub enum SyntaxError {
    #[error("{1}: unexpected character `{0}`")]
    UnexpectedCharacter(char, Span),

    #[error("{0}: unterminated quoted argument")]
    UnterminatedQuotedArgument(Span),

    #[error("{0}: unterminated command name")]
    UnexpectedCommand(Span),

    #[error("{0}: unterminated bracket comment")]
    UnexpectedBracketComment(Span),

    #[error("{0}: unterminated bracket argument")]
    UnexpectedBracketArgument(Span),

    #[error("{0}: unexpected argument")]
    UnexpectedArgument(Span),

    #[error("{0}: missing `(` after command name")]
    MissingOpenParentAfterCommandName(Span),

    #[error("{0}: missing `)` at the end of command")]
    MissingCloseParentAtEndOfCommand(Span),
}
