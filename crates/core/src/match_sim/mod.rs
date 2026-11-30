//! Motor de partida: maquina de estados de 90 minutos mais acrescimos. A forca
//! so pondera probabilidades; nada aqui conhece ou corrige o placar desejado.
//!
//! Todo sorteio vem de um stream proprio de `(seed, SystemTag::Partida,
//! proposito, data, MatchId[, tique])`: o resultado de um jogo nao depende de
//! outros jogos, de threads nem de quantos acrescimos houve antes.

pub mod minute;
pub mod state;

pub use minute::step_minute;
pub use state::{
    EmCampo, Lineup, MatchInput, MatchPhase, MatchResult, MatchState, Team, amplitude_dia_bps,
    bonus_jogo_da_vida_bps, escalar_automatico,
};

use crate::{ChaCha8Rng, CoreError, GameEventKind, SeedTree, SystemTag, World};

// `proposito`s de `SystemTag::Partida` com `id` = `MatchId` (1 e 2 sao da
// escalacao do arbitro). Mudar um numero quebra saves e replays.
const PRE_JOGO: u32 = 3;
const ACRESCIMOS: u32 = 4;
const POSSE: u32 = 5;
const LANCE: u32 = 6;
const CONCLUSAO: u32 = 7;

fn stream(state: &MatchState, seed: u64, proposito: u32, tique: Option<u16>) -> ChaCha8Rng {
    SeedTree::stream(
        seed,
        SystemTag::Partida,
        proposito,
        state.data,
        state.partida.0,
        tique,
    )
}

/// Joga a partida inteira. Os eventos saem em ordem cronologica.
pub fn simular(
    world: &World,
    input: &MatchInput,
    seed: u64,
) -> Result<(MatchResult, Vec<GameEventKind>), CoreError> {
    let mut state = MatchState::new(world, input, seed)?;
    let mut eventos = Vec::new();
    while state.fase != MatchPhase::Encerrada {
        eventos.extend(step_minute(&mut state, seed)?);
    }
    Ok((state.resultado(), eventos))
}

#[cfg(test)]
mod tests;
