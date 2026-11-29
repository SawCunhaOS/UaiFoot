//! Erro unico do crate.

use thiserror::Error;
use uaifoot_pack::PackError;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error(transparent)]
    Pack(#[from] PackError),
}
