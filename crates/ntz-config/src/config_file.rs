/// Metadata about the two kinds of Ntzshell configuration files.
///
/// Each variant knows its file name, its embedded default content, and
/// its scaffold template.
///
/// This was moved here from `ntz-utils` because it is config infrastructure,
/// not a general utility.
#[derive(Clone, Copy, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{}", self.name())]
pub enum ConfigFileKind {
    Config,
    Env,
}

impl ConfigFileKind {
    /// The compiled-in default content (evaluated before the user's file).
    pub const fn default(self) -> &'static str {
        match self {
            Self::Config => include_str!("../default_files/default_config.ntz"),
            Self::Env => include_str!("../default_files/default_env.ntz"),
        }
    }

    /// The scaffold content written when the file does not exist on first
    /// startup.
    pub const fn scaffold(self) -> &'static str {
        match self {
            Self::Config => include_str!("../default_files/scaffold_config.ntz"),
            Self::Env => include_str!("../default_files/scaffold_env.ntz"),
        }
    }

    /// The full doc-commented template written by `config ntz` / `config env`.
    pub const fn doc(self) -> &'static str {
        match self {
            Self::Config => include_str!("../default_files/doc_config.ntz"),
            Self::Env => include_str!("../default_files/doc_env.ntz"),
        }
    }

    /// Human-readable name: `"Config"` or `"Environment config"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Config => "Config",
            Self::Env => "Environment config",
        }
    }

    /// File name: `"config.ntz"` or `"env.ntz"`.
    pub const fn path(self) -> &'static str {
        match self {
            Self::Config => "config.ntz",
            Self::Env => "env.ntz",
        }
    }

    /// Compiled-in default file name: `"default_config.ntz"` or
    /// `"default_env.ntz"`.
    pub const fn default_path(self) -> &'static str {
        match self {
            Self::Config => "default_config.ntz",
            Self::Env => "default_env.ntz",
        }
    }
}
