pub mod config;
pub mod error;
pub mod runtime;

use error::Result;

pub async fn run() -> Result<()> {
    Err("not implemented".into())
}

#[cfg(test)]
pub(crate) static INIT: std::sync::Once = std::sync::Once::new();
