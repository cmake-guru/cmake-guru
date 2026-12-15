use std::collections::HashMap;
use std::sync::LazyLock;

pub static CMAKE_BUILTIN_VARIABLES: LazyLock<HashMap<String, String>> =
    LazyLock::new(init_cmake_builtin_variables_table);

fn init_cmake_builtin_variables_table() -> HashMap<String, String> {
    let mut table: HashMap<String, String> = HashMap::new();
    table.insert(
        "CMAKE_CURRENT_FUNCTION".into(),
        "holds the name of the currently executing function".into(),
    );
    table
}

pub static CMAKE_BUILTIN_POLICIES: LazyLock<HashMap<String, String>> =
    LazyLock::new(init_cmake_builtin_policies_table);

fn init_cmake_builtin_policies_table() -> HashMap<String, String> {
    let mut table: HashMap<String, String> = HashMap::new();
    table.insert(
        "CMP0180".into(),
        "``project()`` always sets ``<PROJECT-NAME>_*`` as normal variables".into(),
    );
    table
}
