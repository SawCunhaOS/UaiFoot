//! Ranking nacional de tecnicos, recalculado todo dia 1o (`MonthStart`):
//! pontuacao inteira em milesimos e deltas de reputacao e salario de mercado.
//! Puro; so `apply` grava.
//!
//! A pontuacao (item 27 de 16/12/2026) soma, por temporada:
//! - resultados: cada jogo vale os pontos ganhos (vitoria 3, empate 1) vezes
//!   `vitoria_pontos / 3`, vezes a forca do adversario, o tipo do jogo e o
//!   nivel da competicao ([`peso_competicao`]);
//! - titulos: `titulo_pontos` vezes o nivel da competicao ganha;
//! - acessos e superacoes da meta.
//!
//! Cada temporada pesa `decaimento_bps` da seguinte. Desempatam os titulos e
//! os resultados das duas ultimas temporadas. [`detalhar`] mostra a conta.

use std::collections::BTreeMap;

use uaifoot_rules::CoachRankingWeights;

use super::confidence::forca_do_clube;
use crate::{
    ClubId, Coach, CoachId, Command, CompetitionId, Date, DesempenhoTemporada, EmployerKind,
    Fixture, Stage, System, SystemTag, TipoPartida, World, par_map_sorted,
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

/// Item 27 de 16/12/2026: o nivel (%) de uma competicao no ranking, sobre os
/// jogos e os titulos: continental, liga pela divisao, estadual ou copa
/// nacional (o que sobra).
pub fn peso_competicao(world: &World, w: &CoachRankingWeights, comp: CompetitionId) -> i32 {
    let Ok(c) = world.competicoes.get(comp) else {
        return 100;
    };
    let def = &c.def;
    if def.continental() {
        return w.peso_continental_pct;
    }
    let divisao = world
        .regras_carreira()
        .ok()
        .and_then(|r| super::offers::divisao_da_competicao(def, &r.ofertas));
    match (divisao, &def.estado) {
        (Some(d), _) => peso_divisao(w, d),
        (None, Some(_)) => w.peso_estadual_pct,
        (None, None) => w.peso_copa_nacional_pct,
    }
}

/// O peso da divisao `d` (`1` = elite); alem da lista, o ultimo.
fn peso_divisao(w: &CoachRankingWeights, d: u8) -> i32 {
    let i = usize::from(d.max(1) - 1);
    w.peso_divisao_pct
        .get(i)
        .or(w.peso_divisao_pct.last())
        .copied()
        .unwrap_or(100)
}

/// Item 27: de onde vem a pontuacao de uma temporada do tecnico, ja com o
/// peso do decaimento. Tudo em milesimos.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LinhaPontuacao {
    pub temporada: u16,
    /// Resultados ponderados (pontos ganhos, nivel da competicao e forca do
    /// adversario).
    pub resultados: i64,
    /// Cada titulo e o que ele vale (`titulo_pontos` vezes o nivel).
    pub titulos: Vec<(CompetitionId, i64)>,
    pub acessos: i64,
    pub superacoes: i64,
    /// Peso da temporada, pontos-base (`10_000` = a atual).
    pub peso_bps: i64,
    /// `(resultados + titulos + acessos + superacoes) * peso / 10_000`.
    pub total: i64,
}

/// Item 27: a pontuacao de cada temporada do `historico`, da mais nova para a
/// mais velha. Os titulos sem a competicao registrada (saves antigos) valem
/// `titulo_pontos` cada.
pub fn detalhar(
    world: &World,
    historico: &[DesempenhoTemporada],
    temporada_atual: u16,
    w: &CoachRankingWeights,
) -> Vec<LinhaPontuacao> {
    let mut linhas: Vec<LinhaPontuacao> = historico
        .iter()
        .map(|d| {
            let idade = temporada_atual.saturating_sub(d.temporada);
            let mut peso = 10_000i64;
            for _ in 0..idade.min(20) {
                peso = peso * i64::from(w.decaimento_bps) / 10_000;
            }
            let mut titulos: Vec<(CompetitionId, i64)> = d
                .conquistas
                .iter()
                .map(|t| {
                    let pct = i64::from(peso_competicao(world, w, t.competicao));
                    (t.competicao, w.titulo_pontos.saturating_mul(pct) / 100)
                })
                .collect();
            // titulos contados sem a competicao (antes do K6)
            let soltos = usize::from(d.titulos).saturating_sub(titulos.len());
            titulos.extend((0..soltos).map(|_| (CompetitionId(u32::MAX), w.titulo_pontos)));
            let acessos = i64::from(d.acessos).saturating_mul(w.acesso_pontos);
            let superacoes = i64::from(d.superacoes).saturating_mul(w.superacao_pontos);
            let bruto = titulos
                .iter()
                .fold(d.vitorias_ponderadas, |a, (_, v)| a.saturating_add(*v))
                .saturating_add(acessos)
                .saturating_add(superacoes);
            LinhaPontuacao {
                temporada: d.temporada,
                resultados: d.vitorias_ponderadas,
                titulos,
                acessos,
                superacoes,
                peso_bps: peso,
                total: bruto.saturating_mul(peso) / 10_000,
            }
        })
        .collect();
    linhas.sort_by_key(|l| std::cmp::Reverse(l.temporada));
    linhas
}

/// Pontuacao de um historico: a soma das temporadas com o decaimento, e os
/// insumos do desempate (titulos e resultados das duas ultimas temporadas).
fn pontuar(
    world: &World,
    historico: &[DesempenhoTemporada],
    temporada_atual: u16,
    w: &CoachRankingWeights,
) -> (i64, u16, i64) {
    let (mut score, mut titulos, mut vitorias) = (0i64, 0u16, 0i64);
    for l in detalhar(world, historico, temporada_atual, w) {
        score = score.saturating_add(l.total);
        // as duas ultimas temporadas pelo ano, nao pela posicao no historico
        if u32::from(l.temporada) + 2 > u32::from(temporada_atual) {
            titulos = titulos.saturating_add(u16::try_from(l.titulos.len()).unwrap_or(u16::MAX));
            vitorias = vitorias.saturating_add(l.resultados);
        }
    }
    (score, titulos, vitorias)
}

/// Perf item K: o que [`vitorias_ponderadas`] le do mundo, montado uma vez
/// por calculo do ranking. Antes cada tecnico varria todos os contratos e, por
/// vinculo, todas as partidas (pack full: ~8.600 tecnicos x ~100 mil partidas).
struct Base<'a> {
    /// Vinculos vigentes de cada tecnico, `(clube, inicio)`, na ordem de id
    /// dos contratos.
    vinculos: BTreeMap<CoachId, Vec<(ClubId, Date)>>,
    /// Partidas com resultado de cada clube, na ordem de id.
    jogos: BTreeMap<ClubId, Vec<&'a Fixture>>,
    /// Forca de cada clube que tem jogo ([`forca_do_clube`]); calculada em
    /// paralelo, mesmo valor da chamada direta.
    forcas: BTreeMap<ClubId, i64>,
}

impl<'a> Base<'a> {
    fn de(world: &'a World) -> Self {
        let mut vinculos: BTreeMap<CoachId, Vec<(ClubId, Date)>> = BTreeMap::new();
        for (_, c) in world.contratos.iter().filter(|(_, c)| c.ativo(world.data)) {
            let clube = match c.employer {
                EmployerKind::Clube(k) => Some(k),
                EmployerKind::Selecao(n) => world
                    .clubes
                    .iter()
                    .find_map(|(k, club)| (club.selecao == Some(n)).then_some(k)),
            };
            if let Some(k) = clube {
                vinculos
                    .entry(c.coach_id)
                    .or_default()
                    .push((k, c.start_date));
            }
        }
        let mut jogos: BTreeMap<ClubId, Vec<&Fixture>> = BTreeMap::new();
        for (_, f) in world.partidas.iter().filter(|(_, f)| f.resultado.is_some()) {
            jogos.entry(f.mandante).or_default().push(f);
            // o jogo do clube contra si mesmo conta uma vez, como na varredura
            if f.visitante != f.mandante {
                jogos.entry(f.visitante).or_default().push(f);
            }
        }
        let clubes: Vec<ClubId> = jogos.keys().copied().collect();
        let forcas = clubes
            .iter()
            .copied()
            .zip(par_map_sorted(&clubes, |&k| forca_do_clube(world, k)))
            .collect();
        Self {
            vinculos,
            jogos,
            forcas,
        }
    }

    fn forca(&self, world: &World, clube: ClubId) -> i64 {
        self.forcas
            .get(&clube)
            .copied()
            .unwrap_or_else(|| forca_do_clube(world, clube))
    }
}

/// Vitorias da temporada do tecnico no clube e na selecao que comanda,
/// ponderadas pela forca do adversario e pela competicao, em milesimos. `None`
/// sem contrato vigente.
// ponytail: so as partidas ainda no mundo (temporada em curso) e so dos
// contratos vigentes; a virada congela o ultimo valor mensal
fn vitorias_ponderadas(
    world: &World,
    base: &Base<'_>,
    coach: CoachId,
    w: &CoachRankingWeights,
) -> Option<i64> {
    let vinculos = base.vinculos.get(&coach)?;
    let mut total = 0i64;
    for &(clube, desde) in vinculos {
        let propria = base.forca(world, clube);
        for f in base.jogos.get(&clube).map_or(&[][..], Vec::as_slice) {
            let Some(r) = &f.resultado else { continue };
            let (pro, contra, adv) = if f.mandante == clube {
                (r.gols_mandante, r.gols_visitante, f.visitante)
            } else if f.visitante == clube {
                (r.gols_visitante, r.gols_mandante, f.mandante)
            } else {
                continue;
            };
            // item 27: o aproveitamento conta (empate vale um terco da
            // vitoria), e o nivel da competicao pesa sobre o tipo do jogo
            let pontos = match pro.cmp(&contra) {
                std::cmp::Ordering::Greater => 3,
                std::cmp::Ordering::Equal => 1,
                std::cmp::Ordering::Less => 0,
            };
            if pontos == 0 || f.data < desde {
                continue;
            }
            let max = i64::from(w.forca_adversario_max_pct).max(0);
            let pct = ((base.forca(world, adv) - propria)
                / i64::from(w.forca_adversario_divisor_bps.max(1)))
            .clamp(-max, max);
            let tipo = i64::from(match f.tipo {
                TipoPartida::Amistoso
                | TipoPartida::AmistosoSelecao
                | TipoPartida::AmistosoSelecaoComAcordo => w.peso_amistoso_pct,
                TipoPartida::Liga => w.peso_liga_pct,
                TipoPartida::Copa => w.peso_copa_pct,
                TipoPartida::Classico => w.peso_classico_pct,
            });
            let nivel = i64::from(
                f.fase
                    .map_or(100, |fase| peso_competicao(world, w, fase.competicao)),
            );
            let valor = w.vitoria_pontos.saturating_mul(pontos) / 3 * (100 + pct) / 100 * tipo
                / 100
                * nivel
                / 100;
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

/// Item 13 da 4.3 (17/12/2026): a reputacao-alvo (pontos-base) de quem esta
/// na `posicao` entre os `pontuados` (os de pontuacao positiva, que abrem o
/// ranking): o 1o mira `10_000` e o ultimo `0`, em linha reta. Antes o alvo era
/// a pontuacao absoluta sobre `pontos_para_reputacao_maxima`, pequena no
/// comeco do save (a temporada pela metade), e o 1o do ranking ficava com
/// reputacao 0,3.
fn alvo_pela_posicao(posicao: u32, pontuados: u32) -> i64 {
    if pontuados <= 1 {
        return 10_000;
    }
    let abaixo = i64::from(pontuados.saturating_sub(posicao.max(1)));
    abaixo * 10_000 / i64::from(pontuados - 1)
}

/// Reputacao e salario de mercado novos em deltas: a reputacao caminha ate o
/// `alvo` em passos limitados (sem alvo, sem pontuacao, fica) e o salario
/// segue a reputacao.
fn deltas(coach: &Coach, alvo: Option<i64>, w: &CoachRankingWeights) -> (i32, i64) {
    let rep = i64::from(coach.reputacao);
    let passo = i64::from(w.passo_reputacao_max);
    let dr = alvo.map_or(0, |a| (a.clamp(0, 10_000) - rep).clamp(-passo, passo));
    let salario = (rep + dr).saturating_mul(w.salario_por_reputacao);
    // o passo cabe em i32
    (dr as i32, salario.saturating_sub(coach.salario_mercado.0))
}

/// O ranking atual do mundo, com as vitorias da temporada em curso recalculadas.
pub fn ranking_tecnicos(
    world: &World,
    w: &CoachRankingWeights,
) -> Vec<(CoachRankingEntry, Option<i64>)> {
    let base = Base::de(world);
    let tecnicos: Vec<(CoachId, &Coach)> = world.tecnicos.iter().collect();
    // perf item K: cada tecnico so le o mundo e a base; sem sorteio
    let calculo = par_map_sorted(&tecnicos, |&(id, c)| {
        let mut historico = c.ranking.historico.clone();
        let fresca = vitorias_ponderadas(world, &base, id, w);
        if let Some(v) = fresca {
            let mut r = c.ranking.clone();
            let linha = r.temporada_mut(world.season);
            // troca de clube no meio do ano: nunca baixa o que ja contou
            linha.vitorias_ponderadas = linha.vitorias_ponderadas.max(v);
            historico = r.historico;
        }
        let (score, titulos, vitorias) = pontuar(world, &historico, world.season, w);
        ((id, score, titulos, vitorias), fresca)
    });
    let mut frescas = BTreeMap::new();
    let mut linhas = Vec::with_capacity(calculo.len());
    for (linha, fresca) in calculo {
        if let Some(v) = fresca {
            frescas.insert(linha.0, v);
        }
        linhas.push(linha);
    }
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
    let ranking = ranking_tecnicos(world, w);
    // os de pontuacao positiva abrem o ranking (ordem por pontos)
    let pontuados = ranking.iter().filter(|(e, _)| e.score > 0).count();
    let pontuados = u32::try_from(pontuados).unwrap_or(u32::MAX);
    for (e, vitorias) in ranking {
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
        let alvo = (e.score > 0).then(|| alvo_pela_posicao(e.position, pontuados));
        let (dr, ds) = deltas(coach, alvo, w);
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
