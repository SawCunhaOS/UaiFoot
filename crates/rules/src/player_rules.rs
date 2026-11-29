//! Regras sobre jogadores.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegrasJogador {
    pub idade_maxima_junior: u8,
}
