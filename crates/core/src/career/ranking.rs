//! Ranking nacional de tecnicos, recalculado todo dia 1o (`MonthStart`):
//! pontuacao inteira em milesimos (vitorias ponderadas, titulos, acessos e
//! superacoes; as duas ultimas temporadas pesam mais e desempatam) e deltas de
//! reputacao e salario de mercado. Puro; so `apply` grava.

use std::collections::BTreeMap;

use uaifoot_rules::CoachRankingWeights;

use super::confidence::forca_do_clube;
use crate::{
    ClubId, Coach, CoachId, Command, Date, DesempenhoTemporada, EmployerKind, Stage, System,
    SystemTag, TipoPartida, World,
};

/// Uma linha do ranking, da melhor para a pior.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CoachRankingEntry {
    pub coach_id: CoachId,
    /// `1`-based.
    pub position: u32,
    /// Milesimos.
    pub score: i64,
    pub recent_titles: u16,
    pub recent_weighted_wins: i64,
}

/// O sistema do ranking mensal.
pub struct CoachRanking;

impl System for CoachRanking {
    fn stage(&self) -> Stage {
        Stage::MonthStart
    }

    fn tag(&self) -> SystemTag {
        SystemTag::Carreira
    }

    fn run(&self, world: &World) -> Vec<Command> {
        let mut comandos = recompute_monthly_coach_ranking(world);
        comandos.extend(super::premios::tecnico_do_mes(world));
        comandos
    }
}

/// Pontuacao de um historico: soma por temporada vezes o peso dela, e os
/// insumos do desempate (as duas ultimas temporadas).
fn pontuar(
    historico: &[DesempenhoTemporada],
    temporada_atual: u16,
    w: &CoachRankingWeights,
) -> (i64, u16, i64) {
    let (mut score, mut titulos, mut vitorias) = (0i64, 0u16, 0i64);
    for d in historico {
        // as duas ultimas temporadas pelo ano, nao pela posicao no historico
        let recente = u32::from(d.temporada) + 2 > u32::from(temporada_atual);
        let bp = i64::from(if recente {
            w.peso_ultimas_duas_temporadas_bp
        } else {
            w.peso_anteriores_bp
        });
        let bruto = d
            .vitorias_ponderadas
            .saturating_add(i64::from(d.titulos).saturating_mul(w.titulo_pontos))
            .saturating_add(i64::from(d.acessos).saturating_mul(w.acesso_pontos))
            .saturating_add(i64::from(d.superacoes).saturating_mul(w.superacao_pontos));
        score = score.saturating_add(bruto.saturating_mul(bp) / 10_000);
        if recente {
            titulos = titulos.saturating_add(d.titulos);
            vitorias = vitorias.saturating_add(d.vitorias_ponderadas);
        }
    }
    (score, titulos, vitorias)
}

/// Vitorias da temporada do tecnico no clube e na selecao que comanda,
/// ponderadas pela forca do adversario e pela competicao, em milesimos. `None`
/// sem contrato vigente.
// ponytail: so as partidas ainda no mundo (temporada em curso) e so dos
// contratos vigentes; a virada congela o ultimo valor mensal
fn vitorias_ponderadas(
    world: &World,
    coach: CoachId,
    w: &CoachRankingWeights,
    forcas: &mut BTreeMap<ClubId, i64>,
) -> Option<i64> {
    let vinculos: Vec<(ClubId, Date)> = world
        .contratos
        .iter()
        .filter(|(_, c)| c.coach_id == coach && c.ativo(world.data))
        .filter_map(|(_, c)| match c.employer {
            EmployerKind::Clube(k) => Some((k, c.start_date)),
            EmployerKind::Selecao(n) => world
                .clubes
                .iter()
                .find_map(|(k, club)| (club.selecao == Some(n)).then_some((k, c.start_date))),
        })
        .collect();
    if vinculos.is_empty() {
        return None;
    }
    let mut total = 0i64;
    for (clube, desde) in vinculos {
        let mut forca = |k| *forcas.entry(k).or_insert_with(|| forca_do_clube(world, k));
        let propria = forca(clube);
        for (_, f) in world.partidas.iter() {
            let Some(r) = &f.resultado else { continue };
            let (pro, contra, adv) = if f.mandante == clube {
                (r.gols_mandante, r.gols_visitante, f.visitante)
            } else if f.visitante == clube {
                (r.gols_visitante, r.gols_mandante, f.mandante)
            } else {
                continue;
            };
            if pro <= contra || f.data < desde {
                continue;
            }
            let max = i64::from(w.forca_adversario_max_pct).max(0);
            let pct = ((forca(adv) - propria) / i64::from(w.forca_adversario_divisor_bps.max(1)))
                .clamp(-max, max);
            let comp = i64::from(match f.tipo {
                TipoPartida::Amistoso
                | TipoPartida::AmistosoSelecao
                | TipoPartida::AmistosoSelecaoComAcordo => w.peso_amistoso_pct,
                TipoPartida::Liga => w.peso_liga_pct,
                TipoPartida::Copa => w.peso_copa_pct,
                TipoPartida::Classico => w.peso_classico_pct,
            });
            let valor = w.vitoria_pontos.saturating_mul(100 + pct) / 100 * comp / 100;
            total = total.saturating_add(valor.max(0));
        }
    }
    Some(total)
}

/// Ordena por pontos, titulos e vitorias das duas ultimas temporadas e, por
/// fim, `CoachId`; atribui as posicoes.
fn ordenar(mut linhas: Vec<(CoachId, i64, u16, i64)>) -> Vec<CoachRankingEntry> {
    linhas.sort_by(|a, b| (b.1, b.2, b.3, a.0).cmp(&(a.1, a.2, a.3, b.0)));
    (1..)
        .zip(linhas)
        .map(
            |(position, (coach_id, score, recent_titles, recent_weighted_wins))| {
                CoachRankingEntry {
                    coach_id,
                    position,
                    score,
                    recent_titles,
                    recent_weighted_wins,
                }
            },
        )
        .collect()
}

/// Reputacao e salario de mercado novos em deltas: a reputacao caminha ate o
/// alvo da pontuacao em passos limitados (sem pontuacao, fica) e o salario
/// segue a reputacao.
fn deltas(coach: &Coach, score: i64, w: &CoachRankingWeights) -> (i32, i64) {
    let rep = i64::from(coach.reputacao);
    let passo = i64::from(w.passo_reputacao_max);
    let dr = if score > 0 {
        let alvo =
            (score.saturating_mul(10_000) / w.pontos_para_reputacao_maxima.max(1)).clamp(0, 10_000);
        (alvo - rep).clamp(-passo, passo)
    } else {
        0
    };
    let salario = (rep + dr).saturating_mul(w.salario_por_reputacao);
    // o passo cabe em i32
    (dr as i32, salario.saturating_sub(coach.salario_mercado.0))
}

/// O ranking atual do mundo, com as vitorias da temporada em curso recalculadas.
pub fn ranking_tecnicos(
    world: &World,
    w: &CoachRankingWeights,
) -> Vec<(CoachRankingEntry, Option<i64>)> {
    let mut forcas = BTreeMap::new();
    let mut frescas = BTreeMap::new();
    let linhas = world
        .tecnicos
        .iter()
        .map(|(id, c)| {
            let mut historico = c.ranking.historico.clone();
            let fresca = vitorias_ponderadas(world, id, w, &mut forcas);
            if let Some(v) = fresca {
                frescas.insert(id, v);
                let mut r = c.ranking.clone();
                let linha = r.temporada_mut(world.season);
                // troca de clube no meio do ano: nunca baixa o que ja contou
                linha.vitorias_ponderadas = linha.vitorias_ponderadas.max(v);
                historico = r.historico;
            }
            let (score, titulos, vitorias) = pontuar(&historico, world.season, w);
            (id, score, titulos, vitorias)
        })
        .collect();
    ordenar(linhas)
        .into_iter()
        .map(|e| (e, frescas.get(&e.coach_id).copied()))
        .collect()
}

/// Os comandos do dia 1o: pontuacao e posicao de cada tecnico e os deltas de
/// reputacao e salario de mercado.
pub fn recompute_monthly_coach_ranking(world: &World) -> Vec<Command> {
    let Ok(carreira) = world.regras_carreira() else {
        return Vec::new();
    };
    let w = &carreira.ranking_tecnicos;
    let mut comandos = Vec::new();
    for (e, vitorias) in ranking_tecnicos(world, w) {
        let Ok(coach) = world.tecnicos.get(e.coach_id) else {
            continue;
        };
        comandos.push(Command::RegistrarRankingTecnico {
            coach: e.coach_id,
            temporada: world.season,
            vitorias_ponderadas: vitorias,
            pontos: e.score,
            posicao: e.position,
        });
        let (dr, ds) = deltas(coach, e.score, w);
        if dr != 0 {
            comandos.push(Command::DeltaReputacaoTecnico {
                coach: e.coach_id,
                delta: dr,
            });
        }
        if ds != 0 {
            comandos.push(Command::DeltaSalarioMercado {
                coach: e.coach_id,
                delta: ds,
            });
        }
    }
    comandos
}

#[cfg(test)]
#[path = "ranking_tests.rs"]
mod tests;
