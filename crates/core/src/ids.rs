//! Identificadores fortemente tipados: um ID nao serve na arena de outro tipo.

use serde::{Deserialize, Serialize};

/// Chave de uma [`Arena`](crate::Arena).
pub trait EntityId: Copy + Ord {
    /// Nome do tipo, usado nas mensagens de erro.
    const KIND: &'static str;
    /// Valor numerico do ID.
    fn raw(self) -> u32;
}

macro_rules! newtype_id {
    ($($(#[$doc:meta])* $name:ident),+ $(,)?) => {$(
        $(#[$doc])*
        #[derive(
            Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize,
        )]
        pub struct $name(pub u32);
    )+};
}

macro_rules! entity_ids {
    ($($name:ident),+ $(,)?) => {$(
        newtype_id!($name);

        impl EntityId for $name {
            const KIND: &'static str = stringify!($name);
            fn raw(self) -> u32 {
                self.0
            }
        }
    )+};
}

entity_ids!(
    PlayerId,
    ClubId,
    CoachId,
    CompetitionId,
    MatchId,
    NationId,
    RefereeId,
    ContractId,
    InboxItemId,
    StadiumId,
);

newtype_id!(
    /// Referencia provisoria a uma entidade criada no mesmo lote de comandos;
    /// nao e chave de arena.
    TmpRef,
);
