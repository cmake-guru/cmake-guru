use std::collections::HashMap;
use std::process::Command;
use std::sync::LazyLock;

const CMAKE_HELP_MODULES_SUBCOMMAND: &str = "--help-modules";
const CMAKE_HELP_COMMANDS_SUBCOMMAND: &str = "--help-commands";
const CMAKE_HELP_VARIABLES_SUBCOMMAND: &str = "--help-variables";
const CMAKE_HELP_POLICIES_SUBCOMMAND: &str = "--help-policies";

#[derive(Debug)]
pub struct CmakeDocument {
    label: String,
    documents: String,
}

impl CmakeDocument {
    pub fn new(label: impl Into<String>, documents: impl Into<String>) -> CmakeDocument {
        CmakeDocument { label: label.into(), documents: documents.into() }
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn documents(&self) -> &str {
        &self.documents
    }
}

pub static CMAKE_BUILTIN_MODULES: LazyLock<HashMap<String, CmakeDocument>> =
    LazyLock::new(collect_cmake_builtin_modules_docs);

pub static CMAKE_BUILTIN_COMMANDS: LazyLock<HashMap<String, CmakeDocument>> =
    LazyLock::new(collect_cmake_builtin_commands_docs);

pub static CMAKE_BUILTIN_VARIABLES: LazyLock<HashMap<String, CmakeDocument>> =
    LazyLock::new(collect_cmake_builtin_variables_docs);

pub static CMAKE_BUILTIN_POLICIES: LazyLock<HashMap<String, CmakeDocument>> =
    LazyLock::new(collect_cmake_builtin_policies_docs);

pub fn initalize_cmake_builtin_documents() {
    #[allow(clippy::redundant_closure)]
    std::thread::scope(|s| {
        s.spawn(|| initalize_cmake_builtin_modules());
        s.spawn(|| initalize_cmake_builtin_commands());
        s.spawn(|| initalize_cmake_builtin_variables());
        s.spawn(|| initalize_cmake_builtin_policies());
    });
}

fn initalize_cmake_builtin_modules() {
    let _ = &*CMAKE_BUILTIN_MODULES;
}

fn initalize_cmake_builtin_commands() {
    let _ = &*CMAKE_BUILTIN_COMMANDS;
}

fn initalize_cmake_builtin_variables() {
    let _ = &*CMAKE_BUILTIN_VARIABLES;
}

fn initalize_cmake_builtin_policies() {
    let _ = &*CMAKE_BUILTIN_POLICIES;
}

fn collect_cmake_documents(kind: &str) -> HashMap<String, CmakeDocument> {
    if let Ok(output) = Command::new("cmake").arg(kind).output() {
        let content = String::from_utf8_lossy(&output.stdout).to_string();
        return parse_cmake_documents(content);
    }
    HashMap::new()
}

fn collect_cmake_builtin_modules_docs() -> HashMap<String, CmakeDocument> {
    if cfg!(test) {
        let mut docs: HashMap<String, CmakeDocument> = HashMap::new();
        docs.insert(
            "AndroidTestUtilities".to_string().to_lowercase(),
            CmakeDocument::new(
                "AndroidTestUtilities",
                "Create a test that automatically loads specified data onto an Android device",
            ),
        );
        return docs;
    }

    collect_cmake_documents(CMAKE_HELP_MODULES_SUBCOMMAND)
}

fn collect_cmake_builtin_commands_docs() -> HashMap<String, CmakeDocument> {
    if cfg!(test) {
        let mut docs: HashMap<String, CmakeDocument> = HashMap::new();
        docs.insert(
            "cmake_policy".to_string(),
            CmakeDocument::new("cmake_policy", "Manage CMake Policy settings"),
        );
        return docs;
    }

    collect_cmake_documents(CMAKE_HELP_COMMANDS_SUBCOMMAND)
}

fn collect_cmake_builtin_variables_docs() -> HashMap<String, CmakeDocument> {
    if cfg!(test) {
        let mut docs: HashMap<String, CmakeDocument> = HashMap::new();
        docs.insert(
            "CMAKE_CURRENT_FUNCTION".to_string().to_lowercase(),
            CmakeDocument::new(
                "CMAKE_CURRENT_FUNCTION",
                "holds the name of the currently executing function",
            ),
        );
        return docs;
    }

    collect_cmake_documents(CMAKE_HELP_VARIABLES_SUBCOMMAND)
}

fn collect_cmake_builtin_policies_docs() -> HashMap<String, CmakeDocument> {
    if cfg!(test) {
        let mut docs: HashMap<String, CmakeDocument> = HashMap::new();
        docs.insert(
            "CMP0180".to_lowercase().to_string(),
            CmakeDocument::new(
                "CMP0180",
                "``project()`` always sets ``<PROJECT-NAME>_*`` as normal variables",
            ),
        );
        return docs;
    }

    collect_cmake_documents(CMAKE_HELP_POLICIES_SUBCOMMAND)
}

fn parse_cmake_documents(content: String) -> HashMap<String, CmakeDocument> {
    let mut compontents: HashMap<String, CmakeDocument> = HashMap::new();

    let mut lines = content.lines().peekable();
    let mut current_header = String::new();
    let mut current_desc = String::new();

    let mut start_parsing_component_docs = false;
    let mut skip_next_line = false;

    while let Some(current_line) = lines.next() {
        if skip_next_line {
            skip_next_line = false;
            continue;
        }

        if let Some(next_line) = lines.peek() {
            let next_line_len = next_line.len();
            if next_line_len != 0 {
                // Start of section document
                if next_line.eq(&"=".repeat(next_line_len)) {
                    if start_parsing_component_docs
                        && !current_header.is_empty()
                        && !current_desc.is_empty()
                    {
                        compontents.insert(
                            current_header.to_string().to_lowercase(),
                            CmakeDocument::new(current_header, current_desc),
                        );

                        current_header = String::new();
                        current_desc = String::new();
                    }
                    skip_next_line = true;
                    continue;
                }

                // Start of component document
                if next_line.eq(&"-".repeat(next_line_len)) {
                    if start_parsing_component_docs
                        && !current_header.is_empty()
                        && !current_desc.is_empty()
                    {
                        compontents.insert(
                            current_header.to_string().to_lowercase(),
                            CmakeDocument::new(current_header, current_desc),
                        );
                    }

                    current_header = current_line.to_string();
                    current_desc = String::new();

                    skip_next_line = true;
                    start_parsing_component_docs = true;
                    continue;
                }

                if skip_next_line {
                    skip_next_line = false;
                    continue;
                }

                // Appent to the current component documents
                current_desc.push_str(current_line);
                current_desc.push('\n');
                continue;
            }

            current_desc.push_str(current_line);
            current_desc.push('\n');
        }
    }

    compontents
}
