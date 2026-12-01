//! Erro unico do crate.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum SaveError {
    #[error("nao e um save .uaifoot")]
    MagicInvalido,
    #[error(
        "versao de formato incompativel: o save usa a {encontrada}, este jogo so le a {esperada}"
    )]
    VersaoIncompativel { encontrada: u32, esperada: u32 },
    #[error("save truncado")]
    Truncado,
    #[error("save excede o limite descomprimido: {declarado} de {limite} bytes")]
    LimiteExcedido { declarado: u64, limite: u64 },
    #[error("SaveSizeBudgetExceeded: o save tem {medido} bytes, o orcamento e {limite}")]
    SaveSizeBudgetExceeded { medido: u64, limite: u64 },
    #[error("save corrompido: {0}")]
    Decodificacao(String),
    #[error("save corrompido: o content_hash nao confere")]
    HashDivergente,
}

impl From<postcard::Error> for SaveError {
    fn from(error: postcard::Error) -> Self {
        match error {
            postcard::Error::DeserializeUnexpectedEnd => Self::Truncado,
            other => Self::Decodificacao(other.to_string()),
        }
    }
}
