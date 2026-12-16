//! Erro unico do crate.

use thiserror::Error;
use uaifoot_core::{CoreError, InboxItemId};
use uaifoot_pack::PackError;
use uaifoot_save::SaveError;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("jogador nao encontrado: {0}")]
    NotFound(String),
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
    /// O desfazer de um passo que falhou nao fechou pelo replay: a sessao
    /// voltou ao estado do ultimo save, com o log vazio.
    #[error("o desfazer falhou e a sessao voltou ao ultimo save: {0}")]
    DesfazerPeloSave(Box<EngineError>),
    #[error("avanco bloqueado por itens urgentes da caixa de entrada: {0:?}")]
    Bloqueado(Vec<InboxItemId>),
    #[error("estado invalido para a consulta: {0}")]
    InvalidState(String),
    #[error("ha uma partida aberta")]
    MatchInProgress,
    #[error("nao ha partida aberta")]
    NoOpenMatch,
    #[error("escalacao invalida para o apito: {0}")]
    InvalidLineup(&'static str),
    #[error("tatica invalida: {0}")]
    TaticaInvalida(String),
    #[error("calibragem invalida: {0}")]
    CalibrationInvalid(String),
}
