//! A partida ao vivo (Story 7.5).

use std::collections::BTreeMap;
use std::error::Error;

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
    assert!(ao_vivo(&mut s, ComandoAoVivo::Postura(Posture::Ofensiva)).is_err());
    let tatica = ComandoAoVivo::Tatica {
        formacao: FormationId("4-4-2".to_owned()),
        estilos: Vec::new(),
    };
    assert!(ao_vivo(&mut s, tatica).is_err());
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
        let datas: Vec<_> = lado.form.results.iter().map(|r| &r.date).collect();
        assert!(datas.windows(2).all(|d| d[0] >= d[1]));
    }
    // o primeiro jogo da temporada nao tem historico
    assert!(view.home.form.results.is_empty() && view.away.form.results.is_empty());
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

    s.match_step(MatchStepUntil::Minutes(30))?;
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
    assert!(ao_vivo(&mut s, ComandoAoVivo::Substituir { sai, entra }).is_err());
    assert_eq!(s.content_hash()?, antes);
    Ok(())
}
