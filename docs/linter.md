---
icon: lucide/spell-check-2
title: Cmake-Guru linter
description: Guide config and use the linter
---

CMake-Guru provides a 'lint' command that diagnoses and suggest fixes
for typical errors, like style violations or bugs that can be deduced via static analysis.

## Using the lint command

```
cmake-guru lint <file_path>
cmake-guru lint <file_path> <config_path>
```

If the config path is not explicity provided, The lint command will search for `cmake-guru.toml` config file
if it exists in the project directory or parents directories to use it, if it not found, it will use the default lint config.

## Generate the default config

You can use the `dump-default-config` command to generate the config with defaults and you can modify the options values to match your favourite style.

```
cmake-guru dump-default-config
```

## Lint options

### Name case styling options

The value of name case styling option must be one of the following

| Name Style | Description                                                           |
| ---------- | --------------------------------------------------------------------- |
| `"ignore"` | :lucide-x: The default value and it used to disable the lint          |
| `"upper"`  | :lucide-case-upper: Check that all characters in name are upper case. |
| `"lower"`  | :lucide-case-lower: Check that all characters in name are lower case. |

Options

| Name                           | Description                                       | Default    |
| ------------------------------ | ------------------------------------------------- | ---------- |
| `command_invocation_name_case` | Check case style of command invokcation name      | `"ignore"` |
| `callable_argument_name_case`  | Check case style of function/macro parameter name | `"ignore"` |

---

### General options

- The value of general options is boolean type and can be true or false

| Name                                    | Description                                            | Default |
| --------------------------------------- | ------------------------------------------------------ | ------- |
| `empty_blocks`                          | Check for empty function/macro/block/loop              | true    |
| `use_non_target_directive`              | Check for using the non-target directive commands      | true    |
| `use_set_to_unset_variable`             | Check for using set command to unset variable          | true    |
| `missing_final_newline`                 | Check missing final new line at end of file            | true    |
| `multi_commands_on_same_line`           | Check for calling two or more commands on same line    | true    |
| `use_optional_argument_in_control_flow` | Check for using optional arg in control flow commands  | true    |
| `use_range_identifier_in_foreach`       | Check for using RANGE keyword as identifier in foreach | true    |
