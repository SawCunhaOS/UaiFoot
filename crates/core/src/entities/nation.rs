use serde::{Deserialize, Serialize};

use crate::{Cores, NameId, Slug};

/// Um pais e sua selecao.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Nation {
    pub origem: Option<Slug>,
    pub nome: NameId,
    pub cores: Cores,
}
