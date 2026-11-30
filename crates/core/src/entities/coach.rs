use serde::{Deserialize, Serialize};

use crate::{NameId, NationId, Slug};

/// Tecnico.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Coach {
    pub origem: Option<Slug>,
    pub nome: NameId,
    /// Nacionalidade.
    pub pais: NationId,
    /// Atributo Tatica, `1..=20`: amplia o bonus de encaixe das formacoes.
    pub tatica: u8,
}
