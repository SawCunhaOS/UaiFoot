//! Escrita unica (AD-2) e determinismo entre 1 e N threads (AD-10).

// o teste le os fontes do pack
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::ops::ControlFlow;
use std::path::Path;

use proptest::prelude::*;
use uaifoot_core::RolloverError;
use uaifoot_core::rules::Attribute;
use uaifoot_core::rules::DiaDoAno;
use uaifoot_core::{
    AberturaDeLigas, Arena, Attributes, Campo, Career, Command, CompetitionId, CoreError, Date,
    Dono, EventPriority, GameEvent, GameEventKind, GoalkeeperAttrs, LimiteTrocas, MatchDay,
    MatchId, MatchInput, MatchResult, MentalAttrs, NewEntity, PhysicalAttrs, PlayerId, PlayerState,
    Ref, RefereeId, Setor, Stadium, StadiumId, Stage, System, SystemTag, TechnicalAttrs,
    TiebreakMode, TipoPartida, TmpRef, VarEfetivo, Virada, World, agregado, apply, check_options,
    default_systems, escalar_arbitro, escalar_automatico, forca_efetiva_posicao, par_map_sorted,
    resolve_tie, run_day, simular, var_efetivo,
};
use uaifoot_engine::{
    AdvanceOutcome, EngineError, Familiarity, FixedSaveOptions, GameSession, ModoAvanco, ModoJogo,
    OpcaoAjustavel, PackFiles, Position, PotentialBand, ReferenceSessionSpec, ReferenceStep,
    UserCommand, build_pack, load, new_game, player_view, run_reference_session, run_until,
    tactics_view,
};
use uaifoot_engine::{
    AtributosTecnico, ComandoAoVivo, FichaDto, FormationId, Licenca, MatchPause, MatchStepOutcome,
    MatchStepUntil, Money, NationId, PlayStyle, Prelecao, Pretensoes, decode_save, replay,
};

type TestResult = Result<(), Box<dyn Error>>;

/// Primeiras escalas do pack ficticio com a seed 42. Mudar quebra replays.
const FROZEN_REFEREES: [u32; 12] = [0, 5, 2, 1, 0, 3, 3, 0, 3, 3, 3, 4];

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
    game_with(None)
}

fn sample_files() -> std::io::Result<PackFiles> {
    let mut files = PackFiles::new();
    // crates/engine/ -> raiz do workspace
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini");
    read_dir(&sample, "", &mut files)?;
    Ok(files)
}

/// Jogo do pack ficticio, opcionalmente com outro `calendario.ron`.
fn game_with(calendar: Option<&str>) -> Result<GameSession, Box<dyn Error>> {
    let mut files = sample_files()?;
    if let Some(text) = calendar {
        files.insert("calendario.ron".to_owned(), text.as_bytes().to_vec());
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

fn pool(threads: usize) -> Result<rayon::ThreadPool, rayon::ThreadPoolBuildError> {
    rayon::ThreadPoolBuilder::new().num_threads(threads).build()
}

fn go_on(_: uaifoot_engine::Progresso) -> ControlFlow<()> {
    ControlFlow::Continue(())
}

/// Sistema de teste: devolve sempre os mesmos comandos.
struct Fixed(Stage, SystemTag, Vec<Command>);

impl System for Fixed {
    fn stage(&self) -> Stage {
        self.0
    }

    fn tag(&self) -> SystemTag {
        self.1
    }

    fn run(&self, _: &World) -> Vec<Command> {
        self.2.clone()
    }
}

/// Mexe na moral de todos em paralelo, lendo o snapshot, e cria um estadio.
struct Busy(SystemTag);

impl System for Busy {
    fn stage(&self) -> Stage {
        Stage::Club
    }

    fn tag(&self) -> SystemTag {
        self.0
    }

    fn run(&self, world: &World) -> Vec<Command> {
        let players: Vec<(PlayerId, u8)> = world
            .jogadores
            .iter()
            .map(|(id, p)| (id, p.estado.moral))
            .collect();
        let day = i64::from(world.data.days());
        let mut commands = par_map_sorted(&players, |&(id, moral)| Command::DeltaMoral {
            jogador: Ref::Id(id),
            delta: (i64::from(moral) * 7 + day + i64::from(id.0) + self.0 as i64) % 11 - 5,
        });
        if let Ok((_, stadium)) = world.estadios.get(StadiumId(0)).map(|s| ((), s.clone())) {
            commands.push(Command::Create {
                tmp: TmpRef(0),
                entity: NewEntity::Stadium(stadium),
            });
            commands.push(Command::DeltaCapacidade {
                estadio: Ref::Tmp(TmpRef(0)),
                delta: i64::from(self.0 as u16),
            });
        }
        commands
    }
}

/// As linhas `reference-hash` sao comparadas entre plataformas pelo CI.
///
/// Hoje `default_systems()` tem um sistema por etapa, entao a comparacao nao
/// exercita paralelismo de verdade; a juncao paralela e coberta por
/// [`parallel_systems_agree_between_thread_counts`].
#[test]
#[allow(clippy::print_stdout)]
fn reference_session_agrees_between_thread_counts() -> TestResult {
    let (pack, _) = build_pack(&sample_files()?)?;
    let spec = ReferenceSessionSpec::epic7_live();
    let run = |threads| -> Result<String, Box<dyn Error>> {
        let hash = pool(threads)?.install(|| run_reference_session(&pack, &spec))?;
        Ok(hash.iter().map(|b| format!("{b:02x}")).collect())
    };
    let (one, eight) = (run(1)?, run(8)?);
    println!("reference-hash threads-1 {one}");
    println!("reference-hash threads-8 {eight}");
    assert_eq!(one, eight);

    // o hash comparado entre plataformas precisa cobrir partidas, PostMatch e
    // recuperacao diaria: os dias da sessao alcancam jogos do calendario
    let days: u16 = spec
        .steps
        .iter()
        .map(|step| match step {
            ReferenceStep::AdvanceDays(days) => *days,
            ReferenceStep::SaveLoadContinue { extra_days } => *extra_days,
            _ => 0,
        })
        .sum();
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: spec.seed,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let mut session = new_game(&pack, spec.seed, options)?;
    let target = session.sim_state().world.data.add_days(i32::from(days))?;
    run_until(&mut session, ModoAvanco::AteData(target), go_on)?;
    let world = &session.sim_state().world;
    assert!(world.partidas.iter().any(|(_, f)| f.resultado.is_some()));
    assert!(world.partidas.iter().any(|(_, f)| !f.notas.is_empty()));
    Ok(())
}

/// Story 7.5: um jogo no modo livre parado no primeiro pre-jogo do usuario.
fn pre_jogo() -> Result<GameSession, Box<dyn Error>> {
    let (pack, _) = build_pack(&sample_files()?)?;
    let spec = ReferenceSessionSpec {
        steps: Vec::new(),
        ..ReferenceSessionSpec::epic7_live()
    };
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: spec.seed,
        modo: ModoJogo::Livre,
        selecao_alvo: None,
    };
    let mut state = new_game(&pack, spec.seed, options)?.sim_state().clone();
    // um amistoso do clube escolhido ja existe no calendario do pack
    let clube = spec.clube.ok_or("sem clube")?;
    apply(
        &mut state.world,
        Command::CriarTecnico {
            regras: "padrao".to_owned(),
            ficha: Box::new(ficha()),
        },
    )?;
    apply(&mut state.world, Command::EscolherClube { clube })?;
    let mut session = GameSession::from_sim_state(state);
    for _ in 0..366 {
        if matches!(session.advance()?, AdvanceOutcome::PreMatch(_)) {
            return Ok(session);
        }
    }
    Err("sem jogo do usuario".into())
}

fn ficha() -> FichaDto {
    FichaDto {
        nome: "Tite Junior".to_owned(),
        idade: 45,
        nacionalidade: NationId(0),
        estado_natal: "MG".to_owned(),
        passado: None,
        licenca: Licenca::B,
        estilo: PlayStyle::ToqueCurto,
        formacao_preferida: FormationId("4-3-3".to_owned()),
        pretensoes: Pretensoes {
            salario: Money(5_000_000),
            divisao_minima: 2,
        },
        apresentacao: String::new(),
        selecao_alvo: None,
        atributos: AtributosTecnico {
            tatica: 8,
            leitura_de_jogo: 6,
            motivacao: 5,
            gestao_de_elenco: 4,
            desenvolvimento: 4,
            negociacao: 3,
            lideranca: 5,
        },
    }
}

/// `match_step(1)` x N e `match_step(Fim)` dao o mesmo hash, com 1 ou 8
/// threads, e uma partida com intervencao reproduz pelo log.
/// O primeiro reserva de linha do banco: a regra de posicao recusa goleiro
/// entrando na linha.
fn reserva_de_linha<'a>(
    world: &uaifoot_core::World,
    mut banco: impl Iterator<Item = &'a uaifoot_core::Reserva>,
) -> Option<PlayerId> {
    banco
        .find(|r| {
            world
                .jogadores
                .get(r.id)
                .is_ok_and(|p| !uaifoot_core::eh_goleiro(p))
        })
        .map(|r| r.id)
}

#[test]
fn live_match_steps_equal_the_jump_and_interventions_replay() -> TestResult {
    let jogar = |until, intervir: bool| -> Result<GameSession, Box<dyn Error>> {
        let mut s = pre_jogo()?;
        if intervir {
            s.match_step(MatchStepUntil::Minutes(20))?;
            let time = s
                .dia_aberto()
                .and_then(|d| d.do_usuario())
                .and_then(|e| e.usuario.as_ref().map(|u| &e.times[u.lado]))
                .ok_or("sem partida")?;
            let sai = time.jogadores.last().ok_or("sem titular")?.id;
            let entra =
                reserva_de_linha(&s.sim_state().world, time.banco.iter()).ok_or("sem banco")?;
            s.send(UserCommand::AoVivo(ComandoAoVivo::Substituir {
                sai,
                entra,
            }))?;
        }
        while s.dia_aberto().is_some() {
            s.match_step(until)?;
        }
        Ok(s)
    };
    let hashes = |threads| -> Result<[[u8; 32]; 3], Box<dyn Error>> {
        pool(threads)?
            .install(|| {
                let run = |until, intervir| -> Result<[u8; 32], String> {
                    let s = jogar(until, intervir).map_err(|e| e.to_string())?;
                    let save = s.save().map_err(|e| e.to_string())?;
                    let save = decode_save(&save).map_err(|e| e.to_string())?;
                    let hash = s.content_hash().map_err(|e| e.to_string())?;
                    let again = replay(save).and_then(|r| r.content_hash());
                    assert_eq!(again.map_err(|e| e.to_string())?, hash);
                    Ok(hash)
                };
                Ok::<_, String>([
                    run(MatchStepUntil::Minutes(1), false)?,
                    run(MatchStepUntil::End, false)?,
                    run(MatchStepUntil::End, true)?,
                ])
            })
            .map_err(Into::into)
    };
    let [passo, salto, com_intervencao] = hashes(1)?;
    assert_eq!(passo, salto);
    assert_ne!(salto, com_intervencao);
    assert_eq!(hashes(8)?, [passo, salto, com_intervencao]);
    Ok(())
}

/// Salvar, carregar e continuar da o mesmo hash que simular direto.
#[test]
fn reference_session_matches_a_run_without_save_load() -> TestResult {
    let (pack, _) = build_pack(&sample_files()?)?;
    let spec = ReferenceSessionSpec::epic2_default();
    let mut direct = spec.clone();
    for step in &mut direct.steps {
        if let ReferenceStep::SaveLoadContinue { extra_days } = *step {
            *step = ReferenceStep::AdvanceDays(extra_days);
        }
    }
    assert_ne!(direct, spec);
    let hash = run_reference_session(&pack, &spec)?;
    assert_eq!(hash, run_reference_session(&pack, &direct)?);

    // remover a intervencao tatica muda o hash da sessao de referencia
    let mut without_tactic = spec.clone();
    without_tactic
        .steps
        .retain(|step| !matches!(step, ReferenceStep::ApplyTactic { .. }));
    assert_ne!(without_tactic.steps.len(), spec.steps.len());
    assert_ne!(hash, run_reference_session(&pack, &without_tactic)?);

    // um passo anexado roda no mesmo runner e muda o resultado
    for step in [
        ReferenceStep::AdvanceDays(1),
        ReferenceStep::SendCommand(UserCommand::DefinirOpcao(OpcaoAjustavel::NivelCaos(3))),
    ] {
        let mut longer = spec.clone();
        longer.steps.push(step);
        assert_ne!(hash, run_reference_session(&pack, &longer)?);
    }
    let other_seed = ReferenceSessionSpec {
        seed: spec.seed + 1,
        ..spec.clone()
    };
    assert_ne!(hash, run_reference_session(&pack, &other_seed)?);
    assert!(matches!(
        run_reference_session(b"lixo", &spec),
        Err(uaifoot_engine::EngineError::Pack(
            uaifoot_pack::PackError::Archive { .. }
        ))
    ));
    Ok(())
}

#[test]
fn calibrate_batch_is_identical_between_1_and_8_threads() -> TestResult {
    let session = game()?;
    assert!(matches!(
        session.calibrate(0, "padrao"),
        Err(EngineError::CalibrationInvalid(_))
    ));
    assert!(matches!(
        session.calibrate(u32::MAX / 2 + 1, "padrao"),
        Err(EngineError::CalibrationInvalid(_))
    ));
    let one = pool(1)?.install(|| session.calibrate(200, "padrao"))?;
    let eight = pool(8)?.install(|| session.calibrate(200, "padrao"))?;
    assert_eq!(one, eight);
    assert!(one.favorite_pairs > 0);
    assert!(one.home_pairs > 0);
    assert_eq!(one.fav_wins + one.draws + one.underdog_wins, 200);
    assert_eq!(one.home_wins + one.home_draws + one.away_wins, 200);
    Ok(())
}

#[test]
fn one_and_eight_threads_agree_over_60_days() -> TestResult {
    let save = game()?.save()?;
    let run = |threads| -> Result<_, Box<dyn Error>> {
        let mut session = load(&save)?;
        let target = session.sim_state().world.data.add_days(60)?;
        let mut events = Vec::new();
        let days = pool(threads)?.install(|| {
            run_until(&mut session, ModoAvanco::AteData(target), |p| {
                let AdvanceOutcome::DiaFechado { eventos, .. } = p.resultado else {
                    return ControlFlow::Break(());
                };
                events.extend(eventos);
                ControlFlow::Continue(())
            })
        })?;
        assert_eq!(days, 60);
        assert_eq!(session.sim_state().world.data, target);
        Ok((session.content_hash()?, events))
    };
    let (one, events) = run(1)?;
    assert_eq!((one, events.clone()), run(8)?);

    // 2026-11-29 .. 2027-01-27: dois dias 1 e uma virada em 31/12
    let dates = |kind| -> Vec<Date> {
        events
            .iter()
            .filter(|e| e.kind == kind)
            .map(|e| e.date)
            .collect()
    };
    assert_eq!(dates(GameEventKind::DiaEncerrado).len(), 60);
    assert_eq!(
        dates(GameEventKind::MesIniciado),
        [Date::new(2026, 12, 1)?, Date::new(2027, 1, 1)?]
    );
    assert_eq!(
        dates(GameEventKind::ViradaDeTemporada),
        [Date::new(2026, 12, 31)?]
    );
    Ok(())
}

#[test]
fn parallel_systems_agree_between_thread_counts() -> TestResult {
    let start = game()?;
    let run = |threads| -> Result<_, Box<dyn Error>> {
        let mut state = start.sim_state().clone();
        let (market, career) = (Busy(SystemTag::Mercado), Busy(SystemTag::Carreira));
        let matches = MatchDay { seed: 42 };
        let opening = AberturaDeLigas { seed: 42 };
        let virada = Virada { seed: 42 };
        let defaults = default_systems(
            &matches,
            &opening,
            &virada,
            &Career { seed: 42 },
            &uaifoot_core::Treinos { seed: 42 },
            &uaifoot_core::MercadoDia { seed: 42 },
            &uaifoot_core::PostMatch { seed: 42 },
            &uaifoot_core::gestao::financas::Financas { seed: 42 },
            &uaifoot_core::EncerramentoDeCompeticoes { seed: 42 },
        );
        let mut systems: Vec<&dyn System> = vec![&market, &career];
        systems.extend(defaults);
        let events = pool(threads)?.install(|| -> Result<_, CoreError> {
            let mut events = Vec::new();
            for _ in 0..60 {
                events.extend(run_day(&mut state.world, &systems)?);
            }
            Ok(events)
        })?;
        let session = GameSession::from_sim_state(state);
        let hash = session.content_hash()?;
        Ok((session.sim_state().world.clone(), events, hash))
    };
    let (one, events, hash) = run(1)?;
    assert!(!events.is_empty());
    assert_eq!((one.clone(), events, hash), run(8)?);
    let before = &start.sim_state().world;
    assert_ne!(one.jogadores, before.jogadores);
    assert_eq!(one.estadios.len(), before.estadios.len() + 120);
    assert_eq!(one.ids.stadium as usize, one.estadios.len());
    Ok(())
}

#[test]
fn tmp_refs_are_scoped_by_system_and_ids_are_monotonic() -> TestResult {
    let mut world = game()?.sim_state().world.clone();
    let first = world.ids.stadium;
    let template = world.estadios.get(StadiumId(0))?.clone();
    let system = |tag, capacidade, delta| {
        let create = Command::Create {
            tmp: TmpRef(0),
            entity: NewEntity::Stadium(Stadium {
                capacidade,
                ..template.clone()
            }),
        };
        let change = Command::DeltaCapacidade {
            estadio: Ref::Tmp(TmpRef(0)),
            delta,
        };
        // a referencia e emitida antes: a ordem vem da `OrderKey`
        Fixed(Stage::Club, tag, vec![change, create])
    };
    let market = system(SystemTag::Mercado, 100, 1);
    let club = system(SystemTag::Clube, 200, 2);
    // a ordem da lista de sistemas nao importa
    run_day(&mut world, &[&club, &market])?;
    assert_eq!(world.estadios.get(StadiumId(first))?.capacidade, 101);
    assert_eq!(world.estadios.get(StadiumId(first + 1))?.capacidade, 202);
    run_day(&mut world, &[&market])?;
    assert_eq!(world.estadios.get(StadiumId(first + 2))?.capacidade, 101);
    assert_eq!(world.ids.stadium, first + 3);
    Ok(())
}

#[test]
fn bad_tmp_refs_are_errors() -> TestResult {
    let start = game()?.sim_state().world.clone();
    let stadium = start.estadios.get(StadiumId(0))?.clone();
    let create = Command::Create {
        tmp: TmpRef(0),
        entity: NewEntity::Stadium(stadium),
    };
    let reference = Command::DeltaCapacidade {
        estadio: Ref::Tmp(TmpRef(0)),
        delta: 1,
    };
    let unresolved = Err(CoreError::TmpRefNaoResolvido { tmp: 0 });
    let run = |systems: &[&dyn System]| run_day(&mut start.clone(), systems).map(drop);
    let creator = |stage, tag| Fixed(stage, tag, vec![create.clone()]);
    let user = |stage, tag| Fixed(stage, tag, vec![reference.clone()]);

    // nunca criado, criado por outro sistema e criado em outra etapa
    assert_eq!(run(&[&user(Stage::Club, SystemTag::Clube)]), unresolved);
    assert_eq!(
        run(&[
            &creator(Stage::Club, SystemTag::Mercado),
            &user(Stage::Club, SystemTag::Clube),
        ]),
        unresolved
    );
    assert_eq!(
        run(&[
            &creator(Stage::Market, SystemTag::Clube),
            &user(Stage::Club, SystemTag::Clube),
        ]),
        unresolved
    );
    // um estadio nao serve de jogador
    let wrong = Command::DeltaMoral {
        jogador: Ref::Tmp(TmpRef(0)),
        delta: 1,
    };
    let mixed = Fixed(Stage::Club, SystemTag::Clube, vec![create.clone(), wrong]);
    assert_eq!(run(&[&mixed]), unresolved);
    let twice = Fixed(
        Stage::Club,
        SystemTag::Clube,
        vec![create.clone(), create.clone()],
    );
    assert_eq!(run(&[&twice]), Err(CoreError::TmpRefDuplicado { tmp: 0 }));
    assert_eq!(
        apply(&mut start.clone(), reference.clone()).map(drop),
        unresolved
    );

    let mut full = start.clone();
    full.ids.stadium = u32::MAX;
    assert_eq!(
        apply(&mut full, create.clone()),
        Err(CoreError::IdsEsgotados { kind: "StadiumId" })
    );
    assert_eq!(full.estadios, start.estadios);
    Ok(())
}

#[test]
fn systems_of_a_stage_read_its_starting_snapshot() -> TestResult {
    /// Zera a capacidade conforme o que leu.
    struct Zero(SystemTag);
    impl System for Zero {
        fn stage(&self) -> Stage {
            Stage::Club
        }
        fn tag(&self) -> SystemTag {
            self.0
        }
        fn run(&self, world: &World) -> Vec<Command> {
            let seen = world.estadios.get(StadiumId(0)).map(|s| s.capacidade);
            seen.map(|c| Command::DeltaCapacidade {
                estadio: Ref::Id(StadiumId(0)),
                delta: 10 - i64::from(c),
            })
            .into_iter()
            .collect()
        }
    }
    let mut world = game()?.sim_state().world.clone();
    let capacity = world.estadios.get(StadiumId(0))?.capacidade;
    assert!(capacity > 10);
    run_day(
        &mut world,
        &[&Zero(SystemTag::Mercado), &Zero(SystemTag::Clube)],
    )?;
    // os dois viram `capacity`: o segundo delta satura em 0 em vez de parar em 10
    assert_eq!(world.estadios.get(StadiumId(0))?.capacidade, 0);
    Ok(())
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "OrderKey duplicada")]
fn duplicate_order_key_panics_in_debug() {
    let emit = Command::Emit {
        priority: EventPriority::Feed,
        kind: GameEventKind::DiaEncerrado,
    };
    // dois sistemas da mesma etapa com a mesma tag geram a mesma chave
    let a = Fixed(Stage::Club, SystemTag::Clube, vec![emit.clone()]);
    let b = Fixed(Stage::Club, SystemTag::Clube, vec![emit]);
    if let Ok(session) = game() {
        let mut world = session.sim_state().world.clone();
        let _ = run_day(&mut world, &[&a, &b]);
    }
}

#[test]
fn events_are_numbered_in_application_order() -> TestResult {
    let mut session = game()?;
    session.send(UserCommand::Registrar { codigo: 7 })?;
    session.send(UserCommand::Registrar { codigo: 3 })?;
    assert_eq!(session.sim_state().world.comandos_do_usuario.len(), 2);
    // a fila faz parte do save
    assert_eq!(load(&session.save()?)?.sim_state(), session.sim_state());
    let today = session.sim_state().world.data;

    let (eventos, autosave_devido) = session.advance()?.fechado()?;
    assert!(!autosave_devido);
    assert!(session.sim_state().world.comandos_do_usuario.is_empty());
    assert_eq!(session.sim_state().world.data, today.add_days(1)?);
    let seen: Vec<_> = eventos
        .iter()
        .map(|e| (e.seq, e.kind, e.priority, e.date))
        .collect();
    let quiet = EventPriority::Silencioso;
    assert_eq!(
        seen,
        [
            (
                0,
                GameEventKind::ComandoRecebido { codigo: 7 },
                quiet,
                today
            ),
            (
                1,
                GameEventKind::ComandoRecebido { codigo: 3 },
                quiet,
                today
            ),
            (2, GameEventKind::DiaEncerrado, quiet, today),
        ]
    );
    Ok(())
}

#[test]
fn first_of_month_and_virada_on_the_same_day() -> TestResult {
    let calendar = "(competicoes: [], virada: Some((mes: 12, dia: 1)))";
    let mut session = game_with(Some(calendar))?;
    let first = Date::new(2026, 12, 1)?;
    run_until(&mut session, ModoAvanco::AteData(first), go_on)?;
    session.send(UserCommand::Registrar { codigo: 9 })?;

    let (eventos, _) = session.advance()?.fechado()?;
    let seen: Vec<_> = eventos
        .iter()
        .map(|e| (e.seq, e.kind, e.priority))
        .collect();
    assert_eq!(
        seen,
        [
            (
                0,
                GameEventKind::ComandoRecebido { codigo: 9 },
                EventPriority::Silencioso
            ),
            (1, GameEventKind::DiaEncerrado, EventPriority::Silencioso),
            (2, GameEventKind::MesIniciado, EventPriority::Feed),
            (3, GameEventKind::ViradaDeTemporada, EventPriority::Feed),
        ]
    );
    Ok(())
}

#[test]
fn a_calendar_without_virada_never_emits_it() -> TestResult {
    let mut session = game_with(Some("(competicoes: [])"))?;
    assert_eq!(session.sim_state().world.calendario.virada, None);
    let target = session.sim_state().world.data.add_days(400)?;
    let mut kinds = Vec::new();
    run_until(&mut session, ModoAvanco::AteData(target), |p| {
        let AdvanceOutcome::DiaFechado { eventos, .. } = p.resultado else {
            return ControlFlow::Break(());
        };
        kinds.extend(eventos.into_iter().map(|e| e.kind));
        ControlFlow::Continue(())
    })?;
    assert!(kinds.contains(&GameEventKind::MesIniciado));
    assert!(!kinds.contains(&GameEventKind::ViradaDeTemporada));
    Ok(())
}

#[test]
fn saving_and_loading_mid_run_keeps_the_hash() -> TestResult {
    let advance = |session: &mut GameSession, days| -> TestResult {
        for _ in 0..days {
            session.advance()?;
        }
        Ok(())
    };
    let queued = UserCommand::Registrar { codigo: 5 };

    let mut straight = game()?;
    advance(&mut straight, 20)?;
    straight.send(queued.clone())?;
    advance(&mut straight, 20)?;

    let mut first = game()?;
    advance(&mut first, 20)?;
    first.send(queued.clone())?;
    let mut resumed = load(&first.save()?)?;
    assert_eq!(resumed.sim_state().world.comandos_do_usuario, [queued]);
    advance(&mut resumed, 20)?;

    assert_eq!(resumed.content_hash()?, straight.content_hash()?);
    Ok(())
}

#[test]
fn a_later_stage_reads_the_writes_of_an_earlier_one() -> TestResult {
    /// Soma ao estadio 1 a capacidade que leu no estadio 0.
    struct Copy;
    impl System for Copy {
        fn stage(&self) -> Stage {
            Stage::Club
        }
        fn tag(&self) -> SystemTag {
            SystemTag::Clube
        }
        fn run(&self, world: &World) -> Vec<Command> {
            let seen = world.estadios.get(StadiumId(0)).map(|s| s.capacidade);
            seen.map(|c| Command::DeltaCapacidade {
                estadio: Ref::Id(StadiumId(1)),
                delta: i64::from(c),
            })
            .into_iter()
            .collect()
        }
    }
    let mut world = game()?.sim_state().world.clone();
    let first = world.estadios.get(StadiumId(0))?.capacidade;
    let second = world.estadios.get(StadiumId(1))?.capacidade;
    let market = Fixed(
        Stage::Market,
        SystemTag::Mercado,
        vec![Command::DeltaCapacidade {
            estadio: Ref::Id(StadiumId(0)),
            delta: 1_000,
        }],
    );
    // a ordem da lista nao muda a ordem das etapas
    run_day(&mut world, &[&Copy, &market])?;
    assert_eq!(
        world.estadios.get(StadiumId(1))?.capacidade,
        second + first + 1_000
    );
    Ok(())
}

#[test]
fn a_stage_cannot_advance_the_date() -> TestResult {
    let mut world = game()?.sim_state().world.clone();
    let before = world.clone();
    let skip = Fixed(Stage::Club, SystemTag::Clube, vec![Command::AdvanceDate]);
    assert_eq!(
        run_day(&mut world, &[&skip]),
        Err(CoreError::AvancoDeDataEmEtapa)
    );
    assert_eq!(world, before);
    Ok(())
}

#[test]
fn a_stage_cannot_zero_the_autosave_counter() -> TestResult {
    let mut world = game()?.sim_state().world.clone();
    world.dias_desde_autosave = 3;
    let before = world.clone();
    let reset = Fixed(
        Stage::Club,
        SystemTag::Clube,
        vec![Command::ZerarDiasDesdeAutosave],
    );
    assert_eq!(
        run_day(&mut world, &[&reset]),
        Err(CoreError::ZeragemDeAutosaveEmEtapa)
    );
    assert_eq!(world, before);
    Ok(())
}

#[test]
fn created_players_resolve_by_tmp_ref_with_clamped_moral() -> TestResult {
    let mut world = game()?.sim_state().world.clone();
    let template = world.jogadores.get(PlayerId(0))?.clone();
    let first = world.ids.player;
    let create = |tmp, moral| Command::Create {
        tmp: TmpRef(tmp),
        entity: NewEntity::Player(uaifoot_core::Player {
            estado: PlayerState {
                moral,
                ..template.estado
            },
            ..template.clone()
        }),
    };
    let delta = |tmp, delta| Command::DeltaMoral {
        jogador: Ref::Tmp(TmpRef(tmp)),
        delta,
    };
    let system = Fixed(
        Stage::Club,
        SystemTag::Clube,
        vec![
            delta(0, 5),
            create(0, 40),
            create(1, 0),
            create(2, 200),
            delta(2, -1),
        ],
    );
    run_day(&mut world, &[&system])?;
    for (offset, moral) in [(0, 45), (1, 0), (2, 99)] {
        assert_eq!(
            world.jogadores.get(PlayerId(first + offset))?.estado.moral,
            moral
        );
    }
    assert_eq!(world.ids.player, first + 3);
    Ok(())
}

#[test]
fn cancelling_stops_after_the_closed_day() -> TestResult {
    let mut session = game()?;
    let start = session.sim_state().world.data;
    let target = start.add_days(30)?;
    let days = run_until(&mut session, ModoAvanco::AteData(target), |p| {
        if p.dias_concluidos == 5 {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    })?;
    assert_eq!(days, 5);
    assert_eq!(session.sim_state().world.data, start.add_days(5)?);

    let mut straight = game()?;
    for _ in 0..5 {
        straight.advance()?;
    }
    assert_eq!(session.content_hash()?, straight.content_hash()?);
    // alvo no presente ou no passado nao simula nada
    for target in [start, session.sim_state().world.data] {
        assert_eq!(
            run_until(&mut session, ModoAvanco::AteData(target), go_on)?,
            0
        );
    }
    Ok(())
}

#[test]
fn a_failed_day_leaves_the_state_untouched() -> TestResult {
    let mut state = game()?.sim_state().clone();
    state.world.data = Date::new(9999, 12, 31)?;
    let mut session = GameSession::from_sim_state(state.clone());
    session.send(UserCommand::Registrar { codigo: 1 })?;
    let before = session.sim_state().clone();
    let log = session.replay_entries().to_vec();
    assert_eq!(log.len(), 1);
    assert!(matches!(
        session.advance(),
        Err(uaifoot_engine::EngineError::Core(
            uaifoot_engine::CoreError::DateOutOfRange
        ))
    ));
    assert_eq!(session.sim_state(), &before);
    assert_eq!(session.replay_entries(), log);
    Ok(())
}

#[test]
fn every_mutable_field_has_one_owner() -> TestResult {
    let world = game()?.sim_state().world.clone();
    // campo novo no `World` quebra a compilacao aqui: atualize a tabela de donos
    let World {
        data: _,
        nomes: _,
        regras: _,
        competicoes: _,
        calendario: _,
        regras_jogadores: _,
        selecoes: _,
        estadios: _,
        clubes: _,
        jogadores: _,
        tecnicos: _,
        arbitros: _,
        partidas: _,
        ligas: _,
        chaves: _,
        ids: _,
        inbox: _,
        pos_jogo: _,
        comandos_do_usuario: _,
        opcoes: _,
        dias_desde_autosave: _,
        season: _,
        vagas_continentais: _,
        reputacao: _,
        historico: _,
        eventos: _,
        eventos_anterior: _,
        contratos: _,
        modo: _,
        data_inicial: _,
        relatorios_temporada: _,
        delegacoes: _,
        convocacoes: _,
        dia_aberto: _,
        patrimonio: _,
        recordes: _,
        // imutavel depois da criacao
        clubes_estrangeiros: _,
        premiacoes: _,
        historico_carreira: _,
        gestao: _,
        mercado: _,
        // imutavel depois da criacao (Story 18.1)
        recorte: _,
        // derivado e fora do save: so o ciclo o monta e apaga (perf item F)
        indices: _,
        // cache derivado, fora do save; so `atualizar_agendas` escreve (item G)
        agendas: _,
    } = world;
    let table: Vec<(Campo, Dono)> = Campo::ALL.iter().map(|&c| (c, c.dono())).collect();
    let club = Dono::Etapa(Stage::Club);
    assert_eq!(
        table,
        [
            (Campo::Data, Dono::Fechamento),
            (Campo::Ids, Dono::Alocacao),
            (
                Campo::ComandosDoUsuario,
                Dono::Etapa(Stage::ComandosDoUsuario)
            ),
            (Campo::Opcoes, Dono::Etapa(Stage::ComandosDoUsuario)),
            (Campo::DiasDesdeAutosave, Dono::Fechamento),
            (Campo::Jogadores, club),
            (Campo::JogadorMoral, club),
            (Campo::Estadios, club),
            (Campo::EstadioCapacidade, club),
            (Campo::PartidaResultado, Dono::Etapa(Stage::MatchDay)),
            (Campo::PosJogo, Dono::Etapa(Stage::MatchDay)),
            (Campo::JogadorCondicao, Dono::Etapa(Stage::PostMatch)),
            (Campo::JogadorDisciplina, Dono::Etapa(Stage::PostMatch)),
            (Campo::JogadorLesao, Dono::Etapa(Stage::PostMatch)),
            (Campo::ClubeEscalacao, Dono::Etapa(Stage::ComandosDoUsuario)),
            (Campo::ClubeNumeracao, Dono::Etapa(Stage::ComandosDoUsuario)),
            (Campo::PartidaNotas, Dono::Etapa(Stage::PostMatch)),
            (Campo::JogadorNotas, Dono::Etapa(Stage::PostMatch)),
            (Campo::JogadorForma, club),
            (Campo::JogadorAtuacaoDia, Dono::Etapa(Stage::PostMatch)),
            (Campo::Partidas, Dono::Etapa(Stage::ComandosDoUsuario)),
            (Campo::Ligas, Dono::Etapa(Stage::ComandosDoUsuario)),
            (Campo::LigaRegistro, Dono::Etapa(Stage::PostMatch)),
            (Campo::Chaves, Dono::Etapa(Stage::ComandosDoUsuario)),
            (Campo::ChaveVencedor, Dono::Etapa(Stage::PostMatch)),
            (Campo::Temporada, Dono::Etapa(Stage::Virada)),
            (Campo::CompeticaoVirada, Dono::Etapa(Stage::Virada)),
            (Campo::Conmebol, Dono::Etapa(Stage::Virada)),
            (Campo::VagasContinentais, Dono::Etapa(Stage::Virada)),
            (Campo::Reputacao, Dono::Etapa(Stage::Virada)),
            (Campo::RankingCbf, Dono::Etapa(Stage::Virada)),
            (Campo::Historico, Dono::Etapa(Stage::Virada)),
            (Campo::Inbox, Dono::Etapa(Stage::ComandosDoUsuario)),
            (Campo::InboxExpiracao, Dono::Etapa(Stage::DayReport)),
            (Campo::Eventos, Dono::Fechamento),
            (Campo::Contratos, Dono::Etapa(Stage::Career)),
            (Campo::ClubeTecnico, Dono::Etapa(Stage::Career)),
            (Campo::InboxProposta, Dono::Etapa(Stage::Career)),
            (Campo::RelatorioTemporada, Dono::Etapa(Stage::Virada)),
            (Campo::SelecaoCargo, Dono::Etapa(Stage::Career)),
            (Campo::Convocacoes, Dono::Etapa(Stage::ComandosDoUsuario)),
            (Campo::DiaAberto, Dono::Etapa(Stage::MatchDay)),
            (Campo::Patrimonio, Dono::Etapa(Stage::Career)),
            (Campo::Recordes, Dono::Etapa(Stage::PostMatch)),
            (Campo::Premiacoes, Dono::Etapa(Stage::Virada)),
            (Campo::PremioDoMes, Dono::Etapa(Stage::MonthStart)),
            (Campo::HistoricoCarreira, Dono::Etapa(Stage::Virada)),
            (Campo::GestaoSequencia, Dono::Etapa(Stage::PostMatch)),
            (Campo::GestaoTreinos, Dono::Etapa(Stage::ComandosDoUsuario)),
            (Campo::GestaoTreinoPontos, Dono::Etapa(Stage::PostMatch)),
            (Campo::GestaoFinancas, Dono::Etapa(Stage::Club)),
            (
                Campo::GestaoPedidosEmprestimo,
                Dono::Etapa(Stage::ComandosDoUsuario),
            ),
            (Campo::Mercado, Dono::Etapa(Stage::Market)),
            (Campo::MercadoPedidos, Dono::Etapa(Stage::ComandosDoUsuario)),
            (
                Campo::GestaoObservados,
                Dono::Etapa(Stage::ComandosDoUsuario)
            ),
            (
                Campo::GestaoConfigEstadio,
                Dono::Etapa(Stage::ComandosDoUsuario)
            ),
            (Campo::GestaoEstadios, club),
            (Campo::GestaoPedidos, Dono::Etapa(Stage::ComandosDoUsuario)),
            (Campo::GestaoPatrocinios, club),
            (Campo::GestaoTorneios, club),
        ]
    );
    Ok(())
}

fn delta() -> impl Strategy<Value = i64> {
    prop_oneof![
        any::<i64>(),
        -200i64..200,
        Just(i64::MIN),
        Just(i64::MAX),
        Just(i64::from(u32::MAX)),
        Just(-i64::from(u32::MAX)),
    ]
}

proptest! {
    #[test]
    fn deltas_saturate(
        moral in 0u8..=100,
        capacidade in prop_oneof![any::<u32>(), Just(u32::MAX)],
        deltas in proptest::collection::vec(delta(), 1..8),
    ) {
        let session = game().map_err(|e| TestCaseError::fail(e.to_string()))?;
        let mut world = session.sim_state().world.clone();
        let fail = |e: CoreError| TestCaseError::fail(e.to_string());
        world.jogadores.get_mut(PlayerId(0)).map_err(fail)?.estado.moral = moral;
        world.estadios.get_mut(StadiumId(0)).map_err(fail)?.capacidade = capacidade;
        // modelo em i128, onde a soma nunca estoura
        let mut expected = (i128::from(moral), i128::from(capacidade));
        for d in deltas {
            apply(&mut world, Command::DeltaMoral { jogador: Ref::Id(PlayerId(0)), delta: d })
                .map_err(fail)?;
            apply(&mut world, Command::DeltaCapacidade { estadio: Ref::Id(StadiumId(0)), delta: d })
                .map_err(fail)?;
            expected.0 = (expected.0 + i128::from(d)).clamp(0, 100);
            expected.1 = (expected.1 + i128::from(d)).clamp(0, i128::from(u32::MAX));
            prop_assert_eq!(i128::from(world.jogadores.get(PlayerId(0)).map_err(fail)?.estado.moral), expected.0);
            prop_assert_eq!(i128::from(world.estadios.get(StadiumId(0)).map_err(fail)?.capacidade), expected.1);
        }
    }
}

#[test]
fn sample_players_have_attributes_positions_and_state() -> TestResult {
    let session = game()?;
    let world = &session.sim_state().world;
    let catalog = &world.regras_jogadores.caracteristicas;
    assert_eq!(
        catalog.iter().map(|t| t.0.as_str()).collect::<Vec<_>>(),
        [
            "Finalizador",
            "Cabeceador",
            "Driblador",
            "Armador",
            "Marcador",
            "Veloz",
            "CobradorDeFalta",
            "Lider",
            "Muralha",
            "PegadorDePenalti",
        ]
    );
    for (id, p) in world.jogadores.iter() {
        for atributo in Attribute::ALL {
            assert!((1..=99).contains(&p.atributos.get(atributo)), "{id:?}");
        }
        assert!((1..=99).contains(&p.potencial), "{id:?}");
        assert!(p.caracteristicas.len() <= 2, "{id:?}");
        assert!(p.caracteristicas.iter().all(|t| catalog.contains(t)));
        assert!(p.setor().is_some(), "{id:?}");
        assert!((1..=99).contains(&p.estado.moral) && p.estado.condicao <= 100);
        assert!((1..=99).contains(&p.estado.forma), "{id:?}");
    }

    // moral escrita no pack vence o sorteio; jogador sem posicao natural e erro
    let club = "clubes/atletico-brumavento.json";
    let edit = |from: &str, to: &str| -> Result<PackFiles, Box<dyn Error>> {
        let mut files = sample_files()?;
        let text = String::from_utf8(files.get(club).ok_or("sem clube")?.clone())?;
        assert!(text.contains(from), "{from}");
        files.insert(club.to_owned(), text.replacen(from, to, 1).into_bytes());
        Ok(files)
    };
    let (pack, _) = build_pack(&edit("\"estado\": {", "\"estado\": { \"moral\": 99,")?)?;
    let options = session.sim_state().opcoes_fixas.clone();
    let changed = new_game(&pack, 42, options)?;
    let players = &changed.sim_state().world.jogadores;
    assert_eq!(
        players.iter().filter(|(_, p)| p.estado.moral == 99).count(),
        1
    );
    // sem `estado` no primeiro jogador; o segundo chega lesionado e suspenso
    let mut files = sample_files()?;
    let mut text = String::from_utf8(files.get(club).ok_or("sem clube")?.clone())?;
    let key = text.find("\"estado\"").ok_or("sem estado")?;
    let start = text[..key].rfind(',').ok_or("sem virgula")?;
    let end = key + text[key..].find('}').ok_or("sem fim")? + 1;
    text.replace_range(start..end, "");
    for (from, to) in [
        ("\"lesao\": 0", "\"lesao\": 12"),
        ("\"suspensao\": 0", "\"suspensao\": 2"),
    ] {
        assert!(text.contains(from), "{from}");
        text = text.replacen(from, to, 1);
    }
    files.insert(club.to_owned(), text.into_bytes());
    let (pack, _) = build_pack(&files)?;
    let changed = new_game(&pack, 42, session.sim_state().opcoes_fixas.clone())?;
    let changed = &changed.sim_state().world;
    let (_, loaded) = changed
        .clubes
        .iter()
        .find(|(_, c)| {
            c.origem
                .as_ref()
                .is_some_and(|s| s.as_str() == "atletico-brumavento")
        })
        .ok_or("sem clube")?;
    let state = |i: usize| -> Result<PlayerState, Box<dyn Error>> {
        let id = *loaded.profissionais.get(i).ok_or("elenco curto")?;
        Ok(changed.jogadores.get(id)?.estado)
    };
    let omitted = state(0)?;
    assert_eq!(
        (
            omitted.condicao,
            omitted.forma,
            omitted.lesao,
            omitted.suspensao
        ),
        (100, 50, 0, 0)
    );
    assert!((50..=70).contains(&omitted.moral), "{omitted:?}");
    let injured = state(1)?;
    assert_eq!((injured.lesao, injured.suspensao), (12, 2));

    let error = build_pack(&edit("\"Natural\"", "\"Adaptado\"")?)
        .err()
        .ok_or("aceitou jogador sem posicao natural")?;
    assert!(error.to_string().contains("posicoes"), "{error}");
    Ok(())
}

#[test]
fn every_attribute_reads_its_own_field() {
    let attributes = Attributes {
        tecnicos: TechnicalAttrs {
            finalizacao: 1,
            passe: 2,
            drible: 3,
            cruzamento: 4,
            desarme: 5,
            cabeceio: 6,
        },
        fisicos: PhysicalAttrs {
            velocidade: 7,
            resistencia: 8,
            forca: 9,
        },
        mentais: MentalAttrs {
            posicionamento: 10,
            decisao: 11,
            lideranca: 12,
            temperamento: 13,
        },
        goleiro: GoalkeeperAttrs {
            reflexo: 14,
            posicionamento: 15,
            saida_do_gol: 16,
        },
    };
    assert_eq!(
        Attribute::ALL.map(|a| (a, attributes.get(a))),
        [
            (Attribute::Finalizacao, 1),
            (Attribute::Passe, 2),
            (Attribute::Drible, 3),
            (Attribute::Cruzamento, 4),
            (Attribute::Desarme, 5),
            (Attribute::Cabeceio, 6),
            (Attribute::Velocidade, 7),
            (Attribute::Resistencia, 8),
            (Attribute::Forca, 9),
            (Attribute::Posicionamento, 10),
            (Attribute::Decisao, 11),
            (Attribute::Lideranca, 12),
            (Attribute::Temperamento, 13),
            (Attribute::Reflexo, 14),
            (Attribute::PosicionamentoGoleiro, 15),
            (Attribute::SaidaDoGol, 16),
        ]
    );
}

#[test]
fn the_sector_follows_the_first_natural_position() {
    let positions = [Position::Ca, Position::Zag].map(|p| (p, Familiarity::Natural));
    assert_eq!(Setor::natural(&positions.into()), Some(Setor::Defesa));
}

/// Todos os atributos iguais a `v`.
fn flat(v: u8) -> Attributes {
    Attributes {
        tecnicos: TechnicalAttrs {
            finalizacao: v,
            passe: v,
            drible: v,
            cruzamento: v,
            desarme: v,
            cabeceio: v,
        },
        fisicos: PhysicalAttrs {
            velocidade: v,
            resistencia: v,
            forca: v,
        },
        mentais: MentalAttrs {
            posicionamento: v,
            decisao: v,
            lideranca: v,
            temperamento: v,
        },
        goleiro: GoalkeeperAttrs {
            reflexo: v,
            posicionamento: v,
            saida_do_gol: v,
        },
    }
}

#[test]
fn effective_strength_applies_familiarity_in_basis_points() -> TestResult {
    let session = game()?;
    let world = &session.sim_state().world;
    let mut rules = world.regras_jogadores.clone();
    let mut player = world.jogadores.get(PlayerId(0))?.clone();
    player.atributos = flat(80);
    for position in Position::ALL {
        for (familiarity, expected) in [
            (Some(Familiarity::Natural), 8_000),
            (Some(Familiarity::Adaptado), 7_200),
            (Some(Familiarity::Improvisado), 6_000),
            // posicao fora do mapa
            (None, 6_000),
        ] {
            player.posicoes = familiarity.map(|f| (position, f)).into_iter().collect();
            let force = forca_efetiva_posicao(&player, position, &rules);
            assert_eq!(force, expected, "{position:?} {familiarity:?}");
        }
    }
    let natural = Familiarity::Natural;
    player.posicoes = [(Position::Ca, natural)].into();
    for (value, expected) in [(1, 100), (99, 9_900)] {
        player.atributos = flat(value);
        assert_eq!(
            forca_efetiva_posicao(&player, Position::Ca, &rules),
            expected
        );
    }
    // os pesos contam: so a finalizacao muda, com 32% do peso do CA
    player.atributos = flat(50);
    player.atributos.tecnicos.finalizacao = 60;
    assert_eq!(forca_efetiva_posicao(&player, Position::Ca, &rules), 5_320);
    // a perda vem das regras, com arredondamento: 5320 * 0,6667 = 3546,8
    rules.perdas_bps.improvisado = 3_333;
    player.posicoes.clear();
    assert_eq!(forca_efetiva_posicao(&player, Position::Ca, &rules), 3_547);
    Ok(())
}

#[test]
fn player_view_shows_only_the_potential_band_of_juniors() -> TestResult {
    let mut world = game()?.sim_state().world.clone();
    let club = world.clubes.iter().next().ok_or("sem clube")?.1.clone();
    let junior = *club.juniores.first().ok_or("sem juniores")?;
    let professional = *club.profissionais.first().ok_or("sem elenco")?;

    for (potencial, band) in [
        (1, PotentialBand::Medio),
        (69, PotentialBand::Medio),
        (70, PotentialBand::Alto),
        (81, PotentialBand::Alto),
        (82, PotentialBand::MuitoAlto),
        (99, PotentialBand::MuitoAlto),
    ] {
        world.jogadores.get_mut(junior)?.potencial = potencial;
        world.jogadores.get_mut(professional)?.potencial = potencial;
        assert_eq!(
            player_view(&world, junior)?.faixa_potencial,
            Some(band),
            "{potencial}"
        );
        assert_eq!(player_view(&world, professional)?.faixa_potencial, None);
    }
    // o numero nao vaza: potenciais diferentes da mesma faixa dao a mesma ficha
    for (id, a, b) in [(junior, 70, 81), (professional, 1, 99)] {
        world.jogadores.get_mut(id)?.potencial = a;
        let first = player_view(&world, id)?;
        world.jogadores.get_mut(id)?.potencial = b;
        assert_eq!(player_view(&world, id)?, first);
    }

    let player = world.jogadores.get(junior)?;
    let view = player_view(&world, junior)?;
    assert_eq!(view.id, junior);
    assert_eq!(view.nome, world.nomes.get(player.nome)?);
    assert_eq!(view.atributos, player.atributos);
    assert_eq!(view.posicoes, player.posicoes);
    assert_eq!(view.estado, player.estado);
    assert!(matches!(
        player_view(&world, PlayerId(u32::MAX)),
        Err(uaifoot_engine::EngineError::Core(
            uaifoot_engine::CoreError::NotFound {
                kind: "PlayerId",
                ..
            }
        ))
    ));
    Ok(())
}

type Played = ([u8; 32], Vec<GameEvent>, World);

/// As partidas de 2027-01 jogadas com `threads` threads: hash e eventos.
fn played(save: &[u8], threads: usize) -> Result<Played, Box<dyn Error>> {
    let mut session = load(save)?;
    let target = Date::new(2027, 1, 24)?;
    let mut events = Vec::new();
    pool(threads)?.install(|| {
        run_until(&mut session, ModoAvanco::AteData(target), |p| {
            let AdvanceOutcome::DiaFechado { eventos, .. } = p.resultado else {
                return ControlFlow::Break(());
            };
            events.extend(eventos);
            ControlFlow::Continue(())
        })
    })?;
    let world = session.sim_state().world.clone();
    Ok((session.content_hash()?, events, world))
}

#[test]
fn match_day_agrees_between_thread_counts() -> TestResult {
    let save = game()?.save()?;
    let (hash, events, world) = played(&save, 1)?;
    assert_eq!((hash, events.clone(), world.clone()), played(&save, 8)?);

    assert_eq!(world.partidas.len(), 7);
    for (id, fixture) in world.partidas.iter() {
        let result = fixture.resultado.ok_or("partida sem resultado")?;
        assert!(result.acrescimos.iter().all(|a| (1..=6).contains(a)));
        // o placar e exatamente o que os eventos contam
        let mut goals = [0u8; 2];
        for event in &events {
            let (own, lance) = match event.kind {
                GameEventKind::GolMarcado(l) if l.partida == id => (false, l),
                GameEventKind::GolContraMarcado(l) if l.partida == id => (true, l),
                _ => continue,
            };
            assert_eq!(event.date, fixture.data);
            assert_eq!(event.minute, Some(u16::from(lance.minuto)));
            let side = usize::from((lance.clube == fixture.visitante) != own);
            goals[side] += 1;
        }
        assert_eq!(goals, [result.gols_mandante, result.gols_visitante]);
    }

    // outra seed e outro nivel de caos mudam os jogos
    let mut state = game()?.sim_state().clone();
    state.opcoes_fixas.seed += 1;
    let other = GameSession::from_sim_state(state).save()?;
    assert_ne!(events, played(&other, 8)?.1);
    let mut state = game()?.sim_state().clone();
    state.world.opcoes.caos = 100;
    let chaos = GameSession::from_sim_state(state).save()?;
    assert_ne!(events, played(&chaos, 8)?.1);
    Ok(())
}

#[test]
fn a_result_is_recorded_only_once() -> TestResult {
    let mut world = game()?.sim_state().world.clone();
    let command = Command::RegistrarResultado {
        partida: MatchId(0),
        resultado: MatchResult {
            gols_mandante: 2,
            gols_visitante: 1,
            acrescimos: [3, 4],
            penaltis: None,
            vencedor_desempate: None,
        },
        atuacoes: Vec::new(),
    };
    apply(&mut world, command.clone())?;
    let before = world.clone();
    assert_eq!(
        apply(&mut world, command),
        Err(CoreError::PartidaJaRealizada { partida: 0 })
    );
    assert_eq!(world, before);
    Ok(())
}

/// A sessao no dia da primeira partida, com os profissionais dos `lados`
/// lesionados (`0` mandante, `1` visitante).
fn first_match_without_squads(lados: &[usize]) -> Result<GameSession, Box<dyn Error>> {
    let mut state = game()?.sim_state().clone();
    state.world.data = Date::new(2027, 1, 9)?;
    let (_, fixture) = state.world.partidas.iter().next().ok_or("sem partida")?;
    let clubes = [fixture.mandante, fixture.visitante];
    for &lado in lados {
        for id in state.world.clubes.get(clubes[lado])?.profissionais.clone() {
            state.world.jogadores.get_mut(id)?.estado.lesao = 1;
        }
    }
    Ok(GameSession::from_sim_state(state))
}

#[test]
fn a_day_without_a_valid_eleven_does_not_stall() -> TestResult {
    let partida = MatchId(0);
    // so um time sem o minimo: W.O.
    let mut session = first_match_without_squads(&[0])?;
    let vencedor = session.sim_state().world.partidas.get(partida)?.visitante;
    let (eventos, _) = session.advance()?.fechado()?;
    assert!(
        eventos
            .iter()
            .any(|e| e.kind == GameEventKind::VitoriaPorWo { partida, vencedor })
    );
    let fixture = session.sim_state().world.partidas.get(partida)?;
    let result = fixture.resultado.ok_or("sem resultado")?;
    assert_eq!((result.gols_mandante, result.gols_visitante), (0, 3));

    // os dois: nao ha partida
    let mut session = first_match_without_squads(&[0, 1])?;
    let (eventos, _) = session.advance()?.fechado()?;
    assert!(
        eventos
            .iter()
            .any(|e| e.kind == GameEventKind::PartidaNaoRealizada { partida })
    );
    assert_eq!(
        session.sim_state().world.partidas.get(partida)?.resultado,
        None
    );
    Ok(())
}

/// O `PostMatch` grava no mesmo dia D o que vale a partir de D+1.
#[test]
fn post_match_writes_wear_bans_and_injuries_from_the_next_day() -> TestResult {
    let mut session = game()?;
    let target = Date::new(2027, 1, 24)?;
    let (mut tired, mut injured, mut booked, mut sent_off) = (0u32, 0u32, 0u32, 0u32);
    while session.sim_state().world.data < target {
        let before = session.sim_state().world.clone();
        let (eventos, _) = session.advance()?.fechado()?;
        let world = &session.sim_state().world;
        assert!(world.pos_jogo.is_empty());
        for event in &eventos {
            let Some(lance) = event.kind.lance() else {
                continue;
            };
            let state = world.jogadores.get(lance.jogador)?.estado;
            let next = Some(event.date.add_days(1)?);
            match event.kind {
                GameEventKind::JogadorLesionado(_) => {
                    assert!(state.lesao > 0);
                    assert_eq!(state.lesao_desde, next);
                    injured += 1;
                }
                GameEventKind::CartaoVermelho(_) => {
                    assert!(state.suspensao > 0);
                    assert_eq!(state.suspensao_desde, next);
                    sent_off += 1;
                }
                GameEventKind::CartaoAmarelo(_) => booked += u32::from(state.amarelos > 0),
                _ => {}
            }
        }
        for (id, player) in world.jogadores.iter() {
            // regens da virada nao existiam na vespera
            let Ok(old) = before.jogadores.get(id).map(|p| p.estado) else {
                continue;
            };
            if player.estado.atuou_no_dia == Some(before.data) {
                tired += u32::from(player.estado.condicao < old.condicao);
                assert!(player.estado.condicao <= old.condicao);
            }
        }
    }
    // 7 partidas, ao menos 22 desgastados em cada
    assert!(
        tired > 100 && injured > 0 && booked > 0,
        "{tired} {injured} {booked} {sent_off}"
    );
    Ok(())
}

#[test]
fn a_single_match_is_reproducible_and_checks_its_clubs() -> TestResult {
    let session = game()?;
    let before = session.sim_state().clone();
    let run = || {
        session.simulate_match(
            "atletico-brumavento",
            "porto-zimbro",
            "padrao",
            TiebreakMode::None,
        )
    };
    let report = pool(1)?.install(run)?;
    assert_eq!(report, pool(8)?.install(run)?);
    assert_eq!(session.sim_state(), &before);
    assert!(!report.eventos.is_empty());
    assert_eq!(report.partida, MatchId(before.world.ids.match_));
    let key = |e: &GameEvent| match e.kind {
        GameEventKind::CartaoComissao(c) => Some((c.minuto, c.acrescimo)),
        kind => kind.lance().map(|l| (l.minuto, l.acrescimo)),
    };
    let clock: Vec<_> = report.eventos.iter().filter_map(key).collect();
    assert!(clock.windows(2).all(|w| w[0] <= w[1]));

    assert!(matches!(
        session.simulate_match("atletico-brumavento", "nao-existe", "padrao", TiebreakMode::None),
        Err(EngineError::ClubNotFound(slug)) if slug == "nao-existe"
    ));
    assert!(matches!(
        session.simulate_match("porto-zimbro", "porto-zimbro", "padrao", TiebreakMode::None),
        Err(EngineError::Core(CoreError::InvalidLineup { .. }))
    ));
    assert!(matches!(
        session.simulate_match("porto-zimbro", "vila-quartzo", "nao-existe", TiebreakMode::None),
        Err(EngineError::Core(CoreError::UnknownRuleSet(id))) if id == "nao-existe"
    ));
    Ok(())
}

/// Quem a tatica definida deixa no banco nao comeca a partida avulsa.
#[test]
fn single_matches_follow_the_saved_lineup() -> TestResult {
    let mut automatica = game()?;
    let mut definida = game()?;
    let world = &definida.sim_state().world;
    let (clube, club) = world
        .clubes
        .iter()
        .find(|(_, c)| {
            c.origem
                .as_ref()
                .is_some_and(|s| s.as_str() == "atletico-brumavento")
        })
        .ok_or("sem clube")?;
    let mut escalacao = tactics_view(world, clube, "padrao", None)?
        .automatica
        .ok_or("sem XI")?;
    // o ultimo da formacao e o centroavante
    let poupado = escalacao.starters.last().ok_or("sem XI")?.jogador;
    let reserva = club
        .profissionais
        .iter()
        .copied()
        .find(|&id| {
            escalacao.starters.iter().all(|s| s.jogador != id)
                && world.jogadores.get(id).is_ok_and(|p| {
                    p.estado.lesao == 0 && p.estado.suspensao == 0 && !uaifoot_core::eh_goleiro(p)
                })
        })
        .ok_or("sem reserva")?;
    escalacao.starters.last_mut().ok_or("sem XI")?.jogador = reserva;
    if escalacao.captain == poupado {
        escalacao.captain = reserva;
    }
    definida.send(UserCommand::DefinirEscalacao { clube, escalacao })?;
    automatica.advance()?;
    definida.advance()?;
    // `true` se ele faz algum lance sem antes ter entrado do banco
    let comeca = |session: &GameSession| -> Result<bool, Box<dyn Error>> {
        let report = session.simulate_match(
            "atletico-brumavento",
            "porto-zimbro",
            "padrao",
            TiebreakMode::None,
        )?;
        for evento in &report.eventos {
            if let GameEventKind::SubstituicaoFeita { entrou, .. } = evento.kind
                && entrou == poupado
            {
                return Ok(false);
            }
            if evento.kind.lance().is_some_and(|l| l.jogador == poupado) {
                return Ok(true);
            }
        }
        Ok(false)
    };
    assert!(comeca(&automatica)?);
    assert!(!comeca(&definida)?);
    Ok(())
}

/// Sem quadro o apito e a verdade: se os lances mudam, ha arbitro em campo.
#[test]
fn calendar_and_single_matches_are_officiated() -> TestResult {
    let session = game()?;
    let mut state = session.sim_state().clone();
    state.world.arbitros = Arena::new();
    let sem_quadro = GameSession::from_sim_state(state);

    // MatchDay
    let com = played(&session.save()?, 30)?.1;
    let sem = played(&sem_quadro.save()?, 30)?.1;
    assert_ne!(com, sem);

    // partidas avulsas
    let clubes = ["atletico-brumavento", "porto-zimbro", "vila-quartzo"];
    let mut diferentes = 0;
    for mandante in clubes {
        for visitante in clubes.into_iter().filter(|&c| c != mandante) {
            let jogar = |s: &GameSession| {
                s.simulate_match(mandante, visitante, "padrao", TiebreakMode::None)
            };
            diferentes += u32::from(jogar(&session)?.eventos != jogar(&sem_quadro)?.eventos);
        }
    }
    assert!(diferentes > 0);
    Ok(())
}

/// MatchDay e `simulate_match` seguem o conjunto da partida, nao o `padrao`.
#[test]
fn each_friendly_is_governed_by_its_own_rules() -> TestResult {
    let mut files = sample_files()?;
    let padrao = String::from_utf8(files.get("regras/padrao.ron").ok_or("sem regras")?.clone())?;
    let curto = padrao.replace("id: \"padrao\"", "id: \"curto\"");
    files.insert("regras/curto.ron".to_owned(), curto.into_bytes());
    let path = "calendario-2027.ron";
    let calendar = String::from_utf8(files.get(path).ok_or("sem calendario")?.clone())?;
    // so o primeiro amistoso
    let calendar = calendar.replacen("regras: \"padrao\"", "regras: \"curto\"", 1);
    files.insert(path.to_owned(), calendar.into_bytes());
    let (pack, _) = build_pack(&files)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 42,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let mut state = new_game(&pack, 42, options)?.sim_state().clone();
    let curto = state.world.regras.get_mut("curto").ok_or("sem regras")?;
    curto.leis.substituicoes.trocas_oficiais = 0;
    let session = GameSession::from_sim_state(state);
    let subbed = |eventos: &[GameEvent], partida| {
        eventos.iter().any(|e| {
            matches!(e.kind, GameEventKind::SubstituicaoFeita { lance, .. }
                if lance.partida == partida)
        })
    };
    for (regras, expected) in [("curto", false), ("padrao", true)] {
        let report = session.simulate_match(
            "atletico-brumavento",
            "porto-zimbro",
            regras,
            TiebreakMode::None,
        )?;
        assert_eq!(
            subbed(&report.eventos, report.partida),
            expected,
            "{regras}"
        );
    }
    let (_, events, world) = played(&session.save()?, 1)?;
    let mut padrao_com_trocas = 0usize;
    for (id, fixture) in world.partidas.iter() {
        if fixture.regras == "curto" {
            assert!(!subbed(&events, id), "{id:?}");
        } else if subbed(&events, id) {
            padrao_com_trocas += 1;
        }
    }
    assert!(padrao_com_trocas > 0);
    assert_eq!(world.partidas.get(MatchId(0))?.regras, "curto");
    Ok(())
}

#[test]
fn injuries_never_shorten_and_bans_accumulate() -> TestResult {
    let mut world = game()?.sim_state().world.clone();
    let jogador = Ref::Id(PlayerId(0));
    let desde = world.data.add_days(1)?;
    for (dias, jogos) in [(30, 1), (5, 2)] {
        apply(
            &mut world,
            Command::Lesionar {
                jogador,
                dias,
                desde,
            },
        )?;
        apply(
            &mut world,
            Command::Suspender {
                jogador,
                jogos,
                desde,
            },
        )?;
    }
    let estado = world.jogadores.get(PlayerId(0))?.estado;
    assert_eq!((estado.lesao, estado.suspensao), (30, 3));
    Ok(())
}

/// A forca pesa nas probabilidades sem decidir o placar: em muitos jogos o
/// favorito vence mais, o azarao tambem vence, e os gols ficam numa faixa larga
/// (a calibragem fina e da Story 2.10).
#[test]
fn strength_weighs_but_never_decides() -> TestResult {
    let world = game()?.sim_state().world.clone();
    let mut ids = world.clubes.iter().map(|(id, _)| id);
    let (strong, weak) = (
        ids.next().ok_or("sem clube")?,
        ids.next().ok_or("sem clube")?,
    );
    let mut world = world.clone();
    for (club, value) in [(strong, 75), (weak, 60)] {
        for id in world.clubes.get(club)?.profissionais.clone() {
            let a = &mut world.jogadores.get_mut(id)?.atributos;
            *a = flat(value);
        }
    }
    let conjunto = world.conjunto("padrao")?;
    let input = MatchInput {
        partida: MatchId(0),
        data: world.data,
        tipo: TipoPartida::Copa,
        mandante: escalar_automatico(&world, strong, conjunto)?,
        visitante: escalar_automatico(&world, weak, conjunto)?,
        caos: 50,
        regras: "padrao".to_owned(),
        limite_trocas: LimiteTrocas::Oficial,
        arbitro: None,
        competicao: None,
        tiebreak: TiebreakMode::None,
        prior_aggregate: None,
        campo_neutro: false,
    };
    let seeds: Vec<u64> = (0..2_000).collect();
    let results = par_map_sorted(&seeds, |&seed| simular(&world, &input, seed).map(|r| r.0));
    let (mut wins, mut losses, mut goals) = (0, 0, 0);
    for result in results {
        let r = result?;
        wins += u32::from(r.gols_mandante > r.gols_visitante);
        losses += u32::from(r.gols_mandante < r.gols_visitante);
        goals += u32::from(r.gols_mandante) + u32::from(r.gols_visitante);
    }
    let seen = format!("vitorias {wins} derrotas {losses} gols {goals} em 2000");
    assert!(wins > 2 * losses, "{seen}");
    assert!(losses > 40, "{seen}");
    assert!((4_000..=8_000).contains(&goals), "{seen}");
    Ok(())
}

/// Arbitro de cada partida: `(competicao, dia, partida)` para 600 partidas.
fn referee_schedule(world: &World, seed: u64) -> Result<Vec<RefereeId>, CoreError> {
    let games: Vec<u32> = (0..600).collect();
    par_map_sorted(&games, |&n| {
        let day = world.data.add_days(i32::try_from(n % 7).unwrap_or(0))?;
        let comp = Some(CompetitionId(n % 2));
        escalar_arbitro(world, seed, comp, day, MatchId(n))
    })
    .into_iter()
    .collect()
}

#[test]
fn referee_assignment_is_deterministic() -> TestResult {
    let world = game()?.sim_state().world.clone();
    let one = pool(1)?.install(|| referee_schedule(&world, 42))?;
    let many = pool(8)?.install(|| referee_schedule(&world, 42))?;
    assert_eq!(one, many);
    assert_ne!(one, referee_schedule(&world, 43)?);
    // o quadro inteiro entra no sorteio
    assert_eq!(
        one.iter().collect::<BTreeSet<_>>().len(),
        world.arbitros.len()
    );
    // vetor congelado: vale em qualquer plataforma
    let first: Vec<u32> = one.iter().take(12).map(|id| id.0).collect();
    assert_eq!(first, FROZEN_REFEREES);

    // a competicao muda a escala da mesma partida e data
    let by_comp = |comp| -> Result<Vec<RefereeId>, CoreError> {
        (0..50)
            .map(|n| {
                escalar_arbitro(
                    &world,
                    42,
                    Some(CompetitionId(comp)),
                    world.data,
                    MatchId(n),
                )
            })
            .collect()
    };
    assert_ne!(by_comp(0)?, by_comp(1)?);

    assert_eq!(
        escalar_arbitro(&world, 42, Some(CompetitionId(9)), world.data, MatchId(0)),
        Err(CoreError::NotFound {
            kind: "CompetitionId",
            id: 9
        })
    );
    let mut empty = world.clone();
    empty.arbitros = Arena::new();
    assert_eq!(
        escalar_arbitro(&empty, 42, Some(CompetitionId(0)), empty.data, MatchId(0)),
        Err(CoreError::NoEligibleReferee { competicao: 0 })
    );
    Ok(())
}

#[test]
fn laws_come_from_the_rule_set_of_each_competition() -> TestResult {
    let mut files = PackFiles::new();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini");
    read_dir(&dir, "", &mut files)?;
    let mut edit = |from: &str, to: &str, changes: &[(&str, &str)]| -> TestResult {
        let mut text = String::from_utf8(files.get(from).ok_or("sem arquivo")?.clone())?;
        for (old, new) in changes {
            assert!(text.contains(old), "{old}");
            text = text.replace(old, new);
        }
        files.insert(to.to_owned(), text.into_bytes());
        Ok(())
    };
    edit(
        "regras/padrao.ron",
        "regras/curto.ron",
        &[
            ("id: \"padrao\"", "id: \"curto\""),
            ("trocas_oficiais: 5", "trocas_oficiais: 3"),
        ],
    )?;
    let regional_path = "competicoes/torneio-regional.ron";
    edit(
        regional_path,
        regional_path,
        &[("regras: \"padrao\"", "regras: \"curto\"")],
    )?;
    let (pack, _) = build_pack(&files)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let mut world = new_game(&pack, 42, options)?.sim_state().world.clone();
    let (league, regional) = (CompetitionId(0), CompetitionId(1));
    assert_eq!(world.leis(league)?.substituicoes.trocas_oficiais, 5);
    assert_eq!(world.leis(regional)?.substituicoes.trocas_oficiais, 3);

    assert_eq!(
        world.leis(CompetitionId(9)),
        Err(CoreError::NotFound {
            kind: "CompetitionId",
            id: 9
        })
    );
    world.regras.remove("curto");
    assert_eq!(
        world.leis(regional),
        Err(CoreError::NotFound {
            kind: "RuleSet",
            id: 1
        })
    );
    Ok(())
}

#[test]
fn effective_var_follows_the_save_only_where_available() -> TestResult {
    // pack ficticio: 0 = liga (VAR ligado por padrao), 1 = regional (sem VAR)
    let mut world = game()?.sim_state().world.clone();
    let (league, regional) = (CompetitionId(0), CompetitionId(1));
    let set = |comp, ativo| Command::DefinirOpcao(OpcaoAjustavel::VarCompeticao { comp, ativo });
    assert_eq!(var_efetivo(&world, league)?, VarEfetivo::Ligado);
    assert_eq!(var_efetivo(&world, regional)?, VarEfetivo::Desligado);

    apply(&mut world, set(league, false))?;
    assert_eq!(var_efetivo(&world, league)?, VarEfetivo::Desligado);
    apply(&mut world, set(league, true))?;
    assert_eq!(var_efetivo(&world, league)?, VarEfetivo::Ligado);

    let before = world.clone();
    let refused = Err(CoreError::VarUnavailableForCompetition { competicao: 1 });
    assert_eq!(apply(&mut world, set(regional, true)), refused);
    let queued = UserCommand::DefinirOpcao(OpcaoAjustavel::VarCompeticao {
        comp: regional,
        ativo: true,
    });
    assert_eq!(apply(&mut world, Command::Enqueue(queued)), refused);
    assert_eq!(world, before);
    // desligar onde nao ha VAR e inofensivo
    apply(&mut world, set(regional, false))?;

    // um save adulterado nao liga o VAR, e e recusado
    world.opcoes.var_por_competicao.insert(regional, true);
    assert_eq!(var_efetivo(&world, regional)?, VarEfetivo::Desligado);
    assert_eq!(
        check_options(&world),
        Err(CoreError::VarUnavailableForCompetition { competicao: 1 })
    );

    let mut state = game()?.sim_state().clone();
    state.world = world.clone();
    let tampered = GameSession::from_sim_state(state).save()?;
    assert!(matches!(
        load(&tampered),
        Err(EngineError::Core(CoreError::VarUnavailableForCompetition {
            competicao: 1
        }))
    ));

    // sem opcao no save, vale o padrao do pack
    world.opcoes.var_por_competicao.clear();
    let mut competitions = Arena::new();
    for (id, competition) in world.competicoes.iter() {
        let mut competition = competition.clone();
        competition.def.var_padrao_ativo = false;
        competitions.insert(id, competition)?;
    }
    world.competicoes = competitions;
    assert_eq!(var_efetivo(&world, league)?, VarEfetivo::Desligado);
    Ok(())
}

#[test]
fn single_match_tiebreaks_do_not_depend_on_threads() -> TestResult {
    let mut state = game()?.sim_state().clone();
    let (um_fio, oito) = (pool(1)?, pool(8)?);
    let mut disputas = 0;
    // todo amistoso avulso do dia usa o mesmo stream: quem varia e a seed
    for seed in 0..40 {
        state.opcoes_fixas.seed = seed;
        let session = GameSession::from_sim_state(state.clone());
        for modo in [
            TiebreakMode::ExtraTimeThenPenalties,
            TiebreakMode::PenaltiesOnly,
        ] {
            let run =
                || session.simulate_match("atletico-brumavento", "porto-zimbro", "padrao", modo);
            let report = um_fio.install(run)?;
            assert_eq!(oito.install(run)?, report, "{modo:?} {seed}");
            disputas += u32::from(report.resultado.penaltis.is_some());
        }
    }
    assert!(disputas > 0);
    Ok(())
}

/// O pack ficticio com um mata-mata, um playoff e uma final, jogados a partir do
/// proprio dia inicial.
fn bracket_game(seed: u64) -> Result<GameSession, Box<dyn Error>> {
    let mut files = sample_files()?;
    let competicoes = [
        (
            "a-mata",
            "Knockout((entrada: Fixed(8), jogos: Single, mando: Draw, sorteio: TwoPots,
                datas: [(mes: 11, dia: 29), (mes: 12, dia: 1), (mes: 12, dia: 3)]))",
            8,
        ),
        (
            "b-playoff",
            "Playoff((entrada: Fixed(4), jogos: TwoLegs, mando: BetterSeed, sorteio: Open,
                datas: [(mes: 12, dia: 5), (mes: 12, dia: 7)]))",
            4,
        ),
        (
            "c-final",
            r#"Final((entrada: Fixed(2), jogos: Single,
                mando: NeutralVenue(stadium: "estadio-farol"), sorteio: Open,
                datas: [(mes: 12, dia: 9)]))"#,
            2,
        ),
    ];
    let clubes = [
        "atletico-brumavento",
        "cacimba-dourada",
        "ferrolandia",
        "jatoba-rubro",
        "lagoa-cinzenta",
        "monte-farol",
        "porto-zimbro",
        "vila-quartzo",
    ];
    for (id, fase, n) in competicoes {
        let participantes: Vec<_> = clubes.iter().take(n).map(|c| format!("{c:?}")).collect();
        let texto = format!(
            r#"(id: "{id}", nome: "{id}", regras: "padrao", participantes: [{}],
            valid_from: 2026, valid_until: None, fases: [{fase}])"#,
            participantes.join(", ")
        );
        files.insert(format!("competicoes/{id}.ron"), texto.into_bytes());
    }
    files.insert(
        "calendario.ron".to_owned(),
        br#"(competicoes: ["a-mata", "b-playoff", "c-final"])"#.to_vec(),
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

#[test]
fn brackets_and_shootouts_are_deterministic_across_thread_counts() -> TestResult {
    let run = |seed, threads| -> Result<_, Box<dyn Error>> {
        let mut state = bracket_game(seed)?.sim_state().clone();
        let matches = MatchDay { seed };
        let opening = AberturaDeLigas { seed };
        let virada = Virada { seed };
        let systems = default_systems(
            &matches,
            &opening,
            &virada,
            &Career { seed: 42 },
            &uaifoot_core::Treinos { seed: 42 },
            &uaifoot_core::MercadoDia { seed: 42 },
            &uaifoot_core::PostMatch { seed: 42 },
            &uaifoot_core::gestao::financas::Financas { seed: 42 },
            &uaifoot_core::EncerramentoDeCompeticoes { seed: 42 },
        );
        pool(threads)?.install(|| -> Result<_, CoreError> {
            for _ in 0..11 {
                run_day(&mut state.world, &systems)?;
            }
            Ok(())
        })?;
        let session = GameSession::from_sim_state(state);
        let hash = session.content_hash()?;
        Ok((session.sim_state().world.clone(), hash))
    };
    // fases que ja foram aos penaltis e sorteios distintos vistos
    let mut nos_penaltis = BTreeSet::new();
    let mut sorteios = BTreeSet::new();
    for seed in 0..40 {
        let (world, hash) = run(seed, 1)?;
        assert_eq!((world.clone(), hash), run(seed, 8)?, "seed {seed}");
        assert_eq!(world.chaves.len(), 3);
        for (fase, chave) in &world.chaves {
            for c in chave.rodadas.iter().flatten() {
                let ida = world.partidas.get(c.ida)?.resultado.ok_or("sem ida")?;
                let volta = match c.volta {
                    Some(id) => Some(world.partidas.get(id)?.resultado.ok_or("sem volta")?),
                    None => None,
                };
                let [a, b] = agregado(&ida, volta.as_ref());
                let decisivo = volta.unwrap_or(ida);
                // penaltis so e sempre no empate, e o vencedor avanca
                assert!(a != b || decisivo.vencedor_desempate == c.vencedor);
                assert_eq!(
                    c.vencedor,
                    Some(resolve_tie(c.clubes, &ida, volta.as_ref())?)
                );
                if decisivo.penaltis.is_some() {
                    assert_eq!(a, b, "seed {seed}");
                    nos_penaltis.insert(*fase);
                }
            }
        }
        assert_eq!(
            world
                .chaves
                .values()
                .map(|c| c.rodadas.len())
                .sum::<usize>(),
            5
        );
        sorteios.insert(
            world
                .chaves
                .values()
                .flat_map(|c| c.rodadas[0].iter().map(|c| c.clubes))
                .collect::<Vec<_>>(),
        );
        if nos_penaltis.len() == 3 && sorteios.len() > 1 {
            return Ok(());
        }
    }
    Err(format!("fases nos penaltis: {nos_penaltis:?}").into())
}

/// Duas divisoes que trocam um clube, uma copa, a Supercopa e as vagas
/// continentais, com virada em 31/12; o pack comeca em 29/11/2026.
fn rollover_game(seed: u64, inicio: &str, virada: u8) -> Result<GameSession, Box<dyn Error>> {
    let mut files = sample_files()?;
    let manifest = String::from_utf8(files.get("manifest.ron").ok_or("sem manifest")?.clone())?;
    files.insert(
        "manifest.ron".to_owned(),
        manifest.replace("2026-11-29", inicio).into_bytes(),
    );
    let datas = |dias: &[u8]| {
        let d: Vec<_> = dias
            .iter()
            .map(|d| format!("(mes: 12, dia: {d})"))
            .collect();
        format!("datas: [{}]", d.join(", "))
    };
    let origem = |comp: &str, de: u16, ate: u16| {
        format!(r#"FromOutcome(comp_id: "{comp}", stage_idx: 0, from_rank: {de}, to_rank: {ate})"#)
    };
    let liga = |dias: &[u8]| {
        format!(
            r#"League((entrada: Fixed(4), turnos: Unico, {},
                desempates: [Points, GoalDiff, DrawLot],
                zonas: [(from_pos: 4, to_pos: 4, label: "Z1", kind: Relegation)]))"#,
            datas(dias)
        )
    };
    let final_ = |dia| {
        format!(
            "Final((entrada: Fixed(2), jogos: Single, mando: Draw, sorteio: Open, {}))",
            datas(&[dia])
        )
    };
    let competicoes = [
        (
            "a-liga",
            0..4,
            Some(format!(
                "Combined([{}, {}])",
                origem("a-liga", 1, 3),
                origem("b-liga", 1, 1)
            )),
            liga(&[2, 4, 6]),
        ),
        (
            "b-liga",
            4..8,
            Some(format!(
                "Combined([{}, {}])",
                origem("a-liga", 4, 4),
                origem("b-liga", 2, 4)
            )),
            liga(&[2, 4, 6]),
        ),
        ("c-copa", 0..2, None, final_(8)),
        (
            "d-super",
            0..2,
            Some(format!(
                "Combined([{}, {}])",
                origem("c-copa", 1, 1),
                origem("a-liga", 1, 1)
            )),
            final_(10),
        ),
    ];
    let clubes = [
        "atletico-brumavento",
        "cacimba-dourada",
        "ferrolandia",
        "jatoba-rubro",
        "lagoa-cinzenta",
        "monte-farol",
        "porto-zimbro",
        "vila-quartzo",
    ];
    for (id, faixa, renovacao, fase) in competicoes {
        let participantes: Vec<_> = clubes[faixa].iter().map(|c| format!("{c:?}")).collect();
        let renovacao = renovacao.map_or_else(String::new, |r| format!("renovacao: Some({r}),"));
        let texto = format!(
            r#"(id: "{id}", nome: "{id}", regras: "padrao", participantes: [{}], {renovacao}
            valid_from: 2026, valid_until: None, fases: [{fase}])"#,
            participantes.join(", ")
        );
        files.insert(format!("competicoes/{id}.ron"), texto.into_bytes());
    }
    files.insert(
        "calendario.ron".to_owned(),
        format!(
            r#"(competicoes: ["a-liga", "b-liga", "c-copa", "d-super"],
            virada: Some((mes: 12, dia: {virada})),
            continental: Some((liga: "a-liga", libertadores_grupos: 1, sul_americana: 1,
                copas: [(comp_id: "c-copa", grupos: 1)], reputacao_libertadores: 2)))"#
        )
        .into_bytes(),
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

#[test]
fn season_rollover_is_deterministic_across_thread_counts() -> TestResult {
    // 2026-11-29 .. 2028-12: tres temporadas e tres viradas
    let run = |threads| -> Result<_, Box<dyn Error>> {
        let mut state = rollover_game(42, "2026-11-29", 31)?.sim_state().clone();
        let matches = MatchDay { seed: 42 };
        let opening = AberturaDeLigas { seed: 42 };
        let virada = Virada { seed: 42 };
        let systems = default_systems(
            &matches,
            &opening,
            &virada,
            &Career { seed: 42 },
            &uaifoot_core::Treinos { seed: 42 },
            &uaifoot_core::MercadoDia { seed: 42 },
            &uaifoot_core::PostMatch { seed: 42 },
            &uaifoot_core::gestao::financas::Financas { seed: 42 },
            &uaifoot_core::EncerramentoDeCompeticoes { seed: 42 },
        );
        pool(threads)?.install(|| -> Result<_, CoreError> {
            for _ in 0..764 {
                run_day(&mut state.world, &systems)?;
            }
            Ok(())
        })?;
        let session = GameSession::from_sim_state(state);
        let hash = session.content_hash()?;
        Ok((session.sim_state().world.clone(), hash))
    };
    let (world, hash) = run(1)?;
    assert_eq!((world.clone(), hash), run(8)?);
    assert_eq!(world.season, 2029);
    assert!(world.ligas.values().all(|l| l.temporada == 2028));
    assert_eq!(world.calendario.conmebol.len(), 3);
    assert!(!world.reputacao.is_empty());
    // Story 21.2: os recordes atravessam duas viradas sem poda
    assert!(
        world
            .recordes
            .clubes
            .values()
            .any(|r| r.artilheiro.is_some())
    );
    assert!(
        world
            .recordes
            .competicoes
            .values()
            .filter_map(|r| r.maior_goleada)
            .any(|p| p.data.year() < 2028)
    );
    for (_, c) in world.competicoes.iter() {
        let unicos: BTreeSet<_> = c.def.participantes.iter().collect();
        assert_eq!(unicos.len(), c.def.participantes.len(), "{}", c.def.id);
    }
    Ok(())
}

#[test]
fn a_refused_rollover_leaves_the_session_intact() -> TestResult {
    // o pack nao aceita virada antes do ultimo jogo: antecipa no estado, para o
    // meio das ligas
    let mut state = rollover_game(42, "2026-11-29", 31)?.sim_state().clone();
    state.world.calendario.virada = Some(DiaDoAno { mes: 12, dia: 3 });
    let mut session = GameSession::from_sim_state(state);
    let eve = Date::new(2026, 12, 3)?;
    run_until(&mut session, ModoAvanco::AteData(eve), go_on)?;
    let before = session.sim_state().clone();
    assert!(matches!(
        session.advance(),
        Err(EngineError::Core(CoreError::Rollover(
            RolloverError::CompetitionNotFinished { .. }
        )))
    ));
    assert_eq!(session.sim_state(), &before);
    Ok(())
}

#[test]
fn a_game_started_after_the_virada_rolls_over_the_next_year() -> TestResult {
    let mut session = rollover_game(42, "2026-12-20", 15)?;
    assert_eq!(session.sim_state().world.season, 2027);
    let dia_seguinte = Date::new(2027, 12, 16)?;
    run_until(&mut session, ModoAvanco::AteData(dia_seguinte), go_on)?;
    let world = &session.sim_state().world;
    assert_eq!((world.data, world.season), (dia_seguinte, 2028));
    Ok(())
}

/// Sessao de referencia do pack nacional atravessando a `Virada` (31/12): os
/// hashes intermediarios e o final batem entre 1 e 8 threads, e um
/// salvar/carregar no meio nao os altera.
#[test]
fn national_session_across_a_virada_agrees_between_thread_counts() -> TestResult {
    let mut files = PackFiles::new();
    read_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample"),
        "",
        &mut files,
    )?;
    let (pack, _) = build_pack(&files)?;
    let run = |threads, reloads: &[i32]| -> Result<Vec<[u8; 32]>, Box<dyn Error>> {
        let options = FixedSaveOptions {
            pack_id: String::new(),
            seed: 42,
            modo: ModoJogo::Carreira,
            selecao_alvo: None,
        };
        let mut session = new_game(&pack, 42, options)?;
        let start = session.sim_state().world.data;
        let mut hashes = Vec::new();
        pool(threads)?
            .install(|| -> Result<(), Box<dyn Error + Send + Sync>> {
                // 2026-11-29 .. 2027-01-13: 45 dias, a virada no dia 33
                for step in 1..=9 {
                    let target = start.add_days(step * 5)?;
                    run_until(&mut session, ModoAvanco::AteData(target), go_on)?;
                    if reloads.contains(&step) {
                        session = load(&session.save()?)?;
                    }
                    hashes.push(session.content_hash()?);
                }
                Ok(())
            })
            .map_err(|e| e.to_string())?;
        assert_eq!(
            session.sim_state().world.season,
            2027,
            "a sessao nao cruzou a virada"
        );
        Ok(hashes)
    };
    // dia 20 (antes da virada, no dia 33) e dia 40 (depois dela)
    let one = run(1, &[])?;
    assert_eq!(one, run(8, &[])?);
    assert_eq!(one, run(8, &[4, 8])?);
    assert_eq!(one, run(1, &[8])?);

    // o hash final fica versionado: o CI o compara em Linux e Windows. Gera com
    // `UAIFOOT_GERAR_DOURADO=1 cargo test --test determinism` com o arquivo
    // ausente; nada e sobrescrito.
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/golden/virada-session.hash");
    let last = one.last().ok_or("sem hashes")?;
    let hash: String = last.iter().map(|b| format!("{b:02x}")).collect();
    if std::env::var_os("UAIFOOT_GERAR_DOURADO").is_some() && !path.exists() {
        fs::write(&path, format!("{hash}\n"))?;
    }
    assert_eq!(hash, fs::read_to_string(&path)?.trim_end());
    Ok(())
}

/// Story 13.1: clubes estrangeiros com elenco, fora do mercado, e uma
/// classificacao por confederacao sorteada a cada temporada.
#[test]
fn foreign_clubs_have_squads_and_a_reproducible_yearly_ranking() -> TestResult {
    let mut files = PackFiles::new();
    read_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample"),
        "",
        &mut files,
    )?;
    let (pack, _) = build_pack(&files)?;
    let game = || {
        let options = FixedSaveOptions {
            pack_id: String::new(),
            seed: 0,
            modo: ModoJogo::Carreira,
            selecao_alvo: None,
        };
        new_game(&pack, 42, options)
    };
    let a = game()?;
    let world = &a.sim_state().world;
    assert!(!world.clubes_estrangeiros.is_empty());
    for &id in &world.clubes_estrangeiros {
        let clube = world.clubes.get(id)?;
        let origem = clube.origem.as_ref().ok_or("sem origem")?.as_str();
        assert!(origem.starts_with("ext-"), "{origem}");
        assert!(clube.selecao.is_none());
        assert_eq!(clube.profissionais.len(), 18);
        assert!(world.estadios.get(clube.estadio).is_ok());
        assert!(world.tecnicos.get(clube.tecnico).is_ok());
        for &j in &clube.profissionais {
            assert_eq!(world.jogadores.get(j)?.pais, clube.pais);
        }
    }
    let conmebol = uaifoot_core::rules::Confederation::Conmebol;
    let seed = a.sim_state().opcoes_fixas.seed;
    let ordem = uaifoot_core::classificacao_estrangeira(world, seed, conmebol, 2027)?;
    // a Sul-Americana pede as vagas 41 a 62 (frente LB: a Libertadores usa
    // as 40 primeiras nas 3 fases preliminares e nos grupos)
    assert_eq!(ordem.len(), 62);
    assert!(ordem.iter().all(|c| world.clubes_estrangeiros.contains(c)));
    let b = game()?;
    let de_novo =
        uaifoot_core::classificacao_estrangeira(&b.sim_state().world, seed, conmebol, 2027)?;
    assert_eq!(ordem, de_novo);
    let anos: BTreeSet<Vec<_>> = (2027..2032)
        .map(|ano| uaifoot_core::classificacao_estrangeira(world, seed, conmebol, ano))
        .collect::<Result<_, _>>()?;
    assert!(anos.len() > 1, "a sorte muda a ordem de um ano para outro");
    let uefa = uaifoot_core::rules::Confederation::Uefa;
    assert_eq!(
        // a Liga dos Campeões (32, frente CT) e a Liga Europa (vagas 33 e 34)
        // pedem 34: o mundo gera os que faltam
        uaifoot_core::classificacao_estrangeira(world, seed, uefa, 2027)?.len(),
        34
    );
    Ok(())
}

/// Story 5.1 e 5.2: atletas no exterior gerados no `new_game` a partir de `data/sample`.
#[test]
fn foreign_based_players_are_reproducible_and_cover_every_sector() -> TestResult {
    let mut files = PackFiles::new();
    read_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample"),
        "",
        &mut files,
    )?;
    let (pack, summary) = build_pack(&files)?;
    let make = |seed| -> Result<GameSession, Box<dyn Error>> {
        let options = FixedSaveOptions {
            pack_id: String::new(),
            seed,
            modo: ModoJogo::Carreira,
            selecao_alvo: None,
        };
        Ok(new_game(&pack, seed, options)?)
    };
    let (a, b, c) = (make(7)?, make(7)?, make(8)?);
    assert_eq!(a.content_hash()?, b.content_hash()?);
    assert_eq!(a.save()?, b.save()?);
    assert_ne!(a.content_hash()?, c.content_hash()?);

    let world = &a.sim_state().world;
    let fora: Vec<_> = world
        .jogadores
        .iter()
        .filter(|(_, p)| p.no_exterior)
        .collect();
    assert!(!fora.is_empty());
    let dos_estrangeiros: usize = world
        .clubes_estrangeiros
        .iter()
        .map(|&c| world.clubes.get(c).map_or(0, |k| k.profissionais.len()))
        .sum();
    assert_eq!(
        world.jogadores.len(),
        summary.jogadores + fora.len() + dos_estrangeiros
    );
    assert_eq!(world.ids.player as usize, world.jogadores.len());
    let brasil = world.selecoes.iter().next().ok_or("sem selecao")?;
    assert!(brasil.1.forca > 0 && brasil.1.confederacao.is_some());
    for setor in [Setor::Goleiro, Setor::Defesa, Setor::Meio, Setor::Ataque] {
        assert!(
            fora.iter().any(|(_, p)| p.setor() == Some(setor)),
            "{setor:?}"
        );
    }
    for (_, p) in &fora {
        assert!(world.selecoes.get(p.pais)?.forca > 0);
        assert!(p.origem.is_none());
        assert!(!world.nomes.get(p.nome)?.is_empty());
        assert_eq!(p.estado.condicao, 100);
    }
    Ok(())
}

/// Story 7.8: no intervalo, a troca nao gasta parada; com formacao nova e
/// prelecao, a partida reproduz pelo log e igual com 1 ou 8 threads. Fora do
/// intervalo, esgotadas as paradas, a troca e recusada sem mudar nada.
#[test]
fn half_time_interventions_and_the_stoppage_limit_replay() -> TestResult {
    let jogar = || -> Result<([u8; 32], [u8; 32]), Box<dyn Error>> {
        let mut s = pre_jogo()?;
        let time = |s: &GameSession| {
            s.dia_aberto()
                .and_then(|d| d.do_usuario())
                .and_then(|e| e.usuario.as_ref().map(|u| e.times[u.lado].clone()))
                .ok_or("sem partida")
        };
        let troca = |s: &mut GameSession| -> Result<(), Box<dyn Error>> {
            let t = time(s)?;
            let sai = t.jogadores.last().ok_or("sem titular")?.id;
            let entra =
                reserva_de_linha(&s.sim_state().world, t.banco.iter().rev()).ok_or("sem banco")?;
            s.send(UserCommand::AoVivo(ComandoAoVivo::Substituir {
                sai,
                entra,
            }))?;
            Ok(())
        };
        // tres paradas com a bola rolando
        for _ in 0..3 {
            s.match_step(MatchStepUntil::Minutes(5))?;
            troca(&mut s)?;
        }
        s.match_step(MatchStepUntil::Minutes(5))?;
        let antes = s.content_hash()?;
        assert!(
            matches!(
                troca(&mut s),
                Err(e) if e.to_string().contains("limite_atingido")
            ),
            "sem paradas"
        );
        assert_eq!(s.content_hash()?, antes);
        // ate o intervalo, sem passar de um tempo de passos
        for passo in 0.. {
            let fim = s.match_step(MatchStepUntil::End)?;
            if matches!(
                fim,
                MatchStepOutcome::Pausa {
                    motivo: MatchPause::Intervalo,
                    ..
                }
            ) {
                break;
            }
            if passo > 90 || s.dia_aberto().is_none() {
                return Err("sem intervalo".into());
            }
        }
        let paradas = time(&s)?.paradas_usadas;
        troca(&mut s)?;
        assert_eq!(time(&s)?.paradas_usadas, paradas);
        let formacao = |s: &GameSession| -> Result<FormationId, Box<dyn Error>> {
            let dia = s.dia_aberto().ok_or("sem dia")?;
            let usuario = dia.do_usuario().and_then(|e| e.usuario.as_ref());
            let lado = usuario.ok_or("sem usuario")?.lado;
            let tatica = dia.inscritos[lado].tatica.as_ref().ok_or("sem tatica")?;
            Ok(tatica.formation.clone())
        };
        let atual = formacao(&s)?;
        let outra = ["4-4-2", "4-3-3"]
            .map(|f| FormationId(f.to_owned()))
            .into_iter()
            .find(|f| *f != atual)
            .ok_or("sem outra formacao")?;
        s.send(UserCommand::AoVivo(ComandoAoVivo::Tatica {
            formacao: outra.clone(),
            estilos: Vec::new(),
        }))?;
        assert_eq!(formacao(&s)?, outra);
        s.send(UserCommand::AoVivo(ComandoAoVivo::Prelecao(
            Prelecao::Elogiar,
        )))?;
        s.pular_partida()?;
        let hash = s.content_hash()?;
        let again = replay(decode_save(&s.save()?)?)?.content_hash()?;
        Ok((hash, again))
    };
    let com = |threads| -> Result<(_, _), Box<dyn Error>> {
        pool(threads)?
            .install(|| jogar().map_err(|e| e.to_string()))
            .map_err(Into::into)
    };
    let (hash, again) = com(1)?;
    assert_eq!(hash, again);
    assert_eq!(com(8)?, (hash, again));
    Ok(())
}
