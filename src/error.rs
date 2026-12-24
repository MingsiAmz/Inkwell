use std::{fmt::Display, path::{self, PathBuf}};

pub type SitegenResult<T> = Result<T, SitegenError>;

#[derive(Debug)]
pub enum SitegenError {
    Io {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    NotFound {
        path: std::path::PathBuf,
    },
    Frontmatter {
        path: std::path::PathBuf,
        message: String,
    },
    Render {
        path: std::path::PathBuf,
        message: String,
    },
    Plugin {
        name: String,
        message: String,
    },
    Cli {
        message: String,
    },
}

impl Display for SitegenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SitegenError::Io { path, source } => {
                write!(f, "io error path: {} source: {source}", path.display())
            }
            SitegenError::NotFound { path } => write!(f, "not found file {}", path.display()),
            SitegenError::Frontmatter { path, message } => {
                write!(f, "frontmatter error path: {} \n {message}", path.display())
            }
            SitegenError::Render { path, message } => {
                write!(f, "render error path: {} \n {message}", path.display())
            }
            SitegenError::Plugin { name, message } => write!(f, "plugin error {name} \n {message}"),
            SitegenError::Cli { message } => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for SitegenError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SitegenError::Io { path, source } => Some(source),
            _ => None,
        }
    }
}

impl From<std::io::Error> for SitegenError {
    fn from(value: std::io::Error) -> Self {
        SitegenError::Io { path: std::path::PathBuf::new(), source: value }
    }
}

