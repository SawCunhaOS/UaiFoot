//! Calendario integrado ponta a ponta: janelas do pack -> `World` -> ciclo ->
//! View.

// o teste le os fontes do pack
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_core::agenda_do_mundo;
use uaifoot_engine::{
    CalendarEntryKind, CalendarFilter, ClubId, CompetitionId, Date, FaseId, FixedSaveOptions,
    GameSession, ModoJogo, PackFiles, build_pack, calendar_view, new_game,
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
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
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
    let view = calendar_view(session.sim_state(), filtro)?;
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
    let view = calendar_view(session.sim_state(), do_clube(clube))?;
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
        calendar_view(session.sim_state(), passada)?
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
            (d(11, 29)?, 0, 1),
            (d(11, 30)?, 1, 1),
            (d(12, 2)?, 0, 2),
            (d(12, 3)?, 1, 2),
            (d(12, 5)?, 0, 3),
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
    assert_eq!(na_regional(&session, vencedor)?, [(d(12, 3)?, 1, 2)]);
    assert_eq!(na_regional(&session, perdedor)?, []);
    assert_eq!(na_regional(&session, ClubId(5))?, []);

    advance(&mut session, 28)?;
    // 6 da liga, 3 da regional
    assert_eq!(disputados(&session), 9);
    let regional = calendar_view(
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
        calendar_view(session.sim_state(), conmebol)?.entradas.len(),
        4
    );
    let novembro = calendar_view(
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
    assert_eq!(datas, &[d(11, 30)?, d(12, 3)?, d(12, 6)?]);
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
