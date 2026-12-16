//! Motor de partida: maquina de estados de 90 minutos mais acrescimos e, no
//! mata-mata, prorrogacao e penaltis. A forca so pondera probabilidades; nada
//! aqui conhece ou corrige o placar desejado.
//!
//! Todo sorteio vem de um stream proprio de `(seed, SystemTag::Partida,
//! proposito, data, MatchId[, tique])`: o resultado de um jogo nao depende de
//! outros jogos, de threads nem de quantos acrescimos houve antes.

pub mod laws;
pub mod live;
pub mod minute;
pub mod ratings;
pub mod shootout;
pub mod state;
pub mod var;

pub use laws::{SACRIFICIO_PERDA_BPS, pode_substituir};
pub use live::{
    ComandoAoVivo, DISTANCIA_CAMISAS, DiaAberto, JogoAoVivo, MatchPause, MatchStepUntil,
    OpcaoExpulsao, Prelecao, Reacao, Reorganizacao, Usuario, bola_parada, camisa_distinta,
    camisas_do_clube, cor_da_camisa, reorganizar_na_expulsao,
};
pub use minute::step_minute;
pub use ratings::{
    PlayerMatchRating, RatingBreakdownItem, RatingItemKind, TeamOutcome, assign_man_of_the_match,
    compute_match_ratings, compute_match_ratings_for_result, compute_match_ratings_from_state,
    compute_player_rating, team_outcome,
};
pub use shootout::{Shootout, ShootoutKickOutcome, ShootoutKickRecord, TiebreakMode};
pub use state::{
    Atuacao, EmCampo, LimiteTrocas, Lineup, MatchInput, MatchPhase, MatchResult, MatchState,
    Reserva, Sumula, Team, amplitude_dia_bps, apto, bonus_jogo_da_vida_bps,
};
pub use var::{
    AdjudicationResult, Arbitro, PlayCall, PlayTruth, VarAtivo, VarReviewMode, adjudicate_play,
};

use crate::{ChaCha8Rng, CoreError, GameEventKind, SeedTree, SystemTag, World};

// `proposito`s de `SystemTag::Partida` com `id` = `MatchId` (1 e 2 sao da
// escalacao do arbitro). Mudar um numero quebra saves e replays.
const PRE_JOGO: u32 = 3;
const ACRESCIMOS: u32 = 4;
const POSSE: u32 = 5;
const LANCE: u32 = 6;
const CONCLUSAO: u32 = 7;
const BANCO: u32 = 8;
// tique do minuto; `+ 1_000` no segundo uso do mesmo proposito
const DISCIPLINA: u32 = 9;
const LESAO: u32 = 10;
const CONTAGEM: u32 = 11;
// o "tique" e o ID de quem entra
const SAIDA_TROCA: u32 = 12;
// tique do minuto: o apito de campo e a revisao do VAR
const ARBITRAGEM: u32 = 13;
const REVISAO_VAR: u32 = 14;
// tique 0: quem comeca a disputa; depois, o numero da cobranca
const PENALTIS: u32 = 15;
// reacoes a prelecao do intervalo
const PRELECAO: u32 = 16;

/// O tique do minuto corrente; nao depende dos acrescimos do tempo anterior.
fn tique_atual(state: &MatchState) -> u16 {
    let tempo = match state.fase {
        MatchPhase::SegundoTempo => 1,
        MatchPhase::ExtraFirstHalf => 2,
        MatchPhase::ExtraSecondHalf => 3,
        _ => 0,
    };
    tempo * 100 + u16::from(state.minuto_do_tempo)
}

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

/// Joga a partida inteira. Os eventos saem em ordem cronologica; as atuacoes,
/// em ordem de ID.
pub fn simular(
    world: &World,
    input: &MatchInput,
    seed: u64,
) -> Result<(MatchResult, Vec<GameEventKind>, Vec<Atuacao>), CoreError> {
    let mut state = MatchState::new(world, input, seed)?;
    let mut eventos = Vec::new();
    while state.fase != MatchPhase::Encerrada {
        eventos.extend(step_minute(world, &mut state, seed)?);
    }
    let resultado = state.resultado();
    Ok((resultado, eventos, state.atuacoes.into_values().collect()))
}

#[cfg(test)]
pub(crate) mod tests;
