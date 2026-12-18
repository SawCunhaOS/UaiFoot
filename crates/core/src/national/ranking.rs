//! FR-59: ranking mundial de selecoes, calculado dos resultados guardados no
//! mundo. Cada jogo vale pelo resultado, pela forca do adversario e pelo peso
//! da partida; a forca da nacao entra como um jogo-prior, para o ranking
//! existir antes da primeira data FIFA. Leitura pura: muda sozinho a cada data
//! FIFA e torneio, sem estado no save.

use std::collections::BTreeMap;

use crate::{ClubId, TipoPartida, World};

/// Peso do prior (a forca da nacao), em jogos amistosos.
const PESO_PRIOR: u32 = 3;
/// Peso de um amistoso e de um jogo de competicao.
const PESO_AMISTOSO: u32 = 1;
const PESO_TORNEIO: u32 = 3;

/// Uma selecao no ranking.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PosicaoRanking {
    /// O [`Club`](crate::Club) da selecao.
    pub selecao: ClubId,
    /// `0..=1000`.
    pub pontos: u32,
    /// Jogos que entraram na conta.
    pub jogos: u32,
}

/// A forca da selecao, `0..=100`: a do pack ou, sem ela, a do elenco.
fn forca(world: &World, id: ClubId) -> u32 {
    let Ok(c) = world.clubes.get(id) else {
        return 0;
    };
    let pack = c
        .selecao
        .and_then(|n| world.selecoes.get(n).ok())
        .map_or(0, |n| u32::from(n.forca));
    if pack > 0 {
        return pack;
    }
    u32::try_from(crate::career::confidence::forca_do_clube(world, id) / 100)
        .unwrap_or(0)
        .min(100)
}

/// O ranking, do melhor ao pior; empate, o menor [`ClubId`].
// ponytail: so os jogos ainda em `World::partidas` (as temporadas completas do
// historico); guardar os pontos no mundo se a janela precisar ser maior
pub fn ranking_selecoes(world: &World) -> Vec<PosicaoRanking> {
    let selecoes: Vec<ClubId> = world
        .clubes
        .iter()
        .filter(|(_, c)| c.selecao.is_some())
        .map(|(id, _)| id)
        .collect();
    let forcas: BTreeMap<ClubId, u32> = selecoes.iter().map(|&s| (s, forca(world, s))).collect();
    // (soma ponderada, soma dos pesos, jogos)
    let mut conta: BTreeMap<ClubId, (u32, u32, u32)> = forcas
        .iter()
        .map(|(&s, &f)| (s, (f * 10 * PESO_PRIOR, PESO_PRIOR, 0)))
        .collect();
    for (_, f) in world.partidas.iter() {
        let Some(r) = f.resultado else { continue };
        let (Some(&fm), Some(&fv)) = (forcas.get(&f.mandante), forcas.get(&f.visitante)) else {
            continue;
        };
        let peso = match f.tipo {
            TipoPartida::AmistosoSelecao | TipoPartida::AmistosoSelecaoComAcordo => PESO_AMISTOSO,
            _ => PESO_TORNEIO,
        };
        let lados = [
            (f.mandante, r.gols_mandante, r.gols_visitante, fv),
            (f.visitante, r.gols_visitante, r.gols_mandante, fm),
        ];
        for (s, pro, contra, adversario) in lados {
            let resultado = match pro.cmp(&contra) {
                std::cmp::Ordering::Greater => 2,
                std::cmp::Ordering::Equal => 1,
                std::cmp::Ordering::Less => 0,
            };
            // vencer o mais forte vale 1000; empatar com o mais fraco, ~170
            let valor = resultado * (50 + adversario) * 1000 / 300;
            if let Some(c) = conta.get_mut(&s) {
                c.0 += valor * peso;
                c.1 += peso;
                c.2 += 1;
            }
        }
    }
    let mut v: Vec<PosicaoRanking> = conta
        .into_iter()
        .map(|(selecao, (soma, pesos, jogos))| PosicaoRanking {
            selecao,
            pontos: soma / pesos.max(1),
            jogos,
        })
        .collect();
    v.sort_by(|a, b| b.pontos.cmp(&a.pontos).then(a.selecao.cmp(&b.selecao)));
    v
}
