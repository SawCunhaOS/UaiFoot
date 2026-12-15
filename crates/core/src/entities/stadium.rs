use serde::{Deserialize, Serialize};

use crate::{NameId, Slug};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Stadium {
    pub origem: Option<Slug>,
    pub nome: NameId,
    pub capacidade: u32,
    /// Story 12.3: altitude do estádio, em metros.
    #[serde(default)]
    pub altitude_m: u16,
}
