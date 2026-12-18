//! `Truth` x apito de campo, protocolo do VAR e o efeito dele na partida.

use std::collections::BTreeSet;

use uaifoot_rules::{CompetitionDef, FaixaSegundos, ReviewablePlay, VarConfig};

use super::*;
use crate::MatchPhase;
use crate::match_sim::tests::{input, world};
use crate::{
    Competition, CompetitionId, Date, EventKind, MatchInput, NameId, NationId, OpcaoAjustavel,
    PlayerId, RefereeId, SeedTree, SystemTag, World, apply, simular, step_minute,
};

type TestResult = Result<(), CoreError>;

const COM_VAR: CompetitionId = CompetitionId(0);
const SEM_VAR: CompetitionId = CompetitionId(1);

const TUDO: VarAtivo = VarAtivo {
    semiautomatico: true,
    escanteio: true,
};

const SO_SEMIAUTOMATICO: CompetitionId = CompetitionId(2);
const SO_ESCANTEIO: CompetitionId = CompetitionId(3);

/// O mundo de teste com o pior arbitro possivel e duas competicoes.
fn cenario() -> Result<(World, MatchInput), CoreError> {
    let mut world = world()?;
    for (id, disponivel, semiautomatico, escanteio) in [
        (COM_VAR, true, true, true),
        (SEM_VAR, false, false, false),
        (SO_SEMIAUTOMATICO, true, true, false),
        (SO_ESCANTEIO, true, false, true),
    ] {
        let def = CompetitionDef {
            id: format!("c{}", id.0),
            nome: "c".to_owned(),
            regras: "padrao".to_owned(),
            participantes: Vec::new(),
            serie: None,
            renovacao: None,
            valid_from: 2027,
            valid_until: None,
            var_disponivel: disponivel,
            var_padrao_ativo: disponivel,
            impedimento_semiautomatico: semiautomatico,
            window: None,
            world_cup_pause: false,
            exclude_continental: false,
            virada: None,
            divisao: None,
            fases: Vec::new(),
            estado: None,
            var_revisa_escanteio: escanteio,
        };
        let competicao = Competition { origem: None, def };
        world.competicoes.insert(id, competicao)?;
    }
    let arbitro = Referee {
        origem: None,
        nome: NameId(0),
        pais: NationId(0),
        precisao: 1,
        rigor_cartoes: 50,
        condicionamento: 1,
    };
    world.arbitros.insert(RefereeId(0), arbitro)?;
    let regras = world
        .regras
        .get_mut("padrao")
        .ok_or(CoreError::InvalidRange)?;
    regras.leis.var.lances_revisaveis = [
        ReviewablePlay::Gol,
        ReviewablePlay::Penalti,
        ReviewablePlay::VermelhoDireto,
        ReviewablePlay::SegundoAmareloErrado,
        ReviewablePlay::IdentidadeErrada,
        ReviewablePlay::Escanteio,
    ]
    .into();
    let mut input = input(&world)?;
    input.arbitro = Some(RefereeId(0));
    input.competicao = Some(COM_VAR);
    Ok((world, input))
}

fn config() -> Result<VarConfig, CoreError> {
    Ok(cenario()?.0.leis_do_conjunto("padrao")?.var.clone())
}

fn rng(n: u32) -> Result<ChaCha8Rng, CoreError> {
    let data = Date::new(2027, 1, 16)?;
    Ok(SeedTree::stream(1, SystemTag::Partida, 0, data, n, None))
}

/// `(tipo, verdade, apito)` de cada erro possivel e o modo que o corrige.
fn erros() -> [(ReviewablePlay, PlayCall, PlayCall, VarReviewMode); 11] {
    use PlayCall::*;
    use ReviewablePlay as R;
    use VarReviewMode::{FactualOverride as Factual, OnFieldMonitor as Monitor};
    let (a, b) = (PlayerId(1), PlayerId(2));
    [
        (R::Gol, Impedimento, Gol, Factual),
        (R::Gol, Gol, BolaFora, Factual),
        (R::Gol, Impedimento, SemImpedimento, Factual),
        (R::Escanteio, TiroDeMeta, Escanteio, Factual),
        (R::Gol, FaltaNoAtaque, Gol, Monitor),
        (R::Penalti, Penalti, SemPenalti, Monitor),
        (R::Penalti, SemPenalti, Penalti, Monitor),
        (R::VermelhoDireto, SemCartao, Vermelho(a), Monitor),
        (R::VermelhoDireto, Vermelho(a), Amarelo(a), Monitor),
        (R::SegundoAmareloErrado, SemCartao, Amarelo(a), Monitor),
        (R::IdentidadeErrada, Amarelo(a), Amarelo(b), Monitor),
    ]
}

#[test]
fn the_protocol_fixes_clear_errors_only_with_var_on() -> TestResult {
    let mut config = config()?;
    for (n, (tipo, truth, campo, esperado)) in (0..).zip(erros()) {
        let julgar = |config: &VarConfig, var, campo| {
            adjudicate_play(config, var, tipo, truth, campo, &mut rng(n)?)
        };
        let faixa = |r: &AdjudicationResult, f: FaixaSegundos| {
            r.review.is_some_and(|(_, s)| (f.min..=f.max).contains(&s))
        };
        let r = julgar(&config, Some(TUDO), campo)?;
        assert_eq!(r.final_call, truth, "{n}");
        assert_eq!(r.review.map(|x| x.0), Some(esperado), "{n}");
        let impedimento = truth.de_impedimento() || campo.de_impedimento();
        let duracao = match esperado {
            VarReviewMode::OnFieldMonitor => config.monitor_s,
            _ if impedimento => config.semiautomatico_s,
            _ if tipo == ReviewablePlay::Escanteio => config.escanteio_s,
            _ => config.correcao_factual_s,
        };
        assert!(faixa(&r, duracao), "{n} {r:?}");
        // sem o semiautomatico o impedimento leva o tempo da correcao comum
        let manual = VarAtivo {
            semiautomatico: false,
            ..TUDO
        };
        if impedimento {
            let r = julgar(&config, Some(manual), campo)?;
            assert!(faixa(&r, config.correcao_factual_s), "{n} {r:?}");
        }
        // decisao certa: checagem silenciosa
        let certo = julgar(&config, Some(TUDO), truth)?;
        assert_eq!(
            certo.review.map(|x| x.0),
            Some(VarReviewMode::SilentConfirm)
        );
        assert!(faixa(&certo, config.checagem_silenciosa_s));
        // VAR desligado: o erro fica
        let fica = julgar(&config, None, campo)?;
        assert_eq!((fica.final_call, fica.review), (campo, None), "{n}");
        // lance fora do protocolo da competicao
        let mut vazio = config.clone();
        vazio.lances_revisaveis.clear();
        assert_eq!(julgar(&vazio, Some(TUDO), campo)?.review, None);
        // sem erro claro o monitor so vale para identidade
        config.erro_claro_bps = 0;
        let r = julgar(&config, Some(TUDO), campo)?;
        let identidade = tipo == ReviewablePlay::IdentidadeErrada;
        let corrige = identidade || esperado == VarReviewMode::FactualOverride;
        assert_eq!(r.final_call, if corrige { truth } else { campo }, "{n}");
        config.erro_claro_bps = 10_000;
    }
    // a revisao de escanteio e opcional na competicao
    let sem_escanteio = VarAtivo {
        escanteio: false,
        ..TUDO
    };
    let r = adjudicate_play(
        &config,
        Some(sem_escanteio),
        ReviewablePlay::Escanteio,
        PlayCall::TiroDeMeta,
        PlayCall::Escanteio,
        &mut rng(0)?,
    )?;
    assert_eq!((r.final_call, r.review), (PlayCall::Escanteio, None));
    Ok(())
}

#[test]
fn referee_errors_follow_precision_stamina_and_strictness() {
    let arbitro = |precisao, rigor_cartoes, condicionamento| Arbitro {
        precisao,
        rigor_cartoes,
        condicionamento,
    };
    let chance = |a: Arbitro, minuto| a.chance_de_erro(minuto, Vies::Nenhum);
    assert!(chance(arbitro(40, 50, 60), 10) > chance(arbitro(90, 50, 60), 10));
    // o desgaste so aparece com o tempo, e menos em quem esta bem fisicamente
    let (fraco, forte) = (arbitro(60, 50, 20), arbitro(60, 50, 90));
    assert_eq!(chance(fraco, 0), chance(forte, 0));
    assert!(chance(fraco, 90) > chance(forte, 90));
    assert!(chance(forte, 90) > chance(forte, 0));
    let (duro, brando) = (arbitro(60, 90, 60), arbitro(60, 10, 60));
    for (vies, mais) in [(Vies::Punir, duro), (Vies::Aliviar, brando)] {
        let menos = if mais == duro { brando } else { duro };
        assert!(mais.chance_de_erro(30, vies) > menos.chance_de_erro(30, vies));
    }
    assert_eq!(chance(duro, 30), chance(brando, 30));
}

#[test]
fn var_follows_the_save_option_only_where_available() -> TestResult {
    let (mut world, mut input) = cenario()?;
    let var = |world: &World, input: &MatchInput| -> Result<_, CoreError> {
        Ok(MatchState::new(world, input, 1)?.var)
    };
    assert_eq!(var(&world, &input)?, Some(TUDO));
    for (comp, semiautomatico, escanteio) in [
        (SO_SEMIAUTOMATICO, true, false),
        (SO_ESCANTEIO, false, true),
    ] {
        input.competicao = Some(comp);
        let esperado = VarAtivo {
            semiautomatico,
            escanteio,
        };
        assert_eq!(var(&world, &input)?, Some(esperado));
    }
    input.competicao = Some(COM_VAR);
    let opcao =
        |comp, ativo| crate::Command::DefinirOpcao(OpcaoAjustavel::VarCompeticao { comp, ativo });
    apply(&mut world, opcao(COM_VAR, false))?;
    // o semiautomatico desliga pela mesma chave
    assert_eq!(var(&world, &input)?, None);
    assert_eq!(
        apply(&mut world, opcao(SEM_VAR, true)),
        Err(CoreError::VarUnavailableForCompetition { competicao: 1 })
    );
    // nem forcando a opcao no mundo
    world.opcoes.var_por_competicao.insert(SEM_VAR, true);
    input.competicao = Some(SEM_VAR);
    assert_eq!(var(&world, &input)?, None);
    input.competicao = None;
    assert_eq!(var(&world, &input)?, None);
    Ok(())
}

/// O que os eventos de um minuto devem mostrar depois de uma revisao.
fn conferir_revisao(eventos: &[GameEventKind], revisao: GameEventKind) -> TestResult {
    let GameEventKind::DecisaoRevisada {
        tipo,
        modo,
        campo,
        decisao,
        ..
    } = revisao
    else {
        return Err(CoreError::InvalidRange);
    };
    assert_ne!(modo, VarReviewMode::SilentConfirm);
    assert_ne!(campo, decisao);
    // so a origem de um gol leva impedimento ao VAR: o de jogo corrido, nao
    assert!(
        ![campo, decisao].contains(&PlayCall::SemImpedimento),
        "{revisao:?}"
    );
    let tem = |kind| eventos.iter().any(|e| e.kind() == kind);
    let amarelo = |id| {
        eventos
            .iter()
            .any(|e| matches!(e, GameEventKind::CartaoAmarelo(l) if l.jogador == id))
    };
    let vermelho = |id| {
        eventos
            .iter()
            .any(|e| matches!(e, GameEventKind::CartaoVermelho(l) if l.jogador == id))
    };
    let gol = tem(EventKind::GolMarcado) || tem(EventKind::GolContraMarcado);
    match decisao {
        PlayCall::Gol => assert!(gol, "{eventos:?}"),
        PlayCall::FaltaNoAtaque | PlayCall::BolaFora => assert!(!gol, "{eventos:?}"),
        PlayCall::Impedimento => assert!(!gol && tem(EventKind::ImpedimentoMarcado)),
        PlayCall::SemImpedimento => {}
        PlayCall::Penalti => assert!(tem(EventKind::PenaltiMarcado), "{tipo:?} {eventos:?}"),
        PlayCall::SemPenalti => assert!(!tem(EventKind::PenaltiMarcado), "{eventos:?}"),
        PlayCall::Escanteio => assert!(tem(EventKind::EscanteioConquistado)),
        PlayCall::TiroDeMeta => {}
        PlayCall::Amarelo(id) => assert!(amarelo(id), "{eventos:?}"),
        PlayCall::Vermelho(id) => assert!(vermelho(id), "{eventos:?}"),
        PlayCall::SemCartao => {}
    }
    // o cartao de campo que foi revisto nunca chega a valer
    if let Some(id) = campo.cartao_de()
        && decisao.cartao_de() != Some(id)
    {
        assert!(!amarelo(id) && !vermelho(id), "{revisao:?} {eventos:?}");
    }
    Ok(())
}

#[test]
fn reviews_change_the_match_and_add_stoppage_time() -> TestResult {
    let (world, input) = cenario()?;
    let mut tipos = BTreeSet::new();
    for seed in 0..1_500 {
        let mut state = MatchState::new(&world, &input, seed)?;
        let base = state.acrescimos;
        let (mut gols, mut eventos_s) = (0u32, [0u16; 2]);
        while state.fase != MatchPhase::Encerrada {
            let tempo = usize::from(state.fase == MatchPhase::SegundoTempo);
            let eventos = step_minute(&world, &mut state, seed)?;
            for &evento in &eventos {
                match evento {
                    GameEventKind::DecisaoRevisada { tipo, segundos, .. } => {
                        tipos.insert(tipo);
                        eventos_s[tempo] += segundos;
                        conferir_revisao(&eventos, evento)?;
                    }
                    GameEventKind::GolMarcado(_) | GameEventKind::GolContraMarcado(_) => gols += 1,
                    GameEventKind::VitoriaPorWo { .. } => return Err(CoreError::InvalidRange),
                    _ => {}
                }
            }
        }
        let r = state.resultado();
        assert_eq!(gols, u32::from(r.gols_mandante + r.gols_visitante));
        for tempo in 0..2 {
            // as checagens silenciosas somam sem evento
            assert!(state.var_segundos[tempo] >= eventos_s[tempo]);
            let extra = state.var_segundos[tempo].div_ceil(60);
            assert_eq!(u16::from(r.acrescimos[tempo] - base[tempo]), extra);
        }
        assert!(state.var_segundos[0] > 0);
    }
    let leis = &world.leis_do_conjunto("padrao")?.var.lances_revisaveis;
    assert_eq!(&tipos, leis);
    assert_eq!(simular(&world, &input, 9)?, simular(&world, &input, 9)?);
    Ok(())
}

#[test]
fn without_var_the_field_call_stands() -> TestResult {
    let (world, input) = cenario()?;
    let mut sem = input.clone();
    sem.competicao = Some(SEM_VAR);
    let mut certo = sem.clone();
    certo.arbitro = None;
    let mut erraram = 0;
    for seed in 0..100 {
        let mut state = MatchState::new(&world, &sem, seed)?;
        let base = state.acrescimos;
        let mut eventos = Vec::new();
        while state.fase != MatchPhase::Encerrada {
            eventos.extend(step_minute(&world, &mut state, seed)?);
        }
        assert_eq!((state.acrescimos, state.var_segundos), (base, [0; 4]));
        assert!(
            eventos
                .iter()
                .all(|e| e.kind() != EventKind::DecisaoRevisada)
        );
        erraram += u32::from(eventos != simular(&world, &certo, seed)?.1);

        // ate a primeira revisao, ligar o VAR nao muda o apito de campo
        let mut com = MatchState::new(&world, &input, seed)?;
        let mut sem = MatchState::new(&world, &sem, seed)?;
        while com.fase == MatchPhase::PrimeiroTempo {
            let revisados = step_minute(&world, &mut com, seed)?;
            if revisados
                .iter()
                .any(|e| e.kind() == EventKind::DecisaoRevisada)
            {
                break;
            }
            assert_eq!(step_minute(&world, &mut sem, seed)?, revisados, "{seed}");
            if sem.fase != MatchPhase::PrimeiroTempo {
                break;
            }
        }
    }
    assert!(erraram > 50, "{erraram}");
    Ok(())
}

/// Os eventos da partida inteira e o estado no apito final.
fn jogar(
    world: &World,
    input: &MatchInput,
    seed: u64,
) -> Result<(MatchState, Vec<GameEventKind>, u32), CoreError> {
    let mut state = MatchState::new(world, input, seed)?;
    let (mut eventos, mut passos) = (Vec::new(), 0);
    while state.fase != MatchPhase::Encerrada {
        eventos.extend(step_minute(world, &mut state, seed)?);
        passos += 1;
    }
    Ok((state, eventos, passos))
}

#[test]
fn without_a_referee_nothing_is_drawn_even_with_var() -> TestResult {
    let (world, mut com) = cenario()?;
    com.arbitro = None;
    let mut sem = com.clone();
    sem.competicao = None;
    for seed in 0..100 {
        let (state, eventos, _) = jogar(&world, &com, seed)?;
        let (outro, esperados, _) = jogar(&world, &sem, seed)?;
        assert!(state.var.is_some());
        assert_eq!(state.var_segundos, [0; 4], "{seed}");
        assert_eq!(state.acrescimos, outro.acrescimos);
        assert_eq!(eventos, esperados);
    }
    Ok(())
}

/// Cada minuto e jogado sem e com VAR a partir do mesmo estado: o apito de
/// campo e o mesmo, entao o que o VAR corrige tem de ter valido sem ele.
#[test]
fn without_var_each_wrong_call_takes_effect() -> TestResult {
    let (world, mut input) = cenario()?;
    input.competicao = None;
    // gol dado e anulado, penalti dado e ignorado, escanteio dado e negado
    let mut vistos = [0u32; 6];
    for seed in 0..3_000 {
        let mut state = MatchState::new(&world, &input, seed)?;
        while state.fase != MatchPhase::Encerrada {
            let mut com = state.clone();
            com.var = Some(TUDO);
            let sem = step_minute(&world, &mut state, seed)?;
            let com = step_minute(&world, &mut com, seed)?;
            for revisao in &com {
                let &GameEventKind::DecisaoRevisada {
                    tipo,
                    campo,
                    decisao,
                    ..
                } = revisao
                else {
                    continue;
                };
                let gols = |e: &[GameEventKind]| {
                    e.iter().any(|e| {
                        matches!(
                            e.kind(),
                            EventKind::GolMarcado | EventKind::GolContraMarcado
                        )
                    })
                };
                let penalti =
                    |e: &[GameEventKind]| e.iter().any(|e| e.kind() == EventKind::PenaltiMarcado);
                // sem o escanteio que vem de uma contagem estourada
                let escanteio = |e: &[GameEventKind]| {
                    e.iter().enumerate().any(|(i, ev)| {
                        ev.kind() == EventKind::EscanteioConquistado
                            && (i == 0 || e[i - 1].kind() != EventKind::ContagemEstourada)
                    })
                };
                let familia = match (tipo, campo) {
                    (ReviewablePlay::Gol, PlayCall::Gol) => {
                        assert!(gols(&sem) && !gols(&com), "{seed} {sem:?}");
                        0
                    }
                    (ReviewablePlay::Gol, _) if decisao == PlayCall::Gol => {
                        assert!(!gols(&sem) && gols(&com), "{seed} {sem:?}");
                        1
                    }
                    (ReviewablePlay::Penalti, PlayCall::Penalti) => {
                        assert!(penalti(&sem) && !penalti(&com), "{seed} {sem:?}");
                        // a falta inventada nao traz cartao nem lesao: so os que o minuto
                        // teria de qualquer jeito (comissao, sem contato)
                        let punicoes = |e: &[GameEventKind]| {
                            e.iter()
                                .filter(|e| {
                                    matches!(
                                        e.kind(),
                                        EventKind::CartaoAmarelo
                                            | EventKind::CartaoVermelho
                                            | EventKind::JogadorLesionado
                                            | EventKind::AtendimentoMedico
                                    )
                                })
                                .copied()
                                .collect::<Vec<_>>()
                        };
                        assert_eq!(punicoes(&sem), punicoes(&com), "{seed}");
                        2
                    }
                    (ReviewablePlay::Penalti, _) => {
                        assert!(!penalti(&sem) && penalti(&com), "{seed} {sem:?}");
                        3
                    }
                    (ReviewablePlay::Escanteio, PlayCall::Escanteio) => {
                        assert!(escanteio(&sem) && !escanteio(&com), "{seed} {sem:?}");
                        4
                    }
                    (ReviewablePlay::Escanteio, _) => {
                        assert!(!escanteio(&sem) && escanteio(&com), "{seed} {sem:?}");
                        5
                    }
                    _ => continue,
                };
                vistos[familia] += 1;
            }
        }
    }
    assert!(vistos.iter().all(|&n| n > 0), "{vistos:?}");
    Ok(())
}

#[test]
fn a_strict_referee_books_more_and_invents_more_penalties() -> TestResult {
    let (world, input) = cenario()?;
    let mut sem_var = input.clone();
    sem_var.competicao = None;
    let contar = |rigor| -> Result<(u32, u32), CoreError> {
        let mut world = world.clone();
        let arbitro = world.arbitros.get_mut(RefereeId(0))?;
        (arbitro.rigor_cartoes, arbitro.condicionamento) = (rigor, 99);
        let (mut cartoes, mut fantasmas) = (0, 0);
        for seed in 0..1_000 {
            cartoes += jogar(&world, &sem_var, seed)?
                .1
                .iter()
                .filter(|e| {
                    matches!(
                        e.kind(),
                        EventKind::CartaoAmarelo | EventKind::CartaoVermelho
                    )
                })
                .count();
            // com VAR todo penalti inventado aparece como revisao
            fantasmas += jogar(&world, &input, seed)?
                .1
                .iter()
                .filter(|e| {
                    matches!(
                        e,
                        GameEventKind::DecisaoRevisada {
                            campo: PlayCall::Penalti,
                            decisao: PlayCall::SemPenalti,
                            ..
                        }
                    )
                })
                .count();
        }
        Ok((cartoes as u32, fantasmas as u32))
    };
    let (duro, brando) = (contar(90)?, contar(10)?);
    assert!(duro.0 > brando.0, "cartoes {duro:?} {brando:?}");
    assert!(duro.1 > brando.1, "penaltis {duro:?} {brando:?}");
    Ok(())
}

#[test]
fn the_referee_and_the_second_half_minute_reach_the_whistle() -> TestResult {
    let (mut world, input) = cenario()?;
    let arbitro = world.arbitros.get_mut(RefereeId(0))?;
    arbitro.precisao = 71;
    arbitro.rigor_cartoes = 42;
    arbitro.condicionamento = 13;
    let mut state = MatchState::new(&world, &input, 1)?;
    let esperado = Arbitro {
        precisao: 71,
        rigor_cartoes: 42,
        condicionamento: 13,
    };
    assert_eq!(state.arbitro, Some(esperado));
    state.minuto_do_tempo = 10;
    assert_eq!(Apito::new(&state, 1).minuto, 10);
    state.fase = MatchPhase::SegundoTempo;
    assert_eq!(Apito::new(&state, 1).minuto, 55);
    Ok(())
}

#[test]
fn var_stoppage_is_capped_and_played_in_full() -> TestResult {
    let (mut world, input) = cenario()?;
    let regras = world
        .regras
        .get_mut("padrao")
        .ok_or(CoreError::InvalidRange)?;
    let var = &mut regras.leis.var;
    let longa = FaixaSegundos { min: 600, max: 600 };
    var.checagem_silenciosa_s = longa;
    var.correcao_factual_s = longa;
    var.semiautomatico_s = longa;
    var.monitor_s = longa;
    var.escanteio_s = longa;
    let mut no_teto = false;
    for seed in 0..50 {
        let (state, eventos, passos) = jogar(&world, &input, seed)?;
        assert!(eventos.iter().all(|e| e.kind() != EventKind::VitoriaPorWo));
        let [primeiro, segundo, ..] = state.acrescimos;
        assert!(primeiro <= 54 && segundo <= 54, "{seed}");
        no_teto |= primeiro == 54 || segundo == 54;
        // os minutos e o passo do intervalo
        assert_eq!(passos, 91 + u32::from(primeiro) + u32::from(segundo));
    }
    assert!(no_teto);
    Ok(())
}
