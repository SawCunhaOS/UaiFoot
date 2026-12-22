use super::*;
use crate::TipoPartida;
use crate::entities::{AtributosTecnico, Coach, Licenca, NivelPassado, PassadoAtleta, Pretensoes};
use crate::match_sim::tests::world;
use crate::{
    Contract, Controle, Fixture, MatchResult, Money, NameId, NationId, apply, comandos_carreira,
};
use uaifoot_rules::{FormationId, PlayStyle};

type TestResult = Result<(), CoreError>;

const USUARIO: crate::CoachId = crate::CoachId(100);
const CLUBE: ClubId = ClubId(0);
const RIVAL: ClubId = ClubId(1);

/// Mundo com o tecnico do usuario contratado no clube 0, confianca 60.
pub(crate) fn mundo() -> Result<(World, ContractId), CoreError> {
    let mut w = world()?;
    w.partidas = crate::Arena::new();
    let ficha = crate::Ficha {
        nome: "Tite".to_owned(),
        idade: 45,
        nacionalidade: NationId(0),
        estado_natal: "RS".to_owned(),
        passado: Some(PassadoAtleta {
            posicao: uaifoot_rules::Position::Zag,
            nivel: NivelPassado::Profissional,
        }),
        licenca: Licenca::B,
        estilo: PlayStyle::ToqueCurto,
        formacao_preferida: FormationId("4-3-3".to_owned()),
        pretensoes: Pretensoes {
            salario: Money(36_000_000),
            divisao_minima: 5,
        },
        apresentacao: String::new(),
        selecao_alvo: None,
        atributos: AtributosTecnico {
            tatica: 5,
            leitura_de_jogo: 5,
            motivacao: 5,
            gestao_de_elenco: 5,
            desenvolvimento: 5,
            negociacao: 5,
            lideranca: 5,
        },
    };
    w.tecnicos.insert(
        USUARIO,
        Coach {
            origem: None,
            nome: NameId(0),
            pais: NationId(0),
            tatica: 5,
            controle: Controle::Usuario,
            ficha: Some(ficha),
            reputacao: 3_000,
            objetivo_selecao: None,
            fidelidade: 10_000,
            salario_mercado: Default::default(),
            ranking: Default::default(),
        },
    )?;
    let id = ContractId(0);
    w.contratos.insert(
        id,
        Contract {
            id,
            coach_id: USUARIO,
            employer: EmployerKind::Clube(CLUBE),
            start_date: w.data,
            end_date: w.data.add_days(730)?,
            salary: Money(1_000_000),
            club_buyout: Money(500_000),
            coach_buyout: Money(250_000),
            goal_bonus: Money(0),
            transfer_budget: Money(0),
            autonomy: 50,
            exclusive_to_club: false,
            board_confidence: 60,
            fan_confidence: 60,
            pressure: BoardPressureState::Normal,
            severance_due: Money(0),
            exit_clause: false,
            buyout_charged: Money(0),
        },
    )?;
    w.ids.contract = 1;
    // sempre longe de domingo, salvo quando o teste muda a data
    Ok((w, id))
}

/// Joga um jogo do clube no dia seguinte e roda a confianca do dia.
fn jogo(w: &mut World, pro: u8, contra: u8, tipo: TipoPartida) -> Result<Vec<Command>, CoreError> {
    w.data = w.data.add_days(1)?;
    if w.data.weekday() == Weekday::Domingo {
        w.data = w.data.add_days(1)?;
    }
    let id = crate::MatchId(w.ids.match_);
    w.ids.match_ += 1;
    w.partidas.insert(
        id,
        Fixture {
            data: w.data,
            mandante: CLUBE,
            visitante: RIVAL,
            tipo,
            regras: "padrao".to_owned(),
            fase: None,
            resultado: Some(MatchResult {
                gols_mandante: pro,
                gols_visitante: contra,
                acrescimos: [0, 0],
                penaltis: None,
                vencedor_desempate: None,
            }),
            notas: Vec::new(),
            publico: 0,
        },
    )?;
    let cmds = comandos_confianca(w)?;
    for c in cmds.iter().cloned() {
        apply(w, c)?;
    }
    Ok(cmds)
}

fn c(w: &World) -> Result<Contract, CoreError> {
    Ok(*w.contratos.get(ContractId(0))?)
}

/// Leva a confianca da diretoria a `alvo`.
fn fixar(w: &mut World, id: ContractId, alvo: i64) -> TestResult {
    let atual = i64::from(c(w)?.board_confidence);
    apply(
        w,
        Command::DeltaBoardConfidence {
            contrato: id,
            delta: alvo - atual,
        },
    )?;
    Ok(())
}

fn tem(cmds: &[Command], f: impl Fn(&Command) -> bool) -> bool {
    cmds.iter().any(f)
}

/// Responde `Aceitar` a primeira proposta aberta, aplica `AceitarProposta` e a
/// posse, e confere o contrato novo.
fn contratar_primeira_proposta(w: &mut World) -> TestResult {
    let (item, _) = w
        .inbox
        .iter()
        .find(|(_, i)| i.proposta.is_some())
        .map(|(id, i)| (id, i.clone()))
        .ok_or(CoreError::InvalidRange)?;
    apply(
        w,
        Command::ResponderInbox {
            id: item,
            opcao: crate::OPCAO_ACEITAR,
            negociacao: None,
        },
    )?;
    apply(w, Command::AceitarProposta { item })?;
    w.data = w.data.add_days(1)?;
    let (novo, _) = w
        .contratos
        .iter()
        .find(|(id, _)| *id != ContractId(0))
        .map(|(id, k)| (id, *k))
        .ok_or(CoreError::InvalidRange)?;
    apply(w, Command::EfetivarContrato { contrato: novo })?;
    let k = *w.contratos.get(novo)?;
    let inicial = w.regras_carreira()?.confianca_inicial;
    assert_eq!((k.board_confidence, k.fan_confidence), (inicial, inicial));
    assert_eq!(k.pressure, BoardPressureState::Normal);
    assert_eq!(k.severance_due, Money(0));
    Ok(())
}

#[test]
fn contrato_novo_nasce_com_confianca_inicial() -> TestResult {
    let (mut w, _) = mundo()?;
    // encerra o contrato de teste e abre o mercado
    w.contratos.get_mut(ContractId(0))?.end_date = w.data;
    w.modo = crate::ModoJogo::Carreira;
    w.data = w.data.add_days(1)?;
    for cmd in comandos_carreira(&w, 7)? {
        apply(&mut w, cmd)?;
    }
    contratar_primeira_proposta(&mut w)
}

#[test]
fn delta_do_jogo_sinais_e_magnitudes() -> TestResult {
    let w_data = Date::new(2027, 1, 1)?;
    let r = ConfiancaRules::default();
    let p = BoardProfile::Politica;
    let jogo = |resultado| Jogo {
        data: w_data,
        resultado,
        saldo: 0,
        classico: false,
        adversario: RIVAL,
    };
    let d = |res, fav, seq| delta_do_jogo(&r, p, &jogo(res), fav, seq, false);
    // vitoria: positiva, e vale mais contra favorito adversario (fav < 0)
    let (v_fav, _) = d(Resultado::Vitoria, 40, 1);
    let (v_azarao, _) = d(Resultado::Vitoria, -40, 1);
    assert!(v_fav > 0 && v_azarao > v_fav);
    // derrota: negativa, e dói mais sendo favorito
    let (d_fav, _) = d(Resultado::Derrota, 40, 1);
    let (d_azarao, _) = d(Resultado::Derrota, -40, 1);
    assert!(d_azarao < 0 && d_fav < d_azarao);
    // sequencias: cada degrau amplia a magnitude no mesmo sinal
    let (v3, t3) = d(Resultado::Vitoria, 0, 3);
    let (v4, _) = d(Resultado::Vitoria, 0, 4);
    let (v1, t1) = d(Resultado::Vitoria, 0, 1);
    assert!(v3 > v1 && v4 > v3 && t3 > t1);
    let (l3, _) = d(Resultado::Derrota, 0, 3);
    let (l4, _) = d(Resultado::Derrota, 0, 4);
    let (l1, _) = d(Resultado::Derrota, 0, 1);
    assert!(l3 < l1 && l4 < l3);
    // regra zerada nao estoura
    let zero = ConfiancaRules {
        sequencia_min: 0,
        ..ConfiancaRules::default()
    };
    let _ = delta_do_jogo(&zero, p, &jogo(Resultado::Vitoria), 0, u8::MAX, false);
    Ok(())
}

#[test]
fn publico_satura_em_menos_10_mil() -> TestResult {
    let (mut w, _) = mundo()?;
    apply(
        &mut w,
        Command::DeltaPublico {
            clube: CLUBE,
            delta: -9_000,
        },
    )?;
    apply(
        &mut w,
        Command::DeltaPublico {
            clube: CLUBE,
            delta: -9_000,
        },
    )?;
    assert_eq!(w.clubes.get(CLUBE)?.fator_publico_bps, -10_000);
    apply(
        &mut w,
        Command::DeltaPublico {
            clube: CLUBE,
            delta: 50_000,
        },
    )?;
    assert_eq!(w.clubes.get(CLUBE)?.fator_publico_bps, 0);
    Ok(())
}

#[test]
fn deltas_saturam_em_0_e_100() -> TestResult {
    let (mut w, id) = mundo()?;
    apply(
        &mut w,
        Command::DeltaBoardConfidence {
            contrato: id,
            delta: 1_000,
        },
    )?;
    apply(
        &mut w,
        Command::DeltaFanConfidence {
            contrato: id,
            delta: -1_000,
        },
    )?;
    assert_eq!((c(&w)?.board_confidence, c(&w)?.fan_confidence), (100, 0));
    Ok(())
}

#[test]
fn seis_rodadas_protegidas_nao_disparam_nada() -> TestResult {
    let (mut w, _) = mundo()?;
    for _ in 0..6 {
        let cmds = jogo(&mut w, 0, 1, TipoPartida::Liga)?;
        assert!(!tem(&cmds, |c| matches!(
            c,
            Command::SackCoach { .. } | Command::TriggerBoardUltimatum { .. }
        )));
    }
    // a confianca caiu mesmo assim
    assert!(c(&w)?.board_confidence < 60);
    assert_eq!(c(&w)?.pressure, BoardPressureState::Normal);
    Ok(())
}

/// A confianca que caiu nos 6 jogos protegidos vira ultimato no setimo, e nao
/// demissao: ate ali nada tinha chegado a Caixa.
#[test]
fn fim_da_protecao_com_a_confianca_no_chao_avisa_antes() -> TestResult {
    let (mut w, id) = mundo()?;
    for _ in 0..6 {
        jogo(&mut w, 0, 1, TipoPartida::Liga)?;
    }
    fixar(&mut w, id, 5)?;
    let cmds = jogo(&mut w, 0, 1, TipoPartida::Liga)?;
    assert!(!tem(&cmds, |c| matches!(c, Command::SackCoach { .. })));
    assert!(tem(&cmds, |c| matches!(
        c,
        Command::Emit {
            kind: GameEventKind::UltimatoDado { .. },
            ..
        }
    )));
    Ok(())
}

#[test]
fn goleadas_seguidas_quebram_a_protecao() -> TestResult {
    let (mut w, id) = mundo()?;
    apply(
        &mut w,
        Command::DeltaBoardConfidence {
            contrato: id,
            delta: -30,
        },
    )?;
    jogo(&mut w, 0, 4, TipoPartida::Liga)?;
    let cmds = jogo(&mut w, 0, 4, TipoPartida::Liga)?;
    assert!(
        tem(&cmds, |c| matches!(
            c,
            Command::TriggerBoardUltimatum { .. } | Command::SackCoach { .. }
        )),
        "{cmds:?}"
    );
    Ok(())
}

/// Sai da protecao com 6 jogos neutros (empates).
fn fora_da_protecao(w: &mut World) -> TestResult {
    for _ in 0..6 {
        jogo(w, 0, 0, TipoPartida::Liga)?;
    }
    Ok(())
}

#[test]
fn alerta_abaixo_de_50_uma_vez_so() -> TestResult {
    let (mut w, id) = mundo()?;
    fora_da_protecao(&mut w)?;
    fixar(&mut w, id, 49)?;
    let cmds = jogo(&mut w, 0, 0, TipoPartida::Liga)?;
    assert!(tem(&cmds, |c| matches!(c, Command::Create { .. })));
    assert!(tem(&cmds, |c| matches!(
        c,
        Command::Emit {
            kind: GameEventKind::ReuniaoDeAlerta { .. },
            ..
        }
    )));
    assert!(matches!(c(&w)?.pressure, BoardPressureState::Alert { .. }));
    assert!(
        w.inbox
            .iter()
            .any(|(_, i)| i.tipo == InboxKind::Diretoria && i.urgente)
    );
    // o proximo jogo nao repete o item
    let cmds = jogo(&mut w, 0, 0, TipoPartida::Liga)?;
    assert!(!tem(&cmds, |c| matches!(c, Command::Create { .. })));
    Ok(())
}

#[test]
fn alerta_cumprido_volta_ao_normal_e_alivia() -> TestResult {
    let (mut w, id) = mundo()?;
    fora_da_protecao(&mut w)?;
    fixar(&mut w, id, 49)?;
    jogo(&mut w, 0, 0, TipoPartida::Liga)?;
    jogo(&mut w, 1, 0, TipoPartida::Liga)?;
    jogo(&mut w, 1, 0, TipoPartida::Liga)?;
    assert_eq!(c(&w)?.pressure, BoardPressureState::Normal);
    assert!(c(&w)?.board_confidence > 49);
    Ok(())
}

#[test]
fn ultimato_cumprido_alivia() -> TestResult {
    let (mut w, id) = mundo()?;
    fora_da_protecao(&mut w)?;
    fixar(&mut w, id, 29)?;
    jogo(&mut w, 0, 0, TipoPartida::Liga)?;
    assert!(matches!(
        c(&w)?.pressure,
        BoardPressureState::Ultimatum { .. }
    ));
    jogo(&mut w, 1, 0, TipoPartida::Liga)?;
    assert_eq!(c(&w)?.pressure, BoardPressureState::Normal);
    assert!(c(&w)?.board_confidence > 29);
    Ok(())
}

#[test]
fn ultimato_abaixo_de_30_e_demissao_se_falhar() -> TestResult {
    let (mut w, id) = mundo()?;
    fora_da_protecao(&mut w)?;
    fixar(&mut w, id, 29)?;
    let cmds = jogo(&mut w, 0, 0, TipoPartida::Liga)?;
    assert!(tem(&cmds, |c| matches!(
        c,
        Command::TriggerBoardUltimatum { .. }
    )));
    assert!(tem(&cmds, |c| matches!(
        c,
        Command::Emit {
            kind: GameEventKind::SondagensNoUltimato { .. },
            ..
        }
    )));
    assert!(matches!(
        c(&w)?.pressure,
        BoardPressureState::Ultimatum {
            games_remaining: 2,
            ..
        }
    ));
    // dois empates: meta de 3 pontos nao cumprida
    let cmds = jogo(&mut w, 0, 0, TipoPartida::Liga)?;
    assert!(!tem(&cmds, |c| matches!(c, Command::SackCoach { .. })));
    let cmds = jogo(&mut w, 0, 0, TipoPartida::Liga)?;
    assert!(
        tem(&cmds, |c| matches!(c, Command::SackCoach { .. })),
        "{cmds:?}"
    );
    let ct = c(&w)?;
    assert_eq!(ct.end_date, w.data);
    assert_eq!(ct.severance_due, ct.club_buyout);
    Ok(())
}

/// UJ-3: abaixo de 15 o usuario recebe o ultimato antes de cair, nem o protesto
/// de domingo o derruba com os 2 jogos por jogar, e a falha reabre o mercado.
#[test]
fn abaixo_de_15_da_ultimato_antes_de_demitir_e_reabre_o_mercado() -> TestResult {
    let demite = |cmds: &[Command]| tem(cmds, |c| matches!(c, Command::SackCoach { .. }));
    let (mut w, id) = mundo()?;
    fora_da_protecao(&mut w)?;
    fixar(&mut w, id, 12)?;
    let cmds = jogo(&mut w, 0, 0, TipoPartida::Liga)?;
    assert!(!demite(&cmds), "{cmds:?}");
    assert!(tem(&cmds, |c| matches!(c, Command::Create { .. })));
    assert!(matches!(
        c(&w)?.pressure,
        BoardPressureState::Ultimatum {
            games_remaining: 2,
            ..
        }
    ));
    while w.data.weekday() != Weekday::Domingo {
        w.data = w.data.add_days(1)?;
    }
    fixar(&mut w, id, 0)?;
    // eliminado, sem jogo que decida: o ultimato nao fica parado
    assert!(demite(&comandos_confianca(&w)?), "ultimato sem fim");
    let (ultimo, mut marcada) = w
        .partidas
        .iter()
        .last()
        .map(|(i, f)| (i, f.clone()))
        .ok_or(CoreError::InvalidRange)?;
    marcada.data = w.data.add_days(30)?;
    marcada.resultado = None;
    w.partidas
        .insert(crate::MatchId(ultimo.0 + 1000), marcada)?;
    assert!(!demite(&comandos_confianca(&w)?), "demitido sem jogar");
    assert!(!demite(&jogo(&mut w, 0, 0, TipoPartida::Liga)?));
    let cmds = jogo(&mut w, 0, 0, TipoPartida::Liga)?;
    assert!(tem(&cmds, |c| matches!(
        c,
        Command::Emit {
            kind: GameEventKind::TecnicoDemitido { .. },
            ..
        }
    )));
    let ct = c(&w)?;
    assert_eq!(ct.end_date, w.data);
    assert_eq!(ct.severance_due, ct.club_buyout);
    // sem contrato ativo, a Career abre uma nova leva no dia seguinte
    w.modo = crate::ModoJogo::Carreira;
    w.data = w.data.add_days(1)?;
    let cmds = comandos_carreira(&w, 7)?;
    assert!(tem(&cmds, |c| matches!(c, Command::Create { .. })));
    for cmd in cmds {
        apply(&mut w, cmd)?;
    }
    contratar_primeira_proposta(&mut w)?;
    Ok(())
}

#[test]
fn torcida_abaixo_de_30_no_domingo_protesta() -> TestResult {
    let (mut w, id) = mundo()?;
    apply(
        &mut w,
        Command::DeltaFanConfidence {
            contrato: id,
            delta: -40,
        },
    )?;
    while w.data.weekday() != Weekday::Domingo {
        w.data = w.data.add_days(1)?;
    }
    let antes = c(&w)?.board_confidence;
    let cmds = comandos_confianca(&w)?;
    for c in cmds.iter().cloned() {
        apply(&mut w, c)?;
    }
    assert!(tem(&cmds, |c| matches!(
        c,
        Command::Emit {
            kind: GameEventKind::ProtestoDaTorcida { .. },
            ..
        }
    )));
    assert!(w.clubes.get(CLUBE)?.fator_publico_bps < 0);
    assert!(c(&w)?.board_confidence < antes);
    // fora do domingo nao ha protesto
    w.data = w.data.add_days(1)?;
    assert!(comandos_confianca(&w)?.is_empty());
    Ok(())
}

#[test]
fn mesma_entrada_gera_os_mesmos_comandos() -> TestResult {
    let (mut a, _) = mundo()?;
    let (mut b, _) = mundo()?;
    let x = jogo(&mut a, 0, 3, TipoPartida::Classico)?;
    let y = jogo(&mut b, 0, 3, TipoPartida::Classico)?;
    assert_eq!(x, y);
    // o classico pesa mais que a liga
    let (mut l, _) = mundo()?;
    jogo(&mut l, 0, 3, TipoPartida::Liga)?;
    assert!(c(&a)?.board_confidence < c(&l)?.board_confidence);
    Ok(())
}
