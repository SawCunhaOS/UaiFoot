//! Ranking CBF: uma janela de pontos anuais por clube, somada com os pesos do
//! pack. A formula e as competicoes que pontuam sao dados
//! ([`uaifoot_rules::CbfRankingSetup`]); so aritmetica inteira.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use uaifoot_rules::CompetitionDef;

use super::groups::{classificacao_da_competicao, classificacao_da_fase};
use crate::{ClubId, CompetitionId, CoreError, FaseId, World};

/// O ranking, do melhor para o pior, cada clube com os pontos brutos da janela
/// (a temporada mais recente primeiro).
pub type Ranking = Vec<(ClubId, Vec<u32>)>;

/// Os pontos de um clube: cada temporada de `anuais` (a mais recente primeiro)
/// vezes o peso dela.
pub fn pontos_ponderados(pesos: &[u16], anuais: &[u32]) -> u64 {
    pesos
        .iter()
        .zip(anuais)
        .fold(0, |soma: u64, (&peso, &ano)| {
            soma.saturating_add(u64::from(peso).saturating_mul(u64::from(ano)))
        })
}

/// O degrau mais alto de cada clube na copa: cada fase de pontos e cada rodada
/// eliminatoria conta um, e o `campeao` fica um acima do ultimo.
fn degraus(
    world: &World,
    copa: CompetitionId,
    temporada: u16,
    campeao: Option<ClubId>,
) -> Result<BTreeMap<ClubId, u8>, CoreError> {
    let mut alcancados = BTreeMap::new();
    let mut degrau = 0u8;
    // o pack limita a 16 fases
    for (indice, _) in (0u16..).zip(&world.competicoes.get(copa)?.def.fases) {
        let fase = FaseId {
            competicao: copa,
            fase: indice,
        };
        if let Some(chave) = world.chaves.get(&fase).filter(|c| c.temporada == temporada) {
            for rodada in &chave.rodadas {
                let clubes = rodada.iter().flat_map(|c| c.clubes);
                alcancados.extend(clubes.map(|c| (c, degrau)));
                degrau = degrau.saturating_add(1);
            }
        } else if let Some(liga) = world.ligas.get(&fase).filter(|l| l.temporada == temporada) {
            alcancados.extend(liga.clubes.iter().map(|&c| (c, degrau)));
            degrau = degrau.saturating_add(1);
        }
    }
    alcancados.extend(campeao.map(|c| (c, degrau)));
    Ok(alcancados)
}

/// O ranking ao fim da `temporada`, do melhor para o pior (empate: menor
/// [`ClubId`]), cada clube com a sua janela ja avancada. Entram os que ja
/// estavam no ranking e os que pontuaram. `disputada` leva o `id` logico a
/// competicao da temporada; a que nao se disputa nao pontua. `None` se o
/// calendario nao calcula o ranking.
pub(super) fn recalcular<'a>(
    world: &World,
    seed: u64,
    temporada: u16,
    disputada: impl Fn(&str) -> Option<(CompetitionId, &'a CompetitionDef)>,
) -> Result<Option<Ranking>, CoreError> {
    let Some(setup) = &world.calendario.cbf else {
        return Ok(None);
    };
    let falta = |motivo| CoreError::InvalidCompetition { motivo };
    let regras = world.conjunto(&setup.regras)?;
    let regras = regras
        .carreira
        .ranking_cbf
        .as_ref()
        .ok_or(falta("o conjunto de regras nao tem a formula do ranking"))?;
    let pendente = || falta("a competicao que pontua nao terminou");
    let mut da_temporada: BTreeMap<ClubId, u32> = BTreeMap::new();
    let mut somar = |clube, pontos| {
        let total = da_temporada.entry(clube).or_default();
        *total = total.saturating_add(pontos);
    };
    for (divisao, liga) in &setup.ligas {
        let Some((competicao, _)) = disputada(&liga.comp_id) else {
            continue;
        };
        let ordem = match liga.fase {
            Some(fase) => {
                let fase = FaseId {
                    competicao,
                    fase: u16::from(fase),
                };
                classificacao_da_fase(world, seed, fase, temporada)?
            }
            None => classificacao_da_competicao(world, seed, competicao, temporada)?,
        };
        let tabela = regras
            .division_points
            .get(divisao)
            .ok_or(falta("divisao sem tabela de pontos"))?;
        for (clube, &pontos) in ordem.ok_or_else(pendente)?.into_iter().zip(tabela) {
            somar(clube, pontos);
        }
    }
    if let Some((copa, _)) = disputada(&setup.copa) {
        let ordem = classificacao_da_competicao(world, seed, copa, temporada)?;
        let campeao = ordem.ok_or_else(pendente)?.first().copied();
        for (clube, degrau) in degraus(world, copa, temporada, campeao)? {
            let pontos = regras.cup_stage_points.get(&degrau);
            somar(clube, pontos.copied().unwrap_or(0));
        }
    }

    let ids: BTreeMap<&str, ClubId> = world
        .clubes
        .iter()
        .filter_map(|(id, c)| Some((c.origem.as_ref()?.as_str(), id)))
        .collect();
    // quem ja esta no ranking nao sai: as vagas do pack continuam cobertas
    for origem in &world.calendario.ranking_cbf {
        let &clube = ids
            .get(origem.as_str())
            .ok_or(falta("clube do ranking sem clube no mundo"))?;
        da_temporada.entry(clube).or_default();
    }
    let mut ranking = Vec::with_capacity(da_temporada.len());
    for (clube, pontos) in da_temporada {
        let Some(origem) = &world.clubes.get(clube)?.origem else {
            continue;
        };
        let anteriores = setup.pontos.get(origem.as_str()).into_iter().flatten();
        let janela: Vec<u32> = std::iter::once(pontos)
            .chain(anteriores.copied())
            .take(regras.window_weights.len())
            .collect();
        ranking.push((clube, janela));
    }
    ranking.sort_by_cached_key(|(clube, janela)| {
        (
            Reverse(pontos_ponderados(&regras.window_weights, janela)),
            *clube,
        )
    });
    Ok(Some(ranking))
}

#[cfg(test)]
mod tests;
