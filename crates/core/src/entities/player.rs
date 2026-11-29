use serde::{Deserialize, Serialize};

use crate::{Date, NameId, NationId, Slug};

/// Setor de campo. Os nomes serde sao os usados nos fontes do pack.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Setor {
    #[serde(rename = "GOL")]
    Goleiro,
    #[serde(rename = "DEF")]
    Defesa,
    #[serde(rename = "MEI")]
    Meio,
    #[serde(rename = "ATA")]
    Ataque,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub origem: Option<Slug>,
    pub nome: NameId,
    /// Nacionalidade.
    pub pais: NationId,
    pub nascimento: Date,
    pub posicao: Setor,
    /// 1..=99; o valor inicial vem da seed.
    pub moral: u8,
}
