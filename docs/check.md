---
icon: lucide/spell-check
title: Cmake-Guru semantic analysis
description: Guide to use semantic analysis check
---

CMake-Guru provides a `check` command that check for syntax and semantic errors.

## Using the `check` command

```
cmake-guru check <file_path>
```

There is no need for configuration to run the sema command,
all checks are enabled by default and they are inspired by Cmake source code
itself.

---

CMake-Guru provides a `verify` command that check for syntax and semantic errors and linting.

## Using the `verify` command

```
cmake-guru verify <file_path>
cmake-guru verify <file_path> <config_path>
```

!!! info

    Verify command is basicly combinting both `check` and `lint` commands
