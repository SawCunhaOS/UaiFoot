//! Views de tecnicos.

use uaifoot_core::rules::ReputacaoInicialRules;
use uaifoot_core::{FichaError, reputacao_inicial, validar_ficha};

use crate::FichaDto;

/// Reputacao inicial que o `new_game` daria a `ficha`, em pontos-base. Pura:
/// nao cria o mundo nem usa RNG; ficha invalida devolve o mesmo erro.
pub fn previsao_reputacao(
    ficha: &FichaDto,
    regras: &ReputacaoInicialRules,
) -> Result<u16, FichaError> {
    validar_ficha(ficha, regras)?;
    Ok(reputacao_inicial(ficha, regras))
}
