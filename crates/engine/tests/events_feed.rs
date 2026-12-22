//! Eventos, prioridade e feed (Story 4.3).

use std::error::Error;
use std::fs;
use std::ops::ControlFlow;
use std::path::Path;

use uaifoot_core::EventPriority;
use uaifoot_engine::{
    AdvanceOutcome, EventKind, FeedRequest, FixedSaveOptions, GameSession, ModoAvanco, ModoJogo,
    OpcaoAjustavel, PackFiles, UserCommand, build_pack, feed_view, new_game, run_until,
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

fn game() -> Result<GameSession, Box<dyn Error>> {
    let mut files = PackFiles::new();
    read_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini"),
        "",
        &mut files,
    )?;
    let (pack, _) = build_pack(&files)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    Ok(new_game(&pack, 42, options)?)
}

fn prioridade(
    session: &mut GameSession,
    tipo: EventKind,
    prioridade: EventPriority,
) -> Result<(), Box<dyn Error>> {
    Ok(
        session.send(UserCommand::DefinirOpcao(OpcaoAjustavel::Prioridade {
            tipo,
            prioridade,
        }))?,
    )
}

fn feed(session: &GameSession, req: FeedRequest) -> uaifoot_engine::FeedView {
    feed_view(&session.sim_state().world, &req)
}

const TUDO: FeedRequest = FeedRequest {
    filtro_clube: None,
    filtro_competicao: None,
    filtro_tipo: None,
    offset: 0,
    limit: usize::MAX,
};

#[test]
fn interrompe_stops_run_until_after_the_day_closes() -> TestResult {
    let mut session = game()?;
    let inicio = session.sim_state().world.data;
    prioridade(
        &mut session,
        EventKind::DiaEncerrado,
        EventPriority::Interrompe,
    )?;
    let alvo = inicio.add_days(30)?;
    let mut ultimo = None;
    let dias = run_until(&mut session, ModoAvanco::AteData(alvo), |p| {
        ultimo = Some(p);
        ControlFlow::Continue(())
    })?;
    // para ao fim do primeiro dia: o dia fechou (data avancou) e conta
    assert_eq!(dias, 1);
    assert_eq!(session.sim_state().world.data, inicio.add_days(1)?);
    let Some(p) = ultimo else {
        return Err("sem progresso".into());
    };
    let AdvanceOutcome::Para {
        interruptor,
        eventos,
        ..
    } = p.resultado
    else {
        return Err("esperava Para".into());
    };
    assert_eq!(interruptor.kind.kind(), EventKind::DiaEncerrado);
    assert_eq!(interruptor.priority, EventPriority::Interrompe);
    assert_eq!(interruptor.date, inicio);
    assert!(eventos.contains(&interruptor));
    Ok(())
}

#[test]
fn save_option_overrides_the_default_priority() -> TestResult {
    let mut session = game()?;
    // padrao: MesIniciado e Feed; DiaEncerrado, Silencioso
    prioridade(&mut session, EventKind::DiaEncerrado, EventPriority::Feed)?;
    prioridade(
        &mut session,
        EventKind::MesIniciado,
        EventPriority::Silencioso,
    )?;
    let (eventos, _) = session.advance()?.fechado()?;
    let dia = eventos
        .iter()
        .find(|e| e.kind.kind() == EventKind::DiaEncerrado)
        .ok_or("sem DiaEncerrado")?;
    assert_eq!(dia.priority, EventPriority::Feed);
    assert!(
        eventos
            .iter()
            .filter(|e| e.kind.kind() == EventKind::MesIniciado)
            .all(|e| e.priority == EventPriority::Silencioso)
    );
    Ok(())
}

#[test]
fn feed_filters_paginates_and_hides_silent_from_the_ticker() -> TestResult {
    let mut session = game()?;
    prioridade(&mut session, EventKind::DiaEncerrado, EventPriority::Feed)?;
    for _ in 0..5 {
        session.advance()?;
    }
    let todos = feed(&session, TUDO);
    assert!(todos.total >= 5);
    assert_eq!(todos.eventos.len(), todos.total);
    // nada silencioso, do mais recente ao mais antigo
    assert!(
        todos
            .eventos
            .iter()
            .all(|e| e.priority != EventPriority::Silencioso)
    );
    assert!(
        todos
            .eventos
            .windows(2)
            .all(|w| (w[0].date, w[0].seq) > (w[1].date, w[1].seq))
    );
    // tipo
    let dias = feed(
        &session,
        FeedRequest {
            filtro_tipo: Some(EventKind::DiaEncerrado),
            ..TUDO
        },
    );
    assert_eq!(dias.total, 5);
    // paginacao: duas paginas de 2 sao o prefixo do todo
    let pag = |offset| {
        feed(
            &session,
            FeedRequest {
                offset,
                limit: 2,
                ..TUDO
            },
        )
    };
    let (p0, p1) = (pag(0), pag(2));
    assert_eq!(p0.total, todos.total);
    assert_eq!([p0.eventos, p1.eventos].concat(), todos.eventos[..4]);
    assert!(pag(todos.total).eventos.is_empty());
    // clube sem partida nem lance: nada
    let nenhum = feed(
        &session,
        FeedRequest {
            filtro_tipo: Some(EventKind::DiaEncerrado),
            filtro_clube: Some(uaifoot_engine::ClubId(u32::MAX)),
            ..TUDO
        },
    );
    assert_eq!(nenhum.total, 0);
    Ok(())
}

#[test]
fn silent_events_never_reach_the_history() -> TestResult {
    let mut session = game()?;
    for _ in 0..3 {
        session.advance()?;
    }
    let world = &session.sim_state().world;
    assert!(
        world
            .eventos
            .iter()
            .all(|e| e.priority != EventPriority::Silencioso)
    );
    assert!(
        !world
            .eventos
            .iter()
            .any(|e| e.kind.kind() == EventKind::DiaEncerrado)
    );
    Ok(())
}

#[test]
fn history_keeps_the_current_and_the_previous_season_only() -> TestResult {
    use uaifoot_engine::{Command, GameEvent, GameEventKind, apply};
    let session = game()?;
    let mut world = session.sim_state().world.clone();
    let ev = |seq, kind| GameEvent {
        date: world.data,
        minute: None,
        seq,
        priority: EventPriority::Feed,
        kind,
    };
    let virada = |seq| ev(seq, GameEventKind::ViradaDeTemporada);
    let mes = |seq| ev(seq, GameEventKind::MesIniciado);
    for dia in [
        vec![mes(0)],
        vec![mes(0), virada(1)],
        vec![mes(0)],
        vec![virada(0)],
    ] {
        apply(&mut world, Command::GravarEventos(dia))?;
    }
    // 1a temporada saiu; a 2a (mes, virada, mes) e a anterior; a atual so tem a virada
    assert_eq!(world.eventos_anterior.len(), 2);
    assert_eq!(world.eventos.len(), 1);
    assert_eq!(world.eventos[0].kind, GameEventKind::ViradaDeTemporada);
    Ok(())
}

#[test]
fn interrupcoes_option_interrupts_and_priority_override_wins() -> TestResult {
    let mut session = game()?;
    session.send(UserCommand::DefinirOpcao(OpcaoAjustavel::Interrupcoes(
        vec![EventKind::DiaEncerrado],
    )))?;
    let AdvanceOutcome::Para { interruptor, .. } = session.advance()? else {
        return Err("esperava Para".into());
    };
    assert_eq!(interruptor.kind.kind(), EventKind::DiaEncerrado);
    assert_eq!(interruptor.priority, EventPriority::Interrompe);

    // a prioridade por tipo vence a lista de interrupcoes
    prioridade(&mut session, EventKind::DiaEncerrado, EventPriority::Feed)?;
    let AdvanceOutcome::DiaFechado { eventos, .. } = session.advance()? else {
        return Err("esperava DiaFechado".into());
    };
    assert!(
        eventos
            .iter()
            .any(|e| e.kind.kind() == EventKind::DiaEncerrado && e.priority == EventPriority::Feed)
    );
    Ok(())
}

#[test]
fn para_day_keeps_autosave_due() -> TestResult {
    let mut session = game()?;
    session.send(UserCommand::DefinirOpcao(OpcaoAjustavel::AutosaveDias(1)))?;
    prioridade(
        &mut session,
        EventKind::DiaEncerrado,
        EventPriority::Interrompe,
    )?;
    let AdvanceOutcome::Para {
        autosave_devido, ..
    } = session.advance()?
    else {
        return Err("esperava Para".into());
    };
    assert!(autosave_devido);
    Ok(())
}

/// A liga de 8 clubes do pack ficticio, com a 1a rodada no dia inicial.
fn liga_game() -> Result<GameSession, Box<dyn Error>> {
    let mut datas = "(mes: 11, dia: 29), (mes: 11, dia: 30)".to_owned();
    for dia in 1..=12 {
        datas.push_str(&format!(", (mes: 12, dia: {dia})"));
    }
    let mut files = PackFiles::new();
    read_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini"),
        "",
        &mut files,
    )?;
    let fases = format!(
        r#"valid_from: 2026,
        fases: [League((
            entrada: Fixed(8), turnos: TurnoEReturno, datas: [{datas}],
            desempates: [Points, Wins, GoalDiff, GoalsFor, HeadToHead,
                FewestRedCards, FewestYellowCards, DrawLot],
            zonas: [],
        ))],"#
    );
    let nome = "competicoes/liga-valdoria.ron";
    let liga = String::from_utf8(files.get(nome).ok_or("sem liga")?.clone())?;
    let original = "valid_from: 2027,\n    valid_until: None,";
    assert!(liga.contains(original));
    files.insert(nome.to_owned(), liga.replace(original, &fases).into_bytes());
    files.insert(
        "calendario.ron".to_owned(),
        br#"(competicoes: ["liga-valdoria"])"#.to_vec(),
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

#[test]
fn positive_club_and_competition_filters() -> TestResult {
    let mut session = liga_game()?;
    prioridade(&mut session, EventKind::ChuteDado, EventPriority::Feed)?;
    prioridade(&mut session, EventKind::FaltaCometida, EventPriority::Feed)?;
    for _ in 0..14 {
        session.advance()?;
    }
    let world = &session.sim_state().world;
    let todos = feed(&session, TUDO);
    let lances: Vec<_> = todos
        .eventos
        .iter()
        .filter_map(|e| e.kind.lance().map(|l| (e, l)))
        .collect();
    let Some((_, primeiro)) = lances.first().copied() else {
        return Err("nenhum lance no feed".into());
    };
    let clube = primeiro.clube;
    let do_clube = feed(
        &session,
        FeedRequest {
            filtro_clube: Some(clube),
            ..TUDO
        },
    );
    assert!(!do_clube.eventos.is_empty());
    assert!(do_clube.total < todos.total || lances.iter().all(|(_, l)| l.clube == clube));
    for e in &do_clube.eventos {
        let p = e.kind.partida().ok_or("evento sem partida")?;
        let f = world.partidas.get(p)?;
        assert!(f.mandante == clube || f.visitante == clube);
    }
    // lances de outro clube em jogo alheio ficam de fora
    for (e, l) in &lances {
        let f = world.partidas.get(l.partida)?;
        if f.mandante != clube && f.visitante != clube {
            assert!(!do_clube.eventos.contains(e));
        }
    }

    let Some(comp) = world
        .partidas
        .get(primeiro.partida)?
        .fase
        .map(|f| f.competicao)
    else {
        return Err("partida sem competicao".into());
    };
    let da_comp = feed(
        &session,
        FeedRequest {
            filtro_competicao: Some(comp),
            ..TUDO
        },
    );
    assert!(!da_comp.eventos.is_empty());
    for e in &da_comp.eventos {
        let p = e.kind.partida().ok_or("evento sem partida")?;
        assert_eq!(
            world.partidas.get(p)?.fase.map(|f| f.competicao),
            Some(comp)
        );
    }
    Ok(())
}

#[test]
fn run_until_step_reports_interrupt_autosave_and_resets_counter() -> TestResult {
    use uaifoot_engine::dto::{AdvanceStopDto, advance_step};

    let mut session = game()?;
    let inicio = session.sim_state().world.data;
    let normal = advance_step(&mut session)?;
    assert_eq!(normal.stop, None);
    assert!(!normal.autosave_due);
    assert_eq!(session.sim_state().world.data, inicio.add_days(1)?);

    session.send(UserCommand::DefinirOpcao(OpcaoAjustavel::AutosaveDias(1)))?;
    prioridade(
        &mut session,
        EventKind::DiaEncerrado,
        EventPriority::Interrompe,
    )?;
    let passo = advance_step(&mut session)?;
    assert_eq!(passo.stop, Some(AdvanceStopDto::Interrupt));
    assert!(passo.autosave_due);

    let (state, log) = session.autosave_snapshot()?;
    assert_eq!(state.world.dias_desde_autosave, 0);
    assert!(!log.entries.is_empty() && session.replay_entries().is_empty());
    Ok(())
}

#[test]
fn advance_step_with_blocking_item_reports_blocked_and_keeps_the_date() -> TestResult {
    use uaifoot_core::{InboxItem, InboxItemId, InboxKind, InboxStatus};
    use uaifoot_engine::dto::{AdvanceStopDto, advance_step};

    let mut st = game()?.sim_state().clone();
    let hoje = st.world.data;
    let id = InboxItemId(st.world.ids.inbox_item);
    st.world.inbox.insert(
        id,
        InboxItem {
            id,
            tipo: InboxKind::Convocacao,
            criado_em: hoje,
            prazo: hoje.add_days(5)?,
            urgente: true,
            estado: InboxStatus::Pendente,
            opcoes: Vec::new(),
            proposta: None,
        },
    )?;
    st.world.ids.inbox_item += 1;
    let mut session = GameSession::from_sim_state(st);

    let passo = advance_step(&mut session)?;
    assert_eq!(passo.stop, Some(AdvanceStopDto::Blocked));
    assert!(!passo.autosave_due);
    assert_eq!(session.sim_state().world.data, hoje);
    Ok(())
}

#[test]
fn advance_step_detects_season_end_and_club_dismissal_only() -> TestResult {
    use uaifoot_core::{
        BoardPressureState, ClubId, Coach, CoachId, Contract, ContractId, Controle, Date,
        EmployerKind, Fixture, MatchId, MatchResult, Money, NationId, TipoPartida,
    };
    use uaifoot_engine::dto::{AdvanceStopDto, AdvanceTransitionDto, advance_step};

    let setup_low_confidence =
        |controle: Controle, employer: EmployerKind| -> Result<GameSession, Box<dyn Error>> {
            let mut st = game()?.sim_state().clone();
            let mut coach: Coach = st
                .world
                .tecnicos
                .iter()
                .next()
                .map(|(_, c)| c.clone())
                .ok_or("sem tecnico")?;
            coach.controle = controle;
            let coach_id = CoachId(st.world.ids.coach);
            st.world.tecnicos.insert(coach_id, coach)?;
            st.world.ids.coach += 1;

            let clube = match employer {
                EmployerKind::Clube(c) => c,
                EmployerKind::Selecao(n) => {
                    st.world.clubes.get_mut(ClubId(0))?.selecao = Some(n);
                    ClubId(0)
                }
            };
            let hoje = st.world.data;
            let inicio = hoje.add_days(-30)?;
            let cid = ContractId(st.world.ids.contract);
            st.world.contratos.insert(
                cid,
                Contract {
                    id: cid,
                    coach_id,
                    employer,
                    start_date: inicio,
                    end_date: hoje.add_days(365)?,
                    salary: Money(10_000),
                    club_buyout: Money(50_000),
                    coach_buyout: Money(20_000),
                    goal_bonus: Money(0),
                    transfer_budget: Money(0),
                    autonomy: 50,
                    exclusive_to_club: false,
                    board_confidence: 10,
                    fan_confidence: 20,
                    // o usuario so cai com o ultimato vencido: o de hoje e o
                    // ultimo jogo dele, e termina em derrota
                    pressure: BoardPressureState::Ultimatum {
                        min_points: 3,
                        games_remaining: 1,
                    },
                    severance_due: Money(0),
                    exit_clause: false,
                    buyout_charged: Money(0),
                },
            )?;
            st.world.ids.contract += 1;

            // 7 jogos ja encerrados no periodo para superar a protecao inicial (rodadas_protegidas = 6).
            for i in 0..7u32 {
                let mid = MatchId(st.world.ids.match_);
                st.world.partidas.insert(
                    mid,
                    Fixture {
                        fase: None,
                        data: if i == 6 {
                            hoje
                        } else {
                            inicio.add_days(i as i32 + 1)?
                        },
                        mandante: clube,
                        visitante: ClubId(1),
                        regras: "padrao".to_owned(),
                        tipo: TipoPartida::Amistoso,
                        resultado: Some(MatchResult {
                            gols_mandante: 0,
                            gols_visitante: 1,
                            acrescimos: [0, 0],
                            penaltis: None,
                            vencedor_desempate: None,
                        }),
                        notas: Vec::new(),
                        publico: 0,
                    },
                )?;
                st.world.ids.match_ += 1;
            }
            Ok(GameSession::from_sim_state(st))
        };

    // 1) Demissao de clube do usuario -> Dismissal + Interrupt.
    let mut club_session = setup_low_confidence(Controle::Usuario, EmployerKind::Clube(ClubId(0)))?;
    let step_club = advance_step(&mut club_session)?;
    assert_eq!(step_club.transition, Some(AdvanceTransitionDto::Dismissal));
    assert_eq!(step_club.stop, Some(AdvanceStopDto::Interrupt));

    // 2) Demissao de selecao do usuario -> nao dispara Dismissal.
    let mut nat_session =
        setup_low_confidence(Controle::Usuario, EmployerKind::Selecao(NationId(0)))?;
    let step_nat = advance_step(&mut nat_session)?;
    assert_eq!(step_nat.transition, None);

    // 3) Demissao de tecnico IA -> nao dispara Dismissal.
    let mut ai_session = setup_low_confidence(Controle::Ia, EmployerKind::Clube(ClubId(0)))?;
    let step_ai = advance_step(&mut ai_session)?;
    assert_eq!(step_ai.transition, None);

    // 4) Virada de temporada -> SeasonEnd + Interrupt.
    let mut st_virada = game()?.sim_state().clone();
    st_virada.world.data = Date::new(2026, 12, 31)?;
    st_virada.world.partidas = Default::default();
    st_virada.world.chaves.clear();
    let mut virada_session = GameSession::from_sim_state(st_virada);
    let step_virada = advance_step(&mut virada_session)?;
    assert_eq!(
        step_virada.transition,
        Some(AdvanceTransitionDto::SeasonEnd)
    );
    assert_eq!(step_virada.stop, Some(AdvanceStopDto::Interrupt));
    Ok(())
}
