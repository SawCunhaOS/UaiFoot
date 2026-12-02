//! Selecoes nacionais.

pub mod competitions;
pub mod generation;

pub use competitions::{limite_de_trocas, register_national_teams, schedule_fifa_window_fixtures};
pub use generation::generate_foreign_based_players;
