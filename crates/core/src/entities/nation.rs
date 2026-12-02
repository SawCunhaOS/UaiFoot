use serde::{Deserialize, Serialize};

use crate::{Cores, Date, NameId, NationId, Slug};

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

/// Por que o cargo de uma selecao vagou. Variante nova vai no fim (o serde
/// grava a posicao).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum VacancyReason {
    /// O tecnico foi demitido.
    Demissao,
    /// O tecnico pediu para sair.
    Saida,
    /// O contrato acabou no fim do ciclo de Copa.
    FimDeCiclo,
}

/// Cargo vago: desde quando e por que.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct NationalVacancy {
    pub desde: Date,
    pub motivo: VacancyReason,
}

/// Resfriamento de uma selecao apos o usuario recusar o convite: ate `until`,
/// a chance de novo convite cai `penalty_bps`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct NationalCooldown {
    pub nation: NationId,
    pub until: Date,
    pub penalty_bps: u16,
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
    /// `Some` enquanto o cargo esta vago; so a `Career` o muda. O tecnico atual
    /// e o do [`Club`](crate::Club) com `selecao` igual a esta nacao.
    pub vaga: Option<NationalVacancy>,
    /// Ultima recusa do usuario; vale ate `until`.
    pub resfriamento: Option<NationalCooldown>,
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
