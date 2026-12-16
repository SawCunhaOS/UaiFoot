//! A matriz de bordas das Leis na partida.

use super::*;
use crate::match_sim::tests::{com_banco, input, world};
use crate::match_sim::var::Apito;
use crate::{ClubId, EventKind, MatchInput, SeedTree, SystemTag, step_minute};

type TestResult = Result<(), CoreError>;

const CASA: ClubId = ClubId(0);

/// Mandante e visitante com 11 titulares e `reservas` no banco (o primeiro,
/// goleiro).
fn jogo(reservas: u32) -> Result<(World, MatchState), CoreError> {
    let mut world = world()?;
    for clube in [CASA, ClubId(1)] {
        com_banco(&mut world, clube, reservas)?;
    }
    let state = MatchState::new(&world, &input(&world)?, 1)?;
    Ok((world, state))
}

fn titular(state: &MatchState, n: usize) -> PlayerId {
    state.times[0].jogadores[n].id
}

fn reserva(state: &MatchState, n: usize) -> PlayerId {
    state.times[0].banco[n].id
}

fn tipos(eventos: &[GameEventKind]) -> Vec<EventKind> {
    eventos.iter().map(|e| e.kind()).collect()
}

fn tem_goleiro(time: &Team) -> bool {
    time.jogadores.iter().any(|j| j.posicao == Position::Gol)
}

#[test]
fn second_yellow_sends_off_without_replacement() -> TestResult {
    let (world, mut state) = jogo(3)?;
    let alvo = titular(&state, 3);
    let mut eventos = Vec::new();
    state.cartao(&world, 1, 0, alvo, false, &mut eventos)?;
    assert_eq!(state.times[0].total(), 11);
    state.cartao(&world, 1, 0, alvo, false, &mut eventos)?;
    assert_eq!(
        tipos(&eventos),
        [
            EventKind::CartaoAmarelo,
            EventKind::CartaoAmarelo,
            EventKind::CartaoVermelho
        ]
    );
    assert_eq!(state.times[0].total(), 10);
    let atuacao = state.atuacoes[&alvo];
    assert_eq!((atuacao.amarelos, atuacao.vermelho), (2, true));
    let entra = reserva(&state, 1);
    assert!(matches!(
        state.substituir(&world, 1, 0, alvo, entra),
        Err(CoreError::IllegalSubstitution { .. })
    ));
    // jogar com menos enfraquece o time
    assert!(state.times[0].meio < state.times[1].meio * 105 / 100);
    Ok(())
}

#[test]
fn an_expelled_coach_hands_over_to_the_assistant() -> TestResult {
    let (_, mut state) = jogo(0)?;
    let mut eventos = Vec::new();
    state.cartao_comissao(0, false, &mut eventos);
    assert!(!state.times[0].auxiliar_no_comando);
    state.cartao_comissao(0, false, &mut eventos);
    state.cartao_comissao(0, true, &mut eventos);
    assert!(state.times[0].auxiliar_no_comando);
    assert_eq!(
        tipos(&eventos),
        [
            EventKind::CartaoComissao,
            EventKind::CartaoComissao,
            EventKind::CartaoComissao,
            EventKind::AuxiliarNoComando
        ]
    );
    let mut direto = Vec::new();
    state.cartao_comissao(1, true, &mut direto);
    assert_eq!(
        tipos(&direto),
        [EventKind::CartaoComissao, EventKind::AuxiliarNoComando]
    );
    Ok(())
}

#[test]
fn an_advantage_that_ends_in_a_goal_has_no_card() -> TestResult {
    let (world, state) = jogo(0)?;
    let faltoso = titular(&state, 2);
    let cartoes = |gol| -> Result<usize, CoreError> {
        let mut total = 0;
        for n in 0..200 {
            let mut state = state.clone();
            let mut rng = SeedTree::stream(n, SystemTag::Partida, 0, world.data, 0, None);
            let mut eventos = Vec::new();
            let mut apito = Apito::new(&state, 1);
            let faltoso = (0, faltoso);
            state.encerrar_vantagem(&world, 1, &mut rng, &mut apito, faltoso, gol, &mut eventos)?;
            total += eventos.len();
        }
        Ok(total)
    };
    assert_eq!(cartoes(true)?, 0);
    assert!(cartoes(false)? > 0);
    Ok(())
}

#[test]
fn a_treated_player_waits_one_minute_outside() -> TestResult {
    let (world, mut state) = jogo(0)?;
    let alvo = titular(&state, 4);
    let mut eventos = Vec::new();
    state.lesionar(&world, 1, 0, alvo, 0, &mut eventos)?;
    assert_eq!(tipos(&eventos), [EventKind::AtendimentoMedico]);
    let em_campo = |s: &MatchState| s.times[0].jogadores.iter().any(|j| j.id == alvo);
    assert!(!em_campo(&state));
    // fora ainda conta para o W.O.
    assert_eq!(state.times[0].total(), 11);
    step_minute(&world, &mut state, 1)?;
    assert!(!em_campo(&state));
    step_minute(&world, &mut state, 1)?;
    assert!(em_campo(&state));
    // o goleiro e atendido sem sair
    let goleiro = titular(&state, 0);
    state.lesionar(&world, 1, 0, goleiro, 0, &mut eventos)?;
    assert!(tem_goleiro(&state.times[0]));
    Ok(())
}

#[test]
fn overrunning_a_count_gives_the_restart_away() -> TestResult {
    let (_, mut state) = jogo(0)?;
    let (infrator, outro) = (titular(&state, 1), state.times[1].jogadores[1].id);
    for (reposicao, limite, premio) in [
        (Reposicao::Lateral, 5, EventKind::LateralRevertido),
        (Reposicao::TiroDeMeta, 5, EventKind::EscanteioConquistado),
        (
            Reposicao::GoleiroComABola,
            8,
            EventKind::EscanteioConquistado,
        ),
    ] {
        let mut eventos = Vec::new();
        state.contar_reposicao((0, reposicao), limite, infrator, outro, &mut eventos);
        assert!(eventos.is_empty(), "{reposicao:?}");
        state.contar_reposicao((0, reposicao), limite + 1, infrator, outro, &mut eventos);
        assert_eq!(tipos(&eventos), [EventKind::ContagemEstourada, premio]);
        let ganhou = eventos[1].lance().map(|l| l.clube);
        assert_eq!(ganhou, Some(ClubId(1)));
    }
    Ok(())
}

#[test]
fn a_slow_exit_keeps_the_substitute_out() -> TestResult {
    for (limite, atrasa) in [(0, true), (60, false)] {
        let (world, mut state) = jogo(3)?;
        state.leis.contagens.saida_troca_s = limite;
        let (sai, entra) = (titular(&state, 5), reserva(&state, 1));
        let eventos = state.substituir(&world, 1, 0, sai, entra)?;
        assert_eq!(state.times[0].fora.len(), usize::from(atrasa));
        assert_eq!(
            tipos(&eventos).contains(&EventKind::ContagemEstourada),
            atrasa
        );
        assert_eq!(state.times[0].total(), 11);
    }
    Ok(())
}

#[test]
fn five_substitutions_in_three_stoppages_with_a_free_interval() -> TestResult {
    let (world, mut state) = jogo(8)?;
    // sem atraso de saida, que nao e o assunto
    state.leis.contagens.saida_troca_s = 60;
    let trocar = |state: &mut MatchState| {
        let (sai, entra) = (titular(state, 10), reserva(state, 0));
        state.substituir(&world, 1, 0, sai, entra).map(drop)
    };
    // duas no mesmo minuto: uma parada
    trocar(&mut state)?;
    trocar(&mut state)?;
    assert_eq!(state.times[0].paradas_usadas, 1);
    for _ in 0..2 {
        state.times[0].parada_aberta = false;
        trocar(&mut state)?;
    }
    state.times[0].parada_aberta = false;
    assert_eq!(
        (state.times[0].trocas_feitas, state.times[0].paradas_usadas),
        (4, 3)
    );
    assert!(matches!(
        trocar(&mut state),
        Err(crate::CoreError::SubLimitReached)
    ));
    // o intervalo nao gasta parada
    state.fase = MatchPhase::Intervalo;
    trocar(&mut state)?;
    assert_eq!(state.times[0].paradas_usadas, 3);
    // sexta troca: nem no intervalo
    assert_eq!(trocar(&mut state), Err(CoreError::SubLimitReached));
    // a prorrogacao da mais uma troca e mais uma parada
    state.fase = MatchPhase::ExtraSecondHalf;
    assert_eq!((state.max_trocas(), state.max_paradas()), (6, 4));
    trocar(&mut state)?;
    assert_eq!(
        (state.times[0].trocas_feitas, state.times[0].paradas_usadas),
        (6, 4)
    );
    assert_eq!(trocar(&mut state), Err(CoreError::SubLimitReached));
    state.fase = MatchPhase::Intervalo;
    state.times[0].parada_aberta = false;
    // com a parada do intervalo contando, as Leis valem
    state.times[0].trocas_feitas = 0;
    state.leis.substituicoes.intervalo_conta_parada = true;
    assert!(matches!(
        trocar(&mut state),
        Err(crate::CoreError::SubLimitReached)
    ));

    let limites = [
        LimiteTrocas::Oficial,
        LimiteTrocas::AmistosoSelecao,
        LimiteTrocas::AmistosoSelecaoComAcordo,
    ];
    assert_eq!(limites.map(|l| max_trocas(&state.leis, l)), [5, 8, 11]);
    Ok(())
}

#[test]
fn nobody_is_substituted_in_a_penalty_shootout() -> TestResult {
    let (world, mut state) = jogo(3)?;
    state.fase = MatchPhase::PenaltyShootout;
    let (sai, entra) = (titular(&state, 5), reserva(&state, 1));
    assert!(matches!(
        state.substituir(&world, 1, 0, sai, entra),
        Err(CoreError::IllegalSubstitution { .. })
    ));
    assert_eq!(state.times[0].trocas_feitas, 0);
    Ok(())
}

#[test]
fn playing_through_pain_costs_forty_percent() -> TestResult {
    let (_, mut state) = jogo(0)?;
    let jogador = &mut state.times[0].jogadores[5];
    let antes = jogador.forca;
    jogador.sacrificar();
    assert_eq!(jogador.forca, antes * 6_000 / 10_000);
    assert_eq!(SACRIFICIO_PERDA_BPS, 4_000);
    Ok(())
}

#[test]
fn nobody_returns_and_only_registered_players_enter() -> TestResult {
    let mut world = world()?;
    com_banco(&mut world, CASA, 3)?;
    let mut input: MatchInput = input(&world)?;
    // o ultimo reserva fica de fora da sumula
    let nao_inscrito = input
        .mandante
        .reservas
        .pop()
        .ok_or(CoreError::InvalidRange)?;
    let suspenso = input.mandante.reservas[1];
    let mut com_suspenso = world.clone();
    com_suspenso.jogadores.get_mut(suspenso)?.estado.suspensao = 1;
    assert!(matches!(
        MatchState::new(&com_suspenso, &input, 1),
        Err(crate::CoreError::InvalidLineup {
            motivo: "jogador lesionado ou suspenso",
            ..
        })
    ));
    let mut lesionado = world.clone();
    lesionado.jogadores.get_mut(suspenso)?.estado.lesao = 1;
    assert!(matches!(
        MatchState::new(&lesionado, &input, 1),
        Err(crate::CoreError::InvalidLineup {
            motivo: "jogador lesionado ou suspenso",
            ..
        })
    ));

    let mut state = MatchState::new(&world, &input, 1)?;
    let (sai, entra) = (titular(&state, 6), reserva(&state, 1));
    state.substituir(&world, 1, 0, sai, entra)?;
    let outro = titular(&state, 7);
    for (sai, entra) in [
        (outro, sai),
        (outro, entra),
        (outro, nao_inscrito),
        (sai, reserva(&state, 0)),
    ] {
        assert!(matches!(
            state.substituir(&world, 1, 0, sai, entra),
            Err(CoreError::IllegalSubstitution { .. })
        ));
    }
    assert!(matches!(
        state.substituir(&world, 1, 2, outro, outro),
        Err(crate::CoreError::IllegalSubstitution {
            motivo: "lado inexistente"
        })
    ));
    state.fase = MatchPhase::Encerrada;
    let banco = reserva(&state, 0);
    assert!(matches!(
        state.substituir(&world, 1, 0, outro, banco),
        Err(crate::CoreError::IllegalSubstitution {
            motivo: "a partida acabou"
        })
    ));
    Ok(())
}

#[test]
fn the_default_policy_replaces_sacrifices_or_plays_short() -> TestResult {
    let (world, mut state) = jogo(2)?;
    let alvo = titular(&state, 8);
    let mut eventos = Vec::new();
    state.lesionar(&world, 1, 0, alvo, 5, &mut eventos)?;
    assert!(tipos(&eventos).contains(&EventKind::SubstituicaoFeita));
    assert_eq!(state.atuacoes[&alvo].lesao_dias, 5);

    // sem trocas: lesao curta segue no sacrificio, a -40%
    state.times[0].trocas_feitas = 5;
    let alvo = titular(&state, 9);
    let antes = state.times[0].jogadores[9];
    eventos.clear();
    state.lesionar(&world, 1, 0, alvo, 21, &mut eventos)?;
    assert_eq!(
        tipos(&eventos),
        [EventKind::JogadorLesionado, EventKind::SeguiuNoSacrificio]
    );
    let depois = state.times[0].jogadores[9];
    assert!(depois.no_sacrificio);
    assert_eq!(depois.forca, antes.forca * 6_000 / 10_000);
    // quem ja esta no sacrificio nao se machuca de novo
    eventos.clear();
    state.lesionar(&world, 1, 0, alvo, 90, &mut eventos)?;
    assert!(eventos.is_empty());

    // lesao longa: sai, e o time fica com um a menos
    let alvo = titular(&state, 7);
    state.lesionar(&world, 1, 0, alvo, 22, &mut eventos)?;
    assert_eq!(tipos(&eventos), [EventKind::JogadorLesionado]);
    assert_eq!(state.times[0].total(), 10);
    Ok(())
}

#[test]
fn a_team_without_keeper_brings_the_bench_one_or_improvises() -> TestResult {
    for reservas in [2, 0] {
        let (world, mut state) = jogo(reservas)?;
        let goleiro = titular(&state, 0);
        let do_banco = state.times[0].banco.first().map(|r| r.id);
        let mut eventos = Vec::new();
        state.cartao(&world, 1, 0, goleiro, true, &mut eventos)?;
        let time = &state.times[0];
        assert_eq!(time.total(), 10);
        let no_gol = time
            .jogadores
            .iter()
            .chain(time.fora.iter().map(|f| &f.0))
            .find(|j| j.posicao == Position::Gol)
            .ok_or(CoreError::InvalidRange)?;
        assert_eq!(do_banco == Some(no_gol.id), reservas > 0);
        assert_eq!(time.trocas_feitas, u8::from(reservas > 0));
    }
    Ok(())
}

#[test]
fn tired_players_are_replaced_at_the_interval() -> TestResult {
    let mut world = world()?;
    com_banco(&mut world, CASA, 2)?;
    let cansado = PlayerId(4);
    // escalado antes de cansar: a automatica o pouparia
    let input = input(&world)?;
    world.jogadores.get_mut(cansado)?.estado.condicao = 50;
    let mut state = MatchState::new(&world, &input, 1)?;
    state.fase = MatchPhase::Intervalo;
    let eventos = step_minute(&world, &mut state, 1)?;
    assert_eq!(tipos(&eventos), [EventKind::SubstituicaoFeita]);
    assert_eq!(eventos[0].lance().map(|l| l.jogador), Some(cansado));
    assert_eq!(state.fase, MatchPhase::SegundoTempo);
    assert_eq!(state.times[0].paradas_usadas, 0);
    Ok(())
}

#[test]
fn falling_below_seven_ends_the_match_by_walkover() -> TestResult {
    // placar (mandante, visitante) no momento -> placar do W.O.
    for (antes, depois) in [
        ((0, 0), (0, 3)),
        ((2, 0), (0, 3)),
        ((0, 2), (0, 3)),
        // o perdedor marcou: o 3 x 0 apaga o gol dos eventos
        ((1, 2), (0, 3)),
        ((0, 5), (0, 5)),
        ((1, 4), (1, 4)),
    ] {
        for por_lesao in [false, true] {
            let (world, mut state) = jogo(0)?;
            (state.times[0].gols, state.times[1].gols) = antes;
            let mut eventos = Vec::new();
            for n in 0..5 {
                assert_ne!(state.fase, MatchPhase::Encerrada, "{n}");
                let alvo = titular(&state, 1);
                if por_lesao {
                    state.lesionar(&world, 1, 0, alvo, 90, &mut eventos)?;
                } else {
                    state.cartao(&world, 1, 0, alvo, true, &mut eventos)?;
                }
            }
            assert_eq!(state.fase, MatchPhase::Encerrada);
            assert_eq!(state.times[0].total(), 6);
            assert_eq!((state.times[0].gols, state.times[1].gols), depois);
            assert_eq!(
                eventos.last(),
                Some(&GameEventKind::VitoriaPorWo {
                    partida: state.partida,
                    vencedor: ClubId(1)
                })
            );
            assert!(step_minute(&world, &mut state, 1)?.is_empty());
        }
    }
    Ok(())
}

#[test]
fn a_short_lineup_loses_before_kickoff() -> TestResult {
    let mut world = world()?;
    for id in 0..5 {
        world.jogadores.get_mut(PlayerId(id))?.estado.lesao = 1;
    }
    let input = input(&world)?;
    let (resultado, eventos, atuacoes) = crate::simular(&world, &input, 1)?;
    assert_eq!((resultado.gols_mandante, resultado.gols_visitante), (0, 3));
    assert_eq!(tipos(&eventos), [EventKind::VitoriaPorWo]);
    assert!(atuacoes.iter().all(|a| a.minutos == 0));
    Ok(())
}

/// Em partidas inteiras os limites nunca estouram e quem sai nao volta.
#[test]
fn whole_matches_respect_the_laws() -> TestResult {
    let mut world = world()?;
    for clube in [CASA, ClubId(1)] {
        com_banco(&mut world, clube, 9)?;
    }
    for id in 0..22 {
        world.jogadores.get_mut(PlayerId(id))?.estado.condicao = 75;
    }
    let input = input(&world)?;
    let mut trocas = 0;
    for seed in 0..400 {
        let mut state = MatchState::new(&world, &input, seed)?;
        let mut fora = std::collections::BTreeSet::new();
        while state.fase != MatchPhase::Encerrada {
            for evento in step_minute(&world, &mut state, seed)? {
                if let Some(lance) = evento.lance() {
                    // o excluido so reaparece estourando a contagem da saida
                    if !matches!(evento, GameEventKind::ContagemEstourada(_)) {
                        assert!(!fora.contains(&lance.jogador), "{seed} {evento:?}");
                    }
                }
                match evento {
                    GameEventKind::SubstituicaoFeita { lance, entrou } => {
                        assert!(!fora.contains(&entrou), "{seed}");
                        fora.insert(lance.jogador);
                        trocas += 1;
                    }
                    GameEventKind::CartaoVermelho(lance) => {
                        fora.insert(lance.jogador);
                    }
                    _ => {}
                }
            }
            for time in &state.times {
                assert!(time.trocas_feitas <= 5 && time.paradas_usadas <= 3);
                assert!(time.total() <= 11);
                if state.fase != MatchPhase::Encerrada {
                    assert!(time.total() >= 7 && tem_goleiro(time), "{seed}");
                }
            }
        }
    }
    assert!(trocas > 400, "{trocas}");
    Ok(())
}

#[test]
fn an_injured_player_leaves_without_the_exit_count() -> TestResult {
    let (world, mut state) = jogo(3)?;
    state.leis.contagens.saida_troca_s = 0;
    let alvo = titular(&state, 5);
    let mut eventos = Vec::new();
    state.lesionar(&world, 1, 0, alvo, 5, &mut eventos)?;
    assert_eq!(
        tipos(&eventos),
        [EventKind::JogadorLesionado, EventKind::SubstituicaoFeita]
    );
    assert!(state.times[0].fora.is_empty());
    assert_eq!(state.times[0].jogadores.len(), 11);
    Ok(())
}

/// A vantagem ligada ao minuto: com gol, o faltoso nao leva cartao.
#[test]
fn in_whole_matches_a_goal_after_advantage_spares_the_offender() -> TestResult {
    let world = world()?;
    let input = input(&world)?;
    let (mut com_gol, mut cartoes_sem_gol) = (0, 0);
    for seed in 0..600 {
        let mut state = MatchState::new(&world, &input, seed)?;
        while state.fase != MatchPhase::Encerrada {
            let eventos = step_minute(&world, &mut state, seed)?;
            let Some(faltoso) = eventos.iter().find_map(|e| match e {
                GameEventKind::VantagemConcedida(l) => Some(l.jogador),
                _ => None,
            }) else {
                continue;
            };
            let gol = eventos.iter().any(|e| {
                matches!(
                    e,
                    GameEventKind::GolMarcado(_) | GameEventKind::GolContraMarcado(_)
                )
            });
            let cartao = eventos
                .iter()
                .any(|e| matches!(e, GameEventKind::CartaoAmarelo(l) if l.jogador == faltoso));
            if gol {
                assert!(!cartao, "{seed} {eventos:?}");
                com_gol += 1;
            } else {
                cartoes_sem_gol += u32::from(cartao);
            }
        }
    }
    assert!(
        com_gol > 20 && cartoes_sem_gol > 20,
        "{com_gol} {cartoes_sem_gol}"
    );
    Ok(())
}

#[test]
fn some_injuries_happen_without_a_foul() -> TestResult {
    let world = world()?;
    let input = input(&world)?;
    let mut sem_falta = 0;
    for seed in 0..100 {
        let mut state = MatchState::new(&world, &input, seed)?;
        while state.fase != MatchPhase::Encerrada {
            let eventos = tipos(&step_minute(&world, &mut state, seed)?);
            let lesao = eventos.contains(&EventKind::JogadorLesionado)
                || eventos.contains(&EventKind::AtendimentoMedico);
            sem_falta += u32::from(lesao && !eventos.contains(&EventKind::FaltaCometida));
        }
    }
    assert!(sem_falta > 0);
    Ok(())
}

/// Um jogo com o titular `PlayerId(4)` na `condicao` dada.
fn com_cansado(condicao: u8) -> Result<(World, MatchState), CoreError> {
    let mut world = world()?;
    com_banco(&mut world, CASA, 3)?;
    // escalado antes de cansar: a automatica o pouparia
    let input = input(&world)?;
    world.jogadores.get_mut(PlayerId(4))?.estado.condicao = condicao;
    let state = MatchState::new(&world, &input, 1)?;
    Ok((world, state))
}

fn cansaco(world: &World, state: &MatchState) -> Resposta {
    state.decidir(world, 0, Motivo::Cansaco)
}

#[test]
fn fatigue_keeps_the_last_substitution_and_stoppage() -> TestResult {
    let (world, mut state) = com_cansado(50)?;
    state.fase = MatchPhase::SegundoTempo;
    state.minuto_do_tempo = 15;
    let troca = |r| matches!(r, Resposta::Substituir { sai, .. } if sai == PlayerId(4));
    assert!(troca(cansaco(&world, &state)));
    // a ultima troca fica para lesao, em qualquer janela
    state.times[0].trocas_feitas = 4;
    for minuto in [15, 30] {
        state.minuto_do_tempo = minuto;
        assert_eq!(cansaco(&world, &state), Resposta::Manter);
    }
    // a ultima parada so se gasta na ultima janela
    state.times[0].trocas_feitas = 0;
    state.times[0].paradas_usadas = 2;
    state.minuto_do_tempo = 15;
    assert_eq!(cansaco(&world, &state), Resposta::Manter);
    state.minuto_do_tempo = 30;
    assert!(troca(cansaco(&world, &state)));

    // reserva que nao esta mais inteiro nao entra
    let (mut world, state) = {
        let (world, mut state) = com_cansado(50)?;
        state.fase = MatchPhase::Intervalo;
        (world, state)
    };
    for r in &state.times[0].banco {
        world.jogadores.get_mut(r.id)?.estado.condicao = 50;
    }
    assert_eq!(cansaco(&world, &state), Resposta::Manter);
    Ok(())
}

#[test]
fn the_second_half_windows_replace_tired_players() -> TestResult {
    for janela in [15, 30] {
        let (world, mut state) = com_cansado(50)?;
        state.fase = MatchPhase::SegundoTempo;
        state.minuto_do_tempo = janela - 1;
        let eventos = step_minute(&world, &mut state, 1)?;
        assert!(
            eventos.iter().any(|e| matches!(
                e,
                GameEventKind::SubstituicaoFeita { lance, .. } if lance.jogador == PlayerId(4)
            )),
            "{janela} {eventos:?}"
        );
    }
    Ok(())
}

#[test]
fn the_replacement_matches_the_position() -> TestResult {
    let (mut world, state) = jogo(3)?;
    let goleiro_reserva = reserva(&state, 0);
    // o goleiro reserva e o mais forte do banco em qualquer posicao
    world
        .jogadores
        .get_mut(goleiro_reserva)?
        .atributos
        .tecnicos
        .passe = 99;
    let entra = |jogador| {
        let motivo = Motivo::Lesao { jogador, dias: 5 };
        match state.decidir(&world, 0, motivo) {
            Resposta::Substituir { entra, .. } => Ok(entra),
            _ => Err(CoreError::InvalidRange),
        }
    };
    assert_ne!(entra(titular(&state, 9))?, goleiro_reserva);
    assert_eq!(entra(titular(&state, 0))?, goleiro_reserva);
    Ok(())
}

#[test]
fn treated_players_return_at_the_interval() -> TestResult {
    let (world, mut state) = jogo(0)?;
    state.leis.contagens.minutos_fora_atendimento = 10;
    let alvo = titular(&state, 4);
    state.lesionar(&world, 1, 0, alvo, 0, &mut Vec::new())?;
    assert_eq!(state.times[0].fora.len(), 1);
    state.fase = MatchPhase::Intervalo;
    step_minute(&world, &mut state, 1)?;
    assert!(state.times[0].fora.is_empty());
    assert!(state.times[0].jogadores.iter().any(|j| j.id == alvo));
    Ok(())
}

#[test]
fn only_protocol_cards_are_reviewable() -> TestResult {
    use PlayCall::{Amarelo, SemCartao, Vermelho};
    use ReviewablePlay as R;
    let (world, mut state) = jogo(0)?;
    let (amarelado, limpo, outro) = (titular(&state, 1), titular(&state, 2), titular(&state, 3));
    state.cartao(&world, 1, 0, amarelado, false, &mut Vec::new())?;
    let segundo = Some(R::SegundoAmareloErrado);
    let vermelho = Some(R::VermelhoDireto);
    let identidade = Some(R::IdentidadeErrada);
    // (verdade, apito) -> lance do protocolo
    for (truth, campo, esperado) in [
        (SemCartao, SemCartao, None),
        // primeiro amarelo: certo, errado ou nao dado
        (Amarelo(limpo), Amarelo(limpo), None),
        (SemCartao, Amarelo(limpo), None),
        (Amarelo(limpo), SemCartao, None),
        // segundo amarelo nao dado
        (Amarelo(amarelado), SemCartao, None),
        (SemCartao, Amarelo(amarelado), segundo),
        (Amarelo(amarelado), Amarelo(amarelado), segundo),
        (SemCartao, Vermelho(limpo), vermelho),
        (Vermelho(limpo), SemCartao, vermelho),
        (Vermelho(limpo), Amarelo(limpo), vermelho),
        (Amarelo(limpo), Vermelho(limpo), vermelho),
        (Vermelho(limpo), Vermelho(limpo), vermelho),
        (Amarelo(limpo), Amarelo(outro), identidade),
        (Vermelho(limpo), Vermelho(outro), identidade),
    ] {
        let tipo = state.cartao_revisavel(truth, campo);
        assert_eq!(tipo, esperado, "{truth:?} {campo:?}");
    }
    Ok(())
}
