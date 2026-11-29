//! Politica de versao do formato. Nos `0.x` nao ha migracao: so a versao atual
//! e lida. As migracoes entram no `1.0.0`.

use crate::{FORMAT_VERSION, SaveError};

pub fn checar_versao(versao: u32) -> Result<(), SaveError> {
    if versao != FORMAT_VERSION {
        return Err(SaveError::VersaoIncompativel {
            encontrada: versao,
            esperada: FORMAT_VERSION,
        });
    }
    Ok(())
}
