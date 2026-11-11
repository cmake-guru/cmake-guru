use crate::ast::Argument;
use crate::ast::ArgumentOrToken;
use crate::ast::CmakeScript;
use crate::ast::Command;
use crate::ast::CommandOrToken;
use crate::syntax_kind::Token;

#[derive(Debug)]
pub(crate) enum Event {
    StartCommand(Token),
    EndCommand,
    SingleArg(Token),
    ParenArgStart,
    ParenArgEnd,
    Token(Token),
}

pub(crate) fn process_events(events: &[Event]) -> CmakeScript {
    let mut elements: Vec<CommandOrToken> = vec![];

    let mut current_command: Option<Token> = None;
    let mut command_args: Vec<ArgumentOrToken> = vec![];
    let mut paren_args_stack: Vec<Vec<ArgumentOrToken>> = vec![];

    for event in events {
        match event {
            Event::StartCommand(token) => current_command = Some(token.to_owned()),
            Event::EndCommand => {
                if let Some(command_name) = current_command {
                    let command =
                        Command::new(command_name.clone(), std::mem::take(&mut command_args));
                    elements.push(CommandOrToken::Node(command));
                    current_command = None;
                    continue;
                }
                panic!("Ending command without saving name");
            }
            Event::SingleArg(token) => {
                let single_arg = Argument::SingleArg(token.to_owned());
                if paren_args_stack.is_empty() {
                    command_args.push(ArgumentOrToken::Node(single_arg));
                    continue;
                }
                paren_args_stack.last_mut().unwrap().push(ArgumentOrToken::Node(single_arg));
            }
            Event::ParenArgStart => {
                paren_args_stack.push(vec![]);
            }
            Event::ParenArgEnd => {
                for paren_arg_elements in paren_args_stack.iter_mut() {
                    if paren_arg_elements.is_empty() {
                        continue;
                    }
                    let paren_arg = Argument::ParenArg(std::mem::take(paren_arg_elements));
                    command_args.push(ArgumentOrToken::Node(paren_arg));
                }
                paren_args_stack.clear();
            }
            Event::Token(token) => {
                if paren_args_stack.is_empty() {
                    elements.push(CommandOrToken::Token(token.to_owned()));
                    continue;
                }
                paren_args_stack.last_mut().unwrap().push(ArgumentOrToken::Token(token.to_owned()));
            }
        }
    }

    debug_assert!(command_args.is_empty());
    debug_assert!(paren_args_stack.is_empty());

    CmakeScript::new(elements)
}
