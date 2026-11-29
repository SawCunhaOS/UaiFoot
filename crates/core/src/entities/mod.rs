//! Entidades do mundo. Relacoes sao IDs; `origem` e o `id` textual do pack
//! (`None` para entidades geradas pelo jogo).

pub mod club;
pub mod coach;
pub mod nation;
pub mod player;
pub mod referee;
pub mod stadium;

pub use club::{Club, Cores, Uniforme};
pub use coach::Coach;
pub use nation::Nation;
pub use player::{Player, Setor};
pub use referee::Referee;
pub use stadium::Stadium;
