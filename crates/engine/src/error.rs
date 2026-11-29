//! Erro unico do crate.

use thiserror::Error;
use uaifoot_core::CoreError;
use uaifoot_pack::PackError;
use uaifoot_save::SaveError;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error(transparent)]
    Pack(#[from] PackError),
    #[error(transparent)]
    Save(#[from] SaveError),
    #[error(transparent)]
    Core(#[from] CoreError),
}
