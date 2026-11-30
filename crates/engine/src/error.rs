//! Erro unico do crate.

use thiserror::Error;
use uaifoot_core::CoreError;
use uaifoot_pack::PackError;
use uaifoot_save::SaveError;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("clube nao encontrado: {0:?}")]
    ClubNotFound(String),
    #[error(transparent)]
    Pack(#[from] PackError),
    #[error(transparent)]
    Save(#[from] SaveError),
    #[error(transparent)]
    Core(#[from] CoreError),
    #[error("replay: a entrada {indice} tem carimbo diferente do estado reproduzido")]
    ReplayForaDeOrdem { indice: usize },
    #[error("replay: a entrada {indice} foi recusada: {causa}")]
    ReplayEntrada {
        indice: usize,
        causa: Box<EngineError>,
    },
    #[error("replay: o content_hash reproduzido diverge do gravado no save")]
    ReplayDivergente,
    #[error("calibragem invalida: {0}")]
    CalibrationInvalid(String),
}
