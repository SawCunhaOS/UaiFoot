use serde::{Deserialize, Serialize};

use crate::{NameId, Slug};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Stadium {
    pub origem: Option<Slug>,
    pub nome: NameId,
    pub capacidade: u32,
}
