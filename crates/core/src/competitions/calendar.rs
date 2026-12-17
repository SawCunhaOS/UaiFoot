//! Partidas marcadas, indexadas por [`MatchId`] e consultadas por [`Date`], e o
//! alocador que da uma data a cada rodada da temporada sem que um clube jogue
//! duas vezes no mesmo dia.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uaifoot_rules::{
    Calendario, CompetitionDef, DiaDoAno, EntrySource, PreferredWeekday, ScheduleWindow, StageDef,
};

use super::data_na_temporada;
use crate::national::ligas_estrangeiras::eh_liga_propria;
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
/// Frente LB: por onde um clube possivel chega a uma fase: as faixas de
/// classificacao `(fase de origem, de, ate)` das entradas
/// [`EntrySource::FromOutcome`] encadeadas; vazio para quem entra direto.
type Caminho<'a> = Vec<(No<'a>, u16, u16)>;
/// Os clubes possiveis de uma fase, cada um com os caminhos por onde chega.
type Possiveis<'a> = BTreeMap<&'a str, BTreeSet<Caminho<'a>>>;
/// Quem ja tem compromisso em cada dia, e por qual caminho.
type Ocupacao<'a> = BTreeMap<Date, Possiveis<'a>>;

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
/// [`Calendario::competicoes`] (uma origem sempre antes de quem depende dela).
/// As rodadas de cada fase se espalham pela fatia dela na janela (a parte
/// proporcional as datas da fase, entre as fases sem `datas` da competicao),
/// cada uma no primeiro dia livre a partir do alvo; se nao couberem assim, no
/// primeiro dia livre da janela. Duas fases so dividem um dia se nenhum clube
/// puder estar nas duas.
///
/// Frente CA (16/12/2026): a alocacao era so gulosa e 38 rodadas a cada 3
/// dias numa janela de abril a dezembro acabavam em julho, deixando o clube
/// cinco meses sem jogo.
// ponytail: os clubes de uma fase encadeada sao todos os que a origem permite, e
// a alocacao nao retrocede: a prioridade do pack resolve o aperto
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
        let direto: Possiveis = clubes.map(|c| (c, BTreeSet::from([Vec::new()]))).into();
        let clubes = clubes.into_iter().collect();
        if data.year() == i32::from(temporada)
            && (reservado(None, data, &clubes) || !ocupar(&mut ocupacao, data, &direto))
        {
            return Err(falta(("amistoso", 0), 1));
        }
    }

    let mut ordem = ordenar(calendario, &vigentes).map_err(|no| falta(no, 1))?;
    // frente SB: as ligas proprias dos estrangeiros por ultimo (ninguem
    // depende delas), para saberem todas as datas continentais
    ordem.sort_by_key(|(_, def, _)| eh_liga_propria(def));
    let estaduais = Estaduais::de(&vigentes);

    // os clubes possiveis de cada fase; a ordem garante a origem antes
    let mut clubes: BTreeMap<No, BTreeSet<&str>> = BTreeMap::new();
    let mut caminhos: BTreeMap<No, Possiveis> = BTreeMap::new();
    for &(no, def, stage) in &ordem {
        let mut possiveis = BTreeSet::new();
        let mut por_onde = Possiveis::new();
        for fonte in stage.entrada().fontes() {
            // frente LB: quem vem de uma classificacao leva a faixa dela no
            // caminho; os demais entram direto
            if let EntrySource::FromOutcome {
                comp_id,
                stage_idx,
                from_rank,
                to_rank,
            } = fonte
            {
                let origem = (comp_id.as_str(), usize::from(*stage_idx));
                for (&c, cs) in caminhos.get(&origem).into_iter().flatten() {
                    for caminho in cs {
                        let mut caminho = caminho.clone();
                        caminho.push((origem, *from_rank, *to_rank));
                        por_onde.entry(c).or_default().insert(caminho);
                    }
                }
                possiveis.extend(clubes.get(&origem).into_iter().flatten());
                continue;
            }
            // os clubes desta fonte, que entram direto
            let mut novos = BTreeSet::new();
            let todos = &mut possiveis;
            let possiveis = &mut novos;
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
                // ponytail: os estrangeiros sorteados nao entram aqui (o sorteio
                // e do dia); a liga propria deles evita as datas continentais
                // (frente SB, abaixo). Recopa e Mundial tem datas proprias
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
            for &c in &novos {
                por_onde.entry(c).or_default().insert(Vec::new());
            }
            todos.extend(novos);
        }
        for barrado in barrados(calendario, def) {
            possiveis.remove(barrado);
            por_onde.remove(barrado);
        }
        clubes.insert(no, possiveis);
        caminhos.insert(no, por_onde);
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
    // frente SE (choque de 18/11/2029 na junção com a LB): o estrangeiro
    // sorteado numa continental pode seguir dela para quem se classifica por
    // ela (o Super Mundial pela final da Libertadores, a Recopa); a ordem
    // traz cada origem antes de quem depende dela
    let mut com_estrangeiro: BTreeSet<&str> = BTreeSet::new();
    for &(_, def, stage) in &ordem {
        let alcanca = def.continental()
            || stage.entrada().fontes().iter().any(|f| {
                origens(&vigentes, f)
                    .iter()
                    .any(|(id, _)| com_estrangeiro.contains(id))
            });
        if alcanca {
            com_estrangeiro.insert(def.id.as_str());
        }
    }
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
                    clubes
                        .get(&no)
                        .zip(caminhos.get(&no))
                        .is_some_and(|(c, p)| {
                            !reservado(Some(def), data, c) && ocupar(&mut ocupacao, data, p)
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
        let (Some(janela), Some(possiveis), Some(por_onde)) =
            (def.window, clubes.get(&no), caminhos.get(&no))
        else {
            return Err(falta(no, 1));
        };
        // depois do ultimo jogo de cada origem
        let piso = antes_de(&vigentes, &estaduais, def, stage)
            .filter_map(|origem| datas.get(&origem)?.last().copied())
            .max()
            .and_then(|ultima| ultima.add_days(1).ok());
        let (inicio, fim) = (dia_de(def, janela.start), dia_de(def, janela.end));
        // a fatia da fase: termina na proporcao das datas ate ela entre as
        // fases sem `datas` da competicao, para as seguintes caberem depois
        let sem_datas = def.fases.iter().filter(|f| f.datas().is_empty());
        let total: usize = sem_datas.clone().map(StageDef::total_datas).sum();
        let ate_aqui: usize = (def.fases.iter().take(no.1 + 1))
            .filter(|f| f.datas().is_empty())
            .map(StageDef::total_datas)
            .sum();
        let fim_da_fatia = inicio.zip(fim).and_then(|(i, f)| {
            let dias = i64::from(f.days_since(i)) * i64::try_from(ate_aqui).ok()?
                / i64::try_from(total).ok()?.max(1);
            i.add_days(i32::try_from(dias).ok()?).ok()
        });
        // frente SB: o estrangeiro pode estar em qualquer continental (o
        // sorteio e do dia) e no que vem delas: a liga propria nao usa
        // nenhuma data dessas
        let continentais: BTreeSet<Date> = if eh_liga_propria(def) {
            datas
                .iter()
                .filter(|((id, _), _)| com_estrangeiro.contains(id))
                .flat_map(|(_, d)| d.iter().copied())
                .collect()
        } else {
            BTreeSet::new()
        };
        let tentar = |preferred, espalhar: bool| {
            alocar(
                ScheduleWindow {
                    preferred,
                    ..janela
                },
                (inicio, fim),
                piso,
                // o estadual curto joga no fim da janela, colado no Brasileiro
                fim_da_fatia
                    .filter(|_| espalhar)
                    .map(|f| (f, estadual(def))),
                // os jogos de uma rodada eliminatoria (ida e volta) ficam juntos
                stage.eliminatoria().map_or(1, |(e, _)| e.jogos.jogos()),
                stage.total_datas(),
                |data| {
                    !pausada(def, data)
                        && !continentais.contains(&data)
                        && !reservado(Some(def), data, possiveis)
                        && ocupacao.get(&data).is_none_or(|dia| cabe(dia, por_onde))
                },
            )
        };
        // o dia preferido vale mais que o espalhamento: a copa de meio de
        // semana nao invade o fim de semana do Brasileiro
        let alocadas = tentar(janela.preferred, true)
            .or_else(|_| tentar(janela.preferred, false))
            .or_else(|_| tentar(PreferredWeekday::Any, true))
            .or_else(|_| tentar(PreferredWeekday::Any, false))
            .map_err(|rodada| falta(no, rodada))?;
        for &data in &alocadas {
            marcar(ocupacao.entry(data).or_default(), por_onde);
        }
        datas.insert(no, alocadas);
    }
    // uma fase de data fixa tambem so abre depois das origens alocadas
    for &(no, def, stage) in &ordem {
        let Some(&abertura) = datas.get(&no).and_then(|d| d.first()) else {
            continue;
        };
        let tarde = antes_de(&vigentes, &estaduais, def, stage)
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
fn ocupar<'a>(ocupacao: &mut Ocupacao<'a>, data: Date, clubes: &Possiveis<'a>) -> bool {
    let dia = ocupacao.entry(data).or_default();
    let livre = cabe(dia, clubes);
    if livre {
        marcar(dia, clubes);
    }
    livre
}

/// Frente LB: os `clubes` cabem no `dia` se nenhum deles ja tem compromisso
/// nele, salvo quando cada caminho de la e cada um de ca se excluem
/// ([`exclusivos`]): os 3os dos grupos da Libertadores, nos playoffs da
/// Sul-Americana, nunca estao nas oitavas dela, e as duas dividem a data.
fn cabe(dia: &Possiveis<'_>, clubes: &Possiveis<'_>) -> bool {
    clubes.iter().all(|(c, aqui)| {
        dia.get(c)
            .is_none_or(|la| la.iter().all(|a| aqui.iter().all(|b| exclusivos(a, b))))
    })
}

/// Dois caminhos se excluem quando passam pela mesma fase em faixas de
/// classificacao sem posicao em comum: o clube termina numa so.
fn exclusivos(a: &Caminho<'_>, b: &Caminho<'_>) -> bool {
    a.iter().any(|&(no, de, ate)| {
        b.iter()
            .any(|&(outro, d, t)| outro == no && (ate < d || t < de))
    })
}

/// Marca os `clubes` no `dia`, com os caminhos.
fn marcar<'a>(dia: &mut Possiveis<'a>, clubes: &Possiveis<'a>) {
    for (&c, caminhos) in clubes {
        dia.entry(c).or_default().extend(caminhos.iter().cloned());
    }
}

/// Teto do espacamento entre rodadas de liga ou grupos ao espalhar: uma por
/// semana, o ritmo dos estaduais e das Series C e D (tabelas da CBF de 2025).
const MAX_DIAS_ENTRE_RODADAS: i64 = 7;
/// Teto entre rodadas eliminatorias de ida e volta ao espalhar: a ida e a
/// volta numa semana e uma semana de folga, como no mata-mata da Serie D.
const MAX_DIAS_ENTRE_RODADAS_ELIMINATORIAS: i64 = 14;

/// `n` datas aceitas da janela, espacadas pelo intervalo minimo; no erro, a
/// data (1-based) que ficou sem lugar. As datas vem em blocos de `bloco` (os
/// jogos de uma rodada eliminatoria). Com `alvo_final`, o bloco `b` de `k`
/// busca a partir do seu alvo, `b/(k-1)` do caminho entre o inicio e
/// `alvo_final` (rodadas espalhadas), e os outros jogos do bloco logo depois;
/// sem ele, todas a partir do inicio (as primeiras datas livres). Quando o
/// teto de ritmo encurta o caminho, ele comeca no inicio ou, com o `bool` de
/// `alvo_final`, termina no alvo final.
fn alocar(
    janela: ScheduleWindow,
    (inicio, fim): (Option<Date>, Option<Date>),
    piso: Option<Date>,
    alvo_final: Option<(Date, bool)>,
    bloco: usize,
    n: usize,
    livre: impl Fn(Date) -> bool,
) -> Result<Vec<Date>, usize> {
    let falhou = |datas: &[Date]| datas.len() + 1;
    let (Some(inicio), Some(fim)) = (inicio.map(|i| piso.map_or(i, |p| p.max(i))), fim) else {
        return Err(1);
    };
    let bloco = bloco.max(1);
    let passos = i64::try_from(n.div_ceil(bloco).saturating_sub(1).max(1)).unwrap_or(1);
    // o espalhamento para no ritmo real: rodada de liga semanal, rodada
    // eliminatoria (ida e volta) a cada duas semanas; uma fase curta numa
    // janela longa joga nesse ritmo desde o inicio, sem semanas vazias
    let teto = if bloco == 1 {
        MAX_DIAS_ENTRE_RODADAS
    } else {
        MAX_DIAS_ENTRE_RODADAS_ELIMINATORIAS
    };
    // so inteiros: o alvo cai no dia inteiro abaixo da fracao
    let caminho = i64::from(alvo_final.map_or(0, |(a, _)| a.days_since(inicio).max(0)));
    let vao = caminho.min(teto * passos);
    let inicio = match alvo_final {
        Some((_, true)) => inicio
            .add_days(i32::try_from(caminho - vao).unwrap_or(0))
            .unwrap_or(inicio),
        _ => inicio,
    };
    let mut datas: Vec<Date> = Vec::with_capacity(n);
    for i in 0..n {
        let alvo = i64::try_from(i / bloco).map_or(0, |b| vao * b / passos);
        let alvo = inicio
            .add_days(i32::try_from(alvo).unwrap_or(0))
            .unwrap_or(inicio);
        let mut candidata = match datas.last() {
            Some(&u) => u
                .add_days(i32::from(janela.min_gap_days.max(1)))
                .map_err(|_| falhou(&datas))?
                .max(alvo),
            None => alvo,
        };
        loop {
            if candidata > fim {
                return Err(falhou(&datas));
            }
            let preferida = match janela.preferred {
                PreferredWeekday::Any => true,
                PreferredWeekday::Weekend => {
                    matches!(candidata.weekday(), Weekday::Sabado | Weekday::Domingo)
                }
                PreferredWeekday::Midweek => matches!(
                    candidata.weekday(),
                    Weekday::Terca | Weekday::Quarta | Weekday::Quinta
                ),
            };
            if preferida && livre(candidata) {
                datas.push(candidata);
                break;
            }
            candidata = candidata.add_days(1).map_err(|_| falhou(&datas))?;
        }
    }
    Ok(datas)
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

/// Os estaduais vigentes, montados uma vez por agenda para o [`antes_de`]:
/// antes, cada chamada varria todas as competicoes e os participantes de cada
/// estadual (quadratico; ~16% da validacao do pack full).
pub(super) struct Estaduais<'a> {
    /// Todas as fases dos estaduais, na ordem de `vigentes`.
    fases: Vec<No<'a>>,
    /// Os clubes que jogam algum estadual.
    clubes: BTreeSet<&'a str>,
}

impl<'a> Estaduais<'a> {
    pub(super) fn de(vigentes: &BTreeMap<&'a str, &'a CompetitionDef>) -> Self {
        let mut fases = Vec::new();
        let mut clubes = BTreeSet::new();
        for (&id, e) in vigentes.iter().filter(|(_, e)| estadual(e)) {
            fases.extend((0..e.fases.len()).map(|f| (id, f)));
            clubes.extend(e.participantes.iter().map(String::as_str));
        }
        Self { fases, clubes }
    }

    /// Regra do usuario (16/12/2026): o estadual vem sempre antes do
    /// Brasileiro. Uma divisao nacional (com `divisao` e sem `estado`) que
    /// divide clubes com algum estadual e do mesmo pais que eles: so abre
    /// depois de todos.
    fn brasileiro(&self, def: &CompetitionDef) -> bool {
        def.estado.is_none()
            && def.divisao.is_some()
            && def
                .participantes
                .iter()
                .any(|c| self.clubes.contains(c.as_str()))
    }
}

/// O campeonato de uma UF. As copas regionais tambem tem `estado` (a regiao,
/// como "NORDESTE"), mas correm junto com os estaduais e nao entram na regra.
fn estadual(def: &CompetitionDef) -> bool {
    def.estado.as_ref().is_some_and(|uf| uf.len() == 2)
}

/// [`dependencias`] mais, numa divisao do [`Estaduais::brasileiro`], todas as
/// fases dos estaduais.
fn antes_de<'a>(
    vigentes: &BTreeMap<&'a str, &'a CompetitionDef>,
    estaduais: &Estaduais<'a>,
    def: &'a CompetitionDef,
    stage: &'a StageDef,
) -> impl Iterator<Item = No<'a>> {
    let deles: &[No<'a>] = if estaduais.brasileiro(def) {
        &estaduais.fases
    } else {
        &[]
    };
    dependencias(vigentes, stage).chain(deles.iter().copied())
}

/// As fases em ordem de prioridade, cada uma depois das suas origens; no erro, a
/// primeira presa num ciclo.
///
/// Ordenacao topologica de Kahn, O(F+E): entre as fases prontas sai sempre a de
/// menor posicao no calendario, a mesma ordem da varredura quadratica antiga
/// (que tirava a primeira pronta a cada passo). Uma origem fora do calendario
/// nao prende ninguem; com `id` repetido, vale a primeira posicao.
#[allow(clippy::type_complexity)]
fn ordenar<'a>(
    calendario: &'a Calendario,
    vigentes: &BTreeMap<&'a str, &'a CompetitionDef>,
) -> Result<Vec<(No<'a>, &'a CompetitionDef, &'a StageDef)>, No<'a>> {
    let fases: Vec<_> = calendario
        .competicoes
        .iter()
        .filter_map(|id| vigentes.get(id.as_str()).copied())
        .flat_map(|d| {
            let fases = d.fases.iter().enumerate();
            fases.map(move |(i, s)| ((d.id.as_str(), i), d, s))
        })
        .collect();
    let mut posicao: BTreeMap<No, usize> = BTreeMap::new();
    for (i, f) in fases.iter().enumerate() {
        posicao.entry(f.0).or_insert(i);
    }
    // quantas origens distintas faltam a cada fase e quem espera por cada uma
    let estaduais = Estaduais::de(vigentes);
    let mut faltam = vec![0_usize; fases.len()];
    let mut esperam: Vec<Vec<usize>> = vec![Vec::new(); fases.len()];
    for (i, &(_, def, stage)) in fases.iter().enumerate() {
        let origens: BTreeSet<usize> = antes_de(vigentes, &estaduais, def, stage)
            .filter_map(|o| posicao.get(&o).copied())
            .collect();
        faltam[i] = origens.len();
        for o in origens {
            esperam[o].push(i);
        }
    }
    let mut prontas: BTreeSet<usize> = (0..fases.len()).filter(|&i| faltam[i] == 0).collect();
    let mut feitas = vec![false; fases.len()];
    let mut ordem = Vec::with_capacity(fases.len());
    while let Some(i) = prontas.pop_first() {
        feitas[i] = true;
        ordem.push(fases[i]);
        for &j in &esperam[i] {
            faltam[j] -= 1;
            if faltam[j] == 0 {
                prontas.insert(j);
            }
        }
    }
    match feitas.iter().position(|&f| !f) {
        Some(presa) => Err(fases[presa].0),
        None => Ok(ordem),
    }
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
    agendar(
        &world.calendario,
        world
            .competicoes
            .iter()
            .map(|(_, c)| &c.def)
            .filter(|d| inclui(d)),
        amistosos(world),
        temporada,
    )
}

/// Os amistosos marcados, com os `id`s de pack dos dois lados; sem `origem`,
/// o jogo nao entra.
fn amistosos(world: &World) -> impl Iterator<Item = (Date, [&str; 2])> {
    let origem = |c: ClubId| Some(world.clubes.get(c).ok()?.origem.as_ref()?.as_str());
    world
        .partidas
        .iter()
        .filter(|(_, f)| f.fase.is_none())
        .filter_map(move |(_, f)| Some((f.data, [origem(f.mandante)?, origem(f.visitante)?])))
}

/// As competicoes que estao hoje na `temporada` (Story 18.2: a europeia ja esta
/// na seguinte depois da virada de junho).
fn defs_da_temporada(world: &World, temporada: u16) -> impl Iterator<Item = &CompetitionDef> {
    world
        .competicoes
        .iter()
        .map(|(_, c)| &c.def)
        .filter(move |d| super::temporada_em(d, world.data) == temporada)
}

/// Tudo o que [`agenda_da_temporada`] le do mundo: a agenda e funcao pura disto
/// e da temporada.
#[derive(Clone, Debug)]
struct EntradaDaAgenda {
    calendario: Calendario,
    defs: Vec<CompetitionDef>,
    amistosos: Vec<(Date, [String; 2])>,
}

impl EntradaDaAgenda {
    fn do_mundo(world: &World, temporada: u16) -> Self {
        Self {
            calendario: world.calendario.clone(),
            defs: defs_da_temporada(world, temporada).cloned().collect(),
            amistosos: amistosos(world)
                .map(|(d, [a, b])| (d, [a.to_owned(), b.to_owned()]))
                .collect(),
        }
    }

    /// A entrada de hoje e esta? Compara sem copiar nada.
    fn vale_para(&self, world: &World, temporada: u16) -> bool {
        self.calendario == world.calendario
            && defs_da_temporada(world, temporada).eq(&self.defs)
            && amistosos(world).eq(self
                .amistosos
                .iter()
                .map(|(d, [a, b])| (*d, [a.as_str(), b.as_str()])))
    }
}

/// Item G (Docs/plano-perf-pack-full.md): as agendas de temporada ja montadas,
/// cada uma com a entrada de que saiu. So [`atualizar_agendas`] escreve; quem le
/// confere a entrada antes de usar, entao um cache velho nunca muda resultado.
/// Fora do save (`#[serde(skip)]`) e da comparacao de mundos: duas
/// [`AgendasEmCache`] sao sempre iguais.
#[derive(Clone, Debug, Default)]
pub struct AgendasEmCache(BTreeMap<u16, (EntradaDaAgenda, Result<Agenda, CalendarError>)>);

impl AgendasEmCache {
    /// As temporadas com agenda guardada, em ordem.
    pub fn temporadas(&self) -> impl Iterator<Item = u16> + '_ {
        self.0.keys().copied()
    }
}

impl PartialEq for AgendasEmCache {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for AgendasEmCache {}

/// [`agenda_filtrada`] com as competicoes que estao hoje na `temporada`, a que a
/// [`AberturaDeLigas`](super::AberturaDeLigas) usa: do cache do mundo quando a
/// entrada nao mudou, senao montada na hora.
pub fn agenda_da_temporada(
    world: &World,
    temporada: u16,
) -> Result<Cow<'_, Agenda>, CalendarError> {
    match world.agendas.0.get(&temporada) {
        Some((entrada, agenda)) if entrada.vale_para(world, temporada) => {
            agenda.as_ref().map(Cow::Borrowed).map_err(Clone::clone)
        }
        _ => agenda_filtrada(world, temporada, |d| {
            super::temporada_em(d, world.data) == temporada
        })
        .map(Cow::Owned),
    }
}

/// As temporadas cuja agenda a abertura do dia consulta: as das competicoes
/// vigentes do calendario com alguma fase sem `datas`.
pub(crate) fn temporadas_com_agenda(world: &World) -> BTreeSet<u16> {
    let no_calendario: BTreeSet<&str> = world
        .calendario
        .competicoes
        .iter()
        .map(String::as_str)
        .collect();
    world
        .competicoes
        .iter()
        .map(|(_, c)| &c.def)
        .filter(|d| no_calendario.contains(d.id.as_str()))
        .filter(|d| d.fases.iter().any(|f| f.datas().is_empty()))
        .map(|d| (d, super::temporada_em(d, world.data)))
        .filter(|&(d, t)| d.vigente(t))
        .map(|(_, t)| t)
        .collect()
}

/// Antes da abertura do dia: guarda no mundo a agenda de cada temporada de
/// [`temporadas_com_agenda`], remontando so a que teve a entrada mudada
/// (virada, competicoes, ranking, vagas, amistosos). Nao muda nenhum resultado,
/// so evita remontar a mesma agenda todo dia.
pub fn atualizar_agendas(world: &mut World) {
    let temporadas = temporadas_com_agenda(world);
    let mut cache = std::mem::take(&mut world.agendas.0);
    cache.retain(|&t, (entrada, _)| temporadas.contains(&t) && entrada.vale_para(world, t));
    for t in temporadas {
        cache.entry(t).or_insert_with(|| {
            let agenda = agenda_filtrada(world, t, |d| super::temporada_em(d, world.data) == t);
            (EntradaDaAgenda::do_mundo(world, t), agenda)
        });
    }
    world.agendas.0 = cache;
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
    /// O público pagante e sócio no estádio, gravado pelas finanças no dia
    /// do jogo junto da bilheteria (só mandante com caixa); `0` antes disso
    /// ou sem registro. Alimenta a meta de média de público do patrocínio.
    #[serde(default)]
    pub publico: u32,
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
