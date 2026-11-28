use std::collections::HashSet;

use crate::scope::Signature;
use crate::scope::SignatureKind;
use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

impl<'a> Sema<'a> {
    pub(crate) fn check_callable_command(
        &mut self,
        command: &CmakeCommand,
        kind: SignatureKind,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.args_count();
        if argc < 1 {
            let message = format!("{} is defined without a name", kind);
            diagnostics.push(Diagnostic::simple(message, command.text_range()));
            return;
        }

        let callable_name = command.first_arg().unwrap().name_str().unwrap().to_lowercase();
        if is_control_flow_command_name(&callable_name) {
            let message =
                format!("Built-in flow control command `{}` cannot be overridden.", callable_name);
            diagnostics
                .push(Diagnostic::simple(message, command.first_arg().unwrap().text_range()));
        }

        let mut visisted_params: HashSet<String> = HashSet::new();
        for arg in command.args().skip(1) {
            if let Some(arg_name) = arg.name_str()
                && !visisted_params.insert(arg_name.clone())
            {
                let message = format!(
                    "parameter `{}` is bound more than once in this parameter list",
                    arg_name
                );
                diagnostics.push(Diagnostic::simple(message, arg.text_range()));
            }
        }

        let signature = Signature::new(kind, argc - 1);
        self.scope_context.add_signature(callable_name, signature);
    }
}

#[inline]
fn is_control_flow_command_name(name: &str) -> bool {
    matches!(
        name,
        "break"
            | "continue"
            | "foreach"
            | "function"
            | "if"
            | "macro"
            | "return"
            | "while"
            | "block"
    )
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_invalid_function_command() {
        let inputs = vec!["function() endfunction()"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert_str_eq!(sema_diags[0].message(), "Function is defined without a name");
        }
    }

    #[test]
    fn test_invalid_macro_command() {
        let inputs = vec!["macro() endmacro()"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert_str_eq!(sema_diags[0].message(), "Macro is defined without a name");
        }
    }

    #[test]
    fn test_invalid_callable_name() {
        let inputs = vec!["function(break) endfunction()", "macro(break) endmacro()"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Built-in flow control command `break` cannot be overridden.";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }

    #[test]
    fn test_multi_parameters_with_same_name() {
        let inputs = vec![
            "function(foo a a) endfunction()",
            "function(foo a a b) endfunction()",
            "macro(foo a a) endmacro()",
            "macro(foo a a b) endmacro()",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "parameter `a` is bound more than once in this parameter list";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
