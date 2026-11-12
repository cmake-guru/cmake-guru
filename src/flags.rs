use std::path::PathBuf;

xflags::xflags! {
    src "./src/flags.rs"

    cmd cmake-guru {
        default cmd lsp-server {

        }

        cmd check {
            required path: PathBuf
        }

        cmd lint {
            required path: PathBuf
        }

        optional -h, --version
    }
}

#[derive(Debug)]
pub struct CmakeGuru {
    pub subcommand: CmakeGuruCmd,
    pub version: bool,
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
    Check(Check),
    Lint(Lint),
}

#[derive(Debug)]
pub struct LspServer;

#[derive(Debug)]
pub struct Check {
    pub path: PathBuf,
}

#[derive(Debug)]
pub struct Lint {
    pub path: PathBuf,
}
