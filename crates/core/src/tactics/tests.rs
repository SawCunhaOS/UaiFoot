use uaifoot_rules::{Celula, Familiarity, FormationId, PesosSetores, PlayStyle, Posture};

use super::*;
use crate::match_sim::tests::{com_banco, input, world};
use crate::{
    AberturaDeLigas, Career, Coach, CoachId, Command, GameEventKind, MatchDay, MatchId, MatchState,
    NameId, NationId, Stage, TiebreakMode, UserCommand, Virada, apply, check_options,
    default_systems, run_day, simular,
};

type TestResult = Result<(), CoreError>;

const CASA: ClubId = ClubId(0);

/// O mundo de teste com 6 reservas por clube (o primeiro, goleiro).
fn mundo() -> Result<World, CoreError> {
    let mut world = world()?;
    for clube in [CASA, ClubId(1)] {
        com_banco(&mut world, clube, 6)?;
    }
    Ok(world)
}

fn auto(world: &World, clube: ClubId) -> Result<Escalacao, CoreError> {
    let regras = world.conjunto("padrao")?;
    let (escalacao, _) = autoescalar(world, clube, regras, None)?.ok_or(CoreError::InvalidRange)?;
    Ok(escalacao)
}

fn tatica(world: &mut World) -> Result<&mut RegrasTatica, CoreError> {
    let regras = world.regras.get_mut("padrao");
    Ok(&mut regras.ok_or(CoreError::InvalidRange)?.tatica)
}

fn definir(clube: ClubId, escalacao: Escalacao) -> Command {
    Command::Enqueue(UserCommand::DefinirEscalacao { clube, escalacao })
}

fn numerar(jogador: u32, numero: u8) -> Command {
    Command::Enqueue(UserCommand::DefinirNumero {
        clube: CASA,
        jogador: PlayerId(jogador),
        numero,
    })
}

/// A partida da escalacao definida de cada clube.
fn estado(world: &World) -> Result<MatchState, CoreError> {
    let regras = world.conjunto("padrao")?;
    let mut input = input(world)?;
    input.mandante = escalar(world, CASA, regras)?;
    input.visitante = escalar(world, ClubId(1), regras)?;
    MatchState::new(world, &input, 5)
}

#[test]
fn grid_cell_defines_the_real_position() -> TestResult {
    let world = mundo()?;
    let regras = &world.conjunto("padrao")?.tatica;
    let em = |col, row| posicao_na_grade(regras, Some(Celula { col, row }));
    assert_eq!(posicao_na_grade(regras, None), Some(Position::Gol));
    // lateral avancado vira ala; volante recuado vira zagueiro
    assert_eq!(
        (em(0, 1), em(0, 3)),
        (Some(Position::Le), Some(Position::Ala))
    );
    assert_eq!(
        (em(2, 2), em(2, 1)),
        (Some(Position::Vol), Some(Position::Zag))
    );
    assert_eq!((em(5, 0), em(0, 6)), (None, None));

    let mut e = auto(&world, CASA)?;
    let lateral = e.starters[4].jogador;
    e.starters[4].celula = Some(Celula { col: 0, row: 3 });
    let mut world = world;
    apply(
        &mut world,
        Command::DefinirEscalacao {
            clube: CASA,
            escalacao: e,
        },
    )?;
    let lineup = escalar(&world, CASA, world.conjunto("padrao")?)?;
    assert!(lineup.titulares.contains(&(Position::Ala, lateral)));
    Ok(())
}

#[test]
fn fit_is_amplified_by_the_coach_and_penalties_are_not() -> TestResult {
    let mut world = mundo()?;
    let (a, b) = (
        FormationId("4-3-3".to_owned()),
        FormationId("4-4-2".to_owned()),
    );
    let regras = tatica(&mut world)?;
    regras.encaixes = [
        (a.clone(), [(b.clone(), 400)].into()),
        (b.clone(), [(a.clone(), -400)].into()),
    ]
    .into();
    regras.tatica_bps_por_ponto = 500;
    assert_eq!(fator_encaixe(regras, &a, &b, 0), 10_400);
    assert_eq!(fator_encaixe(regras, &a, &b, 20), 10_800);
    assert_eq!(fator_encaixe(regras, &b, &a, 20), 9_600);
    assert_eq!(fator_encaixe(regras, &a, &a, 20), 10_000);

    // no motor: o 4-3-3 da casa contra um 4-4-2
    let mut fora = auto(&world, ClubId(1))?;
    let formacao = tatica(&mut world)?.formacoes[0].clone();
    tatica(&mut world)?.formacoes.push(Formation {
        id: b.clone(),
        ..formacao
    });
    fora.formation = b;
    world.clubes.get_mut(ClubId(1))?.escalacao = Some(fora);
    let sem_tecnico = estado(&world)?;
    world.tecnicos.insert(
        CoachId(0),
        Coach {
            origem: None,
            nome: NameId(0),
            pais: NationId(0),
            tatica: 20,
            controle: crate::Controle::Ia,
            ficha: None,
            reputacao: 0,
            objetivo_selecao: None,
            fidelidade: 10_000,
            salario_mercado: Default::default(),
            ranking: Default::default(),
        },
    )?;
    let com_tecnico = estado(&world)?;
    assert!(com_tecnico.times[0].meio > sem_tecnico.times[0].meio);
    // o onus do visitante nao muda com o tecnico
    assert_eq!(com_tecnico.times[1].meio, sem_tecnico.times[1].meio);
    Ok(())
}

#[test]
fn posture_styles_roles_instructions_and_captain_move_the_sectors() -> TestResult {
    let mut world = mundo()?;
    let ofensivo = PesosSetores {
        meio: 10_000,
        ataque: 12_000,
        defesa: 8_000,
    };
    let regras = tatica(&mut world)?;
    regras.posturas = [(Posture::Ofensiva, ofensivo)].into();
    regras.estilos = [(PlayStyle::BolaLonga, ofensivo)].into();
    regras.funcoes = [(Funcao::Finalizador, ofensivo)].into();
    regras.subir_ao_ataque = ofensivo;
    regras.marcador = ofensivo;
    regras.concentracao_bps = 1_000;
    regras.capitao_bps = 1_000;
    let neutra = auto(&world, CASA)?;
    let setores = |world: &mut World, e: Escalacao| -> Result<(u32, u32), CoreError> {
        apply(
            world,
            Command::DefinirEscalacao {
                clube: CASA,
                escalacao: e,
            },
        )?;
        let time = &estado(world)?.times[0];
        Ok((time.ataque, time.defesa))
    };
    let base = setores(&mut world, neutra.clone())?;
    type Mexer = fn(&mut Escalacao);
    let mudancas: [Mexer; 5] = [
        |e| e.posture = Posture::Ofensiva,
        |e| e.styles = vec![PlayStyle::BolaLonga],
        |e| e.starters[9].funcao = Funcao::Finalizador,
        |e| e.starters[9].instrucoes = vec![Instrucao::SubirAoAtaque],
        |e| e.starters[9].instrucoes = vec![Instrucao::Marcar(PlayerId(11))],
    ];
    for (i, mexer) in mudancas.into_iter().enumerate() {
        let mut e = neutra.clone();
        mexer(&mut e);
        let novo = setores(&mut world, e)?;
        assert!(novo.0 > base.0 && novo.1 < base.1, "{i}: {base:?} {novo:?}");
    }
    // concentrar nas laterais: so muda o peso de cada corredor no ataque
    let ponta = neutra.starters[8].jogador;
    world.jogadores.get_mut(ponta)?.atributos.tecnicos.passe = 90;
    let mut e = neutra.clone();
    e.styles = vec![PlayStyle::AtacarPelasLaterais];
    let laterais = setores(&mut world, e.clone())?;
    e.styles = vec![PlayStyle::AtacarPeloMeio];
    let meio = setores(&mut world, e)?;
    assert!(laterais.0 > meio.0, "{laterais:?} {meio:?}");
    // um capitao lider vale mais que um sem lideranca
    let com_capitao = setores(&mut world, neutra.clone())?;
    let capitao = world.jogadores.get_mut(neutra.captain)?;
    capitao.atributos.mentais.lideranca = 1;
    let sem_lideranca = setores(&mut world, neutra)?;
    assert!(com_capitao.1 > sem_lideranca.1);
    Ok(())
}

#[test]
fn marking_and_set_piece_takers_reach_the_match() -> TestResult {
    let mut world = mundo()?;
    tatica(&mut world)?.marcacao_bps = 5_000;
    let alvo = auto(&world, ClubId(1))?.starters[9].jogador;
    let mut e = auto(&world, CASA)?;
    e.starters[1].instrucoes = vec![Instrucao::Marcar(alvo)];
    // o pior finalizador do time e o batedor escolhido
    let batedor = e.starters[1].jogador;
    world
        .jogadores
        .get_mut(batedor)?
        .atributos
        .tecnicos
        .finalizacao = 1;
    e.takers.penaltis = vec![batedor];
    e.takers.escanteio = Some(batedor);
    let simular_varias = |world: &World| -> Result<Vec<Vec<GameEventKind>>, CoreError> {
        let regras = world.conjunto("padrao")?;
        let mut input = input(world)?;
        input.mandante = escalar(world, CASA, regras)?;
        input.visitante = escalar(world, ClubId(1), regras)?;
        input.tiebreak = TiebreakMode::PenaltiesOnly;
        (0..300)
            .map(|seed| Ok(simular(world, &input, seed)?.1))
            .collect()
    };
    let sem_tatica = simular_varias(&world)?;
    apply(
        &mut world,
        Command::DefinirEscalacao {
            clube: CASA,
            escalacao: e,
        },
    )?;
    let jogos = simular_varias(&world)?;
    let chutes = |jogos: &[Vec<GameEventKind>]| {
        jogos
            .iter()
            .flatten()
            .filter(|k| matches!(k, GameEventKind::ChuteDado(l) if l.jogador == alvo))
            .count()
    };
    // marcado, o adversario aparece menos
    assert!(chutes(&jogos) < chutes(&sem_tatica));
    let (mut penaltis, mut escanteios, mut primeiras) = (0, 0, 0);
    for eventos in &jogos {
        // so enquanto o designado nao saiu nem foi atendido
        let sai = |k: &GameEventKind| {
            matches!(k, GameEventKind::SubstituicaoFeita { .. }
                | GameEventKind::CartaoVermelho(_)
                | GameEventKind::JogadorLesionado(_)
                | GameEventKind::AtendimentoMedico(_)
                if k.lance().is_some_and(|l| l.jogador == batedor))
        };
        for evento in eventos.iter().take_while(|k| !sai(k)) {
            match evento {
                GameEventKind::PenaltiMarcado(l) if l.clube == CASA => {
                    assert_eq!(l.jogador, batedor);
                    penaltis += 1;
                }
                // a contagem de reposicao credita escanteio a outro: vale a
                // maioria
                GameEventKind::EscanteioConquistado(l) if l.clube == CASA => {
                    escanteios += i32::from(l.jogador == batedor) * 2 - 1;
                }
                GameEventKind::PenaltyShootoutKick { cobranca, .. }
                    if cobranca.club == CASA && cobranca.order <= 2 =>
                {
                    assert_eq!(cobranca.taker, batedor);
                    primeiras += 1;
                }
                _ => {}
            }
        }
    }
    assert!(
        penaltis > 0 && escanteios > 0 && primeiras > 0,
        "{penaltis} {escanteios} {primeiras}"
    );
    Ok(())
}

#[test]
fn ineligible_players_are_rejected_without_changing_the_world() -> TestResult {
    let mut world = mundo()?;
    let boa = auto(&world, CASA)?;
    let titular = boa.starters[3].jogador;
    let antes = world.clone();
    for lesao in [true, false] {
        let estado = &mut world.jogadores.get_mut(titular)?.estado;
        estado.lesao = u16::from(lesao);
        estado.suspensao = u8::from(!lesao);
        let mexido = world.clone();
        assert_eq!(
            apply(&mut world, definir(CASA, boa.clone())),
            Err(CoreError::PlayerIneligible { jogador: titular.0 })
        );
        assert_eq!(world, mexido);
        world = antes.clone();
    }
    let mut estrangeiro = boa.clone();
    estrangeiro.starters[3].jogador = PlayerId(11);
    assert_eq!(
        apply(&mut world, definir(CASA, estrangeiro)),
        Err(CoreError::PlayerIneligible { jogador: 11 })
    );
    type Mexer = fn(&mut Escalacao);
    let invalidas: [Mexer; 13] = [
        // adversario 11 e 12; o 1 e do proprio clube
        |e| e.starters[1].instrucoes = vec![Instrucao::Marcar(PlayerId(1))],
        |e| {
            e.starters[1].instrucoes = vec![
                Instrucao::Marcar(PlayerId(11)),
                Instrucao::Marcar(PlayerId(12)),
            ];
        },
        |e| e.starters[1].instrucoes = vec![Instrucao::SubirAoAtaque; 2],
        |e| e.formation = FormationId("9-0-1".to_owned()),
        |e| e.takers.penaltis = vec![e.captain; 2],
        |e| e.takers.escanteio = Some(PlayerId(1_001)),
        |e| drop(e.starters.pop()),
        |e| e.starters[1].jogador = e.starters[2].jogador,
        |e| e.starters[1].celula = e.starters[2].celula,
        |e| e.starters[1].celula = None,
        |e| e.styles = vec![PlayStyle::ToqueCurto, PlayStyle::BolaLonga],
        |e| e.captain = PlayerId(1_001),
        |e| {
            e.starters[1].instrucoes = vec![Instrucao::SubirAoAtaque, Instrucao::FicarNaDefesa];
        },
    ];
    for mexer in invalidas {
        let mut e = boa.clone();
        mexer(&mut e);
        assert!(matches!(
            apply(&mut world, definir(CASA, e)),
            Err(CoreError::InvalidLineup { .. })
        ));
    }
    let mut desconhecido = boa;
    desconhecido.starters[1].instrucoes = vec![Instrucao::Marcar(PlayerId(9_999))];
    assert_eq!(
        apply(&mut world, definir(CASA, desconhecido)),
        Err(CoreError::NotFound {
            kind: "PlayerId",
            id: 9_999,
        })
    );
    assert_eq!(world, antes);
    Ok(())
}

#[test]
fn shirt_numbers_swap_and_never_repeat_across_the_queue() -> TestResult {
    let mut world = mundo()?;
    apply(&mut world, numerar(5, 10))?;
    apply(&mut world, numerar(2, 7))?;
    // a 10 esta so na fila: os dois permutam, na ordem de envio
    apply(&mut world, numerar(2, 10))?;
    assert_eq!(
        numeracao_prevista(&world, CASA)?,
        [(PlayerId(2), 10), (PlayerId(5), 7)].into()
    );
    // quem nao tinha camisa toma a do dono, que fica sem
    apply(&mut world, numerar(3, 7))?;
    let antes = world.clone();
    for (comando, erro) in [
        (numerar(3, 0), CoreError::InvalidShirtNumber { numero: 0 }),
        (
            numerar(3, 100),
            CoreError::InvalidShirtNumber { numero: 100 },
        ),
        (numerar(11, 4), CoreError::PlayerIneligible { jogador: 11 }),
    ] {
        assert_eq!(apply(&mut world, comando), Err(erro));
    }
    assert_eq!(world, antes);
    check_options(&world)?;
    let prevista = numeracao_prevista(&world, CASA)?;
    let matches = MatchDay { seed: 1 };
    run_day(
        &mut world,
        &default_systems(
            &matches,
            &AberturaDeLigas { seed: 1 },
            &Virada { seed: 1 },
            &Career { seed: 1 },
            &crate::Treinos { seed: 1 },
            &crate::MercadoDia { seed: 1 },
            &crate::PostMatch { seed: 1 },
            &crate::gestao::financas::Financas { seed: 1 },
            &crate::EncerramentoDeCompeticoes { seed: 1 },
        ),
    )?;
    assert_eq!(world.clubes.get(CASA)?.numeracao, prevista);
    assert_eq!(prevista, [(PlayerId(2), 10), (PlayerId(3), 7)].into());
    assert!(Stage::ALL.starts_with(&[Stage::ComandosDoUsuario, Stage::MatchDay]));
    Ok(())
}

#[test]
fn auto_lineup_picks_by_condition_and_suggests_rotation() -> TestResult {
    let mut world = mundo()?;
    let regras = world.conjunto("padrao")?.clone();
    // iguais em tudo, o cansado perde a vaga para um reserva inteiro
    let cansado = auto(&world, CASA)?.starters[5].jogador;
    world.jogadores.get_mut(cansado)?.estado.condicao = 60;
    let e = auto(&world, CASA)?;
    assert!(e.starters.iter().all(|s| s.jogador != cansado));
    assert!(sugestao_rodizio(&world, CASA, &e, &regras.tatica)?.is_empty());

    // muito melhor, joga mesmo cansado, e vem a sugestao de poupar
    world.jogadores.get_mut(cansado)?.atributos.tecnicos.passe = 99;
    let (e, rodizio) = autoescalar(&world, CASA, &regras, None)?.ok_or(CoreError::InvalidRange)?;
    let slot = e.starters.iter().find(|s| s.jogador == cansado);
    let posicao = posicao_na_grade(&regras.tatica, slot.ok_or(CoreError::InvalidRange)?.celula);
    let [sugestao] = rodizio[..] else {
        return Err(CoreError::InvalidRange);
    };
    assert_eq!((sugestao.sai, Some(sugestao.posicao)), (cansado, posicao));
    let entra = sugestao.entra.ok_or(CoreError::InvalidRange)?;
    assert!(e.starters.iter().all(|s| s.jogador != entra));
    // 70 ja e descansado
    world.jogadores.get_mut(cansado)?.estado.condicao = 70;
    assert!(sugestao_rodizio(&world, CASA, &e, &regras.tatica)?.is_empty());
    Ok(())
}

#[test]
fn saved_lineup_replaces_who_became_ineligible() -> TestResult {
    let mut world = mundo()?;
    let mut e = auto(&world, CASA)?;
    e.posture = Posture::Retranca;
    let fora = e.captain;
    e.takers.penaltis = vec![fora];
    e.starters[0].funcao = Funcao::Marcador;
    apply(
        &mut world,
        Command::DefinirEscalacao {
            clube: CASA,
            escalacao: e.clone(),
        },
    )?;
    world.jogadores.get_mut(fora)?.estado.lesao = 3;
    let regras = world.conjunto("padrao")?;
    let lineup = escalar(&world, CASA, regras)?;
    let jogada = lineup.tatica.clone().ok_or(CoreError::InvalidRange)?;
    assert_eq!(lineup.titulares.len(), 11);
    assert!(lineup.titulares.iter().all(|t| t.1 != fora));
    assert_eq!(jogada.posture, Posture::Retranca);
    assert!(jogada.captain != fora && jogada.takers.penaltis.is_empty());
    // o que esta gravado continua como o usuario deixou
    assert_eq!(world.clubes.get(CASA)?.escalacao, Some(e));
    let mut input = input(&world)?;
    input.mandante = lineup;
    MatchState::new(&world, &input, 1)?;

    // sem goleiro no elenco apto, alguem vai para o gol
    let ids = world.clubes.get(CASA)?.profissionais.clone();
    for &id in ids.iter().skip(5) {
        world.jogadores.get_mut(id)?.estado.suspensao = 1;
    }
    for &id in &ids {
        world.jogadores.get_mut(id)?.posicoes = [(Position::Mc, Familiarity::Natural)].into();
    }
    let lineup = escalar(&world, CASA, world.conjunto("padrao")?)?;
    let goleiros = lineup.titulares.iter().filter(|t| t.0 == Position::Gol);
    assert_eq!(goleiros.count(), 1);
    input.mandante = lineup;
    MatchState::new(&world, &input, 1)?;
    Ok(())
}

#[test]
fn the_match_day_uses_the_saved_tactic_deterministically() -> TestResult {
    let mut start = mundo()?;
    tatica(&mut start)?.posturas = [(
        Posture::TudoAoAtaque,
        PesosSetores {
            meio: 15_000,
            ataque: 15_000,
            defesa: 5_000,
        },
    )]
    .into();
    // so o que o `run_day` produziu, em varias seeds
    let placares = |world: &World| -> Result<Vec<_>, CoreError> {
        let mut placares = Vec::new();
        for seed in 0..20 {
            let mut depois = world.clone();
            run_day(
                &mut depois,
                &default_systems(
                    &MatchDay { seed },
                    &AberturaDeLigas { seed },
                    &Virada { seed },
                    &Career { seed },
                    &crate::Treinos { seed },
                    &crate::MercadoDia { seed },
                    &crate::PostMatch { seed },
                    &crate::gestao::financas::Financas { seed },
                    &crate::EncerramentoDeCompeticoes { seed },
                ),
            )?;
            let mut repetido = world.clone();
            run_day(
                &mut repetido,
                &default_systems(
                    &MatchDay { seed },
                    &AberturaDeLigas { seed },
                    &Virada { seed },
                    &Career { seed },
                    &crate::Treinos { seed },
                    &crate::MercadoDia { seed },
                    &crate::PostMatch { seed },
                    &crate::gestao::financas::Financas { seed },
                    &crate::EncerramentoDeCompeticoes { seed },
                ),
            )?;
            assert_eq!(depois, repetido);
            placares.push(depois.partidas.get(MatchId(0))?.resultado);
        }
        Ok(placares)
    };
    let mut ataque = auto(&start, CASA)?;
    ataque.posture = Posture::TudoAoAtaque;
    let mut definido = start.clone();
    apply(
        &mut definido,
        Command::DefinirEscalacao {
            clube: CASA,
            escalacao: ataque,
        },
    )?;
    assert_ne!(placares(&start)?, placares(&definido)?);
    Ok(())
}

#[test]
fn load_checks_the_stored_structure_but_not_fitness() -> TestResult {
    let mut world = mundo()?;
    let boa = auto(&world, CASA)?;
    let mut marcando = boa.clone();
    marcando.starters[1].instrucoes = vec![Instrucao::Marcar(PlayerId(11))];
    let club = world.clubes.get_mut(CASA)?;
    club.escalacao = Some(marcando);
    club.numeracao = [(PlayerId(0), 1), (PlayerId(1), 99)].into();
    check_options(&world)?;
    // lesionado, suspenso ou ja fora do clube continua carregando
    for (i, slot) in boa.starters.iter().take(2).enumerate() {
        let estado = &mut world.jogadores.get_mut(slot.jogador)?.estado;
        estado.lesao = u16::from(i == 0);
        estado.suspensao = u8::from(i == 1);
    }
    // um titular sem camisa na numeracao acima
    let saiu = boa.starters[2..]
        .iter()
        .map(|s| s.jogador)
        .find(|id| id.0 > 1)
        .ok_or(CoreError::InvalidRange)?;
    world
        .clubes
        .get_mut(CASA)?
        .profissionais
        .retain(|&id| id != saiu);
    check_options(&world)?;

    type Mexer = fn(&mut Escalacao);
    let invalidas: [Mexer; 6] = [
        |e| e.starters[1].jogador = e.starters[2].jogador,
        |e| e.starters[1].celula = e.starters[2].celula,
        |e| e.starters[1].celula = None,
        |e| {
            e.starters[1].instrucoes = vec![Instrucao::Marcar(PlayerId(11)); 2];
        },
        |e| e.styles = vec![PlayStyle::BolaLonga; 2],
        |e| e.takers.penaltis = vec![e.captain; 2],
    ];
    for mexer in invalidas {
        let mut e = boa.clone();
        mexer(&mut e);
        let mut ruim = world.clone();
        ruim.clubes.get_mut(CASA)?.escalacao = Some(e);
        assert!(matches!(
            check_options(&ruim),
            Err(CoreError::InvalidLineup { .. })
        ));
    }
    for (numeracao, erro) in [
        (
            vec![(1, 7), (3, 7)],
            CoreError::DuplicateShirtNumber {
                clube: 0,
                numero: 7,
            },
        ),
        (vec![(1, 0)], CoreError::InvalidShirtNumber { numero: 0 }),
        (
            vec![(1, 100)],
            CoreError::InvalidShirtNumber { numero: 100 },
        ),
        (vec![(11, 5)], CoreError::PlayerIneligible { jogador: 11 }),
    ] {
        let mut ruim = world.clone();
        ruim.clubes.get_mut(CASA)?.numeracao = numeracao
            .into_iter()
            .map(|(id, n)| (PlayerId(id), n))
            .collect();
        assert_eq!(check_options(&ruim), Err(erro));
    }
    Ok(())
}

#[test]
fn load_checks_the_queued_tactic_commands() -> TestResult {
    let world = mundo()?;
    let mut e = auto(&world, CASA)?;
    let titular = e.starters[3].jogador;
    e.starters[3].jogador = PlayerId(11);
    let mut ruim = world.clone();
    ruim.comandos_do_usuario
        .push(UserCommand::DefinirEscalacao {
            clube: CASA,
            escalacao: e,
        });
    assert_eq!(
        check_options(&ruim),
        Err(CoreError::PlayerIneligible { jogador: 11 })
    );
    let mut ruim = world;
    ruim.comandos_do_usuario.push(UserCommand::DefinirNumero {
        clube: CASA,
        jogador: titular,
        numero: 100,
    });
    assert_eq!(
        check_options(&ruim),
        Err(CoreError::InvalidShirtNumber { numero: 100 })
    );
    Ok(())
}

#[test]
fn a_saved_lineup_outside_a_smaller_grid_falls_back_to_the_automatic_one() -> TestResult {
    let mut world = mundo()?;
    let mut e = auto(&world, CASA)?;
    e.posture = Posture::Retranca;
    apply(
        &mut world,
        Command::DefinirEscalacao {
            clube: CASA,
            escalacao: e.clone(),
        },
    )?;
    let mut curto = world.conjunto("padrao")?.clone();
    curto.id = "curto".to_owned();
    curto.tatica.grade.truncate(2);
    curto.tatica.formacoes = vec![Formation {
        id: FormationId("5-5-0".to_owned()),
        celulas: (0..2)
            .flat_map(|row| (0..5).map(move |col| Celula { col, row }))
            .collect(),
    }];
    let lineup = escalar(&world, CASA, &curto)?;
    assert_eq!(lineup, escalar_automatico(&world, CASA, &curto)?);
    let jogada = lineup.tatica.ok_or(CoreError::InvalidRange)?;
    assert_eq!(jogada.formation, curto.tatica.formacoes[0].id);
    assert_eq!(jogada.posture, Posture::Equilibrada);
    // nas regras em que cabe, a definida vale
    let lineup = escalar(&world, CASA, world.conjunto("padrao")?)?;
    assert_eq!(lineup.tatica.map(|t| t.posture), Some(Posture::Retranca));
    Ok(())
}

#[test]
fn a_saved_eleven_plays_under_nine_a_side() -> TestResult {
    let mut world = mundo()?;
    let mut e = auto(&world, CASA)?;
    // capitao e cobradores entre os que ficam de fora
    let ultimo = e.starters[10].jogador;
    e.captain = ultimo;
    e.takers.penaltis = vec![ultimo, e.starters[1].jogador];
    e.takers.falta = Some(ultimo);
    e.takers.escanteio = Some(ultimo);
    apply(
        &mut world,
        Command::DefinirEscalacao {
            clube: CASA,
            escalacao: e,
        },
    )?;
    let regras = world.regras.get_mut("padrao");
    regras
        .ok_or(CoreError::InvalidRange)?
        .leis
        .jogadores_em_campo = 9;
    let regras = world.conjunto("padrao")?;
    let mut input = input(&world)?;
    input.mandante = escalar(&world, CASA, regras)?;
    input.visitante = escalar(&world, ClubId(1), regras)?;
    let titulares = &input.mandante.titulares;
    assert_eq!(titulares.len(), 9);
    assert_eq!(titulares.iter().filter(|t| t.0 == Position::Gol).count(), 1);
    let jogada = input.mandante.tatica.as_ref();
    let jogada = jogada.ok_or(CoreError::InvalidRange)?;
    let em_campo = |id| titulares.iter().any(|t| t.1 == id);
    assert!(em_campo(jogada.captain));
    assert_eq!(jogada.takers.penaltis.len(), 1);
    assert!(jogada.takers.penaltis.iter().all(|&id| em_campo(id)));
    assert_eq!((jogada.takers.falta, jogada.takers.escanteio), (None, None));
    MatchState::new(&world, &input, 1)?;
    Ok(())
}

#[test]
fn captain_and_marker_only_count_while_on_the_pitch() -> TestResult {
    let mut world = mundo()?;
    tatica(&mut world)?.capitao_bps = 1_000;
    let mut e = auto(&world, CASA)?;
    let (marcador, alvo) = (e.starters[1].jogador, PlayerId(11));
    e.starters[1].instrucoes = vec![Instrucao::Marcar(alvo)];
    let capitao = e.captain;
    let mut input = input(&world)?;
    input.mandante.tatica = Some(e);
    let tatica = TaticaEmJogo::new(
        &world,
        &world.conjunto("padrao")?.tatica,
        &input.mandante,
        &input.visitante,
    );
    let todos: Vec<PlayerId> = input.mandante.titulares.iter().map(|t| t.1).collect();
    let sem = |fora| todos.iter().copied().filter(move |&id| id != fora);
    assert!(tatica.do_time(todos.iter().copied()).meio > 10_000);
    assert_eq!(tatica.do_time(sem(capitao)), Setores::default());
    assert_eq!(
        tatica.marcados(todos.iter().copied()),
        [alvo].into_iter().collect()
    );
    assert!(tatica.marcados(sem(marcador)).is_empty());
    Ok(())
}

#[test]
fn tactical_grid_moves_swaps_and_blocks() -> TestResult {
    let mut world = mundo()?;
    let regras = world.conjunto("padrao")?.clone();
    let base = auto(&world, CASA)?;
    let mover = |w: &World, id, celula| mover_na_grade(w, CASA, &regras, base.clone(), id, celula);
    let lugar = |e: &Escalacao, id| {
        let slot = e.starters.iter().find(|s| s.jogador == id);
        slot.map(|s| s.celula)
    };
    let [a, b] = [1, 2].map(|i| base.starters[i].clone());

    // permuta atomica de dois titulares
    let trocada = mover(&world, a.jogador, b.celula)?;
    assert_eq!(lugar(&trocada, a.jogador), Some(b.celula));
    assert_eq!(lugar(&trocada, b.jogador), Some(a.celula));
    apply(&mut world.clone(), definir(CASA, trocada))?;

    // reserva toma o lugar
    let reserva = world
        .clubes
        .get(CASA)?
        .profissionais
        .iter()
        .copied()
        .find(|&id| lugar(&base, id).is_none())
        .ok_or(CoreError::InvalidRange)?;
    let com_reserva = mover(&world, reserva, a.celula)?;
    assert_eq!(lugar(&com_reserva, reserva), Some(a.celula));
    assert_eq!(lugar(&com_reserva, a.jogador), None);

    // celula fora da grade, no comando e na movimentacao
    let fora = Some(Celula { col: 5, row: 0 });
    let erro = CoreError::InvalidGridCell { col: 5, row: 0 };
    assert_eq!(mover(&world, a.jogador, fora), Err(erro.clone()));
    let mut ruim = base.clone();
    ruim.starters[1].celula = fora;
    assert_eq!(apply(&mut world, definir(CASA, ruim)), Err(erro));
    assert!(world.comandos_do_usuario.is_empty());

    // o gol nao fica vazio
    let goleiro = base
        .starters
        .iter()
        .find(|s| s.celula.is_none())
        .ok_or(CoreError::InvalidRange)?
        .jogador;
    let vazia = (0..regras.tatica.grade.len() as u8)
        .map(|row| Some(Celula { col: 0, row }))
        .find(|&c| base.starters.iter().all(|s| s.celula != c))
        .ok_or(CoreError::InvalidRange)?;
    assert!(matches!(
        mover(&world, goleiro, vazia),
        Err(CoreError::InvalidLineup { .. })
    ));

    // suspenso e lesionado nao vao a campo; outro titular lesionado e trocado
    world.jogadores.get_mut(reserva)?.estado.suspensao = 1;
    let erro = CoreError::PlayerIneligible { jogador: reserva.0 };
    assert_eq!(mover(&world, reserva, a.celula), Err(erro));
    world.jogadores.get_mut(b.jogador)?.estado.lesao = 3;
    let erro = CoreError::PlayerIneligible {
        jogador: b.jogador.0,
    };
    assert_eq!(mover(&world, b.jogador, a.celula), Err(erro));
    let ajustada = mover(&world, a.jogador, vazia)?;
    assert_eq!(lugar(&ajustada, b.jogador), None);
    assert_eq!(lugar(&ajustada, a.jogador), Some(vazia));
    apply(&mut world, definir(CASA, ajustada.clone()))?;
    assert_eq!(escalacao_prevista(&world, CASA)?, Some(&ajustada));
    Ok(())
}

#[test]
fn tactical_grid_never_brings_the_benched_player_back() -> TestResult {
    let mut world = mundo()?;
    let regras = world.conjunto("padrao")?.clone();
    let base = auto(&world, CASA)?;
    let [sai, lesionado] = [1, 2].map(|i| base.starters[i].clone());
    let reservas: Vec<PlayerId> = world
        .clubes
        .get(CASA)?
        .profissionais
        .iter()
        .copied()
        .filter(|&id| base.starters.iter().all(|s| s.jogador != id))
        .collect();
    let entra = *reservas.last().ok_or(CoreError::InvalidRange)?;
    // sem outro reserva apto, so quem acabou de sair sobraria para a vaga
    for &id in reservas.iter().filter(|&&id| id != entra) {
        world.jogadores.get_mut(id)?.estado.suspensao = 1;
    }
    world.jogadores.get_mut(lesionado.jogador)?.estado.lesao = 3;
    let e = mover_na_grade(&world, CASA, &regras, base, entra, sai.celula)?;
    assert!(e.starters.iter().all(|s| s.jogador != sai.jogador));
    Ok(())
}

#[test]
fn tactics_panels_rotation_below_70_fills_with_the_fittest() -> TestResult {
    let mut world = mundo()?;
    let regras = world.conjunto("padrao")?.clone();
    let e = auto(&world, CASA)?;
    let ids: Vec<PlayerId> = world.clubes.get(CASA)?.profissionais.clone();
    // todos cansados, menos nenhum: os reservas estao melhores que dois titulares
    for &id in &ids {
        let titular = e.starters.iter().any(|s| s.jogador == id);
        world.jogadores.get_mut(id)?.estado.condicao = if titular { 90 } else { 60 };
    }
    let linha: Vec<PlayerId> = e
        .starters
        .iter()
        .filter(|s| s.celula.is_some())
        .map(|s| s.jogador)
        .collect();
    world.jogadores.get_mut(linha[0])?.estado.condicao = 40;
    // 69 nao e descansado, e nenhum reserva esta melhor
    world.jogadores.get_mut(linha[1])?.estado.condicao = 69;
    let (nova, plano) = aplicar_rodizio(&world, CASA, &regras, e.clone())?;
    let [a, b] = plano[..] else {
        return Err(CoreError::InvalidRange);
    };
    let de = |id| plano.iter().find(|r| r.sai == id).and_then(|r| r.entra);
    let entra = de(linha[0]).ok_or(CoreError::InvalidRange)?;
    assert_eq!(world.jogadores.get(entra)?.estado.condicao, 60);
    assert_eq!(de(linha[1]), None);
    assert!([a.sai, b.sai].contains(&linha[1]));
    assert!(nova.starters.iter().any(|s| s.jogador == entra));
    assert!(nova.starters.iter().any(|s| s.jogador == linha[1]));
    assert!(nova.starters.iter().all(|s| s.jogador != linha[0]));
    check_escalacao(&world, CASA, &nova)?;
    assert_eq!(aplicar_rodizio(&world, CASA, &regras, e)?.0, nova);
    Ok(())
}

#[test]
fn tactics_panels_adjustments_takers_and_strength() -> TestResult {
    let mut world = mundo()?;
    // uma segunda formacao: a primeira com um atacante recuado
    let formacoes = &mut tatica(&mut world)?.formacoes;
    let mut recuada = formacoes[0].clone();
    recuada.id = FormationId("recuada".to_owned());
    let ultima = recuada.celulas.len() - 1;
    let ocupadas = recuada.celulas.clone();
    let livre = (0..5)
        .map(|col| Celula { col, row: 2 })
        .find(|c| !ocupadas.contains(c));
    recuada.celulas[ultima] = livre.ok_or(CoreError::InvalidRange)?;
    formacoes.push(recuada);
    let ataque_total = PesosSetores {
        meio: 10_000,
        ataque: 11_500,
        defesa: 8_000,
    };
    tatica(&mut world)?
        .posturas
        .insert(Posture::TudoAoAtaque, ataque_total);
    let regras = world.conjunto("padrao")?.clone();
    let e = auto(&world, CASA)?;
    let ajuste = |e: &Escalacao, a| definir_tatica(&world, CASA, &regras, e.clone(), a);

    let mut ordem = ordem_penaltis(&world, &e)?;
    ordem.swap(0, 1);
    let batida = ajuste(&e, AjusteTatico::Penaltis(ordem.clone()))?;
    assert_eq!(ordem_penaltis(&world, &batida)?, ordem);
    check_escalacao(&world, CASA, &batida)?;

    let falta = ordem[5];
    let cobrada = ajuste(&e, AjusteTatico::Falta(Some(falta)))?;
    check_escalacao(&world, CASA, &cobrada)?;
    let mut com_falta = world.clone();
    com_falta.clubes.get_mut(CASA)?.escalacao = Some(cobrada);
    assert_eq!(estado(&com_falta)?.times[0].tatica.falta, Some(falta));

    let estilo = |e: &Escalacao, estilo| {
        ajuste(
            e,
            AjusteTatico::Estilo {
                estilo,
                ativo: true,
            },
        )
    };
    let alta = estilo(&e, PlayStyle::MarcacaoAlta)?;
    assert_eq!(
        estilo(&alta, PlayStyle::MarcacaoBaixa)?.styles,
        [PlayStyle::MarcacaoBaixa]
    );

    let outra = regras.tatica.formacoes[1].id.clone();
    let mudada = ajuste(&e, AjusteTatico::Formacao(outra.clone()))?;
    assert_eq!(mudada.formation, outra);
    check_escalacao(&world, CASA, &mudada)?;

    let forca = |e: &Escalacao| forca_do_time(&world, CASA, &regras, e.clone());
    let base = forca(&e)?;
    let ofensiva = forca(&ajuste(&e, AjusteTatico::Postura(Posture::TudoAoAtaque))?)?;
    assert!(base.geral > 0);
    assert!(ofensiva.ataque > base.ataque && ofensiva.defesa < base.defesa);

    let mut atual = ajuste(&e, AjusteTatico::Postura(Posture::Retranca))?;
    atual.takers.penaltis = ordem.clone();
    let nova = escalacao_automatica(&world, CASA, &regras, &atual)?;
    assert_eq!(nova.posture, Posture::Retranca);
    assert_eq!(nova.takers.penaltis, ordem);
    Ok(())
}

#[test]
fn tactics_panels_free_kick_shot_belongs_to_the_designated_taker() -> TestResult {
    let mut world = mundo()?;
    let mut e = auto(&world, CASA)?;
    let linha: Vec<PlayerId> = e
        .starters
        .iter()
        .filter(|s| s.celula.is_some())
        .map(|s| s.jogador)
        .collect();
    let (designado, artilheiro) = (linha[0], linha[1]);
    for (id, nota) in [(designado, 1), (artilheiro, 99)] {
        world.jogadores.get_mut(id)?.atributos.tecnicos.finalizacao = nota;
    }
    e.takers.falta = Some(designado);
    world.clubes.get_mut(CASA)?.escalacao = Some(e);
    let regras = world.conjunto("padrao")?;
    let mut entrada = input(&world)?;
    entrada.mandante = escalar(&world, CASA, regras)?;
    entrada.visitante = escalar(&world, ClubId(1), regras)?;
    let mut cobrancas = 0;
    for seed in 0..40 {
        let mut state = MatchState::new(&world, &entrada, seed)?;
        while state.fase != crate::MatchPhase::Encerrada {
            let em_campo = state.times[0].jogadores.iter().any(|j| j.id == designado);
            let eventos = crate::step_minute(&world, &mut state, seed)?;
            // so a cobranca direta poe o chute logo depois da falta
            for par in eventos.windows(2) {
                if let [
                    GameEventKind::FaltaCometida(_),
                    GameEventKind::ChuteDado(chute),
                ] = par
                    && chute.clube == CASA
                    && em_campo
                {
                    assert_eq!(chute.jogador, designado);
                    cobrancas += 1;
                }
            }
        }
    }
    assert!(cobrancas > 0);
    Ok(())
}

#[test]
fn tactics_panels_tired_goalkeeper_only_swaps_with_a_goalkeeper() -> TestResult {
    let mut world = mundo()?;
    // um segundo goleiro no banco
    world.jogadores.get_mut(PlayerId(1_001))?.posicoes =
        [(Position::Gol, Familiarity::Natural)].into();
    let regras = world.conjunto("padrao")?.clone();
    let e = auto(&world, CASA)?;
    let gol = e.starters.iter().find(|s| s.celula.is_none());
    let gol = gol.ok_or(CoreError::InvalidRange)?.jogador;
    let mut reserva = None;
    for id in world.clubes.get(CASA)?.profissionais.clone() {
        let p = world.jogadores.get_mut(id)?;
        let goleiro = p.setor() == Some(crate::Setor::Goleiro);
        p.estado.condicao = 100;
        if goleiro && id != gol {
            p.estado.condicao = 30;
            reserva = Some(id);
        }
    }
    let reserva = reserva.ok_or(CoreError::InvalidRange)?;
    world.jogadores.get_mut(gol)?.estado.condicao = 40;
    let plano = sugestao_rodizio(&world, CASA, &e, &regras.tatica)?;
    assert_eq!((plano.len(), plano[0].sai, plano[0].entra), (1, gol, None));
    world.jogadores.get_mut(reserva)?.estado.condicao = 90;
    let plano = sugestao_rodizio(&world, CASA, &e, &regras.tatica)?;
    assert_eq!(plano[0].entra, Some(reserva));
    Ok(())
}

#[test]
fn tactics_panels_the_most_tired_gets_the_only_rested_reserve() -> TestResult {
    let mut world = mundo()?;
    let regras = world.conjunto("padrao")?.clone();
    let e = auto(&world, CASA)?;
    let titular = |id| e.starters.iter().any(|s| s.jogador == id);
    let mut descansado = None;
    for id in world.clubes.get(CASA)?.profissionais.clone() {
        let p = world.jogadores.get_mut(id)?;
        p.estado.condicao = if titular(id) { 100 } else { 30 };
        let goleiro = p.setor() == Some(crate::Setor::Goleiro);
        if !titular(id) && !goleiro && descansado.is_none() {
            p.estado.condicao = 90;
            descansado = Some(id);
        }
    }
    let linha: Vec<PlayerId> = e
        .starters
        .iter()
        .filter(|s| s.celula.is_some())
        .map(|s| s.jogador)
        .collect();
    // o menos cansado vem antes na escalacao
    world.jogadores.get_mut(linha[0])?.estado.condicao = 69;
    world.jogadores.get_mut(linha[1])?.estado.condicao = 40;
    let plano = sugestao_rodizio(&world, CASA, &e, &regras.tatica)?;
    let de = |id| plano.iter().find(|r| r.sai == id).map(|r| r.entra);
    assert_eq!(de(linha[1]), Some(descansado));
    assert_eq!(de(linha[0]), Some(None));
    Ok(())
}

#[test]
fn tactics_panels_remaining_arms_and_automatic_lineup_keeps_choices() -> TestResult {
    let world = mundo()?;
    let regras = world.conjunto("padrao")?.clone();
    let e = auto(&world, CASA)?;
    let ajuste = |e: &Escalacao, a| definir_tatica(&world, CASA, &regras, e.clone(), a);
    let outro = e.starters.iter().find(|s| s.jogador != e.captain);
    let outro = outro.ok_or(CoreError::InvalidRange)?.jogador;
    let instrucoes = vec![Instrucao::FicarNaDefesa];
    let mut atual = e.clone();
    for a in [
        AjusteTatico::Capitao(outro),
        AjusteTatico::Escanteio(Some(outro)),
        AjusteTatico::Funcao {
            jogador: outro,
            funcao: Funcao::Armador,
        },
        AjusteTatico::Instrucoes {
            jogador: outro,
            instrucoes: instrucoes.clone(),
        },
        AjusteTatico::Estilo {
            estilo: PlayStyle::ContraAtaque,
            ativo: true,
        },
        AjusteTatico::Estilo {
            estilo: PlayStyle::BolaLonga,
            ativo: true,
        },
        AjusteTatico::Estilo {
            estilo: PlayStyle::ContraAtaque,
            ativo: false,
        },
    ] {
        atual = ajuste(&atual, a)?;
    }
    check_escalacao(&world, CASA, &atual)?;
    let nova = escalacao_automatica(&world, CASA, &regras, &atual)?;
    for e in [&atual, &nova] {
        assert_eq!((e.captain, e.takers.escanteio), (outro, Some(outro)));
        assert_eq!(e.styles, [PlayStyle::BolaLonga]);
        let slot = e.starters.iter().find(|s| s.jogador == outro);
        let slot = slot.ok_or(CoreError::InvalidRange)?;
        assert_eq!(
            (slot.funcao, &slot.instrucoes),
            (Funcao::Armador, &instrucoes)
        );
    }
    Ok(())
}

#[test]
fn tactics_panels_penalty_order_survives_an_injured_saved_starter() -> TestResult {
    let mut world = mundo()?;
    let regras = world.conjunto("padrao")?.clone();
    let e = auto(&world, CASA)?;
    let mut ordem = ordem_penaltis(&world, &e)?;
    ordem.swap(0, 1);
    let lesionado = ordem[3];
    let estado = &mut world.jogadores.get_mut(lesionado)?.estado;
    (estado.lesao, estado.lesao_desde) = (5, None);
    let nova = definir_tatica(
        &world,
        CASA,
        &regras,
        e,
        AjusteTatico::Penaltis(ordem.clone()),
    )?;
    check_escalacao(&world, CASA, &nova)?;
    ordem.retain(|&id| id != lesionado);
    assert_eq!(nova.takers.penaltis, ordem);
    Ok(())
}

/// Story 21.3: a tatica sai e volta igual; noutro clube, mantem formacao,
/// postura, estilos, funcoes e instrucoes, com o elenco de la.
#[test]
fn portable_tactic_round_trips_and_falls_back_to_the_squad() -> TestResult {
    let world = mundo()?;
    let regras = world.conjunto("padrao")?.clone();
    let mut e = auto(&world, CASA)?;
    e.posture = Posture::Ofensiva;
    e.styles = vec![PlayStyle::MarcacaoAlta];
    e.starters[3].funcao = Funcao::Armador;
    e.starters[3].instrucoes = vec![Instrucao::SubirAoAtaque, Instrucao::Marcar(PlayerId(9999))];
    e.takers.penaltis = vec![e.starters[5].jogador, e.starters[2].jogador];
    let t = TaticaPortavel::from(&e);
    assert_eq!(t.lugares[3].instrucoes, vec![Instrucao::SubirAoAtaque]);

    let volta = aplicar_tatica_portavel(&world, CASA, &regras, &t)?;
    let mut esperado = e.clone();
    esperado.starters[3].instrucoes = vec![Instrucao::SubirAoAtaque];
    assert_eq!(volta, esperado);

    let fora = ClubId(1);
    let outro = aplicar_tatica_portavel(&world, fora, &regras, &t)?;
    check_escalacao(&world, fora, &outro)?;
    assert_eq!(
        (outro.posture, &outro.styles),
        (Posture::Ofensiva, &e.styles)
    );
    assert_eq!(outro.starters[3].funcao, Funcao::Armador);
    assert!(outro.starters.iter().all(|s| !e.usa(s.jogador)));
    assert!(outro.takers.penaltis.is_empty());

    let mut ruim = t.clone();
    ruim.formacao = FormationId("9-0-1".into());
    assert!(matches!(
        aplicar_tatica_portavel(&world, CASA, &regras, &ruim),
        Err(crate::CoreError::InvalidLineup {
            motivo: "formacao desconhecida",
            ..
        })
    ));
    let mut ruim = t;
    ruim.lugares.pop();
    assert!(matches!(
        aplicar_tatica_portavel(&world, CASA, &regras, &ruim),
        Err(crate::CoreError::InvalidLineup {
            motivo: "sao 11 titulares",
            ..
        })
    ));
    Ok(())
}
