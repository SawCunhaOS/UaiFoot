//! Estado persistente do save: o `World` autossuficiente e o [`SimState`].
//!
//! Nada aqui depende do pack depois da criacao.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uaifoot_rules::{Calendario, CompetitionDef, RuleSet};

use crate::entities::{Club, Coach, Nation, Player, Referee, Stadium};
use crate::{
    Arena, ClubId, CoachId, CompetitionId, Date, FixedSaveOptions, NameTable, NationId, PlayerId,
    RefereeId, SaveOptions, Slug, StadiumId,
};

/// Uma competicao embutida no mundo. `def` referencia regras e clubes pelo
/// `id` textual ([`Club::origem`]).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Competition {
    pub origem: Option<Slug>,
    pub def: CompetitionDef,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub data: Date,
    pub nomes: NameTable,
    /// Por `id` textual de [`RuleSet`].
    pub regras: BTreeMap<String, RuleSet>,
    /// Todas as definicoes, de todas as faixas de temporada.
    pub competicoes: Arena<CompetitionId, Competition>,
    pub calendario: Calendario,
    pub selecoes: Arena<NationId, Nation>,
    pub estadios: Arena<StadiumId, Stadium>,
    pub clubes: Arena<ClubId, Club>,
    pub jogadores: Arena<PlayerId, Player>,
    pub tecnicos: Arena<CoachId, Coach>,
    pub arbitros: Arena<RefereeId, Referee>,
}

/// Proximo ID livre de cada tipo. So cresce: IDs nunca sao reutilizados.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct IdCounters {
    pub player: u32,
    pub club: u32,
    pub coach: u32,
    pub competition: u32,
    pub match_: u32,
    pub nation: u32,
    pub referee: u32,
    pub stadium: u32,
    pub contract: u32,
    pub inbox_item: u32,
}

/// Tudo que influencia a simulacao (AD-9).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SimState {
    pub world: World,
    pub opcoes_fixas: FixedSaveOptions,
    pub opcoes: SaveOptions,
    pub ids: IdCounters,
}
