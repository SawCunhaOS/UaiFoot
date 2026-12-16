//! Liga em pontos corridos ponta a ponta: pack -> `World` -> ciclo -> View.

// o teste le os fontes do pack
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_core::rules::ZoneKind;
use uaifoot_core::{
    Command, CoreError, Fixture, LeagueRecord, LimiteTrocas, MatchInput, NewEntity, PartidaLiga,
    PlayerId, SimState, TipoPartida, TmpRef, apply, classificar, escalar_arbitro, escalar_contra,
    partidas_do_dia, simular,
};
use uaifoot_engine::{
    ClubId, CompetitionId, FaseId, FixedSaveOptions, GameSession, ModoJogo, PackFiles,
    TiebreakMode, build_pack, league_table_view, load, new_game,
};

type TestResult = Result<(), Box<dyn Error>>;

const LIGA: &str = "competicoes/liga-valdoria.ron";
const REGRAS: &str = "regras/padrao.ron";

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

/// O pack ficticio com a liga de 8 clubes em turno e returno, a primeira rodada
/// no proprio dia inicial do pack (29/11/2026).
fn game() -> Result<GameSession, Box<dyn Error>> {
    let mut datas = "(mes: 11, dia: 29), (mes: 11, dia: 30)".to_owned();
    for dia in 1..=12 {
        datas.push_str(&format!(", (mes: 12, dia: {dia})"));
    }
    game_with("valid_from: 2026,", &datas, r#""liga-valdoria""#)
}

/// A mesma liga com a vigencia, as 14 datas e o calendario dados.
fn game_with(vigencia: &str, datas: &str, calendario: &str) -> Result<GameSession, Box<dyn Error>> {
    let mut files = PackFiles::new();
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini");
    read_dir(&sample, "", &mut files)?;
    let fases = format!(
        r#"{vigencia}
        fases: [League((
            entrada: Fixed(8), turnos: TurnoEReturno, datas: [{datas}],
            desempates: [Points, Wins, GoalDiff, GoalsFor, HeadToHead,
                FewestRedCards, FewestYellowCards, DrawLot],
            zonas: [
                (from_pos: 1, to_pos: 2, label: "G2", kind: Promotion),
                (from_pos: 7, to_pos: 8, label: "Z2", kind: Relegation),
            ],
        ))],"#
    );
    let liga = String::from_utf8(files.get(LIGA).ok_or("sem liga")?.clone())?;
    let original = "valid_from: 2027,\n    valid_until: None,";
    assert!(liga.contains(original));
    // sem `valid_until` na vigencia dada, o padrao e sem fim. Sem a divisao:
    // as 14 rodadas em 14 dias esgotam os elencos, e a elite (outra cota de
    // TV, outro mercado) muda quem chega ao fim com o minimo em campo
    let liga = liga.replace("divisao: Some(1),", "");
    files.insert(LIGA.to_owned(), liga.replace(original, &fases).into_bytes());
    // 14 rodadas em 14 dias de dezembro: com o clima da seed (story 12.3) o
    // calor e a chuva deixam elencos do pack mini abaixo do minimo, e estes
    // testes sao da tabela, nao do tempo
    let regras = String::from_utf8(files.get(REGRAS).ok_or("sem regras")?.clone())?;
    let clubes = "clubes: (estrangeiros_por_partida: 5)";
    assert!(regras.contains(clubes));
    let zero = "(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)";
    let sem_clima = format!(
        "clubes: (estrangeiros_por_partida: 5, estadio: (chuva_bps: {zero}, \
         chuva_forte_bps: {zero}, calor_bps: {zero}))"
    );
    files.insert(
        REGRAS.to_owned(),
        regras.replace(clubes, &sem_clima).into_bytes(),
    );
    files.insert(
        "calendario.ron".to_owned(),
        format!("(competicoes: [{calendario}])").into_bytes(),
    );
    let (pack, _) = build_pack(&files)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    Ok(new_game(&pack, 42, options)?)
}

const FASE: FaseId = FaseId {
    competicao: CompetitionId(0),
    fase: 0,
};

fn advance(session: &mut GameSession, days: u16) -> TestResult {
    for _ in 0..days {
        session.advance()?;
    }
    Ok(())
}

#[test]
fn season_opens_plays_every_round_and_fills_table_and_scorers() -> TestResult {
    let mut session = game()?;
    assert!(session.sim_state().world.ligas.is_empty());
    advance(&mut session, 1)?;

    let world = &session.sim_state().world;
    let mut rodadas: BTreeMap<_, BTreeSet<ClubId>> = BTreeMap::new();
    let jogos: Vec<_> = world
        .partidas
        .iter()
        .filter(|(_, f)| f.fase == Some(FASE))
        .collect();
    assert_eq!(jogos.len(), 56);
    for (_, f) in &jogos {
        assert_eq!(f.tipo, TipoPartida::Liga);
        let clubes = rodadas.entry(f.data).or_default();
        assert!(clubes.insert(f.mandante) && clubes.insert(f.visitante));
    }
    assert_eq!(rodadas.len(), 14);
    // a rodada do proprio dia da abertura ja foi jogada e apurada
    assert_eq!(world.ligas.get(&FASE).ok_or("sem liga")?.temporada, 2026);
    assert_eq!(world.ligas[&FASE].registro.partidas.len(), 4);

    // salvar e carregar no meio nao muda nada
    let mut resumed = load(&session.save()?)?;
    advance(&mut session, 13)?;
    advance(&mut resumed, 13)?;
    assert_eq!(session.content_hash()?, resumed.content_hash()?);

    let world = &session.sim_state().world;
    let registro = &world.ligas[&FASE].registro;
    let jogadas = world
        .partidas
        .iter()
        .filter(|(_, f)| f.fase == Some(FASE) && f.resultado.is_some())
        .count();
    assert_eq!((jogadas, registro.partidas.len()), (56, 56));

    let view = league_table_view(session.sim_state(), FASE)?;
    let zonas: Vec<_> = view
        .tabela
        .iter()
        .map(|l| (l.posicao, l.zona.as_deref(), l.zona_tipo))
        .collect();
    let g2 = (Some("G2"), Some(ZoneKind::Promotion));
    let z2 = (Some("Z2"), Some(ZoneKind::Relegation));
    let esperado: Vec<_> = [g2, g2]
        .into_iter()
        .chain([(None, None); 4])
        .chain([z2, z2])
        .zip(1..)
        .map(|((rotulo, tipo), posicao)| (posicao, rotulo, tipo))
        .collect();
    assert_eq!(zonas, esperado);
    assert!(view.tabela.iter().all(|l| l.jogos == 14));
    let gols: u32 = view.tabela.iter().map(|l| l.gols_pro).sum();
    let artilheiros: u32 = view.artilharia.iter().map(|a| a.gols).sum();
    assert!(artilheiros > 0 && artilheiros <= gols);
    assert!(view.artilharia.windows(2).all(|w| w[0].gols >= w[1].gols));
    assert!(view.artilharia.iter().all(|a| !a.nome.starts_with('#')));
    // FR-54: cada assistencia e de um gol
    let garcons: u32 = view.assistencias.iter().map(|a| a.gols).sum();
    assert!(garcons > 0 && garcons <= gols);
    assert!(view.assistencias.windows(2).all(|w| w[0].gols >= w[1].gols));

    // o ano seguinte abre uma temporada nova, com a classificacao zerada
    advance(&mut session, 20)?;
    let world = &session.sim_state().world;
    assert_eq!(world.ligas[&FASE].temporada, 2027);
    assert!(world.ligas[&FASE].registro.partidas.is_empty());
    assert_eq!(
        world
            .partidas
            .iter()
            .filter(|(_, f)| f.fase.is_some())
            .count(),
        112
    );
    Ok(())
}

#[test]
fn view_survives_an_unknown_scorer() -> TestResult {
    let mut session = game()?;
    advance(&mut session, 1)?;
    let mut state: SimState = session.sim_state().clone();
    let liga = state.world.ligas.get_mut(&FASE).ok_or("sem liga")?;
    liga.registro
        .gols
        .insert(PlayerId(999_999), (ClubId(999), 99));
    let view = league_table_view(&state, FASE)?;
    let primeiro = view.artilharia.first().ok_or("sem artilheiro")?;
    assert_eq!(
        (primeiro.nome.as_str(), primeiro.nome_clube.as_str()),
        ("#999999", "#999")
    );
    assert!(matches!(
        league_table_view(&state, FaseId { fase: 1, ..FASE }),
        Err(uaifoot_engine::EngineError::Core(
            uaifoot_core::CoreError::NotFound {
                kind: "Fase",
                id: 1
            }
        ))
    ));
    Ok(())
}

#[test]
fn apply_refuses_incoherent_league_commands() -> TestResult {
    let mut session = game()?;
    advance(&mut session, 1)?;
    let mut world = session.sim_state().world.clone();
    let (id, played) = world
        .partidas
        .iter()
        .find(|(_, f)| f.fase == Some(FASE) && f.resultado.is_some())
        .map(|(id, f)| (id, f.clone()))
        .ok_or("sem jogo")?;
    let before = world.clone();
    let create = |mandante, visitante, fase| {
        let mut fixture = played.clone();
        fixture.mandante = mandante;
        fixture.visitante = visitante;
        fixture.fase = fase;
        fixture.resultado = None;
        fixture.notas.clear();
        Command::Create {
            tmp: TmpRef(0),
            entity: NewEntity::Fixture(fixture),
        }
    };
    let (a, b) = (played.mandante, played.visitante);
    let invalida = |motivo| CoreError::InvalidCompetition { motivo };
    let sem_clube = CoreError::NotFound {
        kind: "ClubId",
        id: 999,
    };
    for (command, erro) in [
        (
            create(a, a, None),
            invalida("o clube nao joga contra si mesmo"),
        ),
        (create(a, ClubId(999), None), sem_clube.clone()),
        (create(ClubId(999), b, None), sem_clube),
        (
            create(a, b, Some(FaseId { fase: 7, ..FASE })),
            CoreError::NotFound {
                kind: "Fase",
                id: 7,
            },
        ),
        // ja aberta nesta temporada
        (
            Command::AbrirFase {
                fase: FASE,
                temporada: 2026,
                clubes: world.ligas[&FASE].clubes.clone(),
                grupos: Vec::new(),
            },
            invalida("fase ja aberta nesta temporada"),
        ),
        // clubes de menos
        (
            Command::AbrirFase {
                fase: FASE,
                temporada: 2027,
                clubes: vec![a, b],
                grupos: Vec::new(),
            },
            invalida("numero de clubes difere das vagas da entrada"),
        ),
        // registro sem jogo
        (
            Command::RegistrarJogoLiga {
                fase: FASE,
                partida: id,
                jogo: LeagueRecord::default(),
            },
            invalida("registro nao corresponde a partida da fase"),
        ),
        // o mesmo jogo duas vezes
        (
            Command::RegistrarJogoLiga {
                fase: FASE,
                partida: id,
                jogo: LeagueRecord {
                    partidas: world.ligas[&FASE]
                        .registro
                        .partidas
                        .iter()
                        .filter(|p| (p.mandante, p.visitante) == (a, b))
                        .copied()
                        .collect(),
                    gols: BTreeMap::new(),
                },
            },
            invalida("partida ja registrada"),
        ),
    ] {
        assert_eq!(
            apply(&mut world, command.clone()).err(),
            Some(erro),
            "{command:?}"
        );
        assert_eq!(world, before, "{command:?}");
    }
    // cada recusa abaixo so pode vir da checagem visada: o resto confere
    let registro = |fixture: &Fixture| Command::RegistrarJogoLiga {
        fase: FASE,
        partida: id,
        jogo: LeagueRecord {
            partidas: vec![PartidaLiga {
                mandante: fixture.mandante,
                visitante: fixture.visitante,
                gols_mandante: 1,
                gols_visitante: 0,
                vermelhos: [0; 2],
                amarelos: [0; 2],
            }],
            gols: BTreeMap::new(),
        },
    };
    let mut clubes = before.ligas[&FASE].clubes.clone();
    *clubes.last_mut().ok_or("sem clubes")? = ClubId(999);
    assert_eq!(
        apply(
            &mut world,
            Command::AbrirFase {
                fase: FASE,
                temporada: 2027,
                clubes,
                grupos: Vec::new(),
            }
        ),
        Err(CoreError::NotFound {
            kind: "ClubId",
            id: 999
        })
    );
    assert_eq!(world, before);

    let (pendente, marcada) = before
        .partidas
        .iter()
        .find(|(_, f)| f.fase == Some(FASE) && f.resultado.is_none())
        .map(|(id, f)| (id, f.clone()))
        .ok_or("sem jogo pendente")?;
    let mut command = registro(&marcada);
    if let Command::RegistrarJogoLiga { partida, .. } = &mut command {
        *partida = pendente;
    }
    assert_eq!(apply(&mut world, command), Err(CoreError::MatchNotFinished));
    assert_eq!(world, before);

    // classificacao zerada: o registro do jogo ja nao e repetido
    let mut limpo = before.clone();
    limpo.ligas.get_mut(&FASE).ok_or("sem liga")?.registro = LeagueRecord::default();
    apply(&mut limpo.clone(), registro(&played))?;
    for fase in [None, Some(FaseId { fase: 1, ..FASE })] {
        let mut alheio = limpo.clone();
        alheio.partidas.get_mut(id)?.fase = fase;
        let antes = alheio.clone();
        assert_eq!(
            apply(&mut alheio, registro(&played)),
            Err(CoreError::InvalidCompetition {
                motivo: "registro nao corresponde a partida da fase"
            }),
            "{fase:?}"
        );
        assert_eq!(alheio, antes);
    }

    let next = world.ids.match_;
    apply(&mut world, create(a, b, None))?;
    assert_eq!(world.ids.match_, next + 1);
    assert_eq!(world.partidas.len(), before.partidas.len() + 1);

    // um participante inexistente nao abre a fase, nem deixa partidas soltas
    let mut state = game()?.sim_state().clone();
    let mut competicoes = uaifoot_core::Arena::new();
    for (id, c) in state.world.competicoes.iter() {
        let mut c = c.clone();
        c.def.participantes = vec!["fantasma".to_owned(); c.def.participantes.len()];
        competicoes.insert(id, c)?;
    }
    state.world.competicoes = competicoes;
    let partidas = state.world.partidas.len();
    let mut broken = GameSession::from_sim_state(state);
    broken.advance()?;
    assert_eq!(broken.sim_state().world.partidas.len(), partidas);
    assert_eq!(
        broken
            .sim_state()
            .world
            .liga_def(FaseId { fase: 1, ..FASE }),
        Err(CoreError::NotFound {
            kind: "Fase",
            id: 1
        })
    );
    Ok(())
}

#[test]
fn a_season_does_not_depend_on_the_number_of_threads() -> TestResult {
    let run = |threads| -> Result<_, Box<dyn Error>> {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()?;
        let mut session = game()?;
        pool.install(|| -> Result<(), uaifoot_engine::EngineError> {
            for _ in 0..14 {
                session.advance()?;
            }
            Ok(())
        })?;
        let view = league_table_view(session.sim_state(), FASE)?;
        assert!(view.tabela.iter().all(|l| l.jogos == 14));
        Ok((session.content_hash()?, view))
    };
    assert_eq!(run(1)?, run(8)?);
    Ok(())
}

/// Cada jogo do ciclo e o de um `MatchInput` com a competicao da fase e o
/// arbitro escalado para ela.
#[test]
fn league_matches_carry_their_competition_to_referee_and_var() -> TestResult {
    let mut session = game()?;
    advance(&mut session, 1)?;
    let competicao = Some(FASE.competicao);
    for _ in 1..14 {
        let state = session.sim_state().clone();
        let (world, seed) = (&state.world, state.opcoes_fixas.seed);
        let mut esperados = Vec::new();
        for (partida, fixture) in partidas_do_dia(world) {
            let regras = world.conjunto(&fixture.regras)?;
            let input = MatchInput {
                partida,
                data: fixture.data,
                tipo: fixture.tipo,
                // a IA monta o time contra o adversario, com o mando (liga
                // nunca tem campo neutro)
                mandante: escalar_contra(
                    world,
                    fixture.mandante,
                    regras,
                    Some(uaifoot_core::Contra {
                        adversario: fixture.visitante,
                        mando: 1,
                    }),
                )?,
                visitante: escalar_contra(
                    world,
                    fixture.visitante,
                    regras,
                    Some(uaifoot_core::Contra {
                        adversario: fixture.mandante,
                        mando: -1,
                    }),
                )?,
                caos: world.opcoes.caos,
                regras: fixture.regras.clone(),
                limite_trocas: LimiteTrocas::Oficial,
                arbitro: Some(escalar_arbitro(
                    world,
                    seed,
                    competicao,
                    fixture.data,
                    partida,
                )?),
                competicao,
                tiebreak: TiebreakMode::None,
                prior_aggregate: None,
                campo_neutro: false,
            };
            esperados.push((partida, simular(world, &input, seed)?));
        }
        assert_eq!(esperados.len(), 4);
        let (eventos, _) = session.advance()?.fechado()?;
        for (partida, (resultado, lances, _)) in esperados {
            let jogada = session.sim_state().world.partidas.get(partida)?;
            assert_eq!(jogada.resultado.as_ref(), Some(&resultado));
            // os lances do jogo saem no dia, na mesma ordem
            let mut do_dia = eventos.iter().map(|e| &e.kind);
            assert!(lances.iter().all(|l| do_dia.any(|k| k == l)), "{partida:?}");
        }
    }
    Ok(())
}

fn league_fixtures(session: &GameSession) -> Vec<&Fixture> {
    let partidas = session.sim_state().world.partidas.iter();
    partidas
        .map(|(_, f)| f)
        .filter(|f| f.fase.is_some())
        .collect()
}

/// 14 rodadas em janeiro, fora dos dias de amistoso de 2027: no dia inicial do
/// pack a primeira ja passou em 2026.
const JANEIRO: &str = "(mes: 1, dia: 2), (mes: 1, dia: 3), (mes: 1, dia: 4), \
    (mes: 1, dia: 5), (mes: 1, dia: 6), (mes: 1, dia: 7), (mes: 1, dia: 8), \
    (mes: 1, dia: 10), (mes: 1, dia: 11), (mes: 1, dia: 12), (mes: 1, dia: 13), \
    (mes: 1, dia: 14), (mes: 1, dia: 15), (mes: 1, dia: 17)";

#[test]
fn a_league_whose_first_round_passed_opens_only_next_year() -> TestResult {
    let mut session = game_with("valid_from: 2026,", JANEIRO, r#""liga-valdoria""#)?;
    // 29/11 a 31/12/2026
    advance(&mut session, 33)?;
    assert!(league_fixtures(&session).is_empty());
    assert!(session.sim_state().world.ligas.is_empty());
    advance(&mut session, 1)?;
    let jogos = league_fixtures(&session);
    assert_eq!(jogos.len(), 56);
    assert!(jogos.iter().all(|f| f.data.year() == 2027));
    Ok(())
}

#[test]
fn only_listed_and_current_competitions_open() -> TestResult {
    for (vigencia, calendario) in [
        ("valid_from: 2026,", ""),
        ("valid_from: 2027,", r#""liga-valdoria""#),
        (
            "valid_from: 2000, valid_until: Some(2025),",
            r#""liga-valdoria""#,
        ),
    ] {
        // as datas ainda estao por vir em 2026: so a trava impede a abertura
        let datas = (0..14)
            .map(|i| format!("(mes: 12, dia: {})", 10 + i))
            .collect::<Vec<_>>()
            .join(", ");
        let mut session = game_with(vigencia, &datas, calendario)?;
        advance(&mut session, 3)?;
        assert!(
            league_fixtures(&session).is_empty(),
            "{vigencia} {calendario}"
        );
        assert!(session.sim_state().world.ligas.is_empty());
    }
    Ok(())
}

#[test]
fn table_rows_match_the_results_of_the_fixtures() -> TestResult {
    let mut session = game()?;
    advance(&mut session, 14)?;
    let world = &session.sim_state().world;
    // [pontos, V, E, D, gols pro, gols contra]
    let mut contas: BTreeMap<ClubId, [i64; 6]> = BTreeMap::new();
    for f in league_fixtures(&session) {
        let r = f.resultado.as_ref().ok_or("sem resultado")?;
        let (m, v) = (i64::from(r.gols_mandante), i64::from(r.gols_visitante));
        for (clube, pro, contra) in [(f.mandante, m, v), (f.visitante, v, m)] {
            let c = contas.entry(clube).or_default();
            let (pontos, coluna) = if pro > contra {
                (3, 1)
            } else if pro == contra {
                (1, 2)
            } else {
                (0, 3)
            };
            c[0] += pontos;
            c[coluna] += 1;
            c[4] += pro;
            c[5] += contra;
        }
    }
    let view = league_table_view(session.sim_state(), FASE)?;
    assert_eq!(view.tabela.len(), contas.len());
    for l in &view.tabela {
        let [pontos, v, e, d, pro, contra] = contas[&l.clube];
        assert_eq!(l.nome, world.nomes.get(world.clubes.get(l.clube)?.nome)?);
        assert_eq!(
            [
                i64::from(l.pontos),
                l.vitorias.into(),
                l.empates.into(),
                l.derrotas.into(),
                l.gols_pro.into(),
                l.gols_contra.into(),
                l.saldo,
                l.jogos.into(),
            ],
            [pontos, v, e, d, pro, contra, pro - contra, v + e + d],
            "{:?}",
            l.clube
        );
    }
    assert!(view.tabela.windows(2).all(|w| w[0].pontos >= w[1].pontos));
    Ok(())
}

/// Numa tabela toda empatada a ordem vem do sorteio com a seed do save e a
/// temporada da liga.
#[test]
fn an_all_tied_table_is_drawn_from_the_save_seed_and_season() -> TestResult {
    let mut session = game()?;
    advance(&mut session, 1)?;
    let mut state = session.sim_state().clone();
    let liga = state.world.ligas.get_mut(&FASE).ok_or("sem liga")?;
    liga.registro = LeagueRecord::default();
    let clubes = liga.clubes.clone();
    let def = state.world.liga_def(FASE)?.clone();
    let sorteio = |seed, temporada| -> Result<Vec<ClubId>, CoreError> {
        let vazio = LeagueRecord::default();
        let linhas = classificar(&def, &clubes, &vazio, seed, FASE, temporada)?;
        Ok(linhas.iter().map(|l| l.clube).collect())
    };
    let seed = state.opcoes_fixas.seed;
    for (seed, temporada) in [(seed, 2026), (seed + 1, 2026), (seed, 2027)] {
        state.opcoes_fixas.seed = seed;
        state
            .world
            .ligas
            .get_mut(&FASE)
            .ok_or("sem liga")?
            .temporada = temporada;
        let view = league_table_view(&state, FASE)?;
        let ordem: Vec<ClubId> = view.tabela.iter().map(|l| l.clube).collect();
        assert_eq!(ordem, sorteio(seed, temporada)?);
    }
    // as tres entradas dao ordens diferentes: trocar qualquer uma apareceria
    assert_ne!(sorteio(seed, 2026)?, sorteio(seed + 1, 2026)?);
    assert_ne!(sorteio(seed, 2026)?, sorteio(seed, 2027)?);
    Ok(())
}

#[test]
fn home_view_projects_mini_table_around_the_user_club() -> TestResult {
    use uaifoot_core::{BoardPressureState, Controle, EmployerKind};
    use uaifoot_engine::views::home::home_view;

    let mut session = game()?;
    advance(&mut session, 1)?;
    let mut state = session.sim_state().clone();
    let w = &mut state.world;
    let club = w.ligas.get(&FASE).ok_or("sem liga")?.clubes[3];
    let hoje = w.data;
    let (id, c) = w.contratos.iter().next().ok_or("sem contrato")?;
    let coach = c.coach_id;
    w.tecnicos.get_mut(coach)?.controle = Controle::Usuario;
    let c = w.contratos.get_mut(id)?;
    c.employer = EmployerKind::Clube(club);
    c.start_date = hoje;
    c.end_date = hoje.add_days(730)?;
    c.pressure = BoardPressureState::Normal;
    let v = home_view(Some(&state));
    let next = v.next_match.ok_or("sem proximo jogo")?;
    assert!(next.round.is_some() && next.competition.is_some());
    let table = v.main_standings.ok_or("sem mini-tabela")?;
    assert_eq!(table.rows.len(), 5);
    assert_eq!(table.total, 8);
    assert!(table.rows.iter().any(|r| r.club_id == club.0));
    assert!(table.rows.iter().any(|r| r.position == table.my_position));
    assert!(v.confidence.is_some_and(|c| c.goal.is_none()));
    // o feed e de noticias: o miudo de cada jogo (lances, craque, selecao da
    // rodada) fica de fora; os resultados a UI tira do resumo do dia
    assert!(v.feed.iter().all(|e| !matches!(
        e.kind.as_str(),
        "golMarcado" | "chuteDado" | "craqueDoJogoEleito" | "selecaoDaRodadaEleito"
    )));
    Ok(())
}

#[test]
fn home_view_next_match_and_mini_table_edges_are_exact() -> TestResult {
    use uaifoot_core::{BoardPressureState, Controle, EmployerKind};
    use uaifoot_engine::views::home::home_view;

    let mut session = game()?;
    advance(&mut session, 1)?;
    let base = session.sim_state().clone();
    let clubs = base
        .world
        .ligas
        .get(&FASE)
        .ok_or("sem liga")?
        .clubes
        .clone();
    let table = league_table_view(&base, FASE)?.tabela;
    let first = table.first().ok_or("tabela vazia")?.clube;
    let last = table.last().ok_or("tabela vazia")?.clube;
    for &club in &clubs {
        let mut state = base.clone();
        let w = &mut state.world;
        let hoje = w.data;
        let (id, c) = w.contratos.iter().next().ok_or("sem contrato")?;
        let coach = c.coach_id;
        w.tecnicos.get_mut(coach)?.controle = Controle::Usuario;
        let c = w.contratos.get_mut(id)?;
        c.employer = EmployerKind::Clube(club);
        c.start_date = hoje;
        c.end_date = hoje.add_days(730)?;
        c.pressure = BoardPressureState::Normal;
        let v = home_view(Some(&state));

        // proximo jogo: o de menor (data, id) ainda sem resultado
        let w = &state.world;
        let mut mine: Vec<_> = w
            .partidas
            .iter()
            .filter(|(_, f)| f.mandante == club || f.visitante == club)
            .collect();
        mine.sort_by_key(|(id, f)| (f.data, id.0));
        let (nid, nf) = *mine
            .iter()
            .find(|(_, f)| f.resultado.is_none() && f.data >= w.data)
            .ok_or("sem jogo futuro")?;
        let next = v.next_match.ok_or("sem proximo jogo")?;
        assert_eq!(next.match_id, nid.0);
        assert_eq!(
            next.date,
            format!(
                "{:04}-{:02}-{:02}",
                nf.data.year(),
                nf.data.month(),
                nf.data.day()
            )
        );
        assert_eq!(next.home, nf.mandante == club);
        let opp = if next.home { nf.visitante } else { nf.mandante };
        assert_eq!(next.opponent.id, opp.0);
        let pos = mine
            .iter()
            .position(|(i, _)| *i == nid)
            .ok_or("jogo sumiu")?;
        assert_eq!(next.round, Some(u16::try_from(pos + 1)?));
        let est = w.estadios.get(w.clubes.get(nf.mandante)?.estadio)?;
        assert_eq!(next.stadium.as_deref(), Some(w.nomes.get(est.nome)?));

        let ms = v.main_standings.ok_or("sem mini-tabela")?;
        let positions: Vec<u16> = ms.rows.iter().map(|r| r.position).collect();
        assert!(positions.windows(2).all(|p| p[1] == p[0] + 1));
        if club == first {
            assert_eq!(positions.first(), Some(&1));
        }
        if club == last {
            assert_eq!(positions.last(), Some(&ms.total));
        }
    }
    Ok(())
}
