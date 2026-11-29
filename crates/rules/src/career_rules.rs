//! Regras da carreira do tecnico.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegrasCarreira {
    /// Confianca da diretoria na contratacao, 0..=100.
    pub confianca_inicial: u8,
}
