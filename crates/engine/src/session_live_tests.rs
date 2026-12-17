//! A partida ao vivo (Story 7.5).

use std::collections::BTreeMap;
use std::error::Error;

use uaifoot_core::rules::Dificuldade;
use uaifoot_core::{EventKind, MatchResult, PlayerId, Reacao, run_day};

use super::*;
use crate::dto::{self, AdvanceStopDto, MatchStepOutcomeDto, MatchStepUntilDto, UserCommandDto};
use crate::tests::sample_files;

type TestResult = Result<(), Box<dyn Error>>;

/// Um jogo no modo livre, parado no primeiro pre-jogo do usuario, e o estado
/// de antes daquele dia.
fn em_pre_jogo(seed: u64) -> Result<(GameSession, SimState), Box<dyn Error>> {
    let (pack, _) = crate::build_pack(&sample_files()?)?;
    let opcoes = FixedSaveOptions {
        pack_id: String::new(),
        seed,
        modo: ModoJogo::Livre,
        selecao_alvo: None,
    };
    let mut s = new_game_com_ficha(&pack, seed, opcoes, "padrao", ficha_de_referencia())?;
    s.send(UserCommand::EscolherClube { clube: ClubId(0) })?;
    for _ in 0..366 {
        let antes = s.sim_state().clone();
        if matches!(s.advance()?, AdvanceOutcome::PreMatch(_)) {
            return Ok((s, antes));
        }
    }
    Err("sem jogo do usuario em um ano".into())
}

/// Como [`em_pre_jogo`], no primeiro dia do usuario com outras partidas.
fn em_rodada(seed: u64) -> Result<(GameSession, SimState), Box<dyn Error>> {
    let (mut s, mut antes) = em_pre_jogo(seed)?;
    while s.dia_aberto().ok_or("sem dia")?.jogos.len() == 1 {
        s.pular_partida()?;
        loop {
            antes = s.sim_state().clone();
            if matches!(s.advance()?, AdvanceOutcome::PreMatch(_)) {
                break;
            }
        }
    }
    Ok((s, antes))
}

fn estado(s: &GameSession) -> Result<&uaifoot_core::MatchState, Box<dyn Error>> {
    Ok(s.dia_aberto()
        .and_then(DiaAberto::do_usuario)
        .ok_or("sem partida aberta")?)
}

/// O primeiro reserva que pode entrar no lugar de `sai` sem quebrar a regra
/// de posicao: goleiro so no gol, jogador de linha so na linha.
fn reserva_para(
    s: &GameSession,
    time: &uaifoot_core::Team,
    sai: PlayerId,
) -> Result<PlayerId, Box<dyn Error>> {
    let world = &s.sim_state().world;
    let no_gol = time
        .jogadores
        .iter()
        .any(|j| j.id == sai && j.posicao == uaifoot_core::rules::Position::Gol);
    let reserva = time.banco.iter().find(|r| {
        world
            .jogadores
            .get(r.id)
            .is_ok_and(|p| uaifoot_core::eh_goleiro(p) == no_gol)
    });
    Ok(reserva.ok_or("sem reserva")?.id)
}

fn ao_vivo(s: &mut GameSession, c: ComandoAoVivo) -> Result<(), EngineError> {
    s.send(UserCommand::AoVivo(c))
}

/// O dia de jogo rodado sem ninguem assistir.
fn sem_ninguem(antes: SimState) -> Result<World, Box<dyn Error>> {
    let mut world = antes.world;
    let seed = antes.opcoes_fixas.seed;
    let partidas = MatchDay { seed };
    let abertura = AberturaDeLigas { seed };
    let virada = Virada { seed };
    let carreira = Career { seed };
    run_day(
        &mut world,
        &default_systems(
            &partidas,
            &abertura,
            &virada,
            &carreira,
            &uaifoot_core::Treinos { seed },
            &uaifoot_core::MercadoDia { seed },
            &uaifoot_core::PostMatch { seed },
            &uaifoot_core::gestao::financas::Financas { seed },
            &uaifoot_core::EncerramentoDeCompeticoes { seed },
        ),
    )?;
    Ok(world)
}

fn ate_o_intervalo(s: &mut GameSession) -> TestResult {
    loop {
        match s.match_step(MatchStepUntil::End)? {
            MatchStepOutcome::Pausa {
                motivo: MatchPause::Intervalo,
                ..
            } => return Ok(()),
            MatchStepOutcome::Pausa { .. } => {}
            MatchStepOutcome::Fechado(_) => return Err("sem intervalo".into()),
        }
    }
}

#[test]
fn session_live_match_pre_match_stops_before_match_day() -> TestResult {
    let (mut s, antes) = em_pre_jogo(42)?;
    let dia = s.dia_aberto().ok_or("sem dia")?;
    let partida = dia.partida;
    let world = &s.sim_state().world;
    assert_eq!(world.data, antes.world.data);
    assert!(world.pos_jogo.is_empty());
    for jogo in &dia.jogos {
        assert!(world.partidas.get(jogo.partida)?.resultado.is_none());
    }
    // avancar de novo nao muda nada nem entra no log
    let (hash, entradas) = (s.content_hash()?, s.replay_entries().len());
    assert_eq!(s.advance()?, AdvanceOutcome::PreMatch(partida));
    assert_eq!(
        (s.content_hash()?, s.replay_entries().len()),
        (hash, entradas)
    );
    assert!(matches!(s.save(), Err(EngineError::MatchInProgress)));
    let gravou = s.autosave(|_| Ok::<(), EngineError>(()));
    assert!(matches!(gravou, Err(EngineError::MatchInProgress)));
    assert!(matches!(
        s.autosave_snapshot(),
        Err(EngineError::MatchInProgress)
    ));
    let fila = s.send(UserCommand::Registrar { codigo: 1 });
    assert!(matches!(fila, Err(EngineError::MatchInProgress)));
    assert_eq!(s.content_hash()?, hash);
    // zero passos nao joga nada nem entra no log
    assert!(matches!(
        s.match_step(MatchStepUntil::Minutes(0))?,
        MatchStepOutcome::Pausa {
            motivo: MatchPause::Passos,
            ..
        }
    ));
    // antes do primeiro passo nao ha troca
    let lado = estado(&s)?.usuario.as_ref().ok_or("sem usuario")?.lado;
    let time = &estado(&s)?.times[lado];
    let sai = time.jogadores.last().ok_or("sem titular")?.id;
    let entra = reserva_para(&s, time, sai)?;
    assert!(matches!(
        ao_vivo(&mut s, ComandoAoVivo::Substituir { sai, entra }),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "a bola ainda nao rolou"
            }
        ))
    ));
    assert!(matches!(
        ao_vivo(&mut s, ComandoAoVivo::Postura(Posture::Ofensiva)),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "a bola ainda nao rolou"
            }
        ))
    ));
    let tatica = ComandoAoVivo::Tatica {
        formacao: FormationId("4-4-2".to_owned()),
        estilos: Vec::new(),
    };
    assert!(matches!(
        ao_vivo(&mut s, tatica),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "a bola ainda nao rolou"
            }
        ))
    ));
    assert_eq!(
        (s.content_hash()?, s.replay_entries().len()),
        (hash, entradas)
    );
    let bytes = uaifoot_save::encode(&SaveFile::new(s.sim_state().clone(), "teste")?)?;
    assert!(
        matches!(
            load(&bytes),
            Err(crate::EngineError::Core(
                uaifoot_core::CoreError::AcaoInvalida {
                    motivo: "mundo com partida aberta"
                }
            ))
        ),
        "save com o dia aberto"
    );
    s.pular_partida()?;
    let solto = ao_vivo(&mut s, ComandoAoVivo::Postura(Posture::Ofensiva));
    assert!(matches!(solto, Err(EngineError::NoOpenMatch)));
    Ok(())
}

#[test]
fn session_live_match_steps_equal_jumping_and_the_unwatched_day() -> TestResult {
    for seed in [1, 42] {
        let (mut passo, antes) = em_rodada(seed)?;
        let (mut salto, _) = em_rodada(seed)?;
        loop {
            let fim = passo.match_step(MatchStepUntil::Minutes(1))?;
            if matches!(fim, MatchStepOutcome::Fechado(_)) {
                break;
            }
        }
        assert!(salto.dia_aberto().ok_or("sem dia")?.jogos.len() > 1);
        salto.pular_partida()?;
        assert!(passo.dia_aberto().is_none());
        assert_eq!(passo.content_hash()?, salto.content_hash()?);

        // o mesmo dia sem ninguem assistir
        assert_eq!(sem_ninguem(antes)?, salto.sim_state().world);

        // e os dois logs reproduzem
        for s in [passo, salto] {
            let reproduzida = replay(uaifoot_save::decode(&s.save()?)?)?;
            assert_eq!(reproduzida.content_hash()?, s.content_hash()?);
        }
    }
    Ok(())
}

#[test]
fn session_live_match_interventions_apply_now_and_replay() -> TestResult {
    let (mut s, _) = em_pre_jogo(42)?;
    let fala = ComandoAoVivo::Prelecao(Prelecao::Elogiar);
    assert!(
        matches!(
            ao_vivo(&mut s, fala.clone()),
            Err(crate::EngineError::Core(
                uaifoot_core::CoreError::AcaoInvalida {
                    motivo: "a bola ainda nao rolou"
                }
            ))
        ),
        "antes do apito"
    );
    let solto = ComandoAoVivo::SeguirNoSacrificio {
        jogador: uaifoot_core::PlayerId(0),
    };
    assert!(
        matches!(
            ao_vivo(&mut s, solto.clone()),
            Err(crate::EngineError::Core(
                uaifoot_core::CoreError::AcaoInvalida {
                    motivo: "a bola ainda nao rolou"
                }
            ))
        ),
        "antes do apito"
    );
    s.match_step(MatchStepUntil::Minutes(10))?;
    // com a bola rolando, cada recusa tem o motivo proprio
    assert!(matches!(
        ao_vivo(&mut s, fala.clone()),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "prelecao so no intervalo"
            }
        ))
    ));
    assert!(matches!(
        ao_vivo(&mut s, solto),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "nao ha lesao pendente"
            }
        ))
    ));
    let lado = estado(&s)?.usuario.as_ref().ok_or("sem usuario")?.lado;
    let time = &estado(&s)?.times[lado];
    let sai = time.jogadores.last().ok_or("sem titular")?.id;
    let entra = reserva_para(&s, time, sai)?;
    ao_vivo(&mut s, ComandoAoVivo::Substituir { sai, entra })?;
    let log = s.replay_entries().last().ok_or("sem log")?;
    assert_eq!((log.stamp.etapa, log.stamp.minuto), (Stage::MatchDay, 10));
    assert!(
        estado(&s)?.times[lado]
            .jogadores
            .iter()
            .any(|j| j.id == entra)
    );
    // quem saiu nao volta; o recusado nao entra no log
    let entradas = s.replay_entries().len();
    let volta = ComandoAoVivo::Substituir {
        sai: entra,
        entra: sai,
    };
    assert!(matches!(
        ao_vivo(&mut s, volta),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::IllegalSubstitution {
                motivo: "quem entra nao esta disponivel no banco"
            }
        ))
    ));
    assert_eq!(s.replay_entries().len(), entradas);
    let ataque = estado(&s)?.times[lado].ataque;
    ao_vivo(&mut s, ComandoAoVivo::Postura(Posture::Ofensiva))?;
    assert!(estado(&s)?.times[lado].ataque > ataque);
    let setores = |s: &GameSession| -> Result<_, Box<dyn Error>> {
        let t = &estado(s)?.times[lado];
        Ok((t.tatica.clone(), [t.meio, t.ataque, t.defesa]))
    };
    let (tatica, valores) = setores(&s)?;
    ao_vivo(
        &mut s,
        ComandoAoVivo::Tatica {
            formacao: FormationId("4-4-2".to_owned()),
            estilos: vec![PlayStyle::ToqueCurto],
        },
    )?;
    let (nova, novos) = setores(&s)?;
    assert_ne!(nova, tatica);
    assert_ne!(novos, valores);
    let contraditorios = ComandoAoVivo::Tatica {
        formacao: FormationId("4-4-2".to_owned()),
        estilos: vec![PlayStyle::ToqueCurto, PlayStyle::BolaLonga],
    };
    assert!(matches!(
        ao_vivo(&mut s, contraditorios),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "estilos repetidos ou contraditorios"
            }
        ))
    ));
    let sem_formacao = ComandoAoVivo::Tatica {
        formacao: FormationId("nao-existe".to_owned()),
        estilos: Vec::new(),
    };
    assert!(matches!(
        ao_vivo(&mut s, sem_formacao),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "formacao desconhecida"
            }
        ))
    ));
    ate_o_intervalo(&mut s)?;
    ao_vivo(&mut s, fala.clone())?;
    assert!(
        matches!(
            ao_vivo(&mut s, fala),
            Err(crate::EngineError::Core(
                uaifoot_core::CoreError::AcaoInvalida {
                    motivo: "a prelecao ja foi feita"
                }
            ))
        ),
        "so uma prelecao"
    );
    let dia = s.dia_aberto().ok_or("sem dia")?;
    let jogo = dia.jogos.iter().find(|j| j.partida == dia.partida);
    let reacoes: Vec<Reacao> = jogo
        .ok_or("sem jogo")?
        .eventos
        .iter()
        .filter_map(|e| match e {
            GameEventKind::PrelecaoOuvida { reacao, .. } => Some(*reacao),
            _ => None,
        })
        .collect();
    assert!(!reacoes.is_empty());
    let AdvanceOutcome::DiaFechado { eventos, .. } = s.pular_partida()? else {
        return Err("o dia nao fechou normalmente".into());
    };
    assert!(
        eventos
            .iter()
            .any(|e| e.kind.kind() == EventKind::SubstituicaoFeita)
    );
    let (mut parado, _) = em_pre_jogo(42)?;
    parado.pular_partida()?;
    assert_ne!(s.content_hash()?, parado.content_hash()?);
    let reproduzida = replay(uaifoot_save::decode(&s.save()?)?)?;
    assert_eq!(reproduzida.content_hash()?, s.content_hash()?);
    Ok(())
}

/// A primeira lesao do usuario que aparece em algum jogo de estreia.
fn em_lesao() -> Result<(u64, GameSession, uaifoot_core::PlayerId), Box<dyn Error>> {
    for seed in 0..300 {
        let (mut s, _) = em_pre_jogo(seed)?;
        loop {
            match s.match_step(MatchStepUntil::End)? {
                MatchStepOutcome::Pausa {
                    motivo: MatchPause::Lesao { jogador, .. },
                    ..
                } => return Ok((seed, s, jogador)),
                MatchStepOutcome::Pausa { .. } => {}
                MatchStepOutcome::Fechado(_) => break,
            }
        }
    }
    Err("nenhuma lesao em 300 seeds".into())
}

#[test]
fn session_live_match_injury_pauses_and_takes_the_answer() -> TestResult {
    let (seed, mut s, lesionado) = em_lesao()?;
    let passos = s.dia_aberto().ok_or("sem dia")?.passos;
    // nada andou: o lesionado ainda esta inteiro no estado
    let lado = estado(&s)?.usuario.as_ref().ok_or("sem usuario")?.lado;
    let outro = ComandoAoVivo::Postura(Posture::Defensiva);
    assert!(matches!(
        ao_vivo(&mut s, outro.clone()),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::AcaoInvalida {
                motivo: "ha uma lesao pendente: responda a ela"
            }
        ))
    ));
    ao_vivo(
        &mut s,
        ComandoAoVivo::SeguirNoSacrificio { jogador: lesionado },
    )?;
    assert!(
        matches!(
            ao_vivo(&mut s, outro),
            Err(crate::EngineError::Core(
                uaifoot_core::CoreError::AcaoInvalida {
                    motivo: "a lesao ja foi respondida: o jogo segue no proximo minuto"
                }
            ))
        ),
        "minuto por rodar"
    );
    s.match_step(MatchStepUntil::Minutes(1))?;
    assert_eq!(s.dia_aberto().ok_or("sem dia")?.passos, passos + 1);
    let no_sacrificio = estado(&s)?.times[lado]
        .jogadores
        .iter()
        .chain(estado(&s)?.times[lado].fora.iter().map(|f| &f.0))
        .any(|j| j.id == lesionado && j.no_sacrificio);
    assert!(no_sacrificio);
    s.pular_partida()?;
    let reproduzida = replay(uaifoot_save::decode(&s.save()?)?)?;
    assert_eq!(reproduzida.content_hash()?, s.content_hash()?);

    // sair sem reposicao tambem vale
    let (mut s, _) = em_pre_jogo(seed)?;
    while !matches!(
        s.match_step(MatchStepUntil::End)?,
        MatchStepOutcome::Pausa {
            motivo: MatchPause::Lesao { .. },
            ..
        }
    ) {}
    ao_vivo(
        &mut s,
        ComandoAoVivo::SairSemReposicao { jogador: lesionado },
    )?;
    s.match_step(MatchStepUntil::Minutes(1))?;
    let presente =
        estado(&s).is_ok_and(|e| e.times[lado].jogadores.iter().any(|j| j.id == lesionado));
    assert!(!presente);
    Ok(())
}

#[test]
fn session_live_match_injury_substitution_comes_on_and_replays() -> TestResult {
    let (_, mut s, lesionado) = em_lesao()?;
    let lado = estado(&s)?.usuario.as_ref().ok_or("sem usuario")?.lado;
    let entra = reserva_para(&s, &estado(&s)?.times[lado], lesionado)?;
    let entradas = s.replay_entries().len();
    let invalida = ComandoAoVivo::Substituir {
        sai: lesionado,
        entra: lesionado,
    };
    assert!(matches!(
        ao_vivo(&mut s, invalida),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::IllegalSubstitution {
                motivo: "quem entra nao esta disponivel no banco"
            }
        ))
    ));
    assert_eq!(s.replay_entries().len(), entradas);
    ao_vivo(
        &mut s,
        ComandoAoVivo::Substituir {
            sai: lesionado,
            entra,
        },
    )?;
    // responder a lesao nao desliga as trocas por cansaco
    assert!(!estado(&s)?.usuario.as_ref().ok_or("sem usuario")?.trocou);
    s.match_step(MatchStepUntil::Minutes(1))?;
    let time = &estado(&s)?.times[lado];
    assert!(time.jogadores.iter().any(|j| j.id == entra));
    assert!(!time.jogadores.iter().any(|j| j.id == lesionado));
    s.pular_partida()?;
    let reproduzida = replay(uaifoot_save::decode(&s.save()?)?)?;
    assert_eq!(reproduzida.content_hash()?, s.content_hash()?);
    Ok(())
}

#[test]
fn session_live_match_unanswered_injury_equals_the_unwatched_day() -> TestResult {
    let (seed, mut s, _) = em_lesao()?;
    s.pular_partida()?;
    assert_eq!(sem_ninguem(em_pre_jogo(seed)?.1)?, s.sim_state().world);
    Ok(())
}

#[test]
fn session_live_match_half_time_talk_moves_the_strength() -> TestResult {
    let mut vistas = [false; 3];
    for seed in 0..30 {
        let (mut s, _) = em_pre_jogo(seed)?;
        ate_o_intervalo(&mut s)?;
        let lado = estado(&s)?.usuario.as_ref().ok_or("sem usuario")?.lado;
        let forcas = |s: &GameSession| -> Result<BTreeMap<PlayerId, u32>, Box<dyn Error>> {
            let t = &estado(s)?.times[lado];
            Ok(t.jogadores
                .iter()
                .chain(t.fora.iter().map(|f| &f.0))
                .map(|j| (j.id, j.forca))
                .collect())
        };
        let antes = forcas(&s)?;
        ao_vivo(&mut s, ComandoAoVivo::Prelecao(Prelecao::Elogiar))?;
        let depois = forcas(&s)?;
        let dia = s.dia_aberto().ok_or("sem dia")?;
        for evento in dia.jogos.iter().flat_map(|j| &j.eventos) {
            let GameEventKind::PrelecaoOuvida { lance, reacao } = evento else {
                continue;
            };
            let (a, d) = (antes[&lance.jogador], depois[&lance.jogador]);
            let (indice, esperado) = match reacao {
                Reacao::Animado => (0, d > a),
                Reacao::Indiferente => (1, d == a),
                Reacao::Abalado => (2, d < a),
            };
            assert!(esperado, "{reacao:?}: {a} -> {d}");
            vistas[indice] = true;
        }
        if vistas == [true; 3] {
            return Ok(());
        }
    }
    Err(format!("reacoes vistas: {vistas:?}").into())
}

#[test]
fn session_live_match_dto_advance_stops_then_closes_the_day() -> TestResult {
    let (_, antes) = em_pre_jogo(42)?;
    let (data, amanha) = (antes.world.data, antes.world.data.add_days(1)?);
    let mut s = GameSession::from_sim_state(antes.clone());
    let pre = dto::advance_step(&mut s)?;
    assert_eq!(pre.stop, Some(AdvanceStopDto::PreMatch));
    assert_eq!(pre.match_id, s.dia_aberto().map(|d| d.partida.0));
    assert!(pre.match_id.is_some() && !pre.autosave_due);
    assert_eq!(s.sim_state().world.data, data);
    // no pre-jogo, avancar de novo so devolve a mesma parada
    assert_eq!(dto::advance_step(&mut s)?, pre);
    dto::apply_user_command_dto(&mut s, UserCommandDto::IniciarPartida)?;
    // com a bola rolando o avanco tambem nao joga o dia: so `match_step`
    assert_eq!(dto::advance_step(&mut s)?, pre);
    let MatchStepOutcomeDto::DayClosed(fim) = dto::match_step(&mut s, MatchStepUntilDto::End)?
    else {
        return Err("o salto nao fechou o dia".into());
    };
    assert!(s.dia_aberto().is_none());
    assert_eq!((fim.match_id, s.sim_state().world.data), (None, amanha));

    // `AvancarDia` nunca fecha o dia de jogo
    let mut s = GameSession::from_sim_state(antes);
    for _ in 0..2 {
        dto::apply_user_command_dto(&mut s, UserCommandDto::AvancarDia)?;
        assert!(s.pre_jogo().is_some());
        assert_eq!(s.sim_state().world.data, data);
    }
    s.iniciar_partida()?;
    dto::apply_user_command_dto(&mut s, UserCommandDto::AvancarDia)?;
    assert!(s.dia_aberto().is_some());
    assert_eq!(s.sim_state().world.data, data);
    Ok(())
}

#[test]
fn session_live_match_dto_step_maps_every_outcome() -> TestResult {
    let (mut s, antes) = em_pre_jogo(42)?;
    let um = dto::match_step(&mut s, MatchStepUntilDto::Minutes(1))?;
    assert_eq!(um, MatchStepOutcomeDto::Played);
    let mut intervalo = false;
    let fim = loop {
        match dto::match_step(&mut s, MatchStepUntilDto::Minutes(200))? {
            MatchStepOutcomeDto::HalfTime => intervalo = true,
            MatchStepOutcomeDto::DayClosed(fim) => break fim,
            _ => {}
        }
    };
    assert!(intervalo);
    assert_eq!(fim.match_id, None);
    assert!(s.sim_state().world.data > antes.world.data);

    let (seed, _, lesionado) = em_lesao()?;
    let (mut s, _) = em_pre_jogo(seed)?;
    loop {
        match dto::match_step(&mut s, MatchStepUntilDto::Minutes(200))? {
            MatchStepOutcomeDto::Injury { player_id, days } => {
                assert_eq!(player_id, lesionado.0);
                assert!(days > 0);
                return Ok(());
            }
            MatchStepOutcomeDto::DayClosed(_) => return Err("sem lesao".into()),
            _ => {}
        }
    }
}

fn pre_jogo_view(s: &GameSession) -> Result<dto::PreMatchDto, Box<dyn Error>> {
    Ok(crate::views::match_live::pre_match_dto(Some(s))?.ok_or("sem pre-jogo")?)
}

#[test]
fn pre_match_view_is_a_deterministic_read_only_projection() -> TestResult {
    let (s, antes) = em_pre_jogo(42)?;
    let hash = s.content_hash()?;
    let view = pre_jogo_view(&s)?;
    assert_eq!(view, pre_jogo_view(&s)?);
    assert_eq!(s.content_hash()?, hash);
    assert_eq!(Some(view.match_id), s.dia_aberto().map(|d| d.partida.0));
    assert!(!view.started && view.can_start && view.can_adjust);
    assert_eq!(view.lineup_block_reason, None);
    assert!(view.home.is_user != view.away.is_user);
    for lado in [&view.home, &view.away] {
        assert_eq!(lado.lineup.len(), 11);
        assert!(!lado.formation_id.is_empty());
        let soma: u32 = lado.lineup.iter().map(|p| u32::from(p.overall)).sum();
        // media dos pontos-base arredondada: a um ponto da media dos arredondados
        assert!(u32::from(lado.average_strength).abs_diff(soma / 11) <= 1);
        assert!(lado.form.results.len() <= 5);
        // item 14 da 4.3: o entrosamento do clube, o do core
        let clube = ClubId(lado.club.id);
        let world = &s.sim_state().world;
        let esperado = uaifoot_core::gestao::entrosamento::valor(world, clube);
        assert_eq!(lado.entrosamento, esperado);
        let datas: Vec<_> = lado.form.results.iter().map(|r| &r.date).collect();
        assert!(datas.windows(2).all(|d| d[0] >= d[1]));
    }
    // o primeiro jogo da temporada nao tem historico
    assert!(view.home.form.results.is_empty() && view.away.form.results.is_empty());
    assert!(view.head_to_head.is_empty());
    let json = dto::serialize_view(Some(&s), dto::ViewKey::PreMatch)?;
    assert!(json.contains("\"averageStrength\""));
    let fora = GameSession::from_sim_state(antes);
    assert_eq!(
        dto::serialize_view(Some(&fora), dto::ViewKey::PreMatch)?,
        "null"
    );
    Ok(())
}

#[test]
fn pre_match_form_lists_the_last_five_of_the_season() -> TestResult {
    let (s, _) = em_pre_jogo(42)?;
    let aberta = s.dia_aberto().ok_or("sem dia")?.partida;
    let mut state = s.sim_state().clone();
    let hoje = state.world.data;
    let meu = ClubId(0);
    let outros: Vec<MatchId> = state
        .world
        .partidas
        .iter()
        .filter(|&(id, _)| id != aberta)
        .map(|(id, _)| id)
        .take(6)
        .collect();
    assert_eq!(outros.len(), 6);
    for (i, &id) in (0u8..).zip(&outros) {
        let f = state.world.partidas.get_mut(id)?;
        // alterna o mando do clube do usuario
        (f.mandante, f.visitante) = if i % 2 == 0 {
            (meu, ClubId(1))
        } else {
            (ClubId(1), meu)
        };
        // o mandante marca `i`, o visitante 3
        f.data = hoje.add_days(i32::from(i) - 7)?;
        f.resultado = Some(MatchResult {
            gols_mandante: i,
            gols_visitante: 3,
            acrescimos: [0, 0],
            penaltis: None,
            vencedor_desempate: None,
        });
    }
    let meu_lado = |state: &SimState| -> Result<dto::PreMatchClubDto, Box<dyn Error>> {
        let view = pre_jogo_view(&GameSession::from_sim_state(state.clone()))?;
        Ok(if view.home.is_user {
            view.home
        } else {
            view.away
        })
    };
    let ids = |lado: &dto::PreMatchClubDto| -> Vec<u32> {
        lado.form.results.iter().map(|r| r.match_id).collect()
    };
    let lado = meu_lado(&state)?;
    let mut esperados: Vec<u32> = outros.iter().rev().map(|id| id.0).collect();
    assert_eq!(ids(&lado), esperados[..5]);
    for r in &lado.form.results {
        let f = state.world.partidas.get(MatchId(r.match_id))?;
        let gols = f.resultado.ok_or("sem placar")?;
        assert_eq!(r.home, f.mandante == meu);
        let meus = if r.home {
            gols.gols_mandante
        } else {
            gols.gols_visitante
        };
        let (deles, adversario) = if r.home {
            (gols.gols_visitante, f.visitante)
        } else {
            (gols.gols_mandante, f.mandante)
        };
        assert_eq!((r.goals_for, r.goals_against), (meus, deles));
        let clube = state.world.clubes.get(adversario)?;
        assert_eq!(r.opponent, state.world.nomes.get(clube.nome)?);
        let esperado = match r.goals_for.cmp(&r.goals_against) {
            std::cmp::Ordering::Greater => dto::FormOutcomeDto::Win,
            std::cmp::Ordering::Equal => dto::FormOutcomeDto::Draw,
            std::cmp::Ordering::Less => dto::FormOutcomeDto::Loss,
        };
        assert_eq!(r.outcome, esperado);
    }
    // jogo de outra temporada sai da sequencia
    let novo = *outros.last().ok_or("sem jogo")?;
    state.world.partidas.get_mut(novo)?.data = hoje.add_days(-400)?;
    esperados.remove(0);
    assert_eq!(ids(&meu_lado(&state)?), esperados);
    Ok(())
}

#[test]
fn pre_match_lineup_change_applies_at_once_blocks_and_replays() -> TestResult {
    let (mut s, _) = em_pre_jogo(42)?;
    let meu = |v: dto::PreMatchDto| if v.home.is_user { v.home } else { v.away };
    let antes = meu(pre_jogo_view(&s)?);
    let a = &antes.lineup[1].player;
    let posicao = |p: &dto::TacticsPlayerDto| p.slot.as_ref().map(|s| s.pos.clone());
    let b = antes.lineup[2..]
        .iter()
        .map(|p| &p.player)
        .find(|p| posicao(p) != posicao(a))
        .ok_or("XI de uma posicao so")?;
    let (pos_a, pos_b) = (posicao(a), posicao(b));
    let (a, b, destino) = (a.id, b.id, b.slot.as_ref().and_then(|s| s.cell));
    dto::apply_user_command_dto(
        &mut s,
        UserCommandDto::DefinirEscalacao {
            player_id: a,
            cell: destino,
        },
    )?;
    assert!(s.pre_jogo().is_some(), "o pre-jogo segue aberto");
    let depois = meu(pre_jogo_view(&s)?);
    let celula = |lado: &dto::PreMatchClubDto, id| {
        let p = lado.lineup.iter().find(|p| p.player.id == id);
        p.and_then(|p| p.player.slot.as_ref()).and_then(|s| s.cell)
    };
    assert_eq!(celula(&depois, a), destino);
    assert_eq!(celula(&depois, b), celula(&antes, a));
    // os inscritos da partida ja sao os novos: cada um na posicao do outro
    let lado = estado(&s)?.usuario.as_ref().ok_or("sem usuario")?.lado;
    for (id, esperada) in [(a, pos_b), (b, pos_a)] {
        let em_campo = estado(&s)?.times[lado]
            .jogadores
            .iter()
            .find(|j| j.id.0 == id)
            .ok_or("fora de campo")?;
        assert_eq!(
            Some(format!("{:?}", em_campo.posicao).to_uppercase()),
            esperada
        );
    }
    // tatica e rodizio tambem valem no pre-jogo
    dto::apply_user_command_dto(
        &mut s,
        UserCommandDto::DefinirTatica {
            change: dto::TacticChangeDto::Postura {
                posture: dto::PostureDto::Ofensiva,
            },
        },
    )?;
    dto::apply_user_command_dto(&mut s, UserCommandDto::AplicarRodizio)?;
    assert!(s.pre_jogo().is_some());
    let gravada = s
        .sim_state()
        .world
        .clubes
        .get(ClubId(0))?
        .escalacao
        .as_ref();
    assert_eq!(gravada.map(|e| e.posture), Some(Posture::Ofensiva));
    // outros comandos seguem recusados
    let fila = s.send(UserCommand::Registrar { codigo: 1 });
    assert!(matches!(fila, Err(EngineError::MatchInProgress)));

    // um titular da definida se lesiona: o apito e barrado, sem mudar nada
    let mut state = s.sim_state().clone();
    let estado_do_atleta = &mut state.world.jogadores.get_mut(PlayerId(a))?.estado;
    (estado_do_atleta.lesao, estado_do_atleta.lesao_desde) = (5, None);
    let mut barrado = GameSession::from_sim_state(state);
    let view = pre_jogo_view(&barrado)?;
    assert!(!view.can_start);
    assert_eq!(
        view.lineup_block_reason.as_deref(),
        Some("ineligibleStarter")
    );
    let lado = meu(view);
    let lesionado = lado.lineup.iter().find(|p| p.player.id == a);
    assert!(lesionado.is_some_and(|p| p.player.block.is_some()));
    let hash = barrado.content_hash()?;
    let apito = dto::apply_user_command_dto(&mut barrado, UserCommandDto::IniciarPartida);
    assert!(matches!(apito, Err(EngineError::InvalidLineup(_))));
    assert_eq!(barrado.content_hash()?, hash);
    // nem o relogio do host comeca a partida por fora do apito
    for until in [MatchStepUntilDto::Minutes(1), MatchStepUntilDto::End] {
        let passo = dto::match_step(&mut barrado, until);
        assert!(matches!(passo, Err(EngineError::InvalidLineup(_))));
        assert_eq!(barrado.content_hash()?, hash);
    }
    // a escalacao automatica corrige e libera
    dto::apply_user_command_dto(&mut barrado, UserCommandDto::AplicarEscalacaoAutomatica)?;
    assert!(pre_jogo_view(&barrado)?.can_start);

    // com a bola rolando, a escalacao volta a ser recusada
    s.iniciar_partida()?;
    assert!(s.pre_jogo().is_none() && pre_jogo_view(&s)?.started);
    assert!(matches!(
        s.iniciar_partida(),
        Err(EngineError::MatchInProgress)
    ));
    let tarde = dto::apply_user_command_dto(&mut s, UserCommandDto::AplicarEscalacaoAutomatica);
    assert!(matches!(tarde, Err(EngineError::MatchInProgress)));
    s.pular_partida()?;
    assert!(matches!(s.iniciar_partida(), Err(EngineError::NoOpenMatch)));
    // o log reproduz a mudanca feita no pre-jogo
    let bytes = s.save()?;
    assert_eq!(
        replay(uaifoot_save::decode(&bytes)?)?.content_hash()?,
        s.content_hash()?
    );
    Ok(())
}

fn lesionar(state: &mut SimState, id: PlayerId) -> TestResult {
    let estado = &mut state.world.jogadores.get_mut(id)?.estado;
    (estado.lesao, estado.lesao_desde) = (5, None);
    Ok(())
}

/// O pre-jogo com a escalacao inscrita gravada como a definida do usuario, e o
/// lado dele.
fn com_definida(seed: u64) -> Result<(SimState, usize), Box<dyn Error>> {
    let (s, _) = em_pre_jogo(seed)?;
    let lado = estado(&s)?.usuario.as_ref().ok_or("sem usuario")?.lado;
    let inscritos = &s.dia_aberto().ok_or("sem dia")?.inscritos[lado];
    let (clube, tatica) = (inscritos.clube, inscritos.tatica.clone());
    let mut state = s.sim_state().clone();
    state.world.clubes.get_mut(clube)?.escalacao = Some(tatica.ok_or("sem XI")?);
    Ok((state, lado))
}

/// P1 (secao 1 das pendencias): cada impedimento de um titular aparece na view
/// do pre-jogo e recusa o apito com o mesmo motivo, sem mudar nada.
#[test]
fn pre_match_lists_every_lineup_issue_and_refuses_the_kickoff_with_it() -> TestResult {
    let (base, lado) = com_definida(42)?;
    let clube = base.world.dia_aberto.as_ref().ok_or("sem dia")?.inscritos[lado].clube;
    let titular = base
        .world
        .clubes
        .get(clube)?
        .escalacao
        .as_ref()
        .ok_or("sem XI")?
        .starters[1]
        .jogador;
    let hoje = base.world.data;
    type Mudar = fn(&mut SimState, ClubId, PlayerId, Date) -> TestResult;
    let casos: [(Mudar, dto::BlockReasonDto, &str); 4] = [
        (
            |s, _, id, _| lesionar(s, id),
            dto::BlockReasonDto::Lesionado { dias: 5 },
            "titular lesionado",
        ),
        (
            |s, _, id, _| {
                let e = &mut s.world.jogadores.get_mut(id)?.estado;
                (e.suspensao, e.suspensao_desde) = (2, None);
                Ok(())
            },
            dto::BlockReasonDto::Suspenso { jogos: 2 },
            "titular suspenso",
        ),
        (
            |s, _, id, data| {
                s.world.convocacoes.push(uaifoot_core::CallupAssignment {
                    nation: uaifoot_core::NationId(0),
                    players: vec![id],
                    from: data,
                    until: data,
                    confirmada_em: data,
                });
                Ok(())
            },
            dto::BlockReasonDto::Convocado,
            "titular convocado",
        ),
        (
            |s, clube, id, _| {
                s.world
                    .clubes
                    .get_mut(clube)?
                    .profissionais
                    .retain(|&p| p != id);
                Ok(())
            },
            dto::BlockReasonDto::ForaDoClube,
            "titular fora do clube",
        ),
    ];
    for (mudar, razao, motivo) in casos {
        let mut state = base.clone();
        mudar(&mut state, clube, titular, hoje)?;
        let mut s = GameSession::from_sim_state(state);
        let view = pre_jogo_view(&s)?;
        assert!(!view.can_start, "{motivo}");
        assert_eq!(
            view.lineup_issues,
            vec![dto::LineupIssueDto {
                player_id: titular.0,
                reason: razao,
                message: motivo.to_owned(),
            }]
        );
        let hash = s.content_hash()?;
        let apito = dto::apply_user_command_dto(&mut s, UserCommandDto::IniciarPartida);
        assert!(matches!(apito, Err(EngineError::InvalidLineup(m)) if m == motivo));
        assert_eq!(s.content_hash()?, hash);
    }
    // sem impedimento, nada a listar e o apito liberado
    let view = pre_jogo_view(&GameSession::from_sim_state(base))?;
    assert!(view.can_start && view.lineup_issues.is_empty());
    Ok(())
}

#[test]
fn pre_match_first_minute_injury_answer_does_not_return_to_pre_match() -> TestResult {
    let (s, _) = em_pre_jogo(42)?;
    let lado = estado(&s)?.usuario.as_ref().ok_or("sem usuario")?.lado;
    let lesionado = estado(&s)?.times[lado]
        .jogadores
        .last()
        .ok_or("sem titular")?
        .id;
    // a pausa do primeiro minuto: nenhum passo contado, a lesao pendente
    let mut state = s.sim_state().clone();
    let dia = state.world.dia_aberto.as_mut().ok_or("sem dia")?;
    let partida = dia.partida;
    dia.jogos
        .iter_mut()
        .find(|j| j.partida == partida)
        .and_then(|j| j.estado.as_mut()?.usuario.as_mut())
        .ok_or("sem usuario")?
        .pendente = Some((lesionado, 3));
    let mut s = GameSession::from_sim_state(state);
    assert!(s.pre_jogo().is_none());
    ao_vivo(
        &mut s,
        ComandoAoVivo::SeguirNoSacrificio { jogador: lesionado },
    )?;
    assert_eq!(s.dia_aberto().ok_or("sem dia")?.passos, 0);
    assert!(s.pre_jogo().is_none());
    assert!(matches!(
        s.iniciar_partida(),
        Err(EngineError::MatchInProgress)
    ));
    let tarde = dto::apply_user_command_dto(&mut s, UserCommandDto::AplicarEscalacaoAutomatica);
    assert!(matches!(tarde, Err(EngineError::MatchInProgress)));
    assert!(dto::advance_step(&mut s)?.match_id.is_some());
    assert!(matches!(
        dto::match_step(&mut s, MatchStepUntilDto::End)?,
        MatchStepOutcomeDto::DayClosed(_)
    ));
    assert!(s.dia_aberto().is_none());
    Ok(())
}

#[test]
fn pre_match_opponent_lineup_never_exposes_a_block() -> TestResult {
    let (s, _) = em_pre_jogo(42)?;
    let lado = estado(&s)?.usuario.as_ref().ok_or("sem usuario")?.lado;
    let rival = &s.dia_aberto().ok_or("sem dia")?.inscritos[1 - lado];
    let id = rival.titulares.last().ok_or("sem XI")?.1;
    let mut state = s.sim_state().clone();
    lesionar(&mut state, id)?;
    let view = pre_jogo_view(&GameSession::from_sim_state(state))?;
    let adversario = if view.home.is_user {
        view.away
    } else {
        view.home
    };
    assert!(adversario.lineup.iter().any(|p| p.player.id == id.0));
    assert!(adversario.lineup.iter().all(|p| p.player.block.is_none()));
    Ok(())
}

#[test]
fn pre_match_uncorrectable_squad_may_kick_off() -> TestResult {
    let (mut state, lado) = com_definida(42)?;
    let dia = state.world.dia_aberto.as_ref().ok_or("sem dia")?;
    let clube = dia.inscritos[lado].clube;
    let titular = dia.inscritos[lado].titulares.last().ok_or("sem XI")?.1;
    let elenco = state.world.clubes.get(clube)?.profissionais.clone();
    // sobram dez aptos, e um titular esta entre os lesionados
    let mut aptos = 0;
    for id in elenco {
        if id != titular && aptos < 10 {
            aptos += 1;
        } else {
            lesionar(&mut state, id)?;
        }
    }
    let mut s = GameSession::from_sim_state(state);
    let view = pre_jogo_view(&s)?;
    assert!(view.can_start);
    assert_eq!(view.lineup_block_reason, None);
    s.iniciar_partida()?;
    Ok(())
}

#[test]
fn pre_match_side_that_is_not_the_contracted_club_is_not_blocked() -> TestResult {
    let (mut state, lado) = com_definida(42)?;
    let dia = state.world.dia_aberto.as_mut().ok_or("sem dia")?;
    let partida = dia.partida;
    // o usuario no comando do outro lado, como numa selecao
    let outro = dia.inscritos[1 - lado].clone();
    dia.jogos
        .iter_mut()
        .find(|j| j.partida == partida)
        .and_then(|j| j.estado.as_mut()?.usuario.as_mut())
        .ok_or("sem usuario")?
        .lado = 1 - lado;
    let definida = outro.tatica.ok_or("sem XI")?;
    let id = definida.starters.last().ok_or("sem XI")?.jogador;
    state.world.clubes.get_mut(outro.clube)?.escalacao = Some(definida);
    lesionar(&mut state, id)?;
    let mut s = GameSession::from_sim_state(state);
    let view = pre_jogo_view(&s)?;
    assert!(!view.can_adjust && view.can_start);
    assert_eq!(view.lineup_block_reason, None);
    s.iniciar_partida()?;
    Ok(())
}

fn ao_vivo_view(s: &GameSession) -> Result<dto::MatchLiveDto, Box<dyn Error>> {
    Ok(crate::views::match_live::match_live_dto(Some(s))?.ok_or("sem rodada")?)
}

#[test]
fn match_live_view_projects_stats_and_parallel_scores() -> TestResult {
    let (mut s, _) = em_rodada(42)?;
    let pre = ao_vivo_view(&s)?;
    assert!(!pre.started && !pre.finished && pre.events.is_empty());
    assert_eq!(
        pre.parallel_matches.len() + 1,
        s.dia_aberto().ok_or("sem dia")?.jogos.len()
    );
    assert_eq!(
        (pre.stats.home.possession, pre.stats.away.possession),
        (50, 50)
    );
    assert!(pre.user_match.home.is_user != pre.user_match.away.is_user);

    // um penalti a favor pausa o salto (K2): o passo seguinte cobra com o
    // batedor da ordem e o salto continua ate o minuto 30
    for _ in 0..5 {
        let falta = 30 - ao_vivo_view(&s)?.user_match.minute;
        if falta == 0 {
            break;
        }
        s.match_step(MatchStepUntil::Minutes(u16::from(falta)))?;
    }
    let hash = s.content_hash()?;
    let meio = ao_vivo_view(&s)?;
    assert_eq!(meio, ao_vivo_view(&s)?);
    assert_eq!(s.content_hash()?, hash);
    assert!(meio.started && !meio.finished && !meio.events.is_empty());
    assert!(meio.parallel_matches.iter().all(|m| m.minute == 30));

    let MatchStepOutcomeDto::DayClosed(_) = dto::match_step(&mut s, MatchStepUntilDto::End)? else {
        return Err("o salto nao fechou o dia".into());
    };
    let fim = ao_vivo_view(&s)?;
    assert!(fim.finished && fim.match_id == pre.match_id);
    assert_eq!(fim.stats.home.possession + fim.stats.away.possession, 100);
    assert!(fim.stats.home.shots + fim.stats.away.shots > 0);
    // posse, estatisticas e expulsoes conferidas contra o dia encerrado
    let dia = s.dia_encerrado().ok_or("sem dia encerrado")?;
    let posse = dia.do_usuario().ok_or("sem partida")?.posse;
    let total = u32::from(posse[0]) + u32::from(posse[1]);
    assert!(total > 0);
    let casa = (u32::from(posse[0]) * 100 + total / 2) / total;
    assert_eq!(u32::from(fim.stats.home.possession), casa);
    assert_eq!(u32::from(fim.stats.away.possession), 100 - casa);

    let contar = |partida: MatchId, clube: ClubId, quer: &[EventKind]| {
        let jogo = dia.jogos.iter().find(|j| j.partida == partida);
        jogo.map_or(0, |j| {
            j.eventos
                .iter()
                .filter(|e| quer.contains(&e.kind()) && e.lance().is_some_and(|l| l.clube == clube))
                .count()
        })
    };
    let fixture = s.sim_state().world.partidas.get(dia.partida)?;
    for (stats, clube) in [
        (fim.stats.home, fixture.mandante),
        (fim.stats.away, fixture.visitante),
    ] {
        let n = |quer: &[EventKind]| contar(dia.partida, clube, quer);
        assert_eq!(
            [
                stats.corners,
                stats.fouls,
                stats.yellow_cards,
                stats.red_cards
            ]
            .map(usize::from),
            [
                n(&[EventKind::EscanteioConquistado]),
                n(&[EventKind::FaltaCometida, EventKind::VantagemConcedida]),
                n(&[EventKind::CartaoAmarelo]),
                n(&[EventKind::CartaoVermelho]),
            ]
        );
    }
    assert!(fim.stats.home.fouls + fim.stats.away.fouls > 0);
    let mut expulsos = 0;
    for jogo in std::iter::once(&fim.user_match).chain(&fim.parallel_matches) {
        let id = MatchId(jogo.match_id);
        let fixture = s.sim_state().world.partidas.get(id)?;
        for (lado, clube) in [
            (&jogo.home, fixture.mandante),
            (&jogo.away, fixture.visitante),
        ] {
            assert_eq!(
                lado.sent_off.len(),
                contar(id, clube, &[EventKind::CartaoVermelho])
            );
            expulsos += lado.sent_off.len();
        }
    }
    assert!(expulsos > 0, "rodada sem expulsao nao testa nada");
    for jogo in std::iter::once(&fim.user_match).chain(&fim.parallel_matches) {
        assert_eq!(jogo.phase, dto::MatchPhaseDto::Finished);
        let id = MatchId(jogo.match_id);
        let r = s
            .sim_state()
            .world
            .partidas
            .get(id)?
            .resultado
            .ok_or("sem placar")?;
        assert_eq!(
            (jogo.home.goals, jogo.away.goals),
            (r.gols_mandante, r.gols_visitante)
        );
        for lado in [&jogo.home, &jogo.away] {
            assert_eq!(lado.scorers.len(), usize::from(lado.goals));
        }
        assert!(!jogo.home.is_user || id.0 == fim.match_id);
    }
    // os gols no alvo e as finalizacoes saem dos mesmos lances do placar
    assert!(
        fim.stats.home.on_target
            >= u16::from(
                fim.user_match
                    .home
                    .scorers
                    .iter()
                    .filter(|g| !g.own_goal)
                    .count() as u8
            )
    );
    // o proximo avanco descarta o pos-jogo
    s.advance()?;
    assert!(
        s.dia_aberto().is_some() || crate::views::match_live::match_live_dto(Some(&s))?.is_none()
    );
    Ok(())
}

#[test]
fn match_live_view_refuses_a_command_on_another_match() -> TestResult {
    let (mut s, _) = em_rodada(42)?;
    s.iniciar_partida()?;
    let dia = s.dia_aberto().ok_or("sem dia")?;
    let outro = dia
        .jogos
        .iter()
        .find(|j| j.partida != dia.partida)
        .and_then(|j| j.estado.as_ref())
        .ok_or("sem outro jogo")?;
    let time = &outro.times[0];
    let sai = time.jogadores.first().ok_or("sem titular")?.id;
    let entra = time.banco.first().ok_or("sem banco")?.id;
    let antes = s.content_hash()?;
    assert!(matches!(
        ao_vivo(&mut s, ComandoAoVivo::Substituir { sai, entra }),
        Err(crate::EngineError::Core(
            uaifoot_core::CoreError::IllegalSubstitution {
                motivo: "quem sai nao esta em campo"
            }
        ))
    ));
    assert_eq!(s.content_hash()?, antes);
    Ok(())
}

/// Story 7.8: a view traz campo, banco, limites e vestiario, e os comandos
/// do host mudam a partida.
#[test]
fn session_live_team_view_follows_the_hosts_interventions() -> TestResult {
    let (mut s, _) = em_pre_jogo(42)?;
    let view = |s: &GameSession| -> Result<dto::LiveTeamDto, Box<dyn Error>> {
        let live = crate::views::match_live::match_live_dto(Some(s))?.ok_or("sem rodada")?;
        Ok(live.user_team.ok_or("sem time")?)
    };
    let live = crate::views::match_live::match_live_dto(Some(&s))?.ok_or("sem rodada")?;
    assert!(live.user_team.is_none(), "antes do apito");
    ate_o_intervalo(&mut s)?;
    let time = view(&s)?;
    let titulares = |t: &dto::LiveTeamDto| -> Vec<(u32, dto::TacticsSlotDto)> {
        t.players
            .iter()
            .filter_map(|p| Some((p.player.id, p.player.slot.clone()?)))
            .collect()
    };
    let celulas = |t: &dto::LiveTeamDto| -> BTreeMap<Option<(u8, u8)>, u32> {
        titulares(t)
            .into_iter()
            .map(|(id, slot)| (slot.cell.map(|c| (c.col, c.row)), id))
            .collect()
    };
    assert_eq!(
        celulas(&time).len(),
        titulares(&time).len(),
        "uma por celula"
    );
    assert!(time.half_time.as_ref().is_some_and(|h| h.talk.is_none()));
    assert!(time.substitutions.free_window && time.can_intervene);

    // troca no intervalo: quem entra herda a celula e nao gasta parada
    let (sai, slot) = titulares(&time)
        .into_iter()
        .rfind(|(_, slot)| slot.cell.is_some())
        .ok_or("sem titular")?;
    let reserva = time
        .players
        .iter()
        // o goleiro reserva nao entra na linha
        .find(|p| p.player.slot.is_none() && p.player.pos != "GOL")
        .ok_or("sem banco")?;
    assert!(!reserva.fits.is_empty());
    let entra = reserva.player.id;
    let enviar = |s: &mut GameSession, command| {
        dto::apply_user_command_dto(s, UserCommandDto::AoVivo { command })
    };
    enviar(
        &mut s,
        dto::LiveCommandDto::Substituir {
            out_id: sai,
            in_id: entra,
        },
    )?;
    let depois = view(&s)?;
    assert_eq!(depois.substitutions.used, time.substitutions.used + 1);
    assert_eq!(
        depois.substitutions.windows_used,
        time.substitutions.windows_used
    );
    let chave = slot.cell.map(|c| (c.col, c.row));
    assert_eq!(celulas(&depois).get(&chave), Some(&entra));
    // quem saiu fica na lista, sem vaga e marcado como substituido
    assert!(depois.players.iter().any(|p| p.player.id == sai
        && p.player.slot.is_none()
        && p.left == Some(dto::LiveLeftDto::SubbedOff)));

    // a formacao nova move quem esta em campo
    let nova = depois
        .formations
        .iter()
        .find(|f| **f != depois.formation_id)
        .ok_or("uma so formacao")?
        .clone();
    enviar(
        &mut s,
        dto::LiveCommandDto::Formacao {
            formation_id: nova.clone(),
        },
    )?;
    let movido = view(&s)?;
    assert_eq!(movido.formation_id, nova);
    assert_ne!(
        celulas(&movido).keys().collect::<Vec<_>>(),
        celulas(&depois).keys().collect::<Vec<_>>()
    );
    assert_eq!(titulares(&movido).len(), titulares(&depois).len());
    let lado = estado(&s)?.usuario.as_ref().ok_or("sem usuario")?.lado;
    for (id, slot) in titulares(&movido) {
        let t = &estado(&s)?.times[lado];
        let j = t.jogadores.iter().find(|j| j.id.0 == id).ok_or("fora")?;
        assert_eq!(crate::views::tactics::codigo(j.posicao), slot.pos);
    }

    enviar(
        &mut s,
        dto::LiveCommandDto::Prelecao {
            talk: dto::TeamTalkDto::PedirCalma,
        },
    )?;
    let vestiario = view(&s)?.half_time.ok_or("sem vestiario")?;
    assert_eq!(vestiario.talk, Some(dto::TeamTalkDto::PedirCalma));
    assert!(!vestiario.reactions.is_empty());
    for r in &vestiario.reactions {
        let esperado = match r.reaction {
            dto::ReactionDto::Animado => 4,
            dto::ReactionDto::Indiferente => 0,
            dto::ReactionDto::Abalado => -4,
        };
        assert_eq!(r.effect_percent, esperado);
    }
    // a prelecao nao solta a bola
    assert!(view(&s)?.half_time.is_some());
    s.pular_partida()?;
    let live = crate::views::match_live::match_live_dto(Some(&s))?.ok_or("sem pos-jogo")?;
    assert!(live.finished && live.user_team.is_none());
    let reproduzida = replay(uaifoot_save::decode(&s.save()?)?)?;
    assert_eq!(reproduzida.content_hash()?, s.content_hash()?);
    Ok(())
}

#[test]
fn session_live_team_view_exposes_the_pending_injury() -> TestResult {
    let (_, mut s, lesionado) = em_lesao()?;
    let live = crate::views::match_live::match_live_dto(Some(&s))?.ok_or("sem rodada")?;
    let time = live.user_team.ok_or("sem time")?;
    let lesao = time.injury.ok_or("sem lesao")?;
    assert_eq!(lesao.player_id, lesionado.0);
    assert_eq!(lesao.sacrifice_loss_percent, 40);
    assert!(!time.can_intervene && live.started);
    // item 14 da 4.3: o entrosamento do time do usuario, o do core
    let world = &s.sim_state().world;
    let meu = crate::views::home::contrato_de_clube(world)
        .ok_or("sem clube")?
        .0;
    let esperado = uaifoot_core::gestao::entrosamento::valor(world, meu);
    assert_eq!(time.entrosamento, esperado);
    dto::apply_user_command_dto(
        &mut s,
        UserCommandDto::AoVivo {
            command: dto::LiveCommandDto::SeguirNoSacrificio {
                player_id: lesionado.0,
            },
        },
    )?;
    s.match_step(MatchStepUntil::Minutes(1))?;
    let time = crate::views::match_live::match_live_dto(Some(&s))?
        .and_then(|l| l.user_team)
        .ok_or("sem time")?;
    assert!(
        time.players
            .iter()
            .any(|p| p.player.id == lesionado.0 && p.playing_hurt)
    );
    Ok(())
}

fn lado_de(s: &GameSession) -> Result<usize, Box<dyn Error>> {
    Ok(estado(s)?.usuario.as_ref().ok_or("sem usuario")?.lado)
}

fn escalacao(s: &GameSession) -> Result<&uaifoot_core::Escalacao, Box<dyn Error>> {
    let lado = lado_de(s)?;
    let dia = s.dia_aberto().ok_or("sem dia")?;
    Ok(dia.inscritos[lado].tatica.as_ref().ok_or("sem tatica")?)
}

/// Mexe direto no estado da partida do usuario, para montar um cenario.
fn forcar(s: &mut GameSession, mudar: impl FnOnce(&mut uaifoot_core::MatchState)) -> TestResult {
    let dia = s.state.world.dia_aberto.as_mut().ok_or("sem dia")?;
    let partida = dia.partida;
    let jogo = dia.jogos.iter_mut().find(|j| j.partida == partida);
    mudar(jogo.and_then(|j| j.estado.as_mut()).ok_or("sem partida")?);
    Ok(())
}

fn comando(s: &mut GameSession, command: dto::LiveCommandDto) -> Result<(), EngineError> {
    dto::apply_user_command_dto(s, UserCommandDto::AoVivo { command })
}

fn outra_formacao(s: &GameSession) -> Result<dto::LiveCommandDto, Box<dyn Error>> {
    let atual = escalacao(s)?.formation.0.clone();
    let formation_id = if atual == "4-4-2" { "4-3-3" } else { "4-4-2" };
    Ok(dto::LiveCommandDto::Formacao {
        formation_id: formation_id.to_owned(),
    })
}

/// No pre-jogo, com o ultimo da linha armador, cobrador de falta e o time no
/// toque curto. Devolve tambem o id dele.
fn com_armador() -> Result<(GameSession, PlayerId), Box<dyn Error>> {
    let (mut s, _) = em_pre_jogo(42)?;
    let lado = lado_de(&s)?;
    let id = estado(&s)?.times[lado]
        .jogadores
        .last()
        .ok_or("sem titular")?
        .id;
    for change in [
        dto::TacticChangeDto::Funcao {
            player_id: id.0,
            role: dto::RoleDto::Armador,
        },
        dto::TacticChangeDto::Falta {
            player_id: Some(id.0),
        },
        dto::TacticChangeDto::Estilo {
            style: dto::PlayStyleDto::ToqueCurto,
            active: true,
        },
    ] {
        dto::apply_user_command_dto(&mut s, UserCommandDto::DefinirTatica { change })?;
    }
    Ok((s, id))
}

#[test]
fn session_live_substitute_inherits_the_slot_when_the_tactics_are_rebuilt() -> TestResult {
    let (mut s, sai) = com_armador()?;
    s.match_step(MatchStepUntil::Minutes(5))?;
    let lado = lado_de(&s)?;
    let entra = estado(&s)?.times[lado].banco.last().ok_or("sem banco")?.id;
    comando(
        &mut s,
        dto::LiveCommandDto::Substituir {
            out_id: sai.0,
            in_id: entra.0,
        },
    )?;
    comando(
        &mut s,
        dto::LiveCommandDto::Postura {
            posture: dto::PostureDto::Ofensiva,
        },
    )?;
    let e = escalacao(&s)?;
    assert_eq!(e.posture, Posture::Ofensiva);
    assert!(e.starters.iter().all(|slot| slot.jogador != sai));
    let slot = e.starters.iter().find(|slot| slot.jogador == entra);
    assert_eq!(
        slot.ok_or("sem vaga")?.funcao,
        uaifoot_core::rules::Funcao::Armador
    );
    assert_eq!(e.takers.falta, Some(entra));
    assert_eq!(estado(&s)?.times[lado].tatica.falta, Some(entra));
    s.pular_partida()?;
    let reproduzida = replay(uaifoot_save::decode(&s.save()?)?)?;
    assert_eq!(reproduzida.content_hash()?, s.content_hash()?);
    Ok(())
}

#[test]
fn session_live_formation_keeps_sacrifice_talk_roles_and_styles() -> TestResult {
    let (mut s, armador) = com_armador()?;
    ate_o_intervalo(&mut s)?;
    let lado = lado_de(&s)?;
    let em_campo = estado(&s)?.times[lado].jogadores.len();
    // com um a menos e um lesionado no sacrificio
    let mut ferido = PlayerId(0);
    forcar(&mut s, |e| {
        let time = &mut e.times[lado];
        let i = time.jogadores.iter().rposition(|j| j.id != armador);
        if let Some(i) = i {
            time.jogadores.remove(i);
        }
        if let Some(j) = time.jogadores.iter_mut().rfind(|j| j.id != armador) {
            ferido = j.id;
        }
    })?;
    let mut sao = GameSession::from_sim_state(s.sim_state().clone());
    forcar(&mut s, |e| {
        if let Some(j) = e.times[lado].jogadores.iter_mut().find(|j| j.id == ferido) {
            j.no_sacrificio = true;
        }
    })?;
    let mut calado = GameSession::from_sim_state(s.sim_state().clone());
    comando(
        &mut s,
        dto::LiveCommandDto::Prelecao {
            talk: dto::TeamTalkDto::Elogiar,
        },
    )?;
    let forcas = |s: &GameSession| -> Result<BTreeMap<PlayerId, u32>, Box<dyn Error>> {
        let t = &estado(s)?.times[lado];
        Ok(t.jogadores.iter().map(|j| (j.id, j.forca)).collect())
    };
    let nova = outra_formacao(&s)?;
    for sessao in [&mut s, &mut calado, &mut sao] {
        comando(sessao, nova.clone())?;
    }
    let (falado, mudo, inteiro) = (forcas(&s)?, forcas(&calado)?, forcas(&sao)?);
    assert_eq!(falado.len(), em_campo - 1);
    assert_eq!(mudo[&ferido], inteiro[&ferido] * 6_000 / 10_000);
    let dia = s.dia_aberto().ok_or("sem dia")?;
    let mut ouvidas = 0;
    for evento in dia.jogos.iter().flat_map(|j| &j.eventos) {
        if let GameEventKind::PrelecaoOuvida { lance, reacao } = evento
            && let Some(&depois) = falado.get(&lance.jogador)
        {
            let antes = mudo[&lance.jogador];
            assert!(match reacao {
                Reacao::Animado => depois > antes,
                Reacao::Indiferente => depois == antes,
                Reacao::Abalado => depois < antes,
            });
            ouvidas += 1;
        }
    }
    assert_eq!(ouvidas, em_campo - 1);
    let e = escalacao(&s)?;
    assert_eq!(e.styles, [PlayStyle::ToqueCurto]);
    assert_eq!(e.starters.len(), em_campo - 1);
    let slot = e.starters.iter().find(|slot| slot.jogador == armador);
    assert_eq!(
        slot.ok_or("sem vaga")?.funcao,
        uaifoot_core::rules::Funcao::Armador
    );
    assert_eq!(e.takers.falta, Some(armador));
    let celulas: std::collections::BTreeSet<_> = e.starters.iter().map(|s| s.celula).collect();
    assert_eq!(celulas.len(), em_campo - 1);
    Ok(())
}

#[test]
fn session_live_injury_view_says_whether_a_substitution_still_fits() -> TestResult {
    let (_, mut s, lesionado) = em_lesao()?;
    let lado = lado_de(&s)?;
    let cabe = |s: &GameSession| -> Result<bool, Box<dyn Error>> {
        let live = crate::views::match_live::match_live_dto(Some(s))?.ok_or("sem rodada")?;
        let time = live.user_team.ok_or("sem time")?;
        Ok(time.injury.ok_or("sem lesao")?.can_substitute)
    };
    assert!(cabe(&s)?);
    let original = s.sim_state().clone();
    forcar(&mut s, |e| e.times[lado].trocas_feitas = e.max_trocas())?;
    assert!(!cabe(&s)?);
    // no primeiro minuto da prorrogacao a pausa livre ja tera passado
    for (sobra, esperado) in [(0, false), (1, true)] {
        let mut s = GameSession::from_sim_state(original.clone());
        forcar(&mut s, |e| {
            e.fase = uaifoot_core::MatchPhase::ExtraFirstHalf;
            e.minuto_do_tempo = 0;
            e.times[lado].trocas_feitas = 0;
            e.times[lado].paradas_usadas = e.max_paradas() - sobra;
        })?;
        assert_eq!(cabe(&s)?, esperado, "sobra {sobra}");
    }
    let mut s = GameSession::from_sim_state(original);
    comando(
        &mut s,
        dto::LiveCommandDto::SairSemReposicao {
            player_id: lesionado.0,
        },
    )?;
    s.match_step(MatchStepUntil::Minutes(1))?;
    let presente = estado(&s).is_ok_and(|e| {
        let time = &e.times[lado];
        time.jogadores.iter().any(|j| j.id == lesionado)
    });
    assert!(!presente);
    Ok(())
}

/// Story 20.3: o Classico e identico ao jogo sem preset; o Desafiador muda o
/// conjunto de regras e pesa mais na fadiga e nas lesoes.
#[test]
fn presets_de_dificuldade() -> TestResult {
    let (pack, _) = crate::build_pack(&sample_files()?)?;
    let opcoes = || FixedSaveOptions {
        pack_id: String::new(),
        seed: 3,
        modo: ModoJogo::Livre,
        selecao_alvo: None,
    };
    let novo = |p| new_game_com_dificuldade(&pack, 3, opcoes(), "padrao", ficha_de_referencia(), p);
    let base = new_game_com_ficha(&pack, 3, opcoes(), "padrao", ficha_de_referencia())?;
    let classico = novo(DifficultyPreset::Classico)?;
    assert_eq!(classico.content_hash()?, base.content_hash()?);

    let duro = novo(DifficultyPreset::Desafiador)?;
    let (w0, w1) = (&base.sim_state().world, &duro.sim_state().world);
    assert_ne!(w0.regras, w1.regras);
    assert!(w1.queda_condicao(90, 50) > w0.queda_condicao(90, 50));
    assert!(w1.dias_de_lesao(10) > w0.dias_de_lesao(10));
    assert_eq!(w1.dias_de_lesao(0), 0);
    let (c0, c1) = (w0.regras_carreira()?, w1.regras_carreira()?);
    assert!(c1.confianca.derrota_diretoria < c0.confianca.derrota_diretoria);
    assert!(c1.ia.espera_proposta_dias < c0.ia.espera_proposta_dias);

    // o personalizado neutro e o classico
    let neutro = novo(DifficultyPreset::Personalizado(Dificuldade::default()))?;
    assert_eq!(neutro.content_hash()?, base.content_hash()?);
    Ok(())
}

/// O desfazer de `no_lugar` com o log ja com entradas: a escalacao recusada no
/// pre-jogo (pela copia), um erro no meio do dia (pelo replay de `reaplicar`)
/// e o replay que nao fecha (volta ao ultimo save) nunca mudam o estado pela
/// metade.
#[test]
fn erro_com_log_cheio_devolve_o_estado_de_antes() -> TestResult {
    let (mut s, _) = em_pre_jogo(42)?;
    assert!(!s.replay_entries().is_empty() && s.base.is_some());
    let hash = s.content_hash()?;

    // escalacao com um titular do adversario: recusada, nada muda
    let lado = estado(&s)?.usuario.as_ref().ok_or("sem usuario")?.lado;
    let dia = s.dia_aberto().ok_or("sem dia")?;
    let clube = dia.inscritos[lado].clube;
    let mut escalacao = dia.inscritos[lado].tatica.clone().ok_or("sem XI")?;
    let alheio = dia.inscritos[1 - lado].tatica.as_ref().ok_or("sem XI")?;
    escalacao.starters[1].jogador = alheio.starters[1].jogador;
    let recusada = s.send(UserCommand::DefinirEscalacao { clube, escalacao });
    assert!(
        matches!(recusada, Err(EngineError::Core(_))),
        "{recusada:?}"
    );
    assert_eq!(s.content_hash()?, hash);

    // um dia comum que falha no meio: o replay do log devolve o de antes
    s.pular_partida()?;
    assert!(!s.replay_entries().is_empty());
    let hash = s.content_hash()?;
    let seed = s.state.opcoes_fixas.seed;
    let falhou = s.no_lugar(Desfazer::Replay, |world| {
        rodar(seed, world, &Stage::ALL[..2], &mut Vec::new())?;
        Err::<(), _>(EngineError::NoOpenMatch)
    });
    assert!(matches!(falhou, Err(EngineError::NoOpenMatch)));
    assert_eq!(s.content_hash()?, hash);
    // e a sessao segue: o proximo dia sai igual ao de uma sessao intocada
    let mut intocada = replay(uaifoot_save::decode(&s.save()?)?)?;
    s.advance()?;
    intocada.advance()?;
    assert_eq!(s.content_hash()?, intocada.content_hash()?);

    // o replay que nao fecha (entrada fora de ordem) volta ao ultimo save
    let save = s.estado_da_base()?;
    let ultimo_save = GameSession::from_sim_state(save).content_hash()?;
    let mut stamp = s.stamp();
    stamp.minuto = 99;
    let action = ReplayAction::Advance;
    s.log.entries.push(ReplayEntry { stamp, action });
    let perdido = s.no_lugar(Desfazer::Replay, |world| {
        rodar(seed, world, &Stage::ALL[..1], &mut Vec::new())?;
        Err::<(), _>(EngineError::NoOpenMatch)
    });
    assert!(matches!(perdido, Err(EngineError::DesfazerPeloSave(_))));
    assert_eq!(s.content_hash()?, ultimo_save);
    // a base fica: ela e o estado atual
    assert!(s.replay_entries().is_empty() && s.base.is_some());
    Ok(())
}

/// Secao 5: a camisa da partida. O usuario escolhe no pre-jogo, o adversario
/// foge dela pelas cores do pack, a escolha sobrevive a troca de escalacao e
/// ao replay, e nao muda com a bola rolando.
#[test]
fn pre_match_kit_choice_sets_both_kits_and_replays() -> TestResult {
    let (mut s, _) = em_pre_jogo(42)?;
    let lado = estado(&s)?.usuario.as_ref().ok_or("sem usuario")?.lado;
    let kits = |v: &dto::PreMatchDto| [v.home.kit.clone(), v.away.kit.clone()];
    let view = pre_jogo_view(&s)?;
    let [meu, rival] = {
        let [casa, fora] = kits(&view);
        if lado == 0 {
            [casa, fora]
        } else {
            [fora, casa]
        }
    };
    assert_eq!(meu.number, 1, "o usuario comeca com a camisa 1");
    let world = &s.sim_state().world;
    let inscritos = &s.dia_aberto().ok_or("sem dia")?.inscritos;
    let clube_rival = world.clubes.get(inscritos[1 - lado].clube)?;
    assert_eq!(
        rival.number,
        uaifoot_core::camisa_distinta(clube_rival, &meu.shirt)
    );
    assert!(
        meu.available >= 2,
        "o pack de exemplo tem ao menos duas camisas"
    );

    // camisa que o clube nao tem: recusada sem mudar nada
    let hash = s.content_hash()?;
    for numero in [0, meu.available + 1] {
        let fora = dto::apply_user_command_dto(
            &mut s,
            UserCommandDto::AoVivo {
                command: dto::LiveCommandDto::Camisa { number: numero },
            },
        );
        assert!(fora.is_err(), "camisa {numero}");
        assert_eq!(s.content_hash()?, hash);
    }

    dto::apply_user_command_dto(
        &mut s,
        UserCommandDto::AoVivo {
            command: dto::LiveCommandDto::Camisa { number: 2 },
        },
    )?;
    assert!(s.pre_jogo().is_some(), "a camisa nao tira do pre-jogo");
    let view = pre_jogo_view(&s)?;
    let [casa, fora] = kits(&view);
    let (meu, rival) = if lado == 0 {
        (casa, fora)
    } else {
        (fora, casa)
    };
    assert_eq!(meu.number, 2);
    let world = &s.sim_state().world;
    let clube_rival = world.clubes.get(inscritos_do(&s, 1 - lado)?)?;
    assert_eq!(
        rival.number,
        uaifoot_core::camisa_distinta(clube_rival, &meu.shirt)
    );
    // a rodada ao vivo mostra as mesmas camisas
    let live = ao_vivo_view(&s)?;
    assert_eq!([live.home_kit, live.away_kit], kits(&view));

    // reabrir o dia pela escalacao guarda a escolha
    dto::apply_user_command_dto(&mut s, UserCommandDto::AplicarEscalacaoAutomatica)?;
    assert_eq!(kits(&pre_jogo_view(&s)?), kits(&view));
    // o log reproduz a escolha (com o dia aberto nao ha save)
    let base = s.replay_log()?.base.ok_or("log sem base")?;
    let refeita = reaplicar(base, None, s.replay_entries().to_vec())?;
    assert_eq!(refeita.content_hash()?, s.content_hash()?);

    // com a bola rolando, nao se troca mais
    s.iniciar_partida()?;
    let tarde = ao_vivo(&mut s, ComandoAoVivo::Camisa(1));
    assert!(tarde.is_err());
    assert_eq!(ao_vivo_view(&s)?.home_kit, kits(&view)[0]);
    Ok(())
}

fn inscritos_do(s: &GameSession, lado: usize) -> Result<ClubId, Box<dyn Error>> {
    Ok(s.dia_aberto().ok_or("sem dia")?.inscritos[lado].clube)
}

#[path = "session_fila_tests.rs"]
mod fila;
