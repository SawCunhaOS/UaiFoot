//! A agenda anual ou mensal: jogos marcados, rodadas ainda sem confronto e as
//! datas continentais, filtradas por clube e competicao.

use uaifoot_core::{
    Agenda, ClubId, CompetitionId, CoreError, Date, FaseId, MatchId, SimState, World,
    agenda_do_mundo,
};

use super::competitions::nome_clube;
use crate::EngineError;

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
pub struct CalendarView {
    pub temporada: u16,
    /// Em ordem de data.
    pub entradas: Vec<CalendarEntryView>,
}

/// A agenda da temporada da data atual do mundo. Erra se o calendario nao tem
/// data para alguma rodada.
pub fn calendar_view(
    state: &SimState,
    filtro: CalendarFilter,
) -> Result<CalendarView, EngineError> {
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
    rodadas(world, &agenda, filtro, |fase, rodada, data| {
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
    Ok(CalendarView {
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
            if encerrada(world, fase, agendada.datas.first()) {
                continue;
            }
            if let Some(clube) = filtro.clube {
                let origem = world.clubes.get(clube)?.origem.as_ref();
                let possivel = origem.is_some_and(|o| agendada.clubes.contains(o.as_str()));
                if !possivel || fora(world, fase, clube) {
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
/// neste ano.
fn encerrada(world: &World, fase: FaseId, primeira: Option<&Date>) -> bool {
    let ano = world.data.year();
    let liga = world.ligas.get(&fase).map(|l| l.temporada);
    let chave = world.chaves.get(&fase).map(|c| c.temporada);
    let aberta = [liga, chave]
        .into_iter()
        .flatten()
        .any(|t| i32::from(t) == ano);
    !aberta && primeira.is_some_and(|&d| d < world.data)
}

/// A fase ja abriu neste ano sem o `clube`, ou ele ja caiu na chave.
fn fora(world: &World, fase: FaseId, clube: ClubId) -> bool {
    let ano = world.data.year();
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
