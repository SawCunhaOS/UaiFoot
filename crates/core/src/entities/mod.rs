//! Entidades do mundo. Relacoes sao IDs; `origem` e o `id` textual do pack
//! (`None` para entidades geradas pelo jogo).

pub mod club;
pub mod coach;
pub mod contract;
pub mod nation;
pub mod player;
pub mod referee;
pub mod stadium;

pub use club::{Club, Cores, Uniforme};
pub use coach::{
    AtributosTecnico, Coach, Controle, DesempenhoTemporada, Ficha, LIDERANCA_INICIAL, Licenca,
    NivelPassado, PassadoAtleta, Pretensoes, RankingTecnico, TituloTecnico,
};
pub use contract::{BoardPressureState, Contract, EmployerKind, Termos};
pub use nation::{
    Confederation, Nation, NationDef, NationalCooldown, NationalVacancy, VacancyReason,
};
pub use player::{
    Attributes, GoalkeeperAttrs, MAX_HISTORICO_NOTAS, MAX_JANELA_FORMA, MentalAttrs, PhysicalAttrs,
    Player, PlayerState, SeasonRatingStats, Setor, TechnicalAttrs, forca_efetiva_posicao,
};
pub use referee::{Referee, VarEfetivo, escalar_arbitro, var_efetivo};
pub use stadium::Stadium;
