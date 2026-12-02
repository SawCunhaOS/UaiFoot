use serde::{Deserialize, Serialize};

use crate::{Cores, NameId, NationId, Slug};

/// Confederacao continental da selecao.
// INVARIANTE: variante nova vai no fim (o serde grava a posicao).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Confederation {
    Conmebol,
    Uefa,
    Concacaf,
    Caf,
    Afc,
    Ofc,
}

/// Um pais e sua selecao.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Nation {
    pub origem: Option<Slug>,
    pub nome: NameId,
    pub cores: Cores,
    /// Forca da selecao, `1..=100`; 0 = pack sem definicao de geracao.
    pub forca: u8,
    pub confederacao: Option<Confederation>,
}

/// Definicao de uma nacao para gerar atletas no exterior (vem do pack).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NationDef {
    pub nacao: NationId,
    /// `1..=100`.
    pub forca: u8,
    pub nomes: Vec<String>,
    pub sobrenomes: Vec<String>,
}
