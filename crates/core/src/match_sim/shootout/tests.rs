//! Prorrogacao e disputa de penaltis.

use std::collections::BTreeSet;

use super::*;
use crate::PlayerId;
use crate::match_sim::laws::pode_substituir;
use crate::match_sim::minute::batedor;
use crate::match_sim::tests::{com_banco, input, world};
use crate::{
    ClubId, ComandoAoVivo, Decisao, DiaAberto, JogoAoVivo, MatchInput, MatchPause, Motivo,
    Resposta, Usuario, politica_padrao, simular, step_minute,
};
use uaifoot_rules::Posture;

type TestResult = Result<(), CoreError>;

const MODOS: [TiebreakMode; 2] = [
    TiebreakMode::ExtraTimeThenPenalties,
    TiebreakMode::PenaltiesOnly,
];

fn mata_mata(modo: TiebreakMode) -> Result<(World, MatchInput), CoreError> {
    let mut world = world()?;
    for clube in [ClubId(0), ClubId(1)] {
        com_banco(&mut world, clube, 9)?;
    }
    let mut input = input(&world)?;
    input.tiebreak = modo;
    Ok((world, input))
}

/// Joga ate o fim, devolvendo o estado e os eventos.
fn jogar(
    world: &World,
    mut state: MatchState,
    seed: u64,
) -> Result<(MatchState, Vec<GameEventKind>), CoreError> {
    let mut eventos = Vec::new();
    while state.fase != MatchPhase::Encerrada {
        eventos.extend(step_minute(world, &mut state, seed)?);
    }
    Ok((state, eventos))
}

fn cobrancas(eventos: &[GameEventKind]) -> Vec<(ShootoutKickRecord, [u8; 2])> {
    eventos
        .iter()
        .filter_map(|e| match *e {
            GameEventKind::PenaltyShootoutKick {
                cobranca, placar, ..
            } => Some((cobranca, placar)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_series_stops_when_decided_and_then_goes_one_by_one() {
    // 3 x 0 depois de 3 pares: o outro so alcanca 2
    assert_eq!(vencedor_da_disputa([3, 0], [3, 3], 5), Some(0));
    assert_eq!(vencedor_da_disputa([0, 3], [3, 3], 5), Some(1));
    // 3 x 0 antes do terceiro do visitante: ainda alcanca
    assert_eq!(vencedor_da_disputa([3, 0], [3, 2], 5), None);
    assert_eq!(vencedor_da_disputa([2, 0], [3, 3], 5), None);
    assert_eq!(vencedor_da_disputa([4, 4], [5, 5], 5), None);
    assert_eq!(vencedor_da_disputa([5, 4], [5, 5], 5), Some(0));
    // alternadas sucessivas: so com o par completo
    assert_eq!(vencedor_da_disputa([5, 4], [6, 5], 5), None);
    assert_eq!(vencedor_da_disputa([4, 5], [5, 6], 5), None);
    assert_eq!(vencedor_da_disputa([5, 4], [6, 6], 5), Some(0));
    assert_eq!(vencedor_da_disputa([5, 5], [6, 6], 5), None);
}

#[test]
fn an_aggregate_needs_a_tiebreak() -> TestResult {
    let (world, mut input) = mata_mata(TiebreakMode::None)?;
    input.prior_aggregate = Some((1, 0));
    assert_eq!(
        MatchState::new(&world, &input, 1),
        Err(CoreError::InvalidTiebreakConfig)
    );
    Ok(())
}

#[test]
fn without_a_tiebreak_the_draw_stands() -> TestResult {
    let (world, input) = mata_mata(TiebreakMode::None)?;
    let mut empates = 0;
    for seed in 0..100 {
        let (r, eventos, _) = simular(&world, &input, seed)?;
        empates += u32::from(r.gols_mandante == r.gols_visitante);
        assert_eq!((r.penaltis, r.vencedor_desempate), (None, None));
        assert!(cobrancas(&eventos).is_empty());
    }
    assert!(empates > 0);
    Ok(())
}

/// Em cada modo: o desempate so acontece com o confronto empatado, ha sempre um
/// vencedor e os gols da disputa ficam fora do placar.
#[test]
fn every_level_tie_gets_a_winner() -> TestResult {
    for modo in MODOS {
        for agregado in [None, Some((0, 1)), Some((3, 1))] {
            let (world, mut input) = mata_mata(modo)?;
            input.prior_aggregate = agregado;
            let (antes_casa, antes_fora) = agregado.unwrap_or_default();
            let mut sem_desempate = input.clone();
            sem_desempate.tiebreak = TiebreakMode::None;
            sem_desempate.prior_aggregate = None;
            let (mut decididos_na_bola, mut disputas) = (0, 0);
            for seed in 0..150 {
                let (normal, base, _) = simular(&world, &sem_desempate, seed)?;
                let (state, eventos) = jogar(&world, MatchState::new(&world, &input, seed)?, seed)?;
                let r = state.resultado();
                // o tempo regulamentar nao muda com o desempate
                assert_eq!(eventos.get(..base.len()), Some(&base[..]));
                // pular e assistir dao o mesmo jogo
                let (direto, todos, _) = simular(&world, &input, seed)?;
                assert_eq!((direto, &todos), (r, &eventos));

                let empatado =
                    normal.gols_mandante + antes_casa == normal.gols_visitante + antes_fora;
                let prorrogacao = eventos
                    .iter()
                    .any(|e| matches!(e, GameEventKind::ExtraTimeStarted { .. }));
                assert_eq!(
                    prorrogacao,
                    empatado && modo == TiebreakMode::ExtraTimeThenPenalties
                );
                assert_eq!(r.vencedor_desempate.is_some(), empatado, "{seed}");
                if modo == TiebreakMode::PenaltiesOnly || !empatado {
                    assert_eq!(
                        (r.gols_mandante, r.gols_visitante),
                        (normal.gols_mandante, normal.gols_visitante)
                    );
                }
                let gols = eventos
                    .iter()
                    .filter(|e| {
                        matches!(
                            e,
                            GameEventKind::GolMarcado(_) | GameEventKind::GolContraMarcado(_)
                        )
                    })
                    .count();
                assert_eq!(gols, usize::from(r.gols_mandante + r.gols_visitante));
                let batidas = cobrancas(&eventos);
                let casa = r.gols_mandante + antes_casa;
                let fora = r.gols_visitante + antes_fora;
                assert_eq!(!batidas.is_empty(), empatado && casa == fora);
                assert_eq!(r.penaltis, batidas.last().map(|b| b.1));
                if let Some([a, b]) = r.penaltis {
                    disputas += 1;
                    let vencedor = ClubId(u32::from(b > a));
                    assert_ne!(a, b);
                    assert_eq!(r.vencedor_desempate, Some(vencedor));
                    assert_eq!(
                        eventos.last(),
                        Some(&GameEventKind::PenaltyShootoutEnded {
                            partida: input.partida,
                            vencedor,
                            placar: [a, b],
                        })
                    );
                } else if empatado {
                    decididos_na_bola += 1;
                    assert_eq!(r.vencedor_desempate, Some(ClubId(u32::from(fora > casa))));
                }
            }
            assert!(disputas > 0, "{modo:?} {agregado:?}");
            assert_eq!(
                decididos_na_bola > 0,
                modo == TiebreakMode::ExtraTimeThenPenalties
            );
        }
    }
    Ok(())
}

#[test]
fn extra_time_lasts_two_halves_of_fifteen_plus_stoppage() -> TestResult {
    let (world, input) = mata_mata(TiebreakMode::ExtraTimeThenPenalties)?;
    let mut vistas = 0;
    for seed in 0..100 {
        let mut state = MatchState::new(&world, &input, seed)?;
        assert!(state.acrescimos.iter().all(|a| (1..=6).contains(a)));
        let mut minutos = [0u16; 2];
        let mut intervalos = 0;
        while state.fase != MatchPhase::Encerrada {
            let fase = state.fase;
            if fase == MatchPhase::ExtraHalfTime {
                assert_eq!(state.relogio(), (106, 0));
            }
            let eventos = step_minute(&world, &mut state, seed)?;
            let relogio = match fase {
                MatchPhase::ExtraFirstHalf => {
                    minutos[0] += 1;
                    91..=105
                }
                MatchPhase::ExtraHalfTime => {
                    intervalos += 1;
                    106..=106
                }
                MatchPhase::ExtraSecondHalf => {
                    minutos[1] += 1;
                    106..=120
                }
                _ => continue,
            };
            for lance in eventos.iter().filter_map(|e| e.lance()) {
                assert!(relogio.contains(&lance.minuto), "{fase:?} {lance:?}");
            }
        }
        if minutos[0] > 0 {
            vistas += 1;
            assert_eq!(intervalos, 1);
            assert_eq!(minutos[0], 15 + u16::from(state.acrescimos[2]));
            assert_eq!(minutos[1], 15 + u16::from(state.acrescimos[3]));
        }
    }
    assert!(vistas > 0);
    Ok(())
}

#[test]
fn extra_time_grants_one_more_substitution_and_stoppage() -> TestResult {
    let (world, input) = mata_mata(TiebreakMode::ExtraTimeThenPenalties)?;
    let mut state = MatchState::new(&world, &input, 1)?;
    state.fase = MatchPhase::SegundoTempo;
    state.minuto_do_tempo = 40;
    state.times[0].trocas_feitas = 5;
    state.times[0].paradas_usadas = 3;
    assert_eq!((state.max_trocas(), state.max_paradas()), (5, 3));
    assert!(!pode_substituir(&state, &state.times[0]));

    state.fase = MatchPhase::ExtraFirstHalf;
    state.minuto_do_tempo = 3;
    assert_eq!((state.max_trocas(), state.max_paradas()), (6, 4));
    assert!(pode_substituir(&state, &state.times[0]));

    // as duas pausas nao gastam parada
    state.times[0].paradas_usadas = 4;
    assert!(!pode_substituir(&state, &state.times[0]));
    for pausa in [MatchPhase::ExtraFirstHalf, MatchPhase::ExtraHalfTime] {
        let mut state = state.clone();
        state.fase = pausa;
        state.minuto_do_tempo = 0;
        let sai = state.times[0].jogadores[3].id;
        let entra = state.times[0].banco[1].id;
        state.substituir(&world, 1, 0, sai, entra)?;
        assert_eq!(state.times[0].paradas_usadas, 4);
        assert_eq!(state.times[0].trocas_feitas, 6);
        assert!(!pode_substituir(&state, &state.times[0]));
    }

    state.fase = MatchPhase::PenaltyShootout;
    state.times[0].trocas_feitas = 0;
    state.times[0].paradas_usadas = 0;
    assert!(!pode_substituir(&state, &state.times[0]));
    Ok(())
}

#[test]
fn a_walkover_in_extra_time_decides_the_tie() -> TestResult {
    let (world, input) = mata_mata(TiebreakMode::ExtraTimeThenPenalties)?;
    let mut state = MatchState::new(&world, &input, 1)?;
    state.fase = MatchPhase::ExtraSecondHalf;
    state.times[0].jogadores.truncate(6);
    step_minute(&world, &mut state, 1)?;
    assert_eq!(state.fase, MatchPhase::Encerrada);
    assert_eq!(state.resultado().vencedor_desempate, Some(ClubId(1)));
    Ok(())
}

#[test]
fn the_larger_side_drops_takers_and_the_sent_off_never_kick() -> TestResult {
    let (mut world, input) = mata_mata(TiebreakMode::PenaltiesOnly)?;
    // o pior cobrador do visitante
    let pior = input.visitante.titulares[4].1;
    world
        .jogadores
        .get_mut(pior)?
        .atributos
        .mentais
        .temperamento = 1;
    let mut state = MatchState::new(&world, &input, 3)?;
    let expulso = state.times[0].jogadores[5].id;
    state.cartao(&world, 3, 0, expulso, true, &mut Vec::new())?;
    state.fase = MatchPhase::PenaltyShootout;
    let (state, eventos) = jogar(&world, state, 3)?;
    let disputa = state.penaltis.as_ref().ok_or(CoreError::InvalidRange)?;
    for (lado, fila) in disputa.filas.iter().enumerate() {
        let time = &state.times[lado];
        assert_eq!(fila.len(), 10);
        assert_eq!(fila.last(), Some(&goleiro(time)?));
        assert!(!fila.contains(&expulso) && !fila.contains(&pior));
    }
    assert!(cobrancas(&eventos).iter().all(|(c, _)| c.taker != expulso));
    Ok(())
}

#[test]
fn takers_follow_the_queue_and_start_over() -> TestResult {
    let (world, input) = mata_mata(TiebreakMode::PenaltiesOnly)?;
    let mut recomecou = false;
    for seed in 0..300 {
        // sete de cada lado: a fila acaba cedo
        let mut state = MatchState::new(&world, &input, seed)?;
        for time in &mut state.times {
            time.jogadores.truncate(7);
        }
        state.fase = MatchPhase::PenaltyShootout;
        let (state, eventos) = jogar(&world, state, seed)?;
        let disputa = state.penaltis.as_ref().ok_or(CoreError::InvalidRange)?;
        let batidas = cobrancas(&eventos);
        recomecou |= batidas.len() > 15;
        let mut placar = [0u8; 2];
        for (i, (c, parcial)) in batidas.iter().enumerate() {
            let lado = (disputa.primeiro + i) % 2;
            assert_eq!(usize::from(c.order), i + 1);
            assert_eq!(c.club, state.times[lado].clube);
            assert_eq!(c.taker, disputa.filas[lado][i / 2 % 7]);
            assert_eq!(c.keeper, goleiro(&state.times[1 - lado])?);
            placar[lado] += u8::from(c.outcome == ShootoutKickOutcome::Scored);
            assert_eq!(*parcial, placar);
        }
        let quem: BTreeSet<_> = batidas.iter().map(|(c, _)| c.taker).collect();
        assert!(quem.len() <= 14);
        // a partida termina na primeira cobranca que decide
        for i in 1..batidas.len() {
            let mut feitas = [i / 2; 2];
            feitas[disputa.primeiro] = i.div_ceil(2);
            assert_eq!(vencedor_da_disputa(batidas[i - 1].1, feitas, 5), None);
        }
    }
    assert!(recomecou);
    Ok(())
}

#[test]
fn keeper_and_taker_traits_move_the_ratings() -> TestResult {
    let (mut world, input) = mata_mata(TiebreakMode::PenaltiesOnly)?;
    let state = MatchState::new(&world, &input, 1)?;
    let time = &state.times[0];
    let jogador = time.jogadores[0];
    let notas = |world: &World| -> Result<(u32, u32), CoreError> {
        Ok((
            nota_cobrador(world, &jogador)?,
            nota_pegador(world, time, &jogador)?,
        ))
    };
    let antes = notas(&world)?;
    world.jogadores.get_mut(jogador.id)?.caracteristicas = [COBRADOR, PEGADOR]
        .map(|t| uaifoot_rules::TraitId(t.to_owned()))
        .into();
    let depois = notas(&world)?;
    assert!(depois.0 > antes.0 && depois.1 > antes.1);
    Ok(())
}

#[test]
fn a_regulation_walkover_always_names_the_winner() -> TestResult {
    for modo in MODOS {
        // o 3 x 0 do W.O. empata o 0 x 3 anterior, vira o 0 x 1 e nao alcanca o
        // 0 x 5: mesmo o desistente lider do agregado nao avanca
        for agregado in [(0, 3), (0, 1), (0, 5)] {
            let (world, mut input) = mata_mata(modo)?;
            input.prior_aggregate = Some(agregado);
            let mut state = MatchState::new(&world, &input, 1)?;
            state.times[1].jogadores.truncate(6);
            step_minute(&world, &mut state, 1)?;
            assert_eq!(state.fase, MatchPhase::Encerrada);
            let r = state.resultado();
            assert_eq!((r.gols_mandante, r.gols_visitante), (3, 0));
            assert_eq!(
                r.vencedor_desempate,
                Some(ClubId(0)),
                "{modo:?} {agregado:?}"
            );
        }
    }
    Ok(())
}

/// Titulares cansados e banco descansado.
fn cansados() -> Result<(World, MatchState), CoreError> {
    let (mut world, input) = mata_mata(TiebreakMode::ExtraTimeThenPenalties)?;
    for lineup in [&input.mandante, &input.visitante] {
        for &(_, id) in &lineup.titulares {
            world.jogadores.get_mut(id)?.estado.condicao = 50;
        }
    }
    let state = MatchState::new(&world, &input, 1)?;
    Ok((world, state))
}

/// Trocas por cansaco do mandante no proximo passo, com os minutos delas.
fn trocas_no_passo(world: &World, state: &MatchState) -> Result<Vec<u8>, CoreError> {
    let mut state = state.clone();
    let eventos = step_minute(world, &mut state, 1)?;
    Ok(eventos
        .iter()
        .filter_map(|e| match *e {
            GameEventKind::SubstituicaoFeita { lance, .. }
                if lance.clube == ClubId(0) && state.atuacoes[&lance.jogador].lesao_dias == 0 =>
            {
                Some(lance.minuto)
            }
            _ => None,
        })
        .collect())
}

fn cansaco(world: &World, state: &MatchState) -> Resposta {
    politica_padrao(
        world,
        Decisao {
            partida: state,
            lado: 0,
            motivo: Motivo::Cansaco,
        },
    )
}

#[test]
fn tired_players_come_off_in_the_extra_time_windows() -> TestResult {
    let (world, mut state) = cansados()?;
    // (fase, minutos ja jogados, minuto das trocas)
    for (fase, jogados, minuto) in [
        (MatchPhase::ExtraFirstHalf, 0, 91),
        (MatchPhase::ExtraHalfTime, 0, 106),
        (MatchPhase::ExtraSecondHalf, 7, 113),
    ] {
        state.fase = fase;
        state.minuto_do_tempo = jogados;
        assert_eq!(trocas_no_passo(&world, &state)?, [minuto; 2], "{fase:?}");
        assert!(matches!(
            cansaco(&world, &state),
            Resposta::Substituir { .. }
        ));
    }
    // fora da janela, ninguem sai
    for jogados in [1, 6, 8] {
        state.minuto_do_tempo = jogados;
        assert!(trocas_no_passo(&world, &state)?.is_empty(), "{jogados}");
    }
    // a sexta troca e a quarta parada so existem na prorrogacao
    state.times[0].trocas_feitas = 4;
    state.times[0].paradas_usadas = 3;
    state.minuto_do_tempo = 8;
    assert!(matches!(
        cansaco(&world, &state),
        Resposta::Substituir { .. }
    ));
    state.fase = MatchPhase::SegundoTempo;
    state.minuto_do_tempo = 30;
    assert_eq!(cansaco(&world, &state), Resposta::Manter);
    Ok(())
}

#[test]
fn the_laws_set_the_length_of_extra_time_and_of_the_series() -> TestResult {
    let (world, mut state) = cansados()?;
    state.leis.desempate.prorrogacao_minutos = 10;
    state.fase = MatchPhase::ExtraSecondHalf;
    // a janela fica no meio do tempo
    state.minuto_do_tempo = 4;
    assert_eq!(trocas_no_passo(&world, &state)?, [105; 2]);
    state.minuto_do_tempo = 7;
    assert!(trocas_no_passo(&world, &state)?.is_empty());

    state.fase = MatchPhase::ExtraFirstHalf;
    state.minuto_do_tempo = 0;
    let acrescimos = state.acrescimos;
    let mut minutos = [0u8; 2];
    while state.fase != MatchPhase::PenaltyShootout && state.fase != MatchPhase::Encerrada {
        let (tempo, relogio) = match state.fase {
            MatchPhase::ExtraFirstHalf => (Some(0), 91..=100),
            MatchPhase::ExtraSecondHalf => (Some(1), 101..=110),
            _ => (None, 101..=101),
        };
        for lance in step_minute(&world, &mut state, 1)?
            .iter()
            .filter_map(|e| e.lance())
        {
            assert!(relogio.contains(&lance.minuto), "{lance:?}");
        }
        if let Some(tempo) = tempo {
            minutos[tempo] += 1;
        }
    }
    // os acrescimos do VAR nao entram: partida sem VAR
    assert_eq!(minutos, [10 + acrescimos[2], 10 + acrescimos[3]]);

    let (world, input) = mata_mata(TiebreakMode::PenaltiesOnly)?;
    let mut curtas = 0;
    for seed in 0..100 {
        let mut state = MatchState::new(&world, &input, seed)?;
        state.leis.desempate.penaltis_cobrancas = 3;
        state.fase = MatchPhase::PenaltyShootout;
        let (state, eventos) = jogar(&world, state, seed)?;
        let primeiro = state.penaltis.ok_or(CoreError::InvalidRange)?.primeiro;
        let batidas = cobrancas(&eventos);
        for (i, (_, placar)) in batidas.iter().enumerate() {
            let total = i + 1;
            let mut feitas = [total / 2; 2];
            feitas[primeiro] = total.div_ceil(2);
            let decidiu = vencedor_da_disputa(*placar, feitas, 3).is_some();
            assert_eq!(decidiu, total == batidas.len(), "{seed} {total}");
        }
        // com 5 cobrancas nada se decide antes da sexta
        curtas += u32::from(batidas.len() < 6);
    }
    assert!(curtas > 0);
    Ok(())
}

/// Cobrancas convertidas em muitas disputas com todos os cobradores em
/// `cobrador` e todos os goleiros em `pegador`: (gols, cobrancas).
fn aproveitamento(cobrador: u8, pegador: u8) -> Result<(usize, usize), CoreError> {
    let (mut world, input) = mata_mata(TiebreakMode::PenaltiesOnly)?;
    for lineup in [&input.mandante, &input.visitante] {
        for &(_, id) in &lineup.titulares {
            let a = &mut world.jogadores.get_mut(id)?.atributos;
            a.tecnicos.finalizacao = cobrador;
            a.mentais.decisao = cobrador;
            a.mentais.temperamento = cobrador;
            a.goleiro.reflexo = pegador;
            a.goleiro.posicionamento = pegador;
        }
    }
    let (mut gols, mut total) = (0, 0);
    for seed in 0..200 {
        let mut state = MatchState::new(&world, &input, seed)?;
        state.fase = MatchPhase::PenaltyShootout;
        let batidas = cobrancas(&jogar(&world, state, seed)?.1);
        total += batidas.len();
        gols += batidas
            .iter()
            .filter(|(c, _)| c.outcome == ShootoutKickOutcome::Scored)
            .count();
    }
    Ok((gols, total))
}

#[test]
fn better_takers_and_worse_keepers_convert_more() -> TestResult {
    let (forte, de_forte) = aproveitamento(90, 30)?;
    let (fraco, de_fraco) = aproveitamento(30, 90)?;
    // acima de 90% contra abaixo de 30%
    assert!(forte * 10 > de_forte * 9, "{forte}/{de_forte}");
    assert!(fraco * 10 < de_fraco * 3, "{fraco}/{de_fraco}");
    Ok(())
}

#[test]
fn designated_takers_kick_in_the_listed_order() -> TestResult {
    let (mut world, mut input) = mata_mata(TiebreakMode::PenaltiesOnly)?;
    let xi: Vec<PlayerId> = input.mandante.titulares.iter().map(|t| t.1).collect();
    // do pior para o melhor, o maior ID primeiro: o contrario da automatica
    let lista = vec![xi[9], xi[5], xi[2]];
    for (&id, finalizacao) in lista.iter().zip([1, 20, 40]) {
        world.jogadores.get_mut(id)?.atributos.tecnicos.finalizacao = finalizacao;
    }
    let tatica = input.mandante.tatica.as_mut();
    let tatica = tatica.ok_or(CoreError::InvalidRange)?;
    tatica.takers.penaltis = lista.clone();
    let mut state = MatchState::new(&world, &input, 1)?;

    // com a bola rolando: o segundo assume quando o primeiro sai
    let time = &mut state.times[0];
    for &esperado in &lista {
        assert_eq!(batedor(time)?.id, esperado);
        time.jogadores.retain(|j| j.id != esperado);
    }

    let mut state = MatchState::new(&world, &input, 1)?;
    state.fase = MatchPhase::PenaltyShootout;
    step_minute(&world, &mut state, 1)?;
    let disputa = state.penaltis.ok_or(CoreError::InvalidRange)?;
    assert_eq!(disputa.filas[0].get(..3), Some(lista.as_slice()));
    Ok(())
}

/// Um dia aberto so com este jogo, o usuario no mando.
fn dia_ao_vivo(input: &MatchInput, mut estado: MatchState) -> DiaAberto {
    estado.usuario = Some(Usuario::default());
    DiaAberto {
        partida: input.partida,
        inscritos: [input.mandante.clone(), input.visitante.clone()],
        jogos: vec![JogoAoVivo {
            partida: input.partida,
            estado: Some(estado),
            eventos: Vec::new(),
        }],
        eventos_do_dia: Vec::new(),
        passos: 0,
        camisas: [1, 2],
    }
}

/// Trocas do mandante no jogo inteiro; `None` se uma lesao dele entrou na conta.
fn trocas_do_usuario(world: &World, seed: u64, manual: bool) -> Result<Option<usize>, CoreError> {
    let (_, input) = mata_mata(TiebreakMode::ExtraTimeThenPenalties)?;
    let mut dia = dia_ao_vivo(&input, MatchState::new(world, &input, seed)?);
    let (novo, _, mut pausa) = dia.passo(world, seed);
    dia = novo;
    if manual
        && pausa.is_none()
        && let Some(time) = dia.do_usuario().map(|s| &s.times[0])
        && let (Some(sai), Some(entra)) = (time.jogadores.last(), time.banco.last())
    {
        let troca = ComandoAoVivo::Substituir {
            sai: sai.id,
            entra: entra.id,
        };
        dia = dia.intervir(world, seed, &troca)?;
    }
    loop {
        if matches!(pausa, Some(MatchPause::Lesao { .. })) {
            return Ok(None);
        }
        if dia.encerrado() {
            break;
        }
        let (novo, _, proxima) = dia.passo(world, seed);
        (dia, pausa) = (novo, proxima);
    }
    let trocas = dia.jogos[0].eventos.iter().filter(
        |e| matches!(e, GameEventKind::SubstituicaoFeita { lance, .. } if lance.clube == ClubId(0)),
    );
    Ok(Some(trocas.count()))
}

#[test]
fn a_manual_substitution_stops_the_users_fatigue_ones() -> TestResult {
    let (world, _) = cansados()?;
    let mut conferidos = 0;
    for seed in 0..100 {
        if trocas_do_usuario(&world, seed, false)?.is_some_and(|n| n > 1)
            && let Some(com_manual) = trocas_do_usuario(&world, seed, true)?
        {
            assert_eq!(com_manual, 1, "seed {seed}");
            conferidos += 1;
        }
    }
    assert!(conferidos > 0);
    Ok(())
}

/// Mata-mata ao vivo, com prorrogacao e penaltis: o mesmo jogo de `simular`, e
/// na disputa a tatica nao muda.
#[test]
fn a_live_knockout_to_penalties_equals_simular() -> TestResult {
    let (world, input) = mata_mata(TiebreakMode::ExtraTimeThenPenalties)?;
    for seed in 0..150 {
        let (r, eventos, _) = simular(&world, &input, seed)?;
        if r.penaltis.is_none() {
            continue;
        }
        let mut estado = MatchState::new(&world, &input, seed)?;
        estado.usuario = Some(Usuario::default());
        let mut dia = dia_ao_vivo(&input, estado);
        let mut disputa = false;
        while !dia.encerrado() {
            if dia
                .do_usuario()
                .is_some_and(|s| s.fase == MatchPhase::PenaltyShootout)
            {
                disputa = true;
                let postura = ComandoAoVivo::Postura(Posture::Ofensiva);
                assert!(matches!(
                    dia.intervir(&world, seed, &postura),
                    Err(CoreError::AcaoInvalida { .. })
                ));
            }
            dia = dia.passo(&world, seed).0;
        }
        assert!(disputa);
        assert_eq!(dia.do_usuario().map(MatchState::resultado), Some(r));
        assert_eq!(dia.jogos[0].eventos, eventos);
        return Ok(());
    }
    Err(CoreError::AcaoInvalida {
        motivo: "nenhum seed foi aos penaltis",
    })
}

#[test]
fn fr58_the_user_picks_the_next_taker_among_who_has_not_kicked() -> TestResult {
    let (world, input) = mata_mata(TiebreakMode::PenaltiesOnly)?;
    let mut state = MatchState::new(&world, &input, 5)?;
    assert!(state.proximos_cobradores(&world, 0).is_empty());
    assert!(matches!(
        state.escolher_batedor(&world, 5, 0, input.mandante.titulares[0].1),
        Err(crate::CoreError::AcaoInvalida {
            motivo: "fora da disputa de penaltis"
        })
    ));
    state.fase = MatchPhase::PenaltyShootout;
    let fila = state.proximos_cobradores(&world, 0);
    assert_eq!(fila.len(), 11);
    // o ultimo da ordem passa a frente
    let ultimo = *fila.last().ok_or(CoreError::InvalidRange)?;
    state.escolher_batedor(&world, 5, 0, ultimo)?;
    assert_eq!(state.proximos_cobradores(&world, 0).first(), Some(&ultimo));
    // bate as duas primeiras cobrancas: o escolhido ja cobrou
    let mut eventos = Vec::new();
    while state.penaltis.as_ref().map_or(0, |d| d.cobrancas.len()) < 2 {
        eventos.extend(step_minute(&world, &mut state, 5)?);
    }
    let casa = cobrancas(&eventos)
        .into_iter()
        .find(|(c, _)| c.club == state.times[0].clube)
        .ok_or(CoreError::InvalidRange)?;
    assert_eq!(casa.0.taker, ultimo);
    assert!(!state.proximos_cobradores(&world, 0).contains(&ultimo));
    assert!(matches!(
        state.escolher_batedor(&world, 5, 0, ultimo),
        Err(crate::CoreError::AcaoInvalida {
            motivo: "o jogador ja bateu ou nao esta em campo"
        })
    ));
    Ok(())
}

/// 4.3, item 5: a ordem inteira escolhida pelo usuario vale cobranca a
/// cobranca; quem nao veio segue depois, na ordem de antes.
#[test]
fn the_user_order_sets_every_taker_until_the_first_kick() -> TestResult {
    let (world, input) = mata_mata(TiebreakMode::PenaltiesOnly)?;
    let mut state = MatchState::new(&world, &input, 5)?;
    state.fase = MatchPhase::PenaltyShootout;
    let antes = state.proximos_cobradores(&world, 0);
    // os tres ultimos, invertidos, passam a frente
    let ordem: Vec<PlayerId> = antes.iter().rev().take(3).copied().collect();
    state.ordenar_batedores(&world, 5, 0, &ordem)?;
    let fila = state.proximos_cobradores(&world, 0);
    assert_eq!(fila.len(), antes.len());
    assert_eq!(fila.get(..3), Some(ordem.as_slice()));
    let resto: Vec<_> = antes.iter().filter(|id| !ordem.contains(id)).collect();
    assert_eq!(fila[3..].iter().collect::<Vec<_>>(), resto);
    let mut eventos = Vec::new();
    while state.fase == MatchPhase::PenaltyShootout {
        eventos.extend(step_minute(&world, &mut state, 5)?);
    }
    let da_casa: Vec<PlayerId> = cobrancas(&eventos)
        .into_iter()
        .filter(|(c, _)| c.club == state.times[0].clube)
        .map(|(c, _)| c.taker)
        .take(3)
        .collect();
    assert_eq!(da_casa, ordem);
    Ok(())
}

#[test]
fn the_user_order_refuses_repeats_strangers_and_late_changes() -> TestResult {
    let (world, input) = mata_mata(TiebreakMode::PenaltiesOnly)?;
    let mut state = MatchState::new(&world, &input, 5)?;
    let primeiro = input.mandante.titulares[0].1;
    let recusa = |r: Result<(), CoreError>, esperado: &str| {
        assert!(
            matches!(r, Err(CoreError::AcaoInvalida { motivo }) if motivo == esperado),
            "{esperado}"
        );
    };
    recusa(
        state.ordenar_batedores(&world, 5, 0, &[primeiro]),
        "fora da disputa de penaltis",
    );
    state.fase = MatchPhase::PenaltyShootout;
    recusa(
        state.ordenar_batedores(&world, 5, 0, &[primeiro, primeiro]),
        "ordem vazia ou com cobrador repetido",
    );
    recusa(
        state.ordenar_batedores(&world, 5, 0, &[]),
        "ordem vazia ou com cobrador repetido",
    );
    let de_fora = input.visitante.titulares[0].1;
    recusa(
        state.ordenar_batedores(&world, 5, 0, &[de_fora]),
        "o cobrador nao esta na fila da disputa",
    );
    // depois que os dois lados cobraram, a ordem ja nao muda
    while state.penaltis.as_ref().map_or(0, |d| d.cobrancas.len()) < 2 {
        step_minute(&world, &mut state, 5)?;
    }
    let fila = state.proximos_cobradores(&world, 0);
    recusa(
        state.ordenar_batedores(&world, 5, 0, &fila[..1]),
        "a ordem se escolhe antes da primeira cobranca",
    );
    Ok(())
}

/// 4.3, item 6: o dia ao vivo para na entrada da disputa, sem nenhuma
/// cobranca; o passo seguinte (o comando do usuario) bate a 1a. O resultado
/// segue o de `simular`.
#[test]
fn the_live_day_waits_at_the_shootout_before_the_first_kick() -> TestResult {
    let (world, input) = mata_mata(TiebreakMode::PenaltiesOnly)?;
    for seed in 0..150 {
        let (r, eventos, _) = simular(&world, &input, seed)?;
        if r.penaltis.is_none() {
            continue;
        }
        let mut dia = dia_ao_vivo(&input, MatchState::new(&world, &input, seed)?);
        let mut paradas = 0;
        while !dia.encerrado() {
            let (novo, _, pausa) = dia.passo(&world, seed);
            dia = novo;
            if pausa == Some(MatchPause::Disputa) {
                paradas += 1;
                let estado = dia.do_usuario().ok_or(CoreError::InvalidRange)?;
                assert_eq!(estado.fase, MatchPhase::PenaltyShootout);
                assert!(
                    estado
                        .penaltis
                        .as_ref()
                        .is_none_or(|d| d.cobrancas.is_empty())
                );
            }
        }
        assert_eq!(paradas, 1, "seed {seed}");
        assert_eq!(dia.do_usuario().map(MatchState::resultado), Some(r));
        assert_eq!(dia.jogos[0].eventos, eventos);
        return Ok(());
    }
    Err(CoreError::AcaoInvalida {
        motivo: "nenhum seed foi aos penaltis",
    })
}

/// A ordem pelo comando ao vivo, na pausa da disputa.
#[test]
fn the_live_command_reorders_the_users_takers() -> TestResult {
    let (world, input) = mata_mata(TiebreakMode::PenaltiesOnly)?;
    let mut estado = MatchState::new(&world, &input, 5)?;
    estado.fase = MatchPhase::PenaltyShootout;
    let mut dia = dia_ao_vivo(&input, estado);
    // a disputa vem depois do jogo: a bola ja rolou
    dia.passos = 1;
    let fila = dia
        .do_usuario()
        .ok_or(CoreError::InvalidRange)?
        .proximos_cobradores(&world, 0);
    let ultimo = *fila.last().ok_or(CoreError::InvalidRange)?;
    let comando = ComandoAoVivo::OrdemDosBatedores(vec![ultimo]);
    let dia = dia.intervir(&world, 5, &comando)?;
    let estado = dia.do_usuario().ok_or(CoreError::InvalidRange)?;
    assert_eq!(estado.proximos_cobradores(&world, 0).first(), Some(&ultimo));
    Ok(())
}
