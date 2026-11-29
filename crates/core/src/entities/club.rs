use serde::{Deserialize, Serialize};

use crate::{CoachId, NameId, NationId, PlayerId, Slug, StadiumId};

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
}
