//! Projecoes somente leitura do [`World`](uaifoot_core::World).

pub mod player;
pub mod tactics;

pub use player::player_view;
pub use tactics::{TacticsView, TitularView, tactics_view};
