//! O calendario do pack: datas e janelas validas e uma data para cada rodada de
//! cada temporada, sem clube com dois jogos no dia.

use std::collections::BTreeSet;

use uaifoot_core::parallel::par_map_sorted;
use uaifoot_core::{CoreError, Date, agendar};
use uaifoot_rules::DiaDoAno;

use super::{CALENDAR_PATH, Records, invalid};
use crate::{PackError, schema};

/// Os dias da semana se repetem a cada 28 anos (fora as viradas de seculo).
const CICLO_ANOS: u16 = 28;

pub(super) fn check_calendar(r: &Records) -> Result<(), PackError> {
    // ano comum: o dia precisa existir em todo ano
    let existe = |d: DiaDoAno| Date::new(2001, d.mes, d.dia).is_ok();
    let intervalo = |inicio, fim| existe(inicio) && existe(fim) && inicio <= fim;
    let calendario = &r.calendario;
    if !calendario.continental_reserve.iter().all(|&d| existe(d)) {
        let motivo = "continental_reserve com data invalida";
        return Err(invalid(CALENDAR_PATH, "calendario", motivo));
    }
    if !calendario
        .world_cup_windows
        .iter()
        .all(|j| intervalo(j.start, j.end))
    {
        let motivo = "world_cup_windows com data invalida ou fim antes do inicio";
        return Err(invalid(CALENDAR_PATH, "calendario", motivo));
    }
    if !calendario
        .fifa_windows
        .iter()
        .all(|j| intervalo(j.start, j.end))
    {
        let motivo = "fifa_windows com data invalida ou fim antes do inicio";
        return Err(invalid(CALENDAR_PATH, "calendario", motivo));
    }
    // a temporada e o ano civil: a virada o fecha, depois do ultimo jogo
    if calendario.virada.is_some_and(|v| v.mes != 12) {
        let motivo = "a virada precisa ser em dezembro";
        return Err(invalid(CALENDAR_PATH, "calendario", motivo));
    }
    for (id, def) in &r.competicoes {
        let path = format!("competicoes/{id}.ron");
        let recusa = |motivo| PackError::InvalidCompetition {
            caminho: path.clone(),
            motivo,
        };
        // Story 18.2: com virada propria, os dias depois dela vem antes (sao do
        // ano anterior)
        let ordem = |d: DiaDoAno| (!def.ano_anterior(d), d);
        let em_ordem = |a: DiaDoAno, b: DiaDoAno| existe(a) && existe(b) && ordem(a) <= ordem(b);
        if def.virada.is_some_and(|v| !existe(v)) {
            return Err(recusa("virada invalida"));
        }
        if def
            .window
            .is_some_and(|j| !em_ordem(j.start, j.end) || j.min_gap_days == 0)
        {
            return Err(recusa(
                "window precisa de datas validas em ordem e min_gap_days >= 1",
            ));
        }
        let mut dias = def
            .fases
            .iter()
            .flat_map(|f| f.datas())
            .copied()
            .chain(def.window.map(|j| j.end));
        if calendario.competicoes.contains(id)
            && def.virada.is_none()
            && calendario.virada.is_some_and(|v| dias.any(|d| d > v))
        {
            return Err(recusa("data de fase ou fim de window depois da virada"));
        }
        if def.window.is_none() && def.fases.iter().any(|f| f.datas().is_empty()) {
            return Err(recusa("fase sem datas numa competicao sem window"));
        }
        if def.exclude_continental
            && def
                .participantes
                .iter()
                .any(|c| calendario.conmebol.contains(c))
        {
            return Err(recusa(
                "participante da conmebol numa competicao com exclude_continental",
            ));
        }
    }
    check_capacity(r)
}

/// Aloca as temporadas em que o calendario pode mudar: a partir de cada inicio
/// ou fim de vigencia, Copa ou ano de amistosos, um ciclo de dias da semana.
fn check_capacity(r: &Records) -> Result<(), PackError> {
    let agendadas = r
        .competicoes
        .values()
        .filter(|d| r.calendario.competicoes.contains(&d.id));
    let vigencias = agendadas.flat_map(|d| {
        let depois = d.valid_until.map(|ate| ate.saturating_add(1));
        [Some(d.valid_from), depois].into_iter().flatten()
    });
    let eventos = r
        .calendario
        .world_cup_windows
        .iter()
        .map(|j| j.year)
        .chain(r.amistosos.keys().copied())
        .flat_map(|ano| [ano, ano.saturating_add(1)]);
    let temporadas: Vec<u16> = vigencias
        .chain(eventos)
        .flat_map(|ano| ano..ano.saturating_add(CICLO_ANOS))
        .filter(|ano| (1..=9999).contains(ano))
        .collect::<BTreeSet<u16>>()
        .into_iter()
        .collect();
    // Cada temporada se agenda sozinha (o `agendar` inteiro, ~60 vezes no pack
    // full): em paralelo pela feature `parallel` do core. O resultado volta na
    // ordem das temporadas, e o `collect` para no primeiro `Err`: o erro e o da
    // temporada mais antiga que falha, com 1 ou N threads.
    par_map_sorted(&temporadas, |&temporada| {
        let amistosos = r.amistosos.get(&temporada).into_iter().flatten();
        let amistosos = amistosos.filter_map(|a| {
            let data = schema::parse_date(&a.data)?;
            Some((data, [a.mandante.as_str(), a.visitante.as_str()]))
        });
        agendar(&r.calendario, r.competicoes.values(), amistosos, temporada).map(drop)
    })
    .into_iter()
    .collect::<Result<(), _>>()
    .map_err(|e| CoreError::from(e).into())
}
