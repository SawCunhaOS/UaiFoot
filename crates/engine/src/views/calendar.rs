//! A agenda anual ou mensal ([`agenda_view`]: jogos marcados, rodadas ainda sem
//! confronto e as datas continentais) e a grade mensal da tela Calendario
//! ([`calendar_view`]: jogos, "se classificar", datas FIFA e prazos de meta).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use uaifoot_core::rules::EntrySource;
use uaifoot_core::{
    Agenda, ClubId, CompetitionId, Contract, CoreError, Date, FaseId, MatchId, SimState, Weekday,
    World, agenda_do_mundo,
};

use super::competitions::nome_clube;
use super::home::{HomeClubDto, ShortGoalDto, club_dto, confidence, contrato_de_clube, estadio};
use crate::EngineError;
use crate::dto::format_date;

/// Quantos jogos (marcados ou condicionais) entram em "Proximos compromissos".
const UPCOMING_MATCHES: usize = 10;

/// O recorte da agenda; `None` nao filtra.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CalendarFilter {
    pub clube: Option<ClubId>,
    pub competicao: Option<CompetitionId>,
    /// `1..=12`.
    pub mes: Option<u8>,
}

/// O que ha num dia da agenda.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CalendarEntryKind {
    /// Um jogo ja marcado; amistosos nao tem competicao.
    Match {
        partida: MatchId,
        fase: Option<FaseId>,
        mandante: ClubId,
        visitante: ClubId,
        nomes: [String; 2],
        /// `[mandante, visitante]`; `None` = ainda nao disputado.
        placar: Option<[u8; 2]>,
    },
    /// Uma data reservada a uma fase cujos confrontos ainda nao sairam.
    Round {
        fase: FaseId,
        /// 1-based; em eliminatoria cada jogo (ida, volta) conta como um.
        rodada: u16,
    },
    /// Data continental, vazia ate o marco 0.5.
    ContinentalReserve,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CalendarEntryView {
    pub data: Date,
    /// Nome da competicao do jogo ou da rodada.
    pub competicao: Option<String>,
    pub kind: CalendarEntryKind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgendaView {
    pub temporada: u16,
    /// Em ordem de data.
    pub entradas: Vec<CalendarEntryView>,
}

/// A agenda da temporada da data atual do mundo. Erra se o calendario nao tem
/// data para alguma rodada.
pub fn agenda_view(state: &SimState, filtro: CalendarFilter) -> Result<AgendaView, EngineError> {
    let world = &state.world;
    let temporada = u16::try_from(world.data.year()).map_err(|_| CoreError::DateOutOfRange)?;
    let agenda = agenda_do_mundo(world, temporada).map_err(CoreError::from)?;
    let nome_competicao = |id: CompetitionId| {
        let competicao = world.competicoes.get(id).ok();
        competicao.map(|c| c.def.nome.clone())
    };
    let no_recorte = |data: Date| {
        data.year() == i32::from(temporada) && filtro.mes.is_none_or(|m| data.month() == m)
    };
    let mut entradas = Vec::new();
    for (partida, f) in world.partidas.iter() {
        let competicao = f.fase.map(|f| f.competicao);
        if !no_recorte(f.data)
            || filtro
                .clube
                .is_some_and(|c| c != f.mandante && c != f.visitante)
            || filtro.competicao.is_some_and(|c| competicao != Some(c))
        {
            continue;
        }
        entradas.push(CalendarEntryView {
            data: f.data,
            competicao: competicao.and_then(nome_competicao),
            kind: CalendarEntryKind::Match {
                partida,
                fase: f.fase,
                mandante: f.mandante,
                visitante: f.visitante,
                nomes: [f.mandante, f.visitante].map(|c| nome_clube(world, c)),
                placar: f
                    .resultado
                    .as_ref()
                    .map(|r| [r.gols_mandante, r.gols_visitante]),
            },
        });
    }
    rodadas(world, &agenda, filtro, temporada, |fase, rodada, data| {
        // com jogos marcados no dia, a rodada ja aparece por eles
        let marcada = world
            .partidas
            .iter()
            .any(|(_, f)| f.fase == Some(fase) && f.data == data);
        if no_recorte(data) && !marcada {
            entradas.push(CalendarEntryView {
                data,
                competicao: nome_competicao(fase.competicao),
                kind: CalendarEntryKind::Round { fase, rodada },
            });
        }
    })?;
    let reservada = filtro.competicao.is_none()
        && filtro.clube.is_none_or(|c| {
            let origem = world.clubes.get(c).ok().and_then(|c| c.origem.as_ref());
            origem.is_some_and(|o| {
                let conmebol = &world.calendario.conmebol;
                conmebol.iter().any(|id| id == o.as_str())
            })
        });
    if reservada && !world.calendario.conmebol.is_empty() {
        for d in &world.calendario.continental_reserve {
            let data = Date::new(i32::from(temporada), d.mes, d.dia)?;
            if no_recorte(data) {
                entradas.push(CalendarEntryView {
                    data,
                    competicao: None,
                    kind: CalendarEntryKind::ContinentalReserve,
                });
            }
        }
    }
    // estavel: no mesmo dia, jogos, rodadas e reservas, nesta ordem
    entradas.sort_by_key(|e| e.data);
    Ok(AgendaView {
        temporada,
        entradas,
    })
}

/// As datas da agenda que passam nos filtros. Para um clube, so as das fases que
/// ele ainda pode disputar: com a fase aberta, so se esta nela e nao caiu.
fn rodadas(
    world: &World,
    agenda: &Agenda,
    filtro: CalendarFilter,
    temporada: u16,
    mut cada: impl FnMut(FaseId, u16, Date),
) -> Result<(), EngineError> {
    for (id, competicao) in world.competicoes.iter() {
        if filtro.competicao.is_some_and(|c| c != id) {
            continue;
        }
        for indice in 0..competicao.def.fases.len() {
            let Some(agendada) = agenda.get(&(competicao.def.id.clone(), indice)) else {
                continue;
            };
            // o pack limita a 16 fases
            let Ok(indice) = u16::try_from(indice) else {
                continue;
            };
            let fase = FaseId {
                competicao: id,
                fase: indice,
            };
            if encerrada(world, fase, temporada, agendada.datas.first()) {
                continue;
            }
            if let Some(clube) = filtro.clube {
                let origem = world.clubes.get(clube)?.origem.as_ref();
                let possivel = origem.is_some_and(|o| agendada.clubes.contains(o.as_str()));
                if !possivel || fora(world, fase, temporada, clube) {
                    continue;
                }
            }
            for (rodada, &data) in (1..).zip(&agendada.datas) {
                cada(fase, rodada, data);
            }
        }
    }
    Ok(())
}

/// A primeira data passou sem a fase abrir: nenhuma rodada dela sera jogada
/// na `temporada`.
fn encerrada(world: &World, fase: FaseId, temporada: u16, primeira: Option<&Date>) -> bool {
    let ano = i32::from(temporada);
    let liga = world.ligas.get(&fase).map(|l| l.temporada);
    let chave = world.chaves.get(&fase).map(|c| c.temporada);
    let aberta = [liga, chave]
        .into_iter()
        .flatten()
        .any(|t| i32::from(t) == ano);
    !aberta && primeira.is_some_and(|&d| d < world.data)
}

/// A fase ja abriu na `temporada` sem o `clube`, ou ele ja caiu na chave.
fn fora(world: &World, fase: FaseId, temporada: u16, clube: ClubId) -> bool {
    let ano = i32::from(temporada);
    if let Some(liga) = world.ligas.get(&fase)
        && i32::from(liga.temporada) == ano
    {
        return !liga.clubes.contains(&clube);
    }
    world
        .chaves
        .get(&fase)
        .filter(|c| i32::from(c.temporada) == ano)
        .is_some_and(|chave| {
            let caiu = chave
                .rodadas
                .iter()
                .flatten()
                .any(|c| c.clubes.contains(&clube) && c.vencedor.is_some_and(|v| v != clube));
            caiu || !chave.clubes.contains(&clube)
        })
}

/// O recorte da tela Calendario.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CalendarScope {
    #[default]
    MyClub,
    AllCompetitions,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CommitmentKind {
    /// Jogo marcado, ou data certa ainda sem confronto (`matchup` ausente).
    Match,
    /// Data que o clube do usuario so joga se classificar.
    ConditionalMatch,
    FifaDate,
    BoardDeadline,
}

/// O mes pedido; sem `year`/`month`, o da data atual do jogo.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CalendarRequest {
    pub year: Option<i32>,
    /// `1..=12`.
    pub month: Option<u8>,
    pub scope: CalendarScope,
}

/// Os dois lados de um jogo marcado.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarMatchDto {
    pub match_id: u32,
    pub home: HomeClubDto,
    pub away: HomeClubDto,
    pub stadium: Option<String>,
    /// `[mandante, visitante]`; `None` = ainda nao disputado.
    pub score: Option<[u8; 2]>,
    /// A disputa de penaltis, `[mandante, visitante]`, se houve.
    pub penaltis: Option<[u8; 2]>,
}

/// Um compromisso num dia.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpcomingCommitment {
    pub kind: CommitmentKind,
    /// `AAAA-MM-DD`.
    pub date: String,
    /// Ultimo dia da janela FIFA.
    pub end_date: Option<String>,
    /// Nome da competicao; `None` em datas FIFA e prazos.
    pub competition: Option<String>,
    pub matchup: Option<CalendarMatchDto>,
    /// A meta que vence no prazo.
    pub goal: Option<ShortGoalDto>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarDayEntry {
    /// `AAAA-MM-DD`.
    pub date: String,
    pub day: u8,
    /// Coluna na grade: `0` = domingo ... `6` = sabado.
    pub weekday: u8,
    pub events: Vec<UpcomingCommitment>,
}

/// A grade de um mes e os proximos compromissos a partir de hoje.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarView {
    /// `None` sem sessao (e entao `days` vem vazio).
    pub today: Option<String>,
    pub has_club: bool,
    pub year: i32,
    pub month: u8,
    pub scope: CalendarScope,
    /// Todos os dias do mes, em ordem.
    pub days: Vec<CalendarDayEntry>,
    pub upcoming: Vec<UpcomingCommitment>,
}

fn coluna(dia: Weekday) -> u8 {
    match dia {
        Weekday::Domingo => 0,
        Weekday::Segunda => 1,
        Weekday::Terca => 2,
        Weekday::Quarta => 3,
        Weekday::Quinta => 4,
        Weekday::Sexta => 5,
        Weekday::Sabado => 6,
    }
}

const fn compromisso(kind: CommitmentKind, date: String) -> UpcomingCommitment {
    UpcomingCommitment {
        kind,
        date,
        end_date: None,
        competition: None,
        matchup: None,
        goal: None,
    }
}

/// O `clube` esta na fase sem depender de resultado: liga ou grupos com entrada
/// direta pela lista de participantes.
// ponytail: mata-mata e sempre condicional, e a projecao do ano seguinte usa os
// participantes de hoje (antes do acesso e rebaixamento)
fn garantido(world: &World, fase: FaseId, clube: ClubId) -> bool {
    let (Ok(competicao), Ok(clube)) = (
        world.competicoes.get(fase.competicao),
        world.clubes.get(clube),
    ) else {
        return false;
    };
    let def = &competicao.def;
    let (Some(stage), Some(origem)) =
        (def.fases.get(usize::from(fase.fase)), clube.origem.as_ref())
    else {
        return false;
    };
    stage.eliminatoria().is_none()
        && stage.entrada().fontes().iter().any(|fonte| {
            let lista = match fonte {
                EntrySource::Fixed(_) => Some(def.participantes.as_slice()),
                EntrySource::Participants { from_pos, to_pos } => usize::from(*from_pos)
                    .checked_sub(1)
                    .and_then(|de| def.participantes.get(de..usize::from(*to_pos))),
                _ => None,
            };
            lista.is_some_and(|l| l.iter().any(|c| c == origem.as_str()))
        })
}

/// Os jogos marcados e as datas ainda sem confronto do `ano` (so o `mes`, se
/// dado), em ordem de data. `clube` `None` = o mundo todo. Amistosos ficam de
/// fora.
fn jogos_do_ano(
    state: &SimState,
    clube: Option<ClubId>,
    ano: i32,
    mes: Option<u8>,
) -> Result<Vec<(Date, UpcomingCommitment)>, EngineError> {
    let world = &state.world;
    let no_recorte = |d: Date| d.year() == ano && mes.is_none_or(|m| d.month() == m);
    let nome = |fase: FaseId| {
        let competicao = world.competicoes.get(fase.competicao).ok();
        competicao.map(|c| c.def.nome.clone())
    };
    let mut marcados = BTreeSet::new();
    let mut jogos = Vec::new();
    for (id, f) in world.partidas.iter() {
        if !no_recorte(f.data) {
            continue;
        }
        // item 28 de 16/12/2026: o amistoso (sem fase) tambem e jogo da agenda;
        // antes ficava de fora do Calendario
        if let Some(fase) = f.fase {
            marcados.insert((fase, f.data));
        }
        if clube.is_some_and(|c| c != f.mandante && c != f.visitante) {
            continue;
        }
        let mut item = compromisso(CommitmentKind::Match, format_date(f.data));
        item.competition = f.fase.and_then(nome);
        item.matchup = Some(CalendarMatchDto {
            match_id: id.0,
            home: club_dto(state, f.mandante),
            away: club_dto(state, f.visitante),
            stadium: estadio(world, f.mandante),
            score: f
                .resultado
                .as_ref()
                .map(|r| [r.gols_mandante, r.gols_visitante]),
            penaltis: f.resultado.as_ref().and_then(|r| r.penaltis),
        });
        jogos.push((f.data, item));
    }
    // datas sem confronto: so deste ano e do seguinte, e nunca no passado
    let atual = world.data.year();
    if ano == atual || ano == atual + 1 {
        let temporada = u16::try_from(ano).map_err(|_| CoreError::DateOutOfRange)?;
        let agenda = match agenda_do_mundo(world, temporada) {
            Ok(agenda) => agenda,
            // o ano seguinte e so projecao: sem datas para ele, ficam os jogos
            Err(_) if ano != atual => Agenda::new(),
            Err(e) => return Err(CoreError::from(e).into()),
        };
        let filtro = CalendarFilter {
            clube,
            ..CalendarFilter::default()
        };
        rodadas(world, &agenda, filtro, temporada, |fase, _, data| {
            if data >= world.data && no_recorte(data) && !marcados.contains(&(fase, data)) {
                let kind = if clube.is_none_or(|c| garantido(world, fase, c)) {
                    CommitmentKind::Match
                } else {
                    CommitmentKind::ConditionalMatch
                };
                let mut item = compromisso(kind, format_date(data));
                item.competition = nome(fase);
                jogos.push((data, item));
            }
        })?;
    }
    jogos.sort_by_key(|(d, _)| *d);
    Ok(jogos)
}

/// As janelas FIFA do `ano`, como `(inicio, fim)`.
fn janelas_fifa(world: &World, ano: i32) -> impl Iterator<Item = (Date, Date)> + '_ {
    world.calendario.fifa_windows.iter().filter_map(move |w| {
        Some((
            Date::new(ano, w.start.mes, w.start.dia).ok()?,
            Date::new(ano, w.end.mes, w.end.dia).ok()?,
        ))
    })
}

/// O dia em que vence a meta da diretoria: o do ultimo dos jogos que restam.
// ponytail: sem jogos marcados suficientes nao ha data; o Inicio ainda mostra a meta
fn prazo_da_meta(
    world: &World,
    clube: ClubId,
    contrato: &Contract,
) -> Option<(Date, ShortGoalDto)> {
    let meta = confidence(contrato).goal?;
    let mut datas: Vec<Date> = world
        .partidas
        .iter()
        .filter(|(_, f)| {
            f.resultado.is_none()
                && f.data >= world.data
                && (f.mandante == clube || f.visitante == clube)
        })
        .map(|(_, f)| f.data)
        .collect();
    datas.sort_unstable();
    let ultimo = usize::from(meta.games_remaining).checked_sub(1)?;
    Some((*datas.get(ultimo)?, meta))
}

/// A tela Calendario; projecao pura. Erra com mes ou ano invalido.
pub fn calendar_view(
    state: Option<&SimState>,
    pedido: CalendarRequest,
) -> Result<CalendarView, EngineError> {
    let Some(state) = state else {
        return Ok(CalendarView {
            today: None,
            has_club: false,
            year: pedido.year.unwrap_or_default(),
            month: pedido.month.unwrap_or_default(),
            scope: pedido.scope,
            days: Vec::new(),
            upcoming: Vec::new(),
        });
    };
    let world = &state.world;
    let hoje = world.data;
    let ano = pedido.year.unwrap_or_else(|| hoje.year());
    let mes = pedido.month.unwrap_or_else(|| hoje.month());
    let primeiro = Date::new(ano, mes, 1)?;
    let contrato = contrato_de_clube(world);
    let (clube, visivel) = match pedido.scope {
        CalendarScope::MyClub => (contrato.map(|(c, _)| c), contrato.is_some()),
        CalendarScope::AllCompetitions => (None, true),
    };
    let prazo = contrato.and_then(|(c, k)| prazo_da_meta(world, c, &k));
    let item_prazo = |data: Date, meta: ShortGoalDto| {
        let mut item = compromisso(CommitmentKind::BoardDeadline, format_date(data));
        item.goal = Some(meta);
        item
    };
    let item_fifa = |data: Date, fim: Date| {
        let mut item = compromisso(CommitmentKind::FifaDate, format_date(data));
        item.end_date = Some(format_date(fim));
        item
    };

    let mut eventos = Vec::new();
    let mut proximos = Vec::new();
    if visivel {
        eventos = jogos_do_ano(state, clube, ano, Some(mes))?;
        let anos = [hoje.year(), hoje.year() + 1];
        let mut jogos = 0;
        for a in anos {
            for (data, item) in jogos_do_ano(state, clube, a, None)? {
                let pendente = item.matchup.as_ref().is_none_or(|m| m.score.is_none());
                if data >= hoje && pendente && jogos < UPCOMING_MATCHES {
                    jogos += 1;
                    proximos.push((data, item));
                }
            }
        }
        // so a proxima janela FIFA (ou a que esta em curso)
        let janela = anos
            .iter()
            .flat_map(|&a| janelas_fifa(world, a))
            .filter(|&(_, fim)| fim >= hoje)
            .min();
        if let Some((inicio, fim)) = janela {
            let data = inicio.max(hoje);
            proximos.push((data, item_fifa(data, fim)));
        }
        if let Some((data, meta)) = prazo {
            proximos.push((data, item_prazo(data, meta)));
        }
        // estavel: no mesmo dia, jogos, data FIFA e prazo, nesta ordem
        proximos.sort_by_key(|(d, _)| *d);
    }

    let mut days = Vec::with_capacity(31);
    // dia a dia pelo numero: somar um dia ao ultimo do calendario seria erro
    for data in (primeiro.day()..=31).map_while(|d| Date::new(ano, mes, d).ok()) {
        let mut events: Vec<_> = eventos
            .iter()
            .filter(|(d, _)| *d == data)
            .map(|(_, e)| e.clone())
            .collect();
        if visivel {
            if let Some((_, fim)) = janelas_fifa(world, ano).find(|&(i, f)| i <= data && data <= f)
            {
                events.push(item_fifa(data, fim));
            }
            if let Some((d, meta)) = prazo
                && d == data
            {
                events.push(item_prazo(d, meta));
            }
        }
        days.push(CalendarDayEntry {
            date: format_date(data),
            day: data.day(),
            weekday: coluna(data.weekday()),
            events,
        });
    }
    Ok(CalendarView {
        today: Some(format_date(hoje)),
        has_club: contrato.is_some(),
        year: ano,
        month: mes,
        scope: pedido.scope,
        days,
        upcoming: proximos.into_iter().map(|(_, e)| e).collect(),
    })
}
