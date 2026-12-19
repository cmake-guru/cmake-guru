use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

impl<'a> Sema<'a> {
    pub(crate) fn check_foreach_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.args_count();

        // foreach() <- missing loop_var
        if argc == 0 {
            let message = "missing loop variable as first argument";
            diagnostics.push(Diagnostic::simple(message, command.name().text_range()));
            return;
        }

        // foreach(<IDENT>) <- missing range, lists or items
        if argc == 1 {
            let message = "missing range, lists or items after loop variable";
            diagnostics.push(Diagnostic::simple(message, command.name().text_range()));
            return;
        }

        if let Some(second_argument) = command.args().nth(1)
            && second_argument.text() == "RANGE"
        {
            let range_argc = command.args_count() - 2;
            let (start, stop, step) = match range_argc {
                0 => {
                    let message = "missing specifications after `RANGE` keyword";
                    diagnostics.push(Diagnostic::simple(message, second_argument.text_range()));
                    return;
                }
                1 => {
                    // foreach(<loop_var> RANGE <stop>)
                    let stop = try_parse_int(command, "stop", 2, diagnostics).0;
                    let step = if 0 > stop { -1 } else { 1 };
                    (0, stop, step)
                }
                2 => {
                    // foreach(<loop_var> RANGE <start> <stop>)
                    let start = try_parse_int(command, "start", 2, diagnostics).0;
                    let stop = try_parse_int(command, "stop", 3, diagnostics).0;
                    let step = if start > stop { -1 } else { 1 };
                    (start, stop, step)
                }
                3 => {
                    // foreach(<loop_var> RANGE <start> <stop> <step>)
                    let start = try_parse_int(command, "start", 2, diagnostics).0;
                    let stop = try_parse_int(command, "stop", 3, diagnostics).0;
                    let (step, error) = try_parse_int(command, "step", 4, diagnostics);
                    if error {
                        return;
                    }
                    (start, stop, step)
                }
                _ => {
                    let message = "foreach `RANGE` expects <stop> or <start> <stop> [<step>]";
                    diagnostics.push(Diagnostic::simple(message, second_argument.text_range()));
                    return;
                }
            };

            if (start > stop && step > 0) || (start < stop && step < 0) || step == 0 {
                let message = format!(
                    "called with incorrect range specification: start: {}, stop: {}, step: {}.",
                    start, stop, step
                );
                diagnostics.push(Diagnostic::simple(message, second_argument.text_range()));
            }
        }
    }
}

fn try_parse_int(
    command: &CmakeCommand,
    field_name: &str,
    arg_idx: usize,
    diagnostics: &mut Vec<Diagnostic>,
) -> (i32, bool) {
    if let Some(argument) = command.args().nth(arg_idx) {
        match argument.text().parse::<i32>() {
            Ok(value) => return (value, false),
            Err(_) => {
                let message =
                    format!("expected a valid integer value for the range {} argument", field_name);
                diagnostics.push(Diagnostic::simple(message, argument.text_range()));
            }
        };
    }
    (0, true)
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_missing_loop_var() {
        let inputs = vec!["foreach() endforeach()"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message = "missing loop variable as first argument";
            assert!(sema_diags[0].message().contains(expected_message));
        }
    }

    #[test]
    fn test_missing_loop_collections() {
        let inputs = vec!["foreach(i) endforeach()"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message = "missing range, lists or items after loop variable";
            assert!(sema_diags[0].message().contains(expected_message));
        }
    }

    #[test]
    fn test_missing_loop_range_collections() {
        let inputs = vec!["foreach(i RANGE) endforeach()"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message = "missing specifications after `RANGE` keyword";
            assert!(sema_diags[0].message().contains(expected_message));
        }
    }

    #[test]
    fn test_invalid_foreach_range_values() {
        let inputs = vec![
            "foreach(1 RANGE 10 2 1) endforeach()",
            "foreach(1 RANGE 0 10 -1) endforeach()",
            "foreach(1 RANGE 1 2 0) endforeach()",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message = "called with incorrect range specification: start";
            assert!(sema_diags[0].message().contains(expected_message));
        }
    }

    #[test]
    fn test_invalid_foreach_range_extra_args() {
        let inputs = vec![
            "foreach(1 RANGE 0 10 1 2) endforeach()",
            "foreach(1 RANGE 0 10 1 A) endforeach()",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message = "foreach `RANGE` expects <stop> or <start> <stop> [<step>]";
            assert_str_eq!(sema_diags[0].message(), expected_message);
        }
    }

    #[test]
    fn test_invalid_foreach_range_stop() {
        let inputs = vec!["foreach(1 RANGE a) endforeach()", "foreach(1 RANGE 1 a) endforeach()"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message = "expected a valid integer value for the range stop argument";
            assert_str_eq!(sema_diags[0].message(), expected_message);
        }
    }

    #[test]
    fn test_invalid_foreach_range_step() {
        let inputs = vec!["foreach(1 RANGE 1 2 a) endforeach()"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message = "expected a valid integer value for the range step argument";
            assert_str_eq!(sema_diags[0].message(), expected_message);
        }
    }
}
