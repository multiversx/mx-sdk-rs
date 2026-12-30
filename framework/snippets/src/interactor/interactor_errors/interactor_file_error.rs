use std::{error::Error, fmt, io, path::PathBuf};

/// A file the interactor reads or writes could not be used:
/// the config file, `state.toml`, the chain simulator set-state file.
pub enum FileError {
    /// The file exists, or is expected to, but could not be read.
    Read { path: PathBuf, source: io::Error },

    /// The file was read, but its content is not valid.
    Parse {
        path: PathBuf,
        source: Box<dyn Error + Send + Sync>,
    },

    /// The file could not be written.
    Write { path: PathBuf, source: io::Error },
}

impl FileError {
    pub fn path(&self) -> &PathBuf {
        match self {
            FileError::Read { path, .. }
            | FileError::Parse { path, .. }
            | FileError::Write { path, .. } => path,
        }
    }
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileError::Read { path, source } => {
                write!(f, "cannot read {}: {source}", path.display())
            }
            FileError::Parse { path, source } => {
                write!(f, "cannot parse {}: {source}", path.display())
            }
            FileError::Write { path, source } => {
                write!(f, "cannot write {}: {source}", path.display())
            }
        }
    }
}

/// Same as `Display`, so that `unwrap()` and a `main` returning the error print the message.
impl fmt::Debug for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Error for FileError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            FileError::Read { source, .. } | FileError::Write { source, .. } => Some(source),
            FileError::Parse { source, .. } => Some(source.as_ref()),
        }
    }
}
