use btparse::deserialize;
use std::backtrace::Backtrace;
use std::borrow::Cow;
use std::fmt::{Display, Formatter};
use std::path::Path;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Message {
        message: Cow<'static, str>,
        #[cfg(debug_assertions)]
        backtrace: Backtrace,
    },
    Wrapped {
        error: Box<dyn std::error::Error + Send + Sync>,
        #[cfg(debug_assertions)]
        backtrace: Backtrace,
    },
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Wrapped { error, .. } => Some(error.as_ref()),
            _ => None,
        }
    }
}

impl From<&'static str> for Error {
    fn from(it: &'static str) -> Self {
        Self::Message {
            message: Cow::Borrowed(it),
            #[cfg(debug_assertions)]
            backtrace: Backtrace::capture(),
        }
    }
}

impl From<String> for Error {
    fn from(it: String) -> Self {
        Self::Message {
            message: Cow::Owned(it),
            #[cfg(debug_assertions)]
            backtrace: Backtrace::capture(),
        }
    }
}

impl From<Box<dyn std::error::Error + Send + Sync>> for Error {
    fn from(it: Box<dyn std::error::Error + Send + Sync>) -> Self {
        Self::Wrapped {
            error: it,
            #[cfg(debug_assertions)]
            backtrace: Backtrace::capture(),
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        #[cfg(debug_assertions)]
        match self {
            Error::Message { message, backtrace } => {
                write!(f, "{message}\n")?;
                format_backtrace(f, backtrace)
            }
            Error::Wrapped { error, backtrace } => {
                write!(f, "{error}\n")?;
                format_backtrace(f, backtrace)
            }
        }
        #[cfg(not(debug_assertions))]
        match self {
            Error::Message { message, .. } => {
                write!(f, "{message}")
            }
            Error::Wrapped { error, .. } => write!(f, "{error}"),
        }
    }
}

#[cfg(debug_assertions)]
fn format_backtrace(f: &mut Formatter<'_>, backtrace: &Backtrace) -> std::fmt::Result {
    if let Ok(backtrace) = deserialize(backtrace) {
        let package = env!("CARGO_PKG_NAME");
        let main = format!("{package}::main");
        for frame in backtrace.frames {
            let func = frame.function;
            if func.starts_with("std::backtrace") || func.starts_with("tokio::") {
                continue;
            }
            write!(f, "        at {}", func)?;
            if let Some(path) = frame.file.as_ref().map(|it| Path::new(it))
                && let Some(filename) = path.file_name().and_then(|it| it.to_str())
            {
                if let Some(line) = frame.line {
                    write!(f, "({filename}:{line})")?;
                } else {
                    write!(f, "({filename})")?;
                }
            }
            write!(f, "\n")?;
            if func == main {
                break;
            }
        }
        Ok(())
    } else {
        write!(f, "{backtrace}")
    }
}
