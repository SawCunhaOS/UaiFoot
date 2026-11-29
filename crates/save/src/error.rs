//! Erro unico do crate.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum SaveError {
    #[error("save truncado")]
    Truncado,
    #[error("save excede o limite descomprimido: {declarado} de {limite} bytes")]
    LimiteExcedido { declarado: u64, limite: u64 },
    #[error("save corrompido: {0}")]
    Descompressao(#[from] lz4_flex::block::DecompressError),
    #[error("save invalido: {0}")]
    Postcard(#[from] postcard::Error),
    #[error("save invalido: sobram {0} bytes")]
    BytesSobrando(usize),
}
