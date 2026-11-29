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
