use serde::{Deserialize, Serialize};

use crate::{NameId, NationId, Slug};

/// Arbitro.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Referee {
    pub origem: Option<Slug>,
    pub nome: NameId,
    /// Nacionalidade.
    pub pais: NationId,
}
