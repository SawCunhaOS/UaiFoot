use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{ClubId, CoachId, Escalacao, NameId, NationId, PlayerId, Slug, StadiumId};

/// Cores no formato `#rrggbb`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cores {
    pub primaria: String,
    pub secundaria: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Uniforme {
    pub camisa: String,
    pub calcao: String,
    pub meiao: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Club {
    pub origem: Option<Slug>,
    pub nome: NameId,
    pub pais: NationId,
    pub estadio: StadiumId,
    pub cores: Cores,
    pub uniformes: Vec<Uniforme>,
    pub tecnico: CoachId,
    pub profissionais: Vec<PlayerId>,
    pub juniores: Vec<PlayerId>,
    /// A tatica definida pelo usuario; `None` = escalacao automatica.
    pub escalacao: Option<Escalacao>,
    /// Numero de camisa de quem tem um; sem repeticao no clube.
    pub numeracao: BTreeMap<PlayerId, u8>,
    /// UF, para o teto por estado nos grupos.
    pub estado: Option<String>,
    /// Regiao, para a formacao de grupos regionalizados.
    pub regiao: Option<String>,
    /// Ajuste do publico em pontos-base (`-10_000..=0`); so a torcida em
    /// protesto o reduz.
    pub fator_publico_bps: i32,
    /// A nacao de quem e a selecao; `None` nos clubes.
    pub selecao: Option<NationId>,
    /// Rivais declarados no pack (FR-44); o classico vale nos dois sentidos.
    #[serde(default)]
    pub rivais: Vec<ClubId>,
}
