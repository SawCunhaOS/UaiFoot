//! O calendario do pack: datas e janelas validas e uma data para cada rodada de
//! cada temporada, sem clube com dois jogos no dia.

use std::collections::BTreeSet;

use uaifoot_core::parallel::par_map_sorted;
use uaifoot_core::{CoreError, Date, agendar};
use uaifoot_rules::{DiaDoAno, EntrySource};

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
    // full): em paralelo pela feature `parallel` do core, em no maximo
    // `AGENDAS_SIMULTANEAS` lotes de temporadas seguidas. O resultado volta na
    // ordem das temporadas, e o `collect` para no primeiro `Err`: o erro e o da
    // temporada mais antiga que falha, com 1 ou N threads.
    let lote = temporadas.len().div_ceil(AGENDAS_SIMULTANEAS).max(1);
    let lotes: Vec<&[u16]> = temporadas.chunks(lote).collect();
    par_map_sorted(&lotes, |lote| {
        lote.iter()
            .map(|&temporada| {
                let amistosos = r.amistosos.get(&temporada).into_iter().flatten();
                let amistosos = amistosos.filter_map(|a| {
                    let data = schema::parse_date(&a.data)?;
                    Some((data, [a.mandante.as_str(), a.visitante.as_str()]))
                });
                agendar(&r.calendario, r.competicoes.values(), amistosos, temporada).map(drop)
            })
            .collect::<Vec<_>>()
    })
    .into_iter()
    .flatten()
    .collect::<Result<(), _>>()
    .map_err(|e| CoreError::from(e).into())
}

/// Quantas temporadas o [`check_capacity`] agenda ao mesmo tempo. Cada
/// `agendar` do pack full do Brasfoot (8387 clubes) segura ~100 MB: com a
/// pool inteira (18 threads num PC de 24) o validar subia a 2,0-2,6 GB e o
/// processo ficava com isso ate o fim (frente VI, 17/12/2026). Com 4: ~630
/// MB e 2,2 s, contra 1,9 s com 18 e 4,9 s em serie.
// ponytail: teto fixo; trocar por memoria medida se o pack crescer de novo
const AGENDAS_SIMULTANEAS: usize = 4;

/// O jogo novo comeca na data do manifesto (`inicio`): uma competicao do
/// calendario sem virada propria que alimenta a virada nao pode comecar antes
/// dela na temporada inicial. As rodadas de antes ficariam no passado, ela
/// nunca terminaria e a virada recusaria quem depende do resultado dela ("a
/// origem nao terminou na temporada", bug do `reais-bra-rv` de 17/12/2026).
/// Comecando depois da virada do calendario, a temporada inicial e a seguinte
/// e tudo cabe. A competicao que ninguem usa pode perder as primeiras datas.
///
/// O primeiro dia de cada competicao e o inicio da `window` ou a primeira data
/// fixa de fase, o que vier antes.
// ponytail: competicao com virada propria (temporada que cruza o ano) fica de
// fora; conferir a dela pede a agenda da temporada anterior
pub(crate) fn check_inicio(r: &Records, inicio: Date) -> Result<(), PackError> {
    let hoje = DiaDoAno {
        mes: inicio.month(),
        dia: inicio.day(),
    };
    let virada = r.calendario.virada;
    if virada.is_some_and(|v| hoje > v) {
        return Ok(());
    }
    let temporada = u16::try_from(inicio.year()).unwrap_or(0);
    let usadas = usadas_na_virada(r);
    for def in r.competicoes.values().filter(|d| {
        r.calendario.competicoes.contains(&d.id)
            && d.vigente(temporada)
            && d.virada.is_none_or(|v| Some(v) == virada)
            && (d.renovacao.is_some()
                || d.divisao.is_some()
                || usadas.contains(d.id.as_str())
                || usadas.contains(d.serie_id())
                || d.estado
                    .as_ref()
                    .is_some_and(|e| usadas.contains(e.as_str())))
    }) {
        let primeiro = def
            .fases
            .iter()
            .flat_map(|f| f.datas())
            .copied()
            .chain(def.window.map(|j| j.start))
            .min();
        if let Some(dia) = primeiro.filter(|&d| d < hoje) {
            return Err(PackError::InvalidRecord {
                caminho: crate::manifest::MANIFEST_PATH.to_owned(),
                registro: def.id.clone(),
                motivo: format!(
                    "o jogo comeca em {:02}/{:02}/{} e a competicao comeca antes, em {:02}/{:02}: \
                     ela nao terminaria na temporada; use uma data ate esse dia ou depois da virada",
                    hoje.dia,
                    hoje.mes,
                    inicio.year(),
                    dia.dia,
                    dia.mes
                ),
            });
        }
    }
    Ok(())
}

/// Os `id`s de competicao (e as UFs de [`EntrySource::StateQualifiers`]) de
/// cujo resultado outra competicao, o ranking ou as vagas continentais
/// dependem. A referencia de uma fase a outra da mesma competicao nao conta.
fn usadas_na_virada(r: &Records) -> BTreeSet<&str> {
    let mut usadas = BTreeSet::new();
    for def in r.competicoes.values() {
        let de_fora = def.fases.iter().flat_map(|f| f.entrada().fontes()).filter(
            |f| !matches!(f, EntrySource::FromOutcome { comp_id, .. } if *comp_id == def.id),
        );
        for fonte in de_fora.chain(def.renovacao.iter().flat_map(EntrySource::fontes)) {
            match fonte {
                EntrySource::FromOutcome { comp_id, .. } => {
                    usadas.insert(comp_id.as_str());
                }
                EntrySource::StateQualifiers { state, .. } => {
                    usadas.insert(state.as_str());
                }
                _ => {}
            }
        }
    }
    if let Some(c) = &r.calendario.continental {
        usadas.insert(c.liga.as_str());
        usadas.extend(c.copas.iter().map(|c| c.comp_id.as_str()));
    }
    if let Some(c) = &r.calendario.cbf {
        usadas.insert(c.copa.as_str());
        usadas.extend(c.ligas.values().map(|l| l.comp_id.as_str()));
    }
    usadas
}
