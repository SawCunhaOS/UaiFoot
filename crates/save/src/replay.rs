//! O log de replay: as entradas mutantes do motor desde o ultimo autosave. Vai
//! no `.uaifoot` fora do `SimState`, entao nao entra no `content_hash`.

use serde::{Deserialize, Serialize};
use uaifoot_core::{Date, MatchStepUntil, SimState, Stage, UserCommand};

/// Quando a entrada chegou ao motor.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplayStamp {
    pub data: Date,
    pub etapa: Stage,
    /// Com partida aberta (`etapa` = `MatchDay`), os passos ja jogados no dia.
    pub minuto: u16,
}

/// Entrada mutante. Leituras nao entram.
///
/// O `postcard` grava o indice da variante: so acrescente no fim; qualquer
/// outra mudanca exige incrementar o `FORMAT_VERSION`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum ReplayAction {
    Send(UserCommand),
    Advance,
    MatchStep(MatchStepUntil),
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ReplayEntry {
    pub stamp: ReplayStamp,
    pub action: ReplayAction,
}

/// Reaplicar `entries` sobre `base` da o `SimState` gravado junto.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct ReplayLog {
    /// O estado antes da primeira entrada; `None` se nao ha entradas, pois a
    /// base e o proprio estado gravado.
    // ponytail: o save com log leva dois estados; se o tamanho pesar (Story
    // 3.8), gravar so o hash da base e ler o estado do arquivo de autosave
    pub base: Option<SimState>,
    pub entries: Vec<ReplayEntry>,
}
