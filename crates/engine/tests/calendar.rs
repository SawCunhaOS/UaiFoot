//! Calendario integrado ponta a ponta: janelas do pack -> `World` -> ciclo ->
//! View.

// o teste le os fontes do pack
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_core::{BoardPressureState, Controle, EmployerKind, SimState, agenda_do_mundo};
use uaifoot_engine::{
    CalendarEntryKind, CalendarFilter, CalendarRequest, CalendarScope, ClubId, CommitmentKind,
    CompetitionId, Date, FaseId, FixedSaveOptions, GameSession, ModoJogo, PackFiles,
    UpcomingCommitment, agenda_view, build_pack, calendar_view, new_game,
};

type TestResult = Result<(), Box<dyn Error>>;

fn read_dir(dir: &Path, prefix: &str, files: &mut PackFiles) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            read_dir(&entry.path(), &format!("{name}/"), files)?;
        } else {
            files.insert(name, fs::read(entry.path())?);
        }
    }
    Ok(())
}

/// Os clubes em ordem de `id`, que e a dos `ClubId`.
const CLUBES: [&str; 6] = [
    "atletico-brumavento",
    "cacimba-dourada",
    "ferrolandia",
    "jatoba-rubro",
    "lagoa-cinzenta",
    "monte-farol",
];

const JANELA: &str = "window: Some((start: (mes: 11, dia: 29), end: (mes: 12, dia: 28))),";

/// O pack ficticio (que comeca em 29/11/2026) com as competicoes `(id, clubes,
/// campos)`, agendadas nesta ordem, mais os `arquivos` dados.
fn start(
    competicoes: &[(&str, &[&str], String)],
    calendario: &str,
    arquivos: &[(&str, &str)],
) -> Result<GameSession, Box<dyn Error>> {
    let mut files = PackFiles::new();
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini");
    read_dir(&sample, "", &mut files)?;
    for (id, clubes, campos) in competicoes {
        let texto = format!(
            r#"(id: "{id}", nome: "{id}", regras: "padrao", participantes: {clubes:?},
            valid_from: 2026, valid_until: None, {campos})"#
        );
        files.insert(format!("competicoes/{id}.ron"), texto.into_bytes());
    }
    let ids: Vec<_> = competicoes.iter().map(|c| c.0).collect();
    files.insert(
        "calendario.ron".to_owned(),
        format!("(competicoes: {ids:?}, {calendario})").into_bytes(),
    );
    for (caminho, texto) in arquivos {
        files.insert((*caminho).to_owned(), texto.as_bytes().to_vec());
    }
    let (pack, _) = build_pack(&files)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    Ok(new_game(&pack, 42, options)?)
}

fn liga() -> (&'static str, &'static [&'static str], String) {
    let campos = format!(
        "{JANELA} fases: [League((entrada: Fixed(4), turnos: Unico,
        desempates: [Points, DrawLot]))]"
    );
    ("a-liga", &CLUBES[..4], campos)
}

/// Uma liga de 4 clubes e uma regional de mata-mata alimentada pelo ranking, na
/// mesma janela de dezembro e sem datas no pack, e uma liga de datas fixas cuja
/// primeira rodada ja passou. O primeiro clube esta na Conmebol.
fn game() -> Result<GameSession, Box<dyn Error>> {
    let regional = format!(
        "exclude_continental: true, {JANELA}
        fases: [Knockout((entrada: CbfRanking(from_rank: 1, count: 4, exclude_comp: None),
            jogos: Single, mando: BetterSeed, sorteio: Seeded))]"
    );
    let passada = "fases: [League((entrada: Fixed(2), turnos: TurnoEReturno,
        datas: [(mes: 11, dia: 1), (mes: 12, dia: 20)], desempates: [Points, DrawLot]))]";
    let calendario = format!(
        "ranking_cbf: {CLUBES:?}, conmebol: [{:?}],
        continental_reserve: [(mes: 11, dia: 30)]",
        CLUBES[0]
    );
    start(
        &[
            liga(),
            ("b-regional", &[], regional),
            ("c-passada", &CLUBES[4..], passada.to_owned()),
        ],
        &calendario,
        &[],
    )
}

const fn fase(competicao: u32) -> FaseId {
    FaseId {
        competicao: CompetitionId(competicao),
        fase: 0,
    }
}

fn do_clube(clube: ClubId) -> CalendarFilter {
    CalendarFilter {
        clube: Some(clube),
        ..CalendarFilter::default()
    }
}

/// `(data, competicao, rodada)`.
type Rodadas = Vec<(Date, u32, u16)>;

/// As entradas [`CalendarEntryKind::Round`].
fn rodadas(session: &GameSession, filtro: CalendarFilter) -> Result<Rodadas, Box<dyn Error>> {
    let view = agenda_view(session.sim_state(), filtro)?;
    Ok(view
        .entradas
        .iter()
        .filter_map(|e| match e.kind {
            CalendarEntryKind::Round { fase, rodada } => Some((e.data, fase.competicao.0, rodada)),
            _ => None,
        })
        .collect())
}

fn reservas(session: &GameSession, clube: ClubId) -> Result<usize, Box<dyn Error>> {
    let view = agenda_view(session.sim_state(), do_clube(clube))?;
    let reservada = |k: &CalendarEntryKind| *k == CalendarEntryKind::ContinentalReserve;
    Ok(view.entradas.iter().filter(|e| reservada(&e.kind)).count())
}

/// Todo jogo de fase foi disputado e nenhum clube jogou duas vezes no dia;
/// devolve quantos sao.
fn disputados(session: &GameSession) -> usize {
    let partidas = &session.sim_state().world.partidas;
    let mut vistos = BTreeSet::new();
    let mut jogos = 0;
    for (_, f) in partidas.iter().filter(|(_, f)| f.fase.is_some()) {
        assert!(f.resultado.is_some(), "{f:?}");
        for clube in [f.mandante, f.visitante] {
            assert!(vistos.insert((clube, f.data)), "{clube:?} {:?}", f.data);
        }
        jogos += 1;
    }
    jogos
}

fn advance(session: &mut GameSession, days: u16) -> TestResult {
    for _ in 0..days {
        session.advance()?;
    }
    Ok(())
}

#[test]
fn phases_that_missed_their_first_date_are_not_listed() -> TestResult {
    let session = game()?;
    // a rodada de 20/12 nunca sera jogada
    let passada = CalendarFilter {
        competicao: Some(CompetitionId(2)),
        ..CalendarFilter::default()
    };
    assert!(
        agenda_view(session.sim_state(), passada)?
            .entradas
            .is_empty()
    );
    Ok(())
}

#[test]
fn windowed_rounds_are_played_without_clashes_and_shown_in_the_calendar() -> TestResult {
    let mut session = game()?;
    let d = |mes, dia| Date::new(2026, mes, dia);
    assert_eq!(
        rodadas(&session, CalendarFilter::default())?,
        [
            // as rodadas se espalham pela janela, uma por semana (frente CA)
            (d(11, 29)?, 0, 1),
            (d(11, 30)?, 1, 1),
            (d(12, 6)?, 0, 2),
            (d(12, 7)?, 1, 2),
            (d(12, 13)?, 0, 3),
        ]
    );
    assert_eq!(reservas(&session, ClubId(0))?, 1);
    assert_eq!(reservas(&session, ClubId(1))?, 0);
    // o sexto do ranking ainda pode entrar na regional; o da Conmebol, nunca
    assert_eq!(rodadas(&session, do_clube(ClubId(5)))?.len(), 2);
    assert!(
        rodadas(&session, do_clube(ClubId(0)))?
            .iter()
            .all(|r| r.1 == 0)
    );

    // jogada a semifinal, a final ainda nao tem confronto
    advance(&mut session, 2)?;
    // o classificado continental cedeu a vaga ao quinto do ranking
    let chave = session.sim_state().world.chaves[&fase(1)].clone();
    let esperados: Vec<_> = (1..5).map(ClubId).collect();
    assert_eq!(chave.clubes, esperados);
    let semifinal = chave.rodadas[0][0];
    let vencedor = semifinal.vencedor.ok_or("sem vencedor")?;
    let perdedor = semifinal
        .clubes
        .into_iter()
        .find(|&c| c != vencedor)
        .ok_or("sem perdedor")?;
    let na_regional = |session: &GameSession, clube| -> Result<Vec<_>, Box<dyn Error>> {
        let mut r = rodadas(session, do_clube(clube))?;
        r.retain(|r| r.1 == 1);
        Ok(r)
    };
    assert_eq!(na_regional(&session, vencedor)?, [(d(12, 7)?, 1, 2)]);
    assert_eq!(na_regional(&session, perdedor)?, []);
    assert_eq!(na_regional(&session, ClubId(5))?, []);

    advance(&mut session, 28)?;
    // 6 da liga, 3 da regional
    assert_eq!(disputados(&session), 9);
    let regional = agenda_view(
        session.sim_state(),
        CalendarFilter {
            competicao: Some(CompetitionId(1)),
            ..CalendarFilter::default()
        },
    )?;
    assert_eq!(regional.entradas.len(), 3);
    assert!(regional.entradas.iter().all(|e| {
        e.competicao.as_deref() == Some("b-regional")
            && matches!(
                e.kind,
                CalendarEntryKind::Match {
                    placar: Some(_),
                    ..
                }
            )
    }));
    let conmebol = do_clube(ClubId(0));
    // as 3 rodadas da liga e a reserva; nada da regional
    assert_eq!(
        agenda_view(session.sim_state(), conmebol)?.entradas.len(),
        4
    );
    let novembro = agenda_view(
        session.sim_state(),
        CalendarFilter {
            mes: Some(11),
            ..conmebol
        },
    )?;
    // a primeira rodada e a reserva
    assert_eq!(novembro.entradas.len(), 2);
    assert!(novembro.entradas.iter().all(|e| e.data.month() == 11));
    Ok(())
}

#[test]
fn windows_skip_friendly_days() -> TestResult {
    let amistoso = format!(
        r#"(amistosos: [(data: "2026-11-29", mandante: {:?}, visitante: {:?},
        regras: "padrao")])"#,
        CLUBES[0], CLUBES[4]
    );
    let session = start(&[liga()], "", &[("calendario-2026.ron", &amistoso)])?;
    let agenda = agenda_do_mundo(&session.sim_state().world, 2026)?;
    let datas = &agenda[&("a-liga".to_owned(), 0)].datas;
    let d = |mes, dia| Date::new(2026, mes, dia);
    // fora do dia do amistoso e uma rodada por semana
    assert_eq!(datas, &[d(11, 30)?, d(12, 6)?, d(12, 13)?]);
    Ok(())
}

#[test]
fn windowed_groups_and_two_legged_knockouts_are_played() -> TestResult {
    let grupos = format!(
        "{JANELA} fases: [Groups((grupos: 2, liga: (entrada: Fixed(4),
        turnos: TurnoEReturno, desempates: [Points, DrawLot])))]"
    );
    let mata = format!(
        "{JANELA} fases: [Knockout((entrada: Fixed(4), jogos: TwoLegs, mando: BetterSeed,
        sorteio: Seeded))]"
    );
    let mut session = start(
        &[
            ("a-grupos", &CLUBES[..4], grupos),
            ("b-mata", &CLUBES[2..], mata),
        ],
        "",
        &[],
    )?;
    advance(&mut session, 30)?;
    // 2 grupos de 2 em turno e returno (4) e 3 confrontos de ida e volta (6)
    assert_eq!(disputados(&session), 10);
    Ok(())
}

const fn mes(year: i32, month: u8, scope: CalendarScope) -> CalendarRequest {
    CalendarRequest {
        year: Some(year),
        month: Some(month),
        scope,
    }
}

#[test]
fn calendar_view_marks_matches_conditional_dates_and_fifa_windows() -> TestResult {
    let mata = format!(
        "{JANELA} fases: [Knockout((entrada: Fixed(4), jogos: TwoLegs, mando: BetterSeed,
        sorteio: Seeded))]"
    );
    let mut session = start(
        &[("a-mata", &CLUBES[..4], mata)],
        "fifa_windows: [(start: (mes: 12, dia: 7), end: (mes: 12, dia: 9))]",
        &[],
    )?;
    // sem clube: "meu clube" vem vazio, "todas" mostra o mundo
    let vazio = calendar_view(Some(session.sim_state()), CalendarRequest::default())?;
    assert!(!vazio.has_club && vazio.upcoming.is_empty());
    assert!(vazio.days.iter().all(|d| d.events.is_empty()));
    assert_eq!((vazio.year, vazio.month, vazio.days.len()), (2026, 11, 30));
    // 01/11/2026 e domingo
    assert_eq!((vazio.days[0].weekday, vazio.days[6].weekday), (0, 6));
    let todas = calendar_view(
        Some(session.sim_state()),
        mes(2026, 12, CalendarScope::AllCompetitions),
    )?;
    let fifa: Vec<_> = todas
        .days
        .iter()
        .filter(|d| d.events.iter().any(|e| e.kind == CommitmentKind::FifaDate))
        .map(|d| d.day)
        .collect();
    assert_eq!(fifa, [7, 8, 9]);
    assert!(
        todas
            .upcoming
            .iter()
            .any(|e| e.kind == CommitmentKind::FifaDate)
    );
    assert!(
        todas
            .upcoming
            .iter()
            .all(|e| e.kind != CommitmentKind::ConditionalMatch)
    );

    // com a chave aberta, o clube tem a ida e a volta marcadas e a final a definir
    advance(&mut session, 1)?;
    let mut state = session.sim_state().clone();
    let clube = state.world.chaves[&fase(0)].clubes[0];
    contratar(&mut state, clube, 1)?;
    let mut eventos = Vec::new();
    for (ano, m) in [(2026, 11), (2026, 12)] {
        let view = calendar_view(Some(&state), mes(ano, m, CalendarScope::MyClub))?;
        assert!(view.has_club);
        eventos.extend(view.days.into_iter().flat_map(|d| d.events));
    }
    let condicionais: Vec<_> = eventos
        .iter()
        .filter(|e| e.kind == CommitmentKind::ConditionalMatch)
        .collect();
    assert!(!condicionais.is_empty());
    assert!(condicionais.iter().all(|e| e.matchup.is_none()));
    assert!(eventos.iter().any(|e| e.matchup.is_some()));
    let prazo: Vec<_> = eventos
        .iter()
        .filter(|e| e.kind == CommitmentKind::BoardDeadline)
        .collect();
    // o proximo jogo que resta
    let mut datas: Vec<_> = state
        .world
        .partidas
        .iter()
        .filter(|(_, f)| f.resultado.is_none() && [f.mandante, f.visitante].contains(&clube))
        .map(|(_, f)| f.data)
        .collect();
    datas.sort_unstable();
    assert_eq!(prazo.len(), 1);
    assert_eq!(
        prazo[0].date,
        format!("2026-{:02}-{:02}", datas[0].month(), datas[0].day())
    );

    assert!(matches!(
        calendar_view(Some(&state), mes(2026, 13, CalendarScope::MyClub)),
        Err(uaifoot_engine::EngineError::Core(
            uaifoot_core::CoreError::InvalidDate { month: 13, .. }
        ))
    ));
    assert!(
        calendar_view(None, CalendarRequest::default())?
            .days
            .is_empty()
    );
    Ok(())
}

/// Poe o usuario no cargo do `clube`, sob alerta de `jogos` jogos.
fn contratar(state: &mut SimState, clube: ClubId, jogos: u8) -> TestResult {
    let w = &mut state.world;
    let hoje = w.data;
    let (id, coach) = w
        .contratos
        .iter()
        .find(|(_, c)| c.employer == EmployerKind::Clube(clube) && c.ativo(hoje))
        .map(|(id, c)| (id, c.coach_id))
        .ok_or("clube sem tecnico")?;
    w.tecnicos.get_mut(coach)?.controle = Controle::Usuario;
    w.contratos.get_mut(id)?.pressure = BoardPressureState::Alert {
        min_points: 3,
        games_remaining: jogos,
    };
    Ok(())
}

/// Uma liga de turno e returno (6 rodadas) com duas janelas FIFA.
fn returno() -> Result<GameSession, Box<dyn Error>> {
    let campos = format!(
        "{JANELA} fases: [League((entrada: Fixed(4), turnos: TurnoEReturno,
        desempates: [Points, DrawLot]))]"
    );
    start(
        &[("a-liga", &CLUBES[..4], campos)],
        "fifa_windows: [(start: (mes: 12, dia: 7), end: (mes: 12, dia: 9)),
        (start: (mes: 12, dia: 15), end: (mes: 12, dia: 16))]",
        &[],
    )
}

const fn e_jogo(kind: CommitmentKind) -> bool {
    matches!(
        kind,
        CommitmentKind::Match | CommitmentKind::ConditionalMatch
    )
}

/// Os jogos (marcados ou nao) do mes.
fn jogos_do_mes(
    state: &SimState,
    ano: i32,
    m: u8,
    scope: CalendarScope,
) -> Result<Vec<UpcomingCommitment>, Box<dyn Error>> {
    let view = calendar_view(Some(state), mes(ano, m, scope))?;
    let eventos = view.days.into_iter().flat_map(|d| d.events);
    Ok(eventos.filter(|e| e_jogo(e.kind)).collect())
}

fn iso(data: Date) -> String {
    format!("{}-{:02}-{:02}", data.year(), data.month(), data.day())
}

/// Item 28 de 16/12/2026: o amistoso entra na agenda do clube (sem
/// competicao), e as outras competicoes nao o mostram para quem nao joga.
#[test]
fn friendlies_show_in_the_club_month_without_a_competition() -> TestResult {
    let amistoso = format!(
        r#"(amistosos: [(data: "2026-12-20", mandante: {:?}, visitante: {:?},
        regras: "padrao")])"#,
        CLUBES[0], CLUBES[4]
    );
    let mut session = start(&[liga()], "", &[("calendario-2026.ron", &amistoso)])?;
    // os tecnicos so assinam no primeiro dia
    advance(&mut session, 1)?;
    let mut state = session.sim_state().clone();
    assert!(state.world.partidas.iter().any(|(_, f)| f.fase.is_none()));
    contratar(&mut state, ClubId(0), 1)?;
    let view = calendar_view(Some(&state), mes(2026, 12, CalendarScope::MyClub))?;
    let amistosos = view
        .days
        .iter()
        .flat_map(|d| &d.events)
        .filter(|e| e_jogo(e.kind) && e.competition.is_none())
        .count();
    assert_eq!(amistosos, 1);
    Ok(())
}

#[test]
fn undrawn_league_rounds_are_certain_and_only_projected_one_year_ahead() -> TestResult {
    let mut session = returno()?;
    // os tecnicos so assinam no primeiro dia
    advance(&mut session, 1)?;
    let mut state = session.sim_state().clone();
    contratar(&mut state, ClubId(0), 1)?;
    // a liga do ano seguinte tem datas, mas ainda nao confrontos
    let jogos = jogos_do_mes(&state, 2027, 12, CalendarScope::MyClub)?;
    assert!(!jogos.is_empty());
    assert!(
        jogos
            .iter()
            .all(|e| e.kind == CommitmentKind::Match && e.matchup.is_none())
    );
    for (ano, m) in [(2028, 12), (2026, 10), (2025, 12)] {
        let jogos = jogos_do_mes(&state, ano, m, CalendarScope::AllCompetitions)?;
        assert!(jogos.is_empty(), "{ano}-{m}: {jogos:?}");
    }
    let fim = calendar_view(Some(&state), mes(9999, 12, CalendarScope::AllCompetitions))?;
    assert_eq!(fim.days.len(), 31);
    Ok(())
}

#[test]
fn upcoming_deadline_and_results_follow_the_played_matches() -> TestResult {
    let mut session = returno()?;
    advance(&mut session, 4)?;
    let mut state = session.sim_state().clone();
    let clube = ClubId(0);
    contratar(&mut state, clube, 3)?;
    let hoje = iso(state.world.data);

    let view = calendar_view(Some(&state), CalendarRequest::default())?;
    let proximos = &view.upcoming;
    assert!(proximos.windows(2).all(|p| p[0].date <= p[1].date));
    assert!(proximos.iter().all(|e| e.date >= hoje));
    assert!(
        proximos
            .iter()
            .all(|e| e.matchup.as_ref().is_none_or(|m| m.score.is_none()))
    );
    assert_eq!(proximos.iter().filter(|e| e_jogo(e.kind)).count(), 10);
    let quantos = |kind| proximos.iter().filter(|e| e.kind == kind).count();
    assert_eq!(quantos(CommitmentKind::FifaDate), 1);
    assert_eq!(quantos(CommitmentKind::BoardDeadline), 1);

    // o prazo e a data do terceiro jogo que resta
    let mut datas: Vec<_> = state
        .world
        .partidas
        .iter()
        .filter(|(_, f)| f.resultado.is_none() && [f.mandante, f.visitante].contains(&clube))
        .map(|(_, f)| f.data)
        .collect();
    datas.sort_unstable();
    let prazo = proximos
        .iter()
        .find(|e| e.kind == CommitmentKind::BoardDeadline)
        .ok_or("sem prazo")?;
    assert_eq!(prazo.date, iso(*datas.get(2).ok_or("poucos jogos")?));
    // mais jogos na meta do que marcados: nao ha data
    let mut longe = state.clone();
    contratar(&mut longe, clube, u8::try_from(datas.len())? + 1)?;
    let sem = calendar_view(Some(&longe), mes(2026, 12, CalendarScope::MyClub))?;
    let eventos = sem.days.iter().flat_map(|d| &d.events);
    assert!(
        eventos
            .chain(&sem.upcoming)
            .all(|e| e.kind != CommitmentKind::BoardDeadline)
    );

    // o jogo disputado, com uma disputa de penaltis posta a mao
    let (id, mut partida) = state
        .world
        .partidas
        .iter()
        .find(|(_, f)| f.resultado.is_some())
        .map(|(id, f)| (id, f.clone()))
        .ok_or("nada disputado")?;
    let resultado = partida.resultado.as_mut().ok_or("sem resultado")?;
    resultado.penaltis = Some([5, 4]);
    let placar = [resultado.gols_mandante, resultado.gols_visitante];
    let data = partida.data;
    let world = &state.world;
    let estadio = world
        .estadios
        .get(world.clubes.get(partida.mandante)?.estadio)?;
    let estadio = world.nomes.get(estadio.nome)?.to_owned();
    let mandante = partida.mandante.0;
    *state.world.partidas.get_mut(id)? = partida;
    let jogo = jogos_do_mes(
        &state,
        data.year(),
        data.month(),
        CalendarScope::AllCompetitions,
    )?
    .into_iter()
    .filter_map(|e| e.matchup)
    .find(|m| m.match_id == id.0)
    .ok_or("jogo fora do mes")?;
    assert_eq!(jogo.home.id, mandante);
    assert_eq!(jogo.score, Some(placar));
    assert_eq!(jogo.penaltis, Some([5, 4]));
    assert_eq!(jogo.stadium, Some(estadio));
    Ok(())
}
