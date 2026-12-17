//! Selecoes nacionais.

pub mod appointment;
pub mod callup;
pub mod competitions;
pub mod generation;
pub mod ligas_estrangeiras;
pub mod ranking;

pub use appointment::run_national_appointments;
pub use callup::{
    CallupAssignment, OPCAO_CONVOCAR, comandos_convocar, comandos_de_convocacao, melhor_lista,
    validate_callup_list,
};
pub use competitions::{limite_de_trocas, register_national_teams, schedule_fifa_window_fixtures};
pub use generation::{generate_foreign_based_players, generate_foreign_clubs};
pub use ligas_estrangeiras::{DIVISAO_LIGA_PROPRIA, criar_ligas_estrangeiras};
pub use ranking::{PosicaoRanking, ranking_selecoes};
