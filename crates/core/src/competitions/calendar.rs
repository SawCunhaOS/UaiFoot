//! Partidas marcadas, indexadas por [`MatchId`] e consultadas por [`Date`].

use serde::{Deserialize, Serialize};

use crate::{ClubId, Date, FaseId, MatchId, MatchResult, PlayerMatchRating, World};

/// O peso do jogo, que define o bonus de "jogo da vida" do time menor.
// O serde grava a posicao da declaracao: variante nova vai no fim.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum TipoPartida {
    Amistoso,
    Liga,
    Copa,
    Classico,
}

/// Uma partida do calendario.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Fixture {
    pub data: Date,
    pub mandante: ClubId,
    pub visitante: ClubId,
    pub tipo: TipoPartida,
    /// `id` do [`RuleSet`](uaifoot_rules::RuleSet) cujas Leis a partida segue.
    pub regras: String,
    /// A fase de competicao do jogo; `None` em amistosos.
    pub fase: Option<FaseId>,
    /// `None` ate a etapa `MatchDay` do dia.
    pub resultado: Option<MatchResult>,
    /// Notas em meias estrelas e extrato item a item, preenchidas em `PostMatch`.
    pub notas: Vec<PlayerMatchRating>,
}

/// As partidas ainda sem resultado na data atual do mundo, em ordem de
/// [`MatchId`].
// ponytail: varre todas as partidas a cada dia; indexar por data quando o
// calendario das competicoes entrar
pub fn partidas_do_dia(world: &World) -> Vec<(MatchId, Fixture)> {
    world
        .partidas
        .iter()
        .filter(|(_, f)| f.data == world.data && f.resultado.is_none())
        .map(|(id, f)| (id, f.clone()))
        .collect()
}
