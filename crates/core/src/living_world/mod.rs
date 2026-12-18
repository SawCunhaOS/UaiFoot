//! O que acontece com os atletas alem do placar.

pub mod aging;
pub mod injuries;
pub mod peneira;
pub mod recovery;

pub use injuries::{Entrada, Lesao, queda_condicao, sortear_lesao};
pub use recovery::{DailyRecovery, PostMatchRecovery};
