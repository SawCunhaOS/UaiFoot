//! Regras sobre clubes. A composicao minima do elenco e fixa no validador do
//! pack, nao aqui.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegrasClube {
    /// Limite de estrangeiros relacionados por partida.
    pub estrangeiros_por_partida: u8,
}
