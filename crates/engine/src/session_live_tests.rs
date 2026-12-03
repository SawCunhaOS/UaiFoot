//! A partida ao vivo (Story 7.5).

use std::collections::BTreeMap;
use std::error::Error;

use uaifoot_core::{EventKind, PlayerId, Reacao, run_day};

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
        &default_systems(&partidas, &abertura, &virada, &carreira),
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
    let entra = time.banco.first().ok_or("sem banco")?.id;
    assert!(ao_vivo(&mut s, ComandoAoVivo::Substituir { sai, entra }).is_err());
    assert_eq!(
        (s.content_hash()?, s.replay_entries().len()),
        (hash, entradas)
    );
    let bytes = uaifoot_save::encode(&SaveFile::new(s.sim_state().clone(), "teste")?)?;
    assert!(load(&bytes).is_err(), "save com o dia aberto");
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
    assert!(ao_vivo(&mut s, fala.clone()).is_err(), "fora do intervalo");
    let solto = ComandoAoVivo::SeguirNoSacrificio {
        jogador: uaifoot_core::PlayerId(0),
    };
    assert!(ao_vivo(&mut s, solto).is_err(), "sem lesao pendente");
    s.match_step(MatchStepUntil::Minutes(10))?;
    let lado = estado(&s)?.usuario.as_ref().ok_or("sem usuario")?.lado;
    let time = &estado(&s)?.times[lado];
    let sai = time.jogadores.last().ok_or("sem titular")?.id;
    let entra = time.banco.first().ok_or("sem banco")?.id;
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
    assert!(ao_vivo(&mut s, volta).is_err());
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
    assert!(ao_vivo(&mut s, contraditorios).is_err());
    let sem_formacao = ComandoAoVivo::Tatica {
        formacao: FormationId("nao-existe".to_owned()),
        estilos: Vec::new(),
    };
    assert!(ao_vivo(&mut s, sem_formacao).is_err());
    ate_o_intervalo(&mut s)?;
    ao_vivo(&mut s, fala.clone())?;
    assert!(ao_vivo(&mut s, fala).is_err(), "so uma prelecao");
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
    assert!(ao_vivo(&mut s, outro.clone()).is_err());
    ao_vivo(
        &mut s,
        ComandoAoVivo::SeguirNoSacrificio { jogador: lesionado },
    )?;
    assert!(ao_vivo(&mut s, outro).is_err(), "minuto por rodar");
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
    let entra = estado(&s)?.times[lado].banco.first().ok_or("sem banco")?.id;
    let entradas = s.replay_entries().len();
    let invalida = ComandoAoVivo::Substituir {
        sai: lesionado,
        entra: lesionado,
    };
    assert!(ao_vivo(&mut s, invalida).is_err());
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
    let fim = dto::advance_step(&mut s)?;
    assert!(s.dia_aberto().is_none());
    assert_eq!((fim.match_id, s.sim_state().world.data), (None, amanha));

    // o comando `AvancarDia` fecha o dia
    let mut s = GameSession::from_sim_state(antes);
    dto::apply_user_command_dto(&mut s, UserCommandDto::AvancarDia)?;
    assert!(s.dia_aberto().is_none());
    assert_eq!(s.sim_state().world.data, amanha);
    Ok(())
}

#[test]
fn session_live_match_dto_step_maps_every_outcome() -> TestResult {
    let (mut s, antes) = em_pre_jogo(42)?;
    let um = dto::match_step(&mut s, MatchStepUntilDto::Minutes(1))?;
    assert_eq!(um, MatchStepOutcomeDto::Played);
    let mut intervalo = false;
    let fim = loop {
        match dto::match_step(&mut s, MatchStepUntilDto::End)? {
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
        match dto::match_step(&mut s, MatchStepUntilDto::End)? {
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
