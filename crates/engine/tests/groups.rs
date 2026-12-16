//! Grupos, fases encadeadas e entradas por origem ponta a ponta: pack ->
//! `World` -> ciclo -> View.

// o teste le os fontes do pack
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_core::rules::EntrySource;
use uaifoot_core::{Command, CoreError, apply};
use uaifoot_engine::views::{PhaseSheetView, competition_sheet_view, round_team_view};
use uaifoot_engine::{
    ClubId, CompetitionId, FaseId, FixedSaveOptions, GameSession, ModoJogo, PackFiles,
    bracket_view, build_pack, group_tables_view, league_table_view, load, new_game,
};

type TestResult = Result<(), Box<dyn Error>>;

const CLUBES: [&str; 8] = [
    "atletico-brumavento",
    "cacimba-dourada",
    "ferrolandia",
    "jatoba-rubro",
    "lagoa-cinzenta",
    "monte-farol",
    "porto-zimbro",
    "vila-quartzo",
];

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

fn competicao(files: &mut PackFiles, id: &str, extra: &str, clubes: &[&str], fases: &str) {
    let participantes: Vec<_> = clubes.iter().map(|c| format!("{c:?}")).collect();
    let texto = format!(
        r#"(id: "{id}", nome: "{id}", regras: "padrao", participantes: [{}], {extra}
        valid_from: 2026, valid_until: None, fases: [{fases}])"#,
        participantes.join(", ")
    );
    files.insert(format!("competicoes/{id}.ron"), texto.into_bytes());
}

fn datas(dias: &[u8]) -> String {
    let d: Vec<_> = dias
        .iter()
        .map(|d| format!("(mes: 12, dia: {d})"))
        .collect();
    format!("datas: [{}]", d.join(", "))
}

fn origem(fase: u8, ate: u16) -> String {
    format!(r#"FromOutcome(comp_id: "a-serie", stage_idx: {fase}, from_rank: 1, to_rank: {ate})"#)
}

/// `a-serie`: grupos -> quadrangular zerado -> cruzamento que herda os pontos
/// -> final. `b-estadual` alimenta, com o ranking, a `c-copa`. Os quatro
/// primeiros clubes sao de MG e do norte; o pack comeca em 29/11/2026.
fn game(seed: u64) -> Result<GameSession, Box<dyn Error>> {
    let mut files = sample()?;
    for (i, clube) in CLUBES.iter().enumerate() {
        let (uf, regiao) = if i < 4 {
            ("MG", "norte")
        } else {
            ("SP", "sul")
        };
        situar(&mut files, clube, uf, regiao)?;
    }
    let pontos = "desempates: [Points, Wins, GoalDiff, DrawLot]";
    let serie = format!(
        r#"Groups((grupos: 2, restricao: (max_per_state: Some(2)),
            liga: (entrada: Fixed(8), turnos: Unico, datas: [(mes: 11, dia: 29),
                (mes: 11, dia: 30), (mes: 12, dia: 1)], {pontos},
                zonas: [(from_pos: 1, to_pos: 2, label: "G2", kind: Qualification)]))),
        League((entrada: {}, turnos: Unico, {}, {pontos})),
        Groups((grupos: 2, pareamento: CrossGroup,
            liga: (entrada: {}, turnos: Unico, {}, {pontos}, zera_pontos: false))),
        Final((entrada: {}, jogos: Single, mando: BetterSeed, sorteio: Seeded, {}))"#,
        origem(0, 4),
        datas(&[3, 4, 5]),
        origem(1, 4),
        datas(&[7, 8]),
        origem(2, 2),
        datas(&[10]),
    );
    competicao(&mut files, "a-serie", "", &CLUBES, &serie);
    let estadual = format!(
        "League((entrada: Fixed(4), turnos: Unico, {}, {pontos}))",
        datas(&[12, 13, 14])
    );
    competicao(
        &mut files,
        "b-estadual",
        r#"estado: Some("MG"),"#,
        &CLUBES[..4],
        &estadual,
    );
    let copa = format!(
        r#"Knockout((entrada: Combined([StateQualifiers(state: "MG", slots: 2),
            CbfRanking(from_rank: 1, count: 2, exclude_comp: Some("b-estadual"))]),
            jogos: Single, mando: BetterSeed, sorteio: Seeded, {}))"#,
        datas(&[16, 18])
    );
    competicao(&mut files, "c-copa", "", &[], &copa);
    start(files, &["a-serie", "b-estadual", "c-copa"], seed)
}

fn sample() -> Result<PackFiles, Box<dyn Error>> {
    let mut files = PackFiles::new();
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini");
    read_dir(&sample, "", &mut files)?;
    Ok(files)
}

/// Da UF e regiao a um clube do pack.
fn situar(files: &mut PackFiles, clube: &str, uf: &str, regiao: &str) -> TestResult {
    let path = format!("clubes/{clube}.json");
    let json = String::from_utf8(files.get(&path).ok_or("sem clube")?.clone())?;
    let campos = format!(r#"{{"estado":"{uf}","regiao":"{regiao}","#);
    files.insert(path, json.replacen('{', &campos, 1).into_bytes());
    Ok(())
}

/// Um jogo novo com as competicoes agendadas e o ranking na ordem inversa dos
/// `id`s.
fn start(
    mut files: PackFiles,
    competicoes: &[&str],
    seed: u64,
) -> Result<GameSession, Box<dyn Error>> {
    let ranking: Vec<_> = CLUBES.iter().rev().collect();
    files.insert(
        "calendario.ron".to_owned(),
        format!("(competicoes: {competicoes:?}, ranking_cbf: {ranking:?})").into_bytes(),
    );
    let (pack, _) = build_pack(&files)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    Ok(new_game(&pack, seed, options)?)
}

const fn fase(competicao: u32, fase: u16) -> FaseId {
    FaseId {
        competicao: CompetitionId(competicao),
        fase,
    }
}

fn advance(session: &mut GameSession, days: u16) -> TestResult {
    for _ in 0..days {
        session.advance()?;
    }
    Ok(())
}

#[test]
fn competition_sheet_shows_the_open_phases_in_order() -> TestResult {
    let mut session = game(42)?;
    advance(&mut session, 1)?;
    let v = competition_sheet_view(session.sim_state(), CompetitionId(0))?;
    assert_eq!(v.competicao, CompetitionId(0));
    assert!(
        matches!(v.fases.as_slice(), [PhaseSheetView::Grupos(g)] if g.grupos.len() == 2),
        "{:?}",
        v.fases
    );
    // a fase seguinte entra depois da de grupos
    advance(&mut session, 3)?;
    let v = competition_sheet_view(session.sim_state(), CompetitionId(0))?;
    assert!(v.fases.len() >= 2, "{:?}", v.fases);
    assert!(matches!(v.fases[0], PhaseSheetView::Grupos(_)));
    assert!(matches!(
        competition_sheet_view(session.sim_state(), CompetitionId(u32::MAX)),
        Err(uaifoot_engine::EngineError::Core(
            uaifoot_core::CoreError::NotFound {
                kind: "CompetitionId",
                ..
            }
        ))
    ));
    Ok(())
}

#[test]
fn round_team_picks_the_best_of_the_last_day_by_sector() -> TestResult {
    use uaifoot_core::Setor;
    let mut session = game(42)?;
    let world = &session.sim_state().world;
    assert_eq!(round_team_view(world, CompetitionId(0))?, None);
    advance(&mut session, 3)?;
    let world = &session.sim_state().world;
    let v = round_team_view(world, CompetitionId(0))?.ok_or("sem selecao da rodada")?;
    assert!(!v.time.is_empty() && v.time.len() <= 11);
    // goleiro primeiro, depois defesa, meio e ataque
    let ordem = |s: Option<Setor>| match s {
        Some(Setor::Goleiro) => 0,
        Some(Setor::Defesa) => 1,
        Some(Setor::Meio) => 2,
        _ => 3,
    };
    assert!(
        v.time
            .windows(2)
            .all(|w| ordem(w[0].setor) <= ordem(w[1].setor))
    );
    assert!(
        v.time
            .iter()
            .filter(|j| j.setor == Some(Setor::Goleiro))
            .count()
            <= 1
    );
    // todos jogaram naquele dia, pela competicao
    let jogaram: BTreeSet<_> = world
        .partidas
        .iter()
        .filter(|(_, p)| p.data == v.data && p.fase.is_some_and(|f| f.competicao.0 == 0))
        .flat_map(|(_, p)| p.notas.iter().map(|n| n.player_id))
        .collect();
    assert!(v.time.iter().all(|j| jogaram.contains(&j.jogador)));
    Ok(())
}

#[test]
fn chained_stages_open_in_order_and_zero_or_carry_points() -> TestResult {
    let mut session = game(42)?;
    advance(&mut session, 1)?;
    let world = &session.sim_state().world;
    // so as fases de entrada fixa tem de onde tirar clubes
    assert_eq!(
        world.ligas.keys().copied().collect::<Vec<_>>(),
        [fase(0, 0), fase(1, 0)]
    );
    assert!(world.chaves.is_empty());
    let grupos = world.ligas[&fase(0, 0)].grupos.clone();
    assert_eq!(grupos.iter().map(Vec::len).collect::<Vec<_>>(), [4, 4]);
    // no maximo 2 por UF
    for g in &grupos {
        let mg = g
            .iter()
            .filter(|&&c| {
                world
                    .clubes
                    .get(c)
                    .is_ok_and(|c| c.estado.as_deref() == Some("MG"))
            })
            .count();
        assert_eq!(mg, 2);
    }

    advance(&mut session, 2)?;
    let tabelas = group_tables_view(session.sim_state(), fase(0, 0))?;
    // tela 81: grupos de 4 em turno unico, todos jogados
    assert_eq!((tabelas.rodadas_jogadas, tabelas.rodadas_total), (3, 3));
    assert!(matches!(
        league_table_view(session.sim_state(), fase(0, 0)),
        Err(uaifoot_engine::EngineError::Core(
            uaifoot_core::CoreError::NotFound { kind: "Liga", .. }
        ))
    ));
    assert!(
        tabelas
            .grupos
            .iter()
            .flatten()
            .all(|l| l.jogos == 3 && l.zona.is_some() == (l.posicao <= 2))
    );
    // os classificados: os dois primeiros de cada grupo
    let classificados: BTreeSet<ClubId> = tabelas
        .grupos
        .iter()
        .flat_map(|g| g.iter().take(2).map(|l| l.clube))
        .collect();
    assert!(!session.sim_state().world.ligas.contains_key(&fase(0, 1)));

    // salvar e carregar entre as fases nao muda nada
    let mut resumed = load(&session.save()?)?;
    advance(&mut session, 1)?;
    advance(&mut resumed, 1)?;
    assert_eq!(session.content_hash()?, resumed.content_hash()?);
    let world = &session.sim_state().world;
    let quadrangular = &world.ligas[&fase(0, 1)];
    assert_eq!(
        quadrangular.clubes.iter().copied().collect::<BTreeSet<_>>(),
        classificados
    );
    assert!(quadrangular.herdado.is_empty() && quadrangular.registro.partidas.is_empty());
    let jogos: Vec<_> = world
        .partidas
        .iter()
        .filter(|(_, f)| f.fase == Some(fase(0, 1)))
        .map(|(_, f)| (f.data.month(), f.data.day()))
        .collect();
    assert_eq!(jogos.first(), Some(&(12, 3)));
    assert_eq!(jogos.len(), 6);

    // 06/12: abre o cruzamento, que herda o quadrangular
    advance(&mut session, 4)?;
    let view = league_table_view(session.sim_state(), fase(0, 1))?;
    assert!(view.tabela.iter().all(|l| l.jogos == 3));
    assert!(matches!(view.entrada, EntrySource::FromOutcome { .. }));
    let antes: BTreeMap<_, _> = view.tabela.iter().map(|l| (l.clube, l.pontos)).collect();
    let cruzada = group_tables_view(session.sim_state(), fase(0, 2))?;
    for l in cruzada.grupos.iter().flatten() {
        assert_eq!((l.jogos, l.pontos), (3, antes[&l.clube]));
    }

    advance(&mut session, 4)?;
    let cruzada = group_tables_view(session.sim_state(), fase(0, 2))?;
    assert!(cruzada.grupos.iter().flatten().all(|l| l.jogos == 5));

    advance(&mut session, 10)?;
    let finalistas = bracket_view(session.sim_state(), fase(0, 3))?;
    assert!(finalistas.rodadas[0][0].vencedor.is_some());
    // a copa: dois do estadual e os dois melhores do ranking fora dele
    let world = &session.sim_state().world;
    let estadual = league_table_view(session.sim_state(), fase(1, 0))?;
    let copa = &world.chaves[&fase(2, 0)];
    let esperados: Vec<ClubId> = estadual
        .tabela
        .iter()
        .take(2)
        .map(|l| l.clube)
        .chain([ClubId(7), ClubId(6)])
        .collect();
    assert_eq!(copa.clubes, esperados);
    assert_eq!(copa.rodadas.len(), 2);
    assert!(copa.rodadas[1][0].vencedor.is_some());
    Ok(())
}

#[test]
fn chained_season_is_deterministic() -> TestResult {
    for seed in 0..4 {
        let run = || -> Result<_, Box<dyn Error>> {
            let mut session = game(seed)?;
            advance(&mut session, 21)?;
            Ok(session.content_hash()?)
        };
        assert_eq!(run()?, run()?, "seed {seed}");
    }
    Ok(())
}

#[test]
fn apply_refuses_bad_groups() -> TestResult {
    let mut aberta = game(42)?;
    let fresh = aberta.sim_state().world.clone();
    advance(&mut aberta, 1)?;
    let ligas = &aberta.sim_state().world.ligas;
    let (clubes, certos) = (
        ligas[&fase(0, 0)].clubes.clone(),
        ligas[&fase(0, 0)].grupos.clone(),
    );
    let abrir = |fase, clubes: &[ClubId], grupos| Command::AbrirFase {
        fase,
        temporada: 2026,
        clubes: clubes.to_vec(),
        grupos,
    };
    let mut repetido = certos.clone();
    repetido[0][0] = repetido[1][0];
    let mut desiguais = certos.clone();
    let movido = desiguais[0].pop().ok_or("grupo vazio")?;
    desiguais[1].push(movido);
    // troca um clube de MG (`ClubId` < 4) por um de SP: 3 de MG num grupo
    let mut acima = certos.clone();
    let sp = acima[0].iter().position(|c| c.0 >= 4).ok_or("sem SP")?;
    let mg = acima[1].iter().position(|c| c.0 < 4).ok_or("sem MG")?;
    let (a, b) = (acima[0][sp], acima[1][mg]);
    (acima[0][sp], acima[1][mg]) = (b, a);
    let estadual = &ligas[&fase(1, 0)].clubes;
    for (comando, esperado) in [
        (abrir(fase(0, 0), &clubes, repetido), "nao dividem"),
        (abrir(fase(0, 0), &clubes, desiguais), "nao dividem"),
        (abrir(fase(0, 0), &clubes, Vec::new()), "nao dividem"),
        (abrir(fase(0, 0), &clubes, acima), "teto por estado"),
        (
            abrir(fase(1, 0), estadual, vec![estadual.clone()]),
            "nao tem grupos",
        ),
    ] {
        let mut world = fresh.clone();
        let erro = apply(&mut world, comando);
        assert!(
            matches!(erro, Err(CoreError::InvalidCompetition { motivo }) if motivo.contains(esperado)),
            "{esperado}: {erro:?}"
        );
        assert_eq!(world, fresh, "{esperado}");
    }
    // o controle: sem defeito a fase abre
    let mut world = fresh.clone();
    apply(&mut world, abrir(fase(0, 0), &clubes, certos))?;
    assert!(world.ligas.contains_key(&fase(0, 0)));
    Ok(())
}

#[test]
fn regional_groups_follow_region_state_and_ranking_from_the_pack() -> TestResult {
    // por `ClubId`: os impares sao da regiao "a", contra a ordem de `id`
    let locais = [
        ("RJ", "b"),
        ("MG", "a"),
        ("RJ", "b"),
        ("MG", "a"),
        ("BA", "b"),
        ("MG", "a"),
        ("BA", "b"),
        ("SP", "a"),
    ];
    let mut files = sample()?;
    for (clube, (uf, regiao)) in CLUBES.iter().zip(locais) {
        situar(&mut files, clube, uf, regiao)?;
    }
    let grupos = format!(
        r#"Groups((grupos: 2, restricao: (max_per_state: Some(2), regional: true),
            liga: (entrada: Fixed(8), turnos: Unico, {}, desempates: [Points, DrawLot])))"#,
        datas(&[3, 4, 5])
    );
    competicao(&mut files, "a-serie", "", &CLUBES, &grupos);
    let mut session = start(files, &["a-serie"], 42)?;
    advance(&mut session, 1)?;
    // ordem (regiao, estado, ranking): 5 3 1 | 7 || 6 4 | 2 0; o terceiro de MG
    // passa ao segundo grupo pelo teto
    let esperado = [[5, 3, 7, 6], [1, 4, 2, 0]].map(|g| g.map(ClubId).to_vec());
    assert_eq!(
        session.sim_state().world.ligas[&fase(0, 0)].grupos,
        esperado
    );
    Ok(())
}
