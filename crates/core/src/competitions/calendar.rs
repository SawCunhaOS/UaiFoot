//! Partidas marcadas, indexadas por [`MatchId`] e consultadas por [`Date`], e o
//! alocador que da uma data a cada rodada da temporada sem que um clube jogue
//! duas vezes no mesmo dia.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uaifoot_rules::{
    Calendario, CompetitionDef, DiaDoAno, EntrySource, PreferredWeekday, ScheduleWindow, StageDef,
};

use super::data_na_temporada;
use crate::{
    ClubId, CoreError, Date, FaseId, MatchId, MatchResult, PlayerMatchRating, Weekday, World,
};

/// Falhas da montagem do calendario.
#[derive(Clone, Debug, Eq, PartialEq, Error)]
pub enum CalendarError {
    /// A rodada (1-based) nao tem data: janela curta, conflito de clube,
    /// parada de Copa ou origem que termina tarde demais.
    #[error(
        "calendar.no_available_slot: temporada {season}, competicao {competition:?}, fase {stage}, rodada {round} sem data"
    )]
    NoAvailableSlot {
        season: u16,
        competition: String,
        /// Indice da fase, como em `stage_idx`.
        stage: usize,
        round: usize,
    },
}

/// As datas de uma fase e os clubes que podem disputa-la (`id`s de pack).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FaseAgendada {
    /// Uma por rodada (em eliminatoria, por jogo de cada rodada), em ordem.
    pub datas: Vec<Date>,
    pub clubes: BTreeSet<String>,
}

/// Por `(id da competicao, indice da fase)`.
pub type Agenda = BTreeMap<(String, usize), FaseAgendada>;

/// `(id da competicao, indice da fase)`.
type No<'a> = (&'a str, usize);
/// Quem ja tem compromisso em cada dia.
type Ocupacao<'a> = BTreeMap<Date, BTreeSet<&'a str>>;

/// Os clubes que `def` nao aceita: ate o marco 0.5 a vaga continental so tira o
/// clube das competicoes com `exclude_continental`.
pub(crate) fn barrados<'a>(calendario: &'a Calendario, def: &CompetitionDef) -> BTreeSet<&'a str> {
    if !def.exclude_continental {
        return BTreeSet::new();
    }
    calendario.conmebol.iter().map(String::as_str).collect()
}

/// Da data a cada rodada das competicoes do calendario vigentes na `temporada`.
///
/// Primeiro entram os compromissos fixos (datas continentais, amistosos e fases
/// com `datas` no pack); depois as fases sem `datas`, na ordem de
/// [`Calendario::competicoes`] (uma origem sempre antes de quem depende dela),
/// cada rodada no primeiro dia livre da janela. Duas fases so dividem um dia se
/// nenhum clube puder estar nas duas.
// ponytail: os clubes de uma fase encadeada sao todos os que a origem permite, e
// a alocacao e gulosa (sem retrocesso): a prioridade do pack resolve o aperto
pub fn agendar<'a>(
    calendario: &'a Calendario,
    competicoes: impl IntoIterator<Item = &'a CompetitionDef>,
    amistosos: impl IntoIterator<Item = (Date, [&'a str; 2])>,
    temporada: u16,
) -> Result<Agenda, CalendarError> {
    let vigentes: BTreeMap<&str, &CompetitionDef> = competicoes
        .into_iter()
        .filter(|d| d.vigente(temporada) && calendario.competicoes.contains(&d.id))
        .map(|d| (d.id.as_str(), d))
        .collect();
    let falta = |(competicao, fase): No, round| CalendarError::NoAvailableSlot {
        season: temporada,
        competition: competicao.to_owned(),
        stage: fase,
        round,
    };
    let dia = |d: DiaDoAno| Date::new(i32::from(temporada), d.mes, d.dia).ok();

    let mut ocupacao = Ocupacao::new();
    // os classificados ficam livres nas datas reservadas, salvo para as
    // proprias continentais
    let conmebol: BTreeSet<&str> = calendario.conmebol.iter().map(String::as_str).collect();
    let reservadas: BTreeSet<Date> = calendario
        .continental_reserve
        .iter()
        .filter_map(|&d| dia(d))
        .collect();
    let reservado = |def: Option<&CompetitionDef>, data: Date, clubes: &BTreeSet<&str>| {
        !def.is_some_and(CompetitionDef::continental)
            && reservadas.contains(&data)
            && !conmebol.is_disjoint(clubes)
    };
    for (data, clubes) in amistosos {
        let clubes = clubes.into_iter().collect();
        if data.year() == i32::from(temporada)
            && (reservado(None, data, &clubes) || !ocupar(&mut ocupacao, data, &clubes))
        {
            return Err(falta(("amistoso", 0), 1));
        }
    }

    let ordem = ordenar(calendario, &vigentes).map_err(|no| falta(no, 1))?;

    // os clubes possiveis de cada fase; a ordem garante a origem antes
    let mut clubes: BTreeMap<No, BTreeSet<&str>> = BTreeMap::new();
    for &(no, def, stage) in &ordem {
        let mut possiveis = BTreeSet::new();
        for fonte in stage.entrada().fontes() {
            match fonte {
                EntrySource::Fixed(_) => {
                    possiveis.extend(def.participantes.iter().map(String::as_str));
                }
                EntrySource::Participants { from_pos, to_pos } => {
                    possiveis.extend(
                        fatia(&def.participantes, *from_pos, *to_pos)
                            .iter()
                            .map(String::as_str),
                    );
                }
                EntrySource::CbfRanking {
                    from_rank,
                    exclude_comp,
                    ..
                } => {
                    // de certeza fora do ranking, so os fixos da excluida
                    let fora = exclude_comp
                        .as_ref()
                        .and_then(|id| vigentes.get(id.as_str()))
                        .filter(|d| {
                            d.fases.iter().any(|f| {
                                let fontes = f.entrada().fontes();
                                fontes.iter().any(|f| matches!(f, EntrySource::Fixed(_)))
                            })
                        });
                    possiveis.extend(
                        calendario
                            .ranking_cbf
                            .iter()
                            .skip(usize::from(*from_rank).saturating_sub(1))
                            .filter(|c| fora.is_none_or(|d| !d.participantes.contains(c)))
                            .map(String::as_str),
                    );
                }
                EntrySource::ContinentalQualifiers { from_pos, to_pos } => {
                    possiveis.extend(
                        fatia(&calendario.conmebol, *from_pos, *to_pos)
                            .iter()
                            .map(String::as_str),
                    );
                }
                // ponytail: os estrangeiros so jogam continentais, de faixas
                // disjuntas; Recopa e Mundial tem datas proprias no pack
                EntrySource::ForeignDraw { .. } => {}
                // Story 20.1: os das ligas, pelas tabelas; o resto e estrangeiro
                EntrySource::ConfederationQualifiers {
                    confederacao,
                    from_pos,
                    to_pos,
                    ..
                } => {
                    possiveis.extend(calendario.classificados_de(
                        *confederacao,
                        *from_pos,
                        *to_pos,
                    ));
                }
                // FR-51: sem o estadual, a vaga sai do ranking (sem a UF aqui,
                // todos os do ranking podem vir)
                EntrySource::StateQualifiers { state, .. }
                    if !vigentes.values().any(|d| d.estado.as_ref() == Some(state)) =>
                {
                    possiveis.extend(calendario.ranking_cbf.iter().map(String::as_str));
                }
                _ => {
                    for origem in origens(&vigentes, fonte) {
                        possiveis.extend(clubes.get(&origem).into_iter().flatten());
                    }
                }
            }
        }
        for barrado in barrados(calendario, def) {
            possiveis.remove(barrado);
        }
        clubes.insert(no, possiveis);
    }

    // Story 18.2: as datas de cada competicao na propria temporada
    let dia_de = |def: &CompetitionDef, d: DiaDoAno| data_na_temporada(def, temporada, d).ok();
    let pausada = |def: &CompetitionDef, data: Date| {
        def.world_cup_pause
            && calendario.world_cup_windows.iter().any(|j| {
                let d = |x: DiaDoAno| Date::new(i32::from(j.year), x.mes, x.dia).ok();
                d(j.start).is_some_and(|d| d <= data) && d(j.end).is_some_and(|d| data <= d)
            })
    };
    let mut datas: BTreeMap<No, Vec<Date>> = BTreeMap::new();
    for &(no, def, stage) in &ordem {
        if stage.datas().is_empty() {
            continue;
        }
        let mut fixas = Vec::with_capacity(stage.datas().len());
        for (i, &d) in stage.datas().iter().enumerate() {
            let data = dia_de(def, d)
                .filter(|&data| !pausada(def, data))
                .filter(|&data| {
                    clubes.get(&no).is_some_and(|c| {
                        !reservado(Some(def), data, c) && ocupar(&mut ocupacao, data, c)
                    })
                })
                .ok_or_else(|| falta(no, i + 1))?;
            fixas.push(data);
        }
        datas.insert(no, fixas);
    }
    for &(no, def, stage) in &ordem {
        if !stage.datas().is_empty() {
            continue;
        }
        let (Some(janela), Some(possiveis)) = (def.window, clubes.get(&no)) else {
            return Err(falta(no, 1));
        };
        // depois do ultimo jogo de cada origem
        let piso = dependencias(&vigentes, stage)
            .filter_map(|origem| datas.get(&origem)?.last().copied())
            .max()
            .and_then(|ultima| ultima.add_days(1).ok());
        let tentar = |preferred| {
            alocar(
                ScheduleWindow {
                    preferred,
                    ..janela
                },
                (dia_de(def, janela.start), dia_de(def, janela.end)),
                piso,
                stage.total_datas(),
                |data| {
                    !pausada(def, data)
                        && !reservado(Some(def), data, possiveis)
                        && ocupacao.get(&data).is_none_or(|c| c.is_disjoint(possiveis))
                },
            )
        };
        let alocadas = tentar(janela.preferred)
            .or_else(|_| tentar(PreferredWeekday::Any))
            .map_err(|rodada| falta(no, rodada))?;
        for &data in &alocadas {
            ocupacao.entry(data).or_default().extend(possiveis);
        }
        datas.insert(no, alocadas);
    }
    // uma fase de data fixa tambem so abre depois das origens alocadas
    for &(no, _, stage) in &ordem {
        let Some(&abertura) = datas.get(&no).and_then(|d| d.first()) else {
            continue;
        };
        let tarde = dependencias(&vigentes, stage)
            .any(|o| datas.get(&o).and_then(|d| d.last()) >= Some(&abertura));
        if tarde {
            return Err(falta(no, 1));
        }
    }

    Ok(ordem
        .iter()
        .map(|&(no, ..)| {
            let fase = FaseAgendada {
                datas: datas.remove(&no).unwrap_or_default(),
                clubes: clubes
                    .remove(&no)
                    .unwrap_or_default()
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
            };
            ((no.0.to_owned(), no.1), fase)
        })
        .collect())
}

/// As posicoes `de..=ate` (1-based) de `lista`; vazia se nao as tem.
pub(crate) fn fatia(lista: &[String], de: u16, ate: u16) -> &[String] {
    usize::from(de)
        .checked_sub(1)
        .and_then(|inicio| lista.get(inicio..usize::from(ate)))
        .unwrap_or_default()
}

/// Marca `clubes` no dia; `false` (sem marcar) se algum ja tem compromisso.
fn ocupar<'a>(ocupacao: &mut Ocupacao<'a>, data: Date, clubes: &BTreeSet<&'a str>) -> bool {
    let dia = ocupacao.entry(data).or_default();
    let livre = dia.is_disjoint(clubes);
    if livre {
        dia.extend(clubes);
    }
    livre
}

/// As `n` primeiras datas aceitas da janela, espacadas pelo intervalo minimo; no
/// erro, a rodada (1-based) que ficou sem data.
fn alocar(
    janela: ScheduleWindow,
    (inicio, fim): (Option<Date>, Option<Date>),
    piso: Option<Date>,
    n: usize,
    livre: impl Fn(Date) -> bool,
) -> Result<Vec<Date>, usize> {
    let mut datas = Vec::new();
    let mut candidata = inicio.map(|i| piso.map_or(i, |p| p.max(i)));
    while let (Some(data), Some(fim)) = (candidata, fim)
        && data <= fim
        && datas.len() < n
    {
        let preferida = match janela.preferred {
            PreferredWeekday::Any => true,
            PreferredWeekday::Weekend => {
                matches!(data.weekday(), Weekday::Sabado | Weekday::Domingo)
            }
            PreferredWeekday::Midweek => matches!(
                data.weekday(),
                Weekday::Terca | Weekday::Quarta | Weekday::Quinta
            ),
        };
        let salto = if preferida && livre(data) {
            datas.push(data);
            janela.min_gap_days.max(1)
        } else {
            1
        };
        candidata = data.add_days(i32::from(salto)).ok();
    }
    if datas.len() == n {
        Ok(datas)
    } else {
        Err(datas.len() + 1)
    }
}

/// As fases cujo resultado traz clubes por `fonte`.
fn origens<'a>(
    vigentes: &BTreeMap<&'a str, &'a CompetitionDef>,
    fonte: &'a EntrySource,
) -> Vec<No<'a>> {
    match fonte {
        EntrySource::FromOutcome {
            comp_id, stage_idx, ..
        } => vec![(comp_id.as_str(), usize::from(*stage_idx))],
        EntrySource::StateQualifiers { state, .. } => vigentes
            .iter()
            .filter(|(_, d)| d.estado.as_ref() == Some(state))
            .flat_map(|(&id, d)| (0..d.fases.len()).map(move |f| (id, f)))
            .collect(),
        EntrySource::Fixed(_)
        | EntrySource::Participants { .. }
        | EntrySource::CbfRanking { .. }
        | EntrySource::ContinentalQualifiers { .. }
        | EntrySource::ForeignDraw { .. }
        | EntrySource::ConfederationQualifiers { .. }
        | EntrySource::Combined(_) => Vec::new(),
    }
}

/// As fases que precisam terminar antes de `stage` abrir. Na exclusao do
/// ranking, as que trazem clubes de fora para a competicao excluida.
fn dependencias<'a>(
    vigentes: &BTreeMap<&'a str, &'a CompetitionDef>,
    stage: &'a StageDef,
) -> impl Iterator<Item = No<'a>> {
    stage
        .entrada()
        .fontes()
        .iter()
        .flat_map(|fonte| match fonte {
            EntrySource::CbfRanking {
                exclude_comp: Some(id),
                ..
            } => vigentes
                .get(id.as_str())
                .into_iter()
                .flat_map(|d| &d.fases)
                .flat_map(|f| f.entrada().fontes())
                .flat_map(|f| origens(vigentes, f))
                .filter(|o| o.0 != id)
                .collect(),
            _ => origens(vigentes, fonte),
        })
}

/// As fases em ordem de prioridade, cada uma depois das suas origens; no erro, a
/// primeira presa num ciclo.
#[allow(clippy::type_complexity)]
fn ordenar<'a>(
    calendario: &'a Calendario,
    vigentes: &BTreeMap<&'a str, &'a CompetitionDef>,
) -> Result<Vec<(No<'a>, &'a CompetitionDef, &'a StageDef)>, No<'a>> {
    let mut pendentes: Vec<_> = calendario
        .competicoes
        .iter()
        .filter_map(|id| vigentes.get(id.as_str()).copied())
        .flat_map(|d| {
            let fases = d.fases.iter().enumerate();
            fases.map(move |(i, s)| ((d.id.as_str(), i), d, s))
        })
        .collect();
    let mut faltam: BTreeSet<No> = pendentes.iter().map(|p| p.0).collect();
    let mut ordem = Vec::with_capacity(pendentes.len());
    while let Some(&(primeiro, ..)) = pendentes.first() {
        let pronta = pendentes
            .iter()
            .position(|p| !dependencias(vigentes, p.2).any(|o| faltam.contains(&o)))
            .ok_or(primeiro)?;
        let fase = pendentes.remove(pronta);
        faltam.remove(&fase.0);
        ordem.push(fase);
    }
    Ok(ordem)
}

/// [`agendar`] sobre o que o save embutiu do pack.
pub fn agenda_do_mundo(world: &World, temporada: u16) -> Result<Agenda, CalendarError> {
    agenda_filtrada(world, temporada, |_| true)
}

/// [`agenda_do_mundo`] so com as competicoes que `inclui` aceita (Story 18.2:
/// as que estao na `temporada` hoje).
pub fn agenda_filtrada(
    world: &World,
    temporada: u16,
    inclui: impl Fn(&CompetitionDef) -> bool,
) -> Result<Agenda, CalendarError> {
    let origem = |c: ClubId| Some(world.clubes.get(c).ok()?.origem.as_ref()?.as_str());
    let amistosos = world
        .partidas
        .iter()
        .filter(|(_, f)| f.fase.is_none())
        .filter_map(|(_, f)| Some((f.data, [origem(f.mandante)?, origem(f.visitante)?])));
    agendar(
        &world.calendario,
        world
            .competicoes
            .iter()
            .map(|(_, c)| &c.def)
            .filter(|d| inclui(d)),
        amistosos,
        temporada,
    )
}

/// As datas da `fase` na `temporada`: as do pack ou, sem elas, as da `agenda`.
pub(crate) fn datas_da_fase(
    world: &World,
    fase: FaseId,
    temporada: u16,
    agenda: &Agenda,
) -> Result<Vec<Date>, CoreError> {
    let stage = world.fase_def(fase)?;
    if stage.datas().is_empty() {
        let id = world.competicoes.get(fase.competicao)?.def.id.clone();
        let fase = agenda.get(&(id, usize::from(fase.fase)));
        return Ok(fase.map_or_else(Vec::new, |f| f.datas.clone()));
    }
    let def = &world.competicoes.get(fase.competicao)?.def;
    stage
        .datas()
        .iter()
        .map(|&d| super::data_na_temporada(def, temporada, d))
        .collect()
}

/// O peso do jogo, que define o bonus de "jogo da vida" do time menor.
// O serde grava a posicao da declaracao: variante nova vai no fim.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum TipoPartida {
    Amistoso,
    Liga,
    Copa,
    Classico,
    /// Amistoso entre selecoes, no limite padrao de trocas.
    AmistosoSelecao,
    /// Amistoso entre selecoes em que os dois lados acordaram o limite
    /// ampliado de trocas.
    AmistosoSelecaoComAcordo,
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

#[cfg(test)]
#[path = "calendar/tests.rs"]
mod tests;
