//! Leis do jogo.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Leis {
    pub jogadores_em_campo: u8,
    pub substituicoes: u8,
    pub janelas_de_substituicao: u8,
    /// A opcao do save so liga o VAR onde ele esta disponivel.
    pub var_disponivel: bool,
}
