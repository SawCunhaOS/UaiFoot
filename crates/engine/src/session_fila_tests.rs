//! K1, K2 e V2: a fila de trocas ao vivo, o penalti a favor e os avisos
//! classificados.

use uaifoot_core::rules::Position;
use uaifoot_core::{CoreError, GameEventKind, Lance};

use super::*;
use crate::dto::LiveAlertKindDto;

fn erro_de_acao(r: Result<(), EngineError>) -> Option<&'static str> {
    match r {
        Err(EngineError::Core(CoreError::AcaoInvalida { motivo })) => Some(motivo),
        _ => None,
    }
}

fn marcar_parada(s: &mut GameSession, parada: bool) -> TestResult {
    forcar(s, |e| {
        if let Some(u) = e.usuario.as_mut() {
            u.bola_parada = parada;
        }
    })
}

/// Um jogo com a bola rolando, sem bola parada agora, e uma troca de linha
/// valida (sai, entra).
fn rolando() -> Result<(GameSession, PlayerId, PlayerId), Box<dyn Error>> {
    let (mut s, _) = em_pre_jogo(42)?;
    s.match_step(MatchStepUntil::Minutes(3))?;
    marcar_parada(&mut s, false)?;
    let lado = lado_de(&s)?;
    let time = &estado(&s)?.times[lado];
    let sai = time
        .jogadores
        .iter()
        .rfind(|j| j.posicao != Position::Gol)
        .ok_or("sem titular")?
        .id;
    let entra = reserva_para(&s, time, sai)?;
    Ok((s, sai, entra))
}

fn em_campo(s: &GameSession, id: PlayerId) -> Result<bool, Box<dyn Error>> {
    let lado = lado_de(s)?;
    Ok(estado(s)?.times[lado].jogadores.iter().any(|j| j.id == id))
}

fn fila(s: &GameSession) -> Result<Vec<(PlayerId, PlayerId)>, Box<dyn Error>> {
    Ok(estado(s)?
        .usuario
        .as_ref()
        .ok_or("sem usuario")?
        .fila
        .clone())
}

#[test]
fn fila_entra_so_na_proxima_bola_parada() -> TestResult {
    let (mut s, sai, entra) = rolando()?;
    ao_vivo(&mut s, ComandoAoVivo::EnfileirarTroca { sai, entra })?;
    assert_eq!(fila(&s)?, vec![(sai, entra)]);
    assert!(em_campo(&s, sai)?, "na fila, ainda nao trocou");
    for _ in 0..60 {
        if fila(&s)?.is_empty() {
            break;
        }
        assert!(em_campo(&s, sai)?);
        let parada = uaifoot_core::bola_parada(estado(&s)?);
        s.match_step(MatchStepUntil::Minutes(1))?;
        // com a bola parada antes do passo, a fila entra nele; sem, espera
        assert_eq!(fila(&s)?.is_empty(), parada);
    }
    assert!(fila(&s)?.is_empty(), "a bola parou em 60 minutos");
    assert!(!em_campo(&s, sai)? && em_campo(&s, entra)?);
    s.pular_partida()?;
    let reproduzida = replay(uaifoot_save::decode(&s.save()?)?)?;
    assert_eq!(reproduzida.content_hash()?, s.content_hash()?);
    Ok(())
}

#[test]
fn fila_desfaz_antes_de_entrar() -> TestResult {
    let (mut s, sai, entra) = rolando()?;
    ao_vivo(&mut s, ComandoAoVivo::EnfileirarTroca { sai, entra })?;
    ao_vivo(&mut s, ComandoAoVivo::DesfazerTroca { sai })?;
    assert!(fila(&s)?.is_empty());
    assert_eq!(
        erro_de_acao(ao_vivo(&mut s, ComandoAoVivo::DesfazerTroca { sai })),
        Some("a troca nao esta na fila")
    );
    marcar_parada(&mut s, true)?;
    s.match_step(MatchStepUntil::Minutes(1))?;
    assert!(em_campo(&s, sai)?, "desfeita, nao entra");
    marcar_parada(&mut s, false)?;
    // o mesmo jogador nao entra duas vezes na fila
    ao_vivo(&mut s, ComandoAoVivo::EnfileirarTroca { sai, entra })?;
    assert_eq!(
        erro_de_acao(ao_vivo(
            &mut s,
            ComandoAoVivo::EnfileirarTroca { sai, entra }
        )),
        Some("o jogador ja esta na fila de trocas")
    );
    Ok(())
}

#[test]
fn fila_respeita_o_limite_de_trocas() -> TestResult {
    let (mut s, sai, entra) = rolando()?;
    let lado = lado_de(&s)?;
    let max = estado(&s)?.max_trocas();
    forcar(&mut s, |e| e.times[lado].trocas_feitas = max - 1)?;
    ao_vivo(&mut s, ComandoAoVivo::EnfileirarTroca { sai, entra })?;
    let time = &estado(&s)?.times[lado];
    let outro = time
        .jogadores
        .iter()
        .find(|j| j.posicao != Position::Gol && j.id != sai)
        .ok_or("sem titular")?
        .id;
    let world = &s.sim_state().world;
    let reserva = time
        .banco
        .iter()
        .find(|r| {
            r.id != entra
                && world
                    .jogadores
                    .get(r.id)
                    .is_ok_and(|p| !uaifoot_core::eh_goleiro(p))
        })
        .ok_or("sem reserva de linha")?
        .id;
    // somada a da fila, a segunda passaria do limite
    let r = ao_vivo(
        &mut s,
        ComandoAoVivo::EnfileirarTroca {
            sai: outro,
            entra: reserva,
        },
    );
    assert!(
        matches!(r, Err(EngineError::Core(CoreError::SubLimitReached))),
        "{r:?}"
    );
    assert_eq!(fila(&s)?.len(), 1);
    Ok(())
}

#[test]
fn fila_respeita_as_janelas() -> TestResult {
    let (mut s, sai, entra) = rolando()?;
    let lado = lado_de(&s)?;
    let paradas = estado(&s)?.max_paradas();
    forcar(&mut s, |e| {
        e.times[lado].paradas_usadas = paradas;
        e.times[lado].parada_aberta = false;
    })?;
    let r = ao_vivo(&mut s, ComandoAoVivo::EnfileirarTroca { sai, entra });
    assert!(matches!(
        r,
        Err(EngineError::Core(CoreError::SubLimitReached))
    ));
    assert!(fila(&s)?.is_empty());
    Ok(())
}

#[test]
fn fila_nunca_deixa_o_time_sem_goleiro() -> TestResult {
    let (mut s, _, _) = rolando()?;
    let lado = lado_de(&s)?;
    let time = estado(&s)?.times[lado].clone();
    let goleiro = time
        .jogadores
        .iter()
        .find(|j| j.posicao == Position::Gol)
        .ok_or("sem goleiro")?
        .id;
    let world = &s.sim_state().world;
    let linha = time
        .banco
        .iter()
        .find(|r| {
            world
                .jogadores
                .get(r.id)
                .is_ok_and(|p| !uaifoot_core::eh_goleiro(p))
        })
        .ok_or("sem reserva de linha")?
        .id;
    let reserva_do_gol = reserva_para(&s, &time, goleiro)?;
    // linha no gol com goleiro no banco: trava
    assert_eq!(
        erro_de_acao(ao_vivo(
            &mut s,
            ComandoAoVivo::EnfileirarTroca {
                sai: goleiro,
                entra: linha,
            },
        )),
        Some("jogador de linha no gol com goleiro disponivel")
    );
    ao_vivo(
        &mut s,
        ComandoAoVivo::EnfileirarTroca {
            sai: goleiro,
            entra: reserva_do_gol,
        },
    )?;
    assert_eq!(fila(&s)?, vec![(goleiro, reserva_do_gol)]);
    Ok(())
}

#[test]
fn expulso_o_goleiro_o_reserva_do_gol_entra_pela_fila() -> TestResult {
    let (mut s, _, _) = rolando()?;
    let lado = lado_de(&s)?;
    let world = s.sim_state().world.clone();
    let seed = s.sim_state().opcoes_fixas.seed;
    let goleiro = estado(&s)?.times[lado]
        .jogadores
        .iter()
        .find(|j| j.posicao == Position::Gol)
        .ok_or("sem goleiro")?
        .id;
    // o goleiro sai de campo, como num vermelho
    forcar(&mut s, |e| {
        e.times[lado].jogadores.retain(|j| j.id != goleiro)
    })?;
    let opcoes = uaifoot_core::reorganizar_na_expulsao(&world, seed, estado(&s)?, lado, goleiro);
    assert_eq!(opcoes.len(), 3);
    let (sai, entra, sugerida) = opcoes
        .iter()
        .find_map(|o| match o.reorganizacao {
            uaifoot_core::Reorganizacao::Recompor { sai, entra } => Some((sai, entra, o.sugerida)),
            _ => None,
        })
        .ok_or("sem recompor")?;
    assert!(sugerida, "recompor o gol e a sugestao");
    assert!(uaifoot_core::eh_goleiro(world.jogadores.get(entra)?));
    ao_vivo(&mut s, ComandoAoVivo::EnfileirarTroca { sai, entra })?;
    marcar_parada(&mut s, true)?;
    s.match_step(MatchStepUntil::Minutes(1))?;
    let no_gol = estado(&s)?.times[lado]
        .jogadores
        .iter()
        .any(|j| j.id == entra && j.posicao == Position::Gol);
    assert!(no_gol);
    Ok(())
}

/// O primeiro penalti a favor do usuario, parado antes da cobranca.
fn em_penalti() -> Result<(GameSession, PlayerId), Box<dyn Error>> {
    for seed in 0..60 {
        let (mut s, _) = em_pre_jogo(seed)?;
        loop {
            match s.match_step(MatchStepUntil::End)? {
                MatchStepOutcome::Pausa {
                    motivo: MatchPause::Penalti { batedor },
                    ..
                } => return Ok((s, batedor)),
                MatchStepOutcome::Pausa { .. } => {}
                MatchStepOutcome::Fechado(_) => break,
            }
        }
    }
    Err("nenhum penalti a favor em 60 jogos".into())
}

#[test]
fn penalti_a_favor_pausa_e_bate_quem_o_tecnico_escolher() -> TestResult {
    let (mut s, padrao) = em_penalti()?;
    let passos = s.dia_aberto().ok_or("sem dia")?.passos;
    let live = crate::views::match_live::match_live_dto(Some(&s))?.ok_or("sem rodada")?;
    let time = live.user_team.ok_or("sem time")?;
    let penalti = time.penalty.ok_or("sem penalti na view")?;
    assert_eq!(penalti.taker_id, padrao.0);
    assert!(!time.can_intervene);
    let outro = penalti
        .takers
        .iter()
        .map(|t| PlayerId(t.player_id))
        .find(|&id| id != padrao)
        .ok_or("so um batedor")?;
    assert_eq!(
        erro_de_acao(ao_vivo(&mut s, ComandoAoVivo::Postura(Posture::Defensiva))),
        Some("ha um penalti a cobrar: escolha quem bate")
    );
    ao_vivo(&mut s, ComandoAoVivo::Batedor { jogador: outro })?;
    let antes = s
        .dia_aberto()
        .and_then(|d| d.jogos.iter().find(|j| j.partida == d.partida))
        .map_or(0, |j| j.eventos.len());
    // o proximo passo cobra, sem parar de novo
    let feito = s.match_step(MatchStepUntil::Minutes(1))?;
    assert!(!matches!(
        feito,
        MatchStepOutcome::Pausa {
            motivo: MatchPause::Penalti { .. },
            ..
        }
    ));
    let dia = s.dia_aberto().ok_or("sem dia")?;
    assert_eq!(dia.passos, passos + 1);
    let jogo = dia
        .jogos
        .iter()
        .find(|j| j.partida == dia.partida)
        .ok_or("sem jogo")?;
    let bateu = jogo.eventos[antes..].iter().any(
        |e| matches!(e, GameEventKind::PenaltiMarcado(Lance { jogador, .. }) if *jogador == outro),
    );
    assert!(bateu, "bate o escolhido");
    s.pular_partida()?;
    let reproduzida = replay(uaifoot_save::decode(&s.save()?)?)?;
    assert_eq!(reproduzida.content_hash()?, s.content_hash()?);
    Ok(())
}

/// Outra partida do dia aberto que conta nos avisos de `partida`: da mesma
/// competicao ou, num amistoso, qualquer uma.
fn outro_da_competicao(
    world: &World,
    partida: uaifoot_core::MatchId,
) -> Option<uaifoot_core::MatchId> {
    let competicao = world.partidas.get(partida).ok()?.fase.map(|f| f.competicao);
    world
        .dia_aberto
        .as_ref()?
        .jogos
        .iter()
        .map(|j| j.partida)
        .find(|&id| {
            id != partida
                && world.partidas.get(id).is_ok_and(|f| {
                    competicao.is_none() || f.fase.map(|x| x.competicao) == competicao
                })
        })
}

#[test]
fn avisos_ao_vivo_sao_classificados() -> TestResult {
    let (mut s, _) = em_rodada(42)?;
    s.match_step(MatchStepUntil::Minutes(5))?;
    let lado = lado_de(&s)?;
    let time = &estado(&s)?.times[lado];
    let clube = time.clube;
    let ids: Vec<PlayerId> = time
        .jogadores
        .iter()
        .skip(1)
        .take(3)
        .map(|j| j.id)
        .collect();
    let [a, b, c] = ids[..] else {
        return Err("sem titulares".into());
    };
    let partida = s.dia_aberto().ok_or("sem dia")?.partida;
    let outro = outro_da_competicao(&s.state.world, partida).ok_or("sem outro jogo")?;
    assert_eq!(
        s.state.world.partidas.get(partida)?.fase,
        None,
        "amistoso: todos contam"
    );
    let fixture = s.state.world.partidas.get(outro)?.clone();
    let autor = s.state.world.clubes.get(fixture.mandante)?.profissionais[0];
    let lance = |clube, jogador, partida| Lance {
        partida,
        clube,
        jogador,
        minuto: 4,
        acrescimo: 0,
    };
    let dia = s.state.world.dia_aberto.as_mut().ok_or("sem dia")?;
    for jogo in &mut dia.jogos {
        if jogo.partida == partida {
            // amarelo para `a`, atendimento de `b` e `c` exausto
            jogo.eventos
                .push(GameEventKind::CartaoAmarelo(lance(clube, a, partida)));
            jogo.eventos
                .push(GameEventKind::AtendimentoMedico(lance(clube, b, partida)));
            let e = jogo.estado.as_mut().ok_or("sem estado")?;
            e.atuacoes
                .entry(a)
                .or_insert_with(|| uaifoot_core::Atuacao::nova(a))
                .amarelos = 1;
            e.atuacoes
                .entry(c)
                .or_insert_with(|| uaifoot_core::Atuacao::nova(c))
                .minutos = 250;
        } else if jogo.partida == outro {
            jogo.eventos.push(GameEventKind::GolMarcado(lance(
                fixture.mandante,
                autor,
                outro,
            )));
        }
    }
    let live = crate::views::match_live::match_live_dto(Some(&s))?.ok_or("sem rodada")?;
    let de = |kind: LiveAlertKindDto, id: PlayerId| {
        live.alerts
            .iter()
            .find(|x| x.kind == kind && x.player_id == Some(id.0))
    };
    let amarelo = de(LiveAlertKindDto::Booked, a).ok_or("sem amarelo")?;
    assert!(amarelo.yellows >= Some(1) && amarelo.can_swap);
    assert!(de(LiveAlertKindDto::Knock, b).is_some(), "lesao leve");
    let fisico = de(LiveAlertKindDto::Physical, c).ok_or("sem cansaco")?;
    assert!(fisico.condition.is_some());
    // o placar e o de logo depois do gol injetado (o ultimo daquele jogo)
    let gol = live
        .alerts
        .iter()
        .rfind(|x| x.kind == LiveAlertKindDto::OtherGoal && x.player_id == Some(autor.0))
        .ok_or("sem gol de outro jogo")?;
    assert!(gol.home_goals >= Some(1) && gol.home_name.is_some());
    let mut chaves: Vec<_> = live.alerts.iter().map(|x| x.key.clone()).collect();
    chaves.sort();
    chaves.dedup();
    assert_eq!(chaves.len(), live.alerts.len());
    assert!(live.alerts.windows(2).all(|w| w[0].minute <= w[1].minute));
    Ok(())
}

#[test]
fn previa_tatica_ao_vivo_mostra_a_forca_antes_e_depois() -> TestResult {
    let (s, _, _) = rolando()?;
    let hash = s.content_hash()?;
    let ataque = dto::LiveCommandDto::Postura {
        posture: dto::PostureDto::TudoAoAtaque,
    };
    let previa = crate::views::tactics::live_tactic_preview(&s, &[ataque])?.ok_or("sem previa")?;
    assert!(previa.attack.after > previa.attack.before, "{previa:?}");
    assert!(previa.defense.after < previa.defense.before, "{previa:?}");
    assert_eq!(s.content_hash()?, hash, "so ensaia");
    Ok(())
}

/// Bug 2 (16/12): respondida a lesao, a gaveta travava ate o proximo minuto
/// ("avance o minuto"), embora a fila so entre na bola parada seguinte.
#[test]
fn fila_cabe_depois_da_lesao_respondida() -> TestResult {
    let (_, mut s, lesionado) = em_lesao()?;
    ao_vivo(
        &mut s,
        ComandoAoVivo::SeguirNoSacrificio { jogador: lesionado },
    )?;
    let live = crate::views::match_live::match_live_dto(Some(&s))?.ok_or("sem rodada")?;
    assert!(live.user_team.ok_or("sem time")?.can_queue);
    let lado = lado_de(&s)?;
    let time = &estado(&s)?.times[lado];
    let sai = time
        .jogadores
        .iter()
        .rfind(|j| j.posicao != Position::Gol && j.id != lesionado)
        .ok_or("sem titular")?
        .id;
    let entra = reserva_para(&s, time, sai)?;
    ao_vivo(&mut s, ComandoAoVivo::EnfileirarTroca { sai, entra })?;
    for _ in 0..60 {
        if fila(&s)?.is_empty() {
            break;
        }
        s.match_step(MatchStepUntil::Minutes(1))?;
    }
    assert!(em_campo(&s, entra)?, "a troca da fila entrou");
    Ok(())
}

/// Bug 2: com o penalti a cobrar a fila tambem cabe (so a tatica espera).
#[test]
fn fila_cabe_com_o_penalti_a_cobrar() -> TestResult {
    let (mut s, batedor) = em_penalti()?;
    let lado = lado_de(&s)?;
    let time = &estado(&s)?.times[lado];
    let sai = time
        .jogadores
        .iter()
        .rfind(|j| j.posicao != Position::Gol && j.id != batedor)
        .ok_or("sem titular")?
        .id;
    let entra = reserva_para(&s, time, sai)?;
    ao_vivo(&mut s, ComandoAoVivo::EnfileirarTroca { sai, entra })?;
    assert_eq!(fila(&s)?, vec![(sai, entra)]);
    ao_vivo(&mut s, ComandoAoVivo::DesfazerTroca { sai })?;
    assert!(fila(&s)?.is_empty());
    Ok(())
}

/// Bug 3 (16/12): o expulso sumia da lista do time. Ele fica, sem vaga e
/// marcado como expulso, e nao conta como reserva.
#[test]
fn expulso_fica_na_lista_marcado() -> TestResult {
    let (mut s, sai, _) = rolando()?;
    let lado = lado_de(&s)?;
    forcar(&mut s, |e| {
        e.times[lado].jogadores.retain(|j| j.id != sai);
        if let Some(a) = e.atuacoes.get_mut(&sai) {
            a.vermelho = true;
        }
    })?;
    let live = crate::views::match_live::match_live_dto(Some(&s))?.ok_or("sem rodada")?;
    let time = live.user_team.ok_or("sem time")?;
    let expulso = time
        .players
        .iter()
        .find(|x| x.player.id == sai.0)
        .ok_or("o expulso sumiu da lista")?;
    assert_eq!(expulso.left, Some(crate::dto::LiveLeftDto::SentOff));
    assert!(expulso.player.slot.is_none());
    Ok(())
}

/// Bug 4 (16/12): com um expulso, mudar a formacao ao vivo era recusado. A
/// formacao nova vale para os 10 que ficaram, sem gastar janela.
#[test]
fn expulso_a_formacao_muda_com_dez() -> TestResult {
    let (mut s, sai, _) = rolando()?;
    let lado = lado_de(&s)?;
    forcar(&mut s, |e| {
        e.times[lado].jogadores.retain(|j| j.id != sai);
        if let Some(a) = e.atuacoes.get_mut(&sai) {
            a.vermelho = true;
        }
    })?;
    let live = crate::views::match_live::match_live_dto(Some(&s))?.ok_or("sem rodada")?;
    let time = live.user_team.ok_or("sem time")?;
    let nova = time
        .formations
        .iter()
        .find(|f| **f != time.formation_id)
        .ok_or("uma formacao so")?
        .clone();
    let janelas = time.substitutions.windows_used;
    let comando = dto::comando_no_dia(
        s.dia_aberto(),
        crate::dto::LiveCommandDto::Formacao {
            formation_id: nova.clone(),
        },
    )?;
    s.send(UserCommand::AoVivo(comando))?;
    let live = crate::views::match_live::match_live_dto(Some(&s))?.ok_or("sem rodada")?;
    let time = live.user_team.ok_or("sem time")?;
    assert_eq!(time.formation_id, nova);
    assert_eq!(time.substitutions.windows_used, janelas);
    let em_campo: Vec<_> = time
        .players
        .iter()
        .filter(|x| x.player.slot.is_some())
        .collect();
    assert_eq!(em_campo.len(), 10);
    assert!(em_campo.iter().all(|x| x.player.id != sai.0));
    s.match_step(MatchStepUntil::Minutes(5))?;
    Ok(())
}

/// Bug 5 (16/12): ao vivo nao havia como trocar um jogador por outro na
/// posicao. O reserva entra pela fila na vaga de quem sai; dois titulares
/// trocam de vaga sem gastar troca nem janela.
#[test]
fn troca_na_posicao_pela_fila_e_entre_titulares() -> TestResult {
    let (mut s, sai, entra) = rolando()?;
    let lado = lado_de(&s)?;
    let vaga = |s: &GameSession, id| -> Result<Position, Box<dyn Error>> {
        Ok(estado(s)?.times[lado]
            .jogadores
            .iter()
            .find(|j| j.id == id)
            .ok_or("fora de campo")?
            .posicao)
    };
    let posicao_de_quem_sai = vaga(&s, sai)?;
    let comando = dto::comando_no_dia(
        s.dia_aberto(),
        crate::dto::LiveCommandDto::EnfileirarTroca {
            out_id: sai.0,
            in_id: entra.0,
        },
    )?;
    s.send(UserCommand::AoVivo(comando))?;
    assert_eq!(fila(&s)?, vec![(sai, entra)]);
    marcar_parada(&mut s, true)?;
    s.match_step(MatchStepUntil::Minutes(1))?;
    assert_eq!(vaga(&s, entra)?, posicao_de_quem_sai);

    // titular com titular: as vagas trocam e as trocas e janelas ficam
    let time = &estado(&s)?.times[lado];
    let (usadas, janelas) = (time.trocas_feitas, time.paradas_usadas);
    let linha: Vec<_> = time
        .jogadores
        .iter()
        .filter(|j| j.posicao != Position::Gol)
        .collect();
    let a = linha.first().ok_or("sem linha")?;
    let b = linha
        .iter()
        .find(|j| j.posicao != a.posicao)
        .ok_or("todos na mesma posicao")?;
    let (a, pa, b, pb) = (a.id, a.posicao, b.id, b.posicao);
    let comando = dto::comando_no_dia(
        s.dia_aberto(),
        crate::dto::LiveCommandDto::TrocarPosicoes {
            a_id: a.0,
            b_id: b.0,
        },
    )?;
    s.send(UserCommand::AoVivo(comando))?;
    assert_eq!((vaga(&s, a)?, vaga(&s, b)?), (pb, pa));
    let time = &estado(&s)?.times[lado];
    assert_eq!((time.trocas_feitas, time.paradas_usadas), (usadas, janelas));
    s.match_step(MatchStepUntil::Minutes(3))?;
    assert_eq!((vaga(&s, a)?, vaga(&s, b)?), (pb, pa), "a troca dura");
    Ok(())
}

/// 4.3, item 4: a partida do usuario posta numa chave, como ida, volta ou
/// jogo unico.
fn na_chave(
    s: &mut GameSession,
    ida: MatchId,
    volta: Option<MatchId>,
) -> Result<uaifoot_core::FaseId, Box<dyn Error>> {
    let partida = s.dia_aberto().ok_or("sem dia")?.partida;
    let world = &mut s.state.world;
    let fase = uaifoot_core::FaseId {
        competicao: uaifoot_core::CompetitionId(0),
        fase: 0,
    };
    world.partidas.get_mut(partida)?.fase = Some(fase);
    let clubes = [ClubId(0), ClubId(1)];
    let confronto = uaifoot_core::competitions::Confronto {
        clubes,
        ida,
        volta,
        vencedor: None,
    };
    let outro = uaifoot_core::competitions::Confronto {
        ida: MatchId(u32::MAX - 1),
        volta: None,
        ..confronto
    };
    world.chaves.insert(
        fase,
        uaifoot_core::competitions::Chave {
            temporada: 2026,
            // 8 clubes: quartas (1), semi (2) e final (3)
            clubes: (0..8).map(ClubId).collect(),
            // a partida esta nas semis; as quartas sao de outros jogos
            rodadas: vec![vec![outro; 4], vec![confronto, outro]],
        },
    );
    Ok(fase)
}

#[test]
fn ao_vivo_mostra_a_volta_com_a_ida_e_o_agregado() -> TestResult {
    let (mut s, _) = em_pre_jogo(42)?;
    s.match_step(MatchStepUntil::Minutes(3))?;
    let partida = s.dia_aberto().ok_or("sem dia")?.partida;
    // a ida: uma partida qualquer de outra data, com o placar posto a mao
    let r = uaifoot_core::MatchResult {
        gols_mandante: 3,
        gols_visitante: 1,
        acrescimos: [0; 2],
        penaltis: None,
        vencedor_desempate: None,
    };
    let ida = s
        .sim_state()
        .world
        .partidas
        .iter()
        .find_map(|(id, _)| (id != partida).then_some(id))
        .ok_or("sem outra partida")?;
    s.state.world.partidas.get_mut(ida)?.resultado = Some(r);
    na_chave(&mut s, ida, Some(partida))?;
    forcar(&mut s, |e| {
        e.times[0].gols = 1;
        e.times[1].gols = 2;
    })?;
    let dia = s.dia_aberto().ok_or("sem dia")?;
    let k = crate::views::match_live::mata_mata(&s.sim_state().world, dia).ok_or("sem chave")?;
    assert_eq!((k.round, k.rounds_total), (2, 3));
    assert_eq!(k.leg, crate::dto::KnockoutLegDto::Second);
    assert!(k.decisive);
    // na volta o mandante e o visitante da ida
    let primeira = (r.gols_visitante, r.gols_mandante);
    assert_eq!(k.first_leg, Some(primeira));
    assert_eq!(k.aggregate, Some((primeira.0 + 1, primeira.1 + 2)));
    assert_eq!(ao_vivo_view(&s)?.knockout, Some(k));
    Ok(())
}

#[test]
fn ao_vivo_mostra_a_ida_e_o_jogo_unico() -> TestResult {
    let (mut s, _) = em_pre_jogo(42)?;
    let partida = s.dia_aberto().ok_or("sem dia")?.partida;
    na_chave(&mut s, partida, Some(MatchId(u32::MAX)))?;
    let k = ao_vivo_view(&s)?.knockout.ok_or("sem chave")?;
    assert_eq!(k.leg, crate::dto::KnockoutLegDto::First);
    assert!(!k.decisive && k.first_leg.is_none() && k.aggregate.is_none());
    na_chave(&mut s, partida, None)?;
    let k = ao_vivo_view(&s)?.knockout.ok_or("sem chave")?;
    assert_eq!(k.leg, crate::dto::KnockoutLegDto::Single);
    assert!(k.decisive);
    Ok(())
}

#[test]
fn liga_nao_tem_mata_mata_no_ao_vivo() -> TestResult {
    let (s, _) = em_pre_jogo(42)?;
    assert_eq!(ao_vivo_view(&s)?.knockout, None);
    assert_eq!(ao_vivo_view(&s)?.shootout, None);
    Ok(())
}

/// 4.3, itens 5 e 6: na disputa, a ordem pelo comando do host; cada passo e
/// uma cobranca, com batedor, goleiro e o desfecho no lance.
#[test]
fn disputa_ao_vivo_com_ordem_do_usuario_e_cobranca_a_cobranca() -> TestResult {
    let (mut s, _) = em_pre_jogo(42)?;
    s.match_step(MatchStepUntil::Minutes(3))?;
    forcar(&mut s, |e| {
        e.fase = uaifoot_core::MatchPhase::PenaltyShootout
    })?;
    let disputa = ao_vivo_view(&s)?.shootout.ok_or("sem disputa")?;
    assert!(disputa.can_reorder && disputa.kicks.is_empty());
    assert_eq!(disputa.score, (0, 0));
    let ultimo = disputa.user_order.last().ok_or("sem fila")?.player_id;
    comando(
        &mut s,
        dto::LiveCommandDto::OrdemDosBatedores {
            player_ids: vec![ultimo],
        },
    )?;
    let disputa = ao_vivo_view(&s)?.shootout.ok_or("sem disputa")?;
    assert_eq!(
        disputa.user_order.first().map(|t| t.player_id),
        Some(ultimo)
    );
    s.match_step(MatchStepUntil::Minutes(1))?;
    let live = ao_vivo_view(&s)?;
    let disputa = live.shootout.ok_or("sem disputa")?;
    assert_eq!(disputa.kicks.len(), 1, "um passo, uma cobranca");
    let chute = &disputa.kicks[0];
    let lance = live
        .events
        .iter()
        .rfind(|e| e.kind == "penaltyShootoutKick")
        .ok_or("sem lance")?;
    assert_eq!(lance.player_id, Some(chute.taker_id));
    assert_eq!(lance.other_id, Some(chute.keeper_id));
    assert_eq!(lance.shootout_outcome, Some(chute.outcome));
    Ok(())
}
