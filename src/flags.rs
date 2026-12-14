use std::path::PathBuf;

xflags::xflags! {
    src "./src/flags.rs"

    cmd cmake-guru {
        /// Start the language server protocol (LSP).
        default cmd lsp-server {
            /// Enable linter on language server protocol.
            optional --enable-linter enable_linter: bool
        }

        /// Check semantic analysis of Cmake file.
        cmd check {
            /// Path of Cmake file to check it.
            required path: PathBuf
        }

        /// Check and Lint Cmake file.
        cmd verify {
            /// Path of Cmake file to verify it.
            required path: PathBuf

            /// Path of Cmake Guru config file.
            optional --config config: PathBuf
        }

        /// Lint Cmake file.
        cmd lint {
            /// Path of Cmake file to lint it.
            required path: PathBuf

            /// Path of Cmake Guru config file.
            optional --config config: PathBuf
        }

        /// Print the Cmake-guru default config in `cmake-guru.toml`.
        cmd dump-default-config {}

        /// Print Cmake Guru version
        cmd version {}
    }
}

#[derive(Debug)]
pub struct CmakeGuru {
    pub subcommand: CmakeGuruCmd,
}

impl CmakeGuru {
    #[allow(dead_code)]
    pub fn from_env_or_exit() -> Self {
        Self::from_env_or_exit_()
    }

    #[allow(dead_code)]
    pub fn from_env() -> xflags::Result<Self> {
        Self::from_env_()
    }

    #[allow(dead_code)]
    pub fn from_vec(args: Vec<std::ffi::OsString>) -> xflags::Result<Self> {
        Self::from_vec_(args)
    }
}

#[derive(Debug)]
pub enum CmakeGuruCmd {
    LspServer(LspServer),
    Verify(Verify),
    Check(Check),
    Lint(Lint),
    DumpDefaultConfig(DumpDefaultConfig),
    Version(Version),
}

#[derive(Debug)]
pub struct LspServer {
    pub enable_linter: Option<bool>,
}

#[derive(Debug)]
pub struct Verify {
    pub path: PathBuf,
    pub config: Option<PathBuf>,
}

#[derive(Debug)]
pub struct Check {
    pub path: PathBuf,
}

#[derive(Debug)]
pub struct Lint {
    pub path: PathBuf,
    pub config: Option<PathBuf>,
}

#[derive(Debug)]
pub struct DumpDefaultConfig;

#[derive(Debug)]
pub struct Version;
