//! Eventos estruturados do dia: so tipos, IDs e numeros; o texto e da UI (AD-6).

use serde::{Deserialize, Serialize};

use crate::Date;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum EventPriority {
    Interrompe,
    Feed,
    Silencioso,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum GameEventKind {
    ComandoRecebido { codigo: u32 },
    DiaEncerrado,
    MesIniciado,
    ViradaDeTemporada,
}

/// O tipo de um [`GameEventKind`], sem os dados: o que o usuario escolhe nas
/// interrupcoes. Variante nova vai no fim (o save grava a posicao).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum EventKind {
    ComandoRecebido,
    DiaEncerrado,
    MesIniciado,
    ViradaDeTemporada,
}

impl GameEventKind {
    /// O tipo deste evento; o `match` exaustivo impede evento sem [`EventKind`].
    pub const fn kind(self) -> EventKind {
        match self {
            Self::ComandoRecebido { .. } => EventKind::ComandoRecebido,
            Self::DiaEncerrado => EventKind::DiaEncerrado,
            Self::MesIniciado => EventKind::MesIniciado,
            Self::ViradaDeTemporada => EventKind::ViradaDeTemporada,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GameEvent {
    pub date: Date,
    /// `None` fora de partidas.
    pub minute: Option<u16>,
    /// Posicao no dia, dada depois da barreira, na ordem de aplicacao.
    pub seq: u32,
    pub priority: EventPriority,
    pub kind: GameEventKind,
}
