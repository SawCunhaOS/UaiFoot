//! Estado persistente do save: o `World` autossuficiente e o [`SimState`].
//!
//! Nada aqui depende do pack depois da criacao.
//!
//! # Dono de cada campo mutavel (AD-2)
//!
//! So [`apply`](crate::apply()) escreve. Cada campo mutavel tem um unico
//! [`Dono`]; os campos ausentes da tabela sao imutaveis depois da criacao. A
//! versao inspecionavel e [`Campo::dono`].
//!
//! | Campo                      | Dono                                              |
//! |----------------------------|---------------------------------------------------|
//! | `data`                     | fechamento do dia                                 |
//! | `ids`                      | alocacao em `apply`                               |
//! | `comandos_do_usuario`      | etapa `ComandosDoUsuario` (o `send` so enfileira) |
//! | `opcoes`                   | etapa `ComandosDoUsuario`                         |
//! | `dias_desde_autosave`      | fechamento do dia (o autosave do engine zera)     |
//! | `jogadores` (criacao)      | etapa `Club`                                      |
//! | `jogadores[].estado.moral` | etapa `Club` (so delta)                           |
//! | `estadios` (criacao)       | etapa `Club`                                      |
//! | `estadios[].capacidade`    | etapa `Club` (so delta)                           |
//! | `partidas[].resultado`     | etapa `MatchDay`                                  |

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uaifoot_rules::{Calendario, CompetitionDef, LawsDef, PlayerRulesDef, RuleSet};

use crate::entities::{Club, Coach, Nation, Player, Referee, Stadium};
use crate::{
    Arena, ClubId, CoachId, CompetitionId, CoreError, Date, FixedSaveOptions, Fixture, MatchId,
    NameTable, NationId, PlayerId, RefereeId, SaveOptions, Slug, StadiumId, Stage, UserCommand,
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
    /// Familiaridade, pesos por posicao, faixas de potencial e catalogo de
    /// caracteristicas, validos para o mundo inteiro.
    pub regras_jogadores: PlayerRulesDef,
    /// Todas as definicoes, de todas as faixas de temporada.
    pub competicoes: Arena<CompetitionId, Competition>,
    pub calendario: Calendario,
    pub selecoes: Arena<NationId, Nation>,
    pub estadios: Arena<StadiumId, Stadium>,
    pub clubes: Arena<ClubId, Club>,
    pub jogadores: Arena<PlayerId, Player>,
    pub tecnicos: Arena<CoachId, Coach>,
    pub arbitros: Arena<RefereeId, Referee>,
    /// Partidas marcadas, jogadas ou nao.
    pub partidas: Arena<MatchId, Fixture>,
    pub ids: IdCounters,
    /// Fila na ordem de envio, esvaziada na etapa `ComandosDoUsuario`.
    pub comandos_do_usuario: Vec<UserCommand>,
    /// Opcoes ajustaveis do save. Ficam no mundo para que so
    /// [`apply`](crate::apply()) as escreva.
    pub opcoes: SaveOptions,
    /// Dias fechados desde o ultimo autosave.
    pub dias_desde_autosave: u32,
}

impl World {
    /// Leis do Jogo da competicao: as do [`RuleSet`] que a sua definicao
    /// aponta. [`CoreError::NotFound`] se a competicao ou o conjunto faltar.
    pub fn leis(&self, comp: CompetitionId) -> Result<&LawsDef, CoreError> {
        let def = &self.competicoes.get(comp)?.def;
        let regras = self.regras.get(&def.regras).ok_or(CoreError::NotFound {
            kind: "RuleSet",
            // o conjunto so tem `id` textual: vai o da competicao que o aponta
            id: comp.0,
        })?;
        Ok(&regras.leis)
    }
}

/// Quem emite as escritas de um campo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dono {
    /// A propria alocacao de IDs dentro de `apply`.
    Alocacao,
    /// O ciclo, depois da ultima etapa do dia.
    Fechamento,
    Etapa(Stage),
}

/// Os campos mutaveis do [`World`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Campo {
    Data,
    Ids,
    ComandosDoUsuario,
    Opcoes,
    DiasDesdeAutosave,
    Jogadores,
    JogadorMoral,
    Estadios,
    EstadioCapacidade,
    PartidaResultado,
}

impl Campo {
    pub const ALL: [Self; 10] = [
        Self::Data,
        Self::Ids,
        Self::ComandosDoUsuario,
        Self::Opcoes,
        Self::DiasDesdeAutosave,
        Self::Jogadores,
        Self::JogadorMoral,
        Self::Estadios,
        Self::EstadioCapacidade,
        Self::PartidaResultado,
    ];

    /// O unico dono do campo; o `match` exaustivo impede campo sem dono.
    pub const fn dono(self) -> Dono {
        match self {
            Self::Data | Self::DiasDesdeAutosave => Dono::Fechamento,
            Self::Ids => Dono::Alocacao,
            Self::PartidaResultado => Dono::Etapa(Stage::MatchDay),
            Self::ComandosDoUsuario | Self::Opcoes => Dono::Etapa(Stage::ComandosDoUsuario),
            Self::Jogadores | Self::JogadorMoral | Self::Estadios | Self::EstadioCapacidade => {
                Dono::Etapa(Stage::Club)
            }
        }
    }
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

/// Tudo que influencia a simulacao (AD-9), e so isso: e o corpo do `.uaifoot`.
/// Indices derivados (o da [`NameTable`]) nao sao serializados; a leitura os
/// reconstroi em ordem de ID.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SimState {
    pub world: World,
    /// Fora do [`World`]: nenhum comando as alcanca.
    pub opcoes_fixas: FixedSaveOptions,
}
