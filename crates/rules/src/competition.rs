//! Definicoes declarativas de competicoes e calendario.

use serde::{Deserialize, Serialize};

/// Uma competicao (`competicoes/<id>.ron`). As fases entram com o motor de
/// competicoes.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompetitionDef {
    pub id: String,
    pub nome: String,
    /// `id` do [`RuleSet`](crate::RuleSet).
    pub regras: String,
    /// `id`s dos clubes participantes.
    pub participantes: Vec<String>,
    /// Primeira temporada em que a definicao vale.
    pub valid_from: u16,
    /// Ultima temporada; `None` = sem fim.
    pub valid_until: Option<u16>,
    /// A competicao tem estrutura de VAR; sem isto a opcao do save nao o liga.
    #[serde(default)]
    pub var_disponivel: bool,
    /// Estado do VAR quando o save nao diz nada.
    #[serde(default)]
    pub var_padrao_ativo: bool,
    /// So se aplica com o VAR efetivo ligado.
    #[serde(default)]
    pub impedimento_semiautomatico: bool,
    /// So se aplica com o VAR efetivo ligado.
    #[serde(default)]
    pub var_revisa_escanteio: bool,
}

/// Competicoes disputadas (`calendario.ron`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calendario {
    /// `id`s de [`CompetitionDef`].
    pub competicoes: Vec<String>,
    /// Dia em que a temporada vira; `None` = sem virada.
    #[serde(default)]
    pub virada: Option<DiaDoAno>,
}

/// Um dia que existe todo ano (29/02 e recusado por `pack validate`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiaDoAno {
    pub mes: u8,
    pub dia: u8,
}
