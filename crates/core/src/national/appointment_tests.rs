use super::*;
use crate::entities::Cores;
use crate::match_sim::tests::world;
use crate::{
    BoardPressureState, ClubId, Coach, Contract, ContractId, EventPriority, NameId, Nation,
    NationalCooldown, OPCAO_RECUSAR, OrderKey, Stage, apply, apply_stage_batch,
};

type TestResult = Result<(), CoreError>;

const NACAO: NationId = NationId(1);
const SELECAO: ClubId = ClubId(8);
/// Forca 80: exige `1_000 + 80 * 60 = 5_800`.
const EXIGIDA: u16 = 5_800;

fn coach(reputacao: u16, pais: NationId, controle: Controle) -> Coach {
    Coach {
        origem: None,
        nome: NameId(0),
        pais,
        tatica: 5,
        controle,
        ficha: None,
        reputacao,
        objetivo_selecao: None,
        fidelidade: 10_000,
        salario_mercado: Default::default(),
        ranking: Default::default(),
    }
}

fn contrato(
    id: u32,
    coach: CoachId,
    employer: EmployerKind,
    w: &World,
) -> Result<Contract, CoreError> {
    Ok(Contract {
        id: ContractId(id),
        coach_id: coach,
        employer,
        start_date: w.data.add_days(-400)?,
        end_date: w.data.add_days(300)?,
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
    })
}

/// Selecao `SELECAO` da `NACAO` (forca 80) cujo tecnico (`CoachId(8)`) acabou
/// de ter o contrato encerrado por `motivo`, e dois tecnicos da IA empregados
/// em clubes: `CoachId(0)` e `CoachId(1)`, com a reputacao e o pais dados.
fn mundo(motivo: VacancyReason, ia: [(u16, NationId); 2]) -> Result<World, CoreError> {
    let mut w = world()?;
    w.partidas = crate::Arena::new();
    let base = w.clubes.get(ClubId(0))?.clone();
    w.selecoes.insert(
        NACAO,
        Nation {
            origem: None,
            nome: NameId(0),
            cores: Cores {
                primaria: "#000000".to_owned(),
                secundaria: "#ffffff".to_owned(),
            },
            forca: 80,
            confederacao: None,
            vaga: None,
            resfriamento: None,
        },
    )?;
    for (i, (rep, pais)) in (0u32..).zip(ia) {
        w.tecnicos
            .insert(CoachId(i), coach(rep, pais, Controle::Ia))?;
        w.clubes.get_mut(ClubId(i))?.tecnico = CoachId(i);
        let c = contrato(i, CoachId(i), EmployerKind::Clube(ClubId(i)), &w)?;
        w.contratos.insert(ContractId(i), c)?;
    }
    w.tecnicos
        .insert(CoachId(8), coach(9_000, NACAO, Controle::Ia))?;
    w.clubes.insert(
        SELECAO,
        crate::Club {
            selecao: Some(NACAO),
            tecnico: CoachId(8),
            ..base
        },
    )?;
    let mut velho = contrato(8, CoachId(8), EmployerKind::Selecao(NACAO), &w)?;
    velho.end_date = w.data;
    match motivo {
        VacancyReason::Demissao => velho.severance_due = velho.club_buyout,
        VacancyReason::Saida => velho.buyout_charged = velho.coach_buyout,
        VacancyReason::FimDeCiclo => {}
    }
    w.contratos.insert(ContractId(8), velho)?;
    w.ids.coach = 9;
    w.ids.contract = 9;
    Ok(w)
}

fn com_usuario(w: &mut World, reputacao: u16) -> Result<CoachId, CoreError> {
    let id = CoachId(w.ids.coach);
    w.tecnicos
        .insert(id, coach(reputacao, NationId(0), Controle::Usuario))?;
    w.ids.coach += 1;
    Ok(id)
}

/// O dia da `Career` so para as selecoes, aplicado na ordem da barreira.
fn rodar(w: &mut World) -> Result<Vec<(EventPriority, GameEventKind)>, CoreError> {
    let mut batch: Vec<(OrderKey, Command)> = (0..)
        .zip(run_national_appointments(w, 1)?)
        .map(|(local_idx, c)| {
            let key = OrderKey {
                stage: Stage::Career,
                kind: c.kind(),
                entity_raw_id: c.entity_raw_id(),
                emitter: SystemTag::Carreira,
                local_idx,
            };
            (key, c)
        })
        .collect();
    batch.sort_by_key(|(k, _)| *k);
    apply_stage_batch(w, batch)
}

fn convite(w: &World) -> Option<(InboxItemId, InboxItem)> {
    w.inbox
        .iter()
        .find(|(_, i)| i.tipo == InboxKind::ConviteSelecao)
        .map(|(id, i)| (id, i.clone()))
}

fn tecnico_da_selecao(w: &World) -> Result<CoachId, CoreError> {
    Ok(w.clubes.get(SELECAO)?.tecnico)
}

#[test]
fn a_formula_da_reputacao_exigida_e_inteira_e_presa() {
    let r = SelecaoRules::default();
    assert_eq!(r.required_reputation(80), EXIGIDA);
    assert_eq!(r.required_reputation(255), 10_000);
    assert_eq!(r.nation_affinity_bonus(true), r.bonus_nacionalidade);
    assert_eq!(r.nation_affinity_bonus(false), 0);
}

#[test]
fn a_vaga_abre_pelo_motivo_do_contrato_e_a_ia_assume_sem_usuario() -> TestResult {
    for motivo in [
        VacancyReason::Demissao,
        VacancyReason::Saida,
        VacancyReason::FimDeCiclo,
    ] {
        let mut w = mundo(motivo, [(7_000, NationId(0)), (3_000, NationId(0))])?;
        let comandos = run_national_appointments(&w, 1)?;
        assert!(comandos.contains(&Command::AbrirVagaSelecao {
            nacao: NACAO,
            motivo
        }));
        rodar(&mut w)?;
        assert_eq!(w.selecoes.get(NACAO)?.vaga, None);
        // o unico qualificado (7.000 >= 5.800)
        assert_eq!(tecnico_da_selecao(&w)?, CoachId(0));
        assert!(w.contratos.iter().any(|(_, c)| {
            c.coach_id == CoachId(0)
                && c.employer == EmployerKind::Selecao(NACAO)
                && c.ativo(w.data)
        }));
        // sem vaga nova no dia seguinte
        assert!(run_national_appointments(&w, 1)?.is_empty());
    }
    Ok(())
}

#[test]
fn selecao_com_tecnico_vigente_nao_abre_vaga() -> TestResult {
    let mut w = mundo(
        VacancyReason::FimDeCiclo,
        [(7_000, NationId(0)), (3_000, NationId(0))],
    )?;
    w.contratos.get_mut(ContractId(8))?.end_date = w.data.add_days(10)?;
    assert!(run_national_appointments(&w, 1)?.is_empty());
    Ok(())
}

#[test]
fn preferencia_pelo_tecnico_do_proprio_pais_admite_estrangeiro() -> TestResult {
    // compatriota 5.500 + 1.500 > estrangeiro 6.500: o do pais vence
    let mut w = mundo(
        VacancyReason::Demissao,
        [(6_500, NationId(0)), (5_500, NACAO)],
    )?;
    rodar(&mut w)?;
    assert_eq!(tecnico_da_selecao(&w)?, CoachId(1));
    // compatriota fraco demais (3.000 + 1.500 < 5.800): o estrangeiro qualificado
    let mut w = mundo(
        VacancyReason::Demissao,
        [(6_500, NationId(0)), (3_000, NACAO)],
    )?;
    rodar(&mut w)?;
    assert_eq!(tecnico_da_selecao(&w)?, CoachId(0));
    Ok(())
}

#[test]
fn sem_ninguem_qualificado_o_melhor_da_ia_assume() -> TestResult {
    let mut w = mundo(
        VacancyReason::Demissao,
        [(2_000, NationId(0)), (3_000, NationId(0))],
    )?;
    rodar(&mut w)?;
    assert_eq!(tecnico_da_selecao(&w)?, CoachId(1));
    assert_eq!(w.selecoes.get(NACAO)?.vaga, None);
    Ok(())
}

#[test]
fn sem_candidato_um_tecnico_gerado_assume() -> TestResult {
    let mut w = mundo(
        VacancyReason::Demissao,
        [(2_000, NationId(0)), (3_000, NationId(0))],
    )?;
    for i in 0..2 {
        w.contratos.get_mut(ContractId(i))?.end_date = w.data;
    }
    w.nomes.intern("y")?;
    rodar(&mut w)?;
    let novo = tecnico_da_selecao(&w)?;
    assert!(novo.0 >= 9);
    assert_eq!(w.selecoes.get(NACAO)?.vaga, None);
    Ok(())
}

#[test]
fn usuario_qualificado_recebe_convite_interruptor() -> TestResult {
    let mut w = mundo(
        VacancyReason::Demissao,
        [(7_000, NationId(0)), (3_000, NationId(0))],
    )?;
    com_usuario(&mut w, 6_000)?;
    let eventos = rodar(&mut w)?;
    let (_, item) = convite(&w).ok_or(CoreError::InvalidRange)?;
    assert!(item.urgente);
    assert_eq!(item.estado, InboxStatus::Pendente);
    assert!(item.proposta.is_some_and(|p| p.clube == SELECAO));
    assert!(eventos.contains(&(
        EventPriority::Interrompe,
        GameEventKind::ConviteDeSelecao { selecao: SELECAO }
    )));
    // a vaga espera a resposta; ninguem foi nomeado
    assert!(w.selecoes.get(NACAO)?.vaga.is_some());
    assert_eq!(tecnico_da_selecao(&w)?, CoachId(8));
    assert!(run_national_appointments(&w, 1)?.is_empty());
    Ok(())
}

#[test]
fn usuario_abaixo_da_reputacao_minima_fica_sem_convite() -> TestResult {
    let mut w = mundo(
        VacancyReason::Demissao,
        [(7_000, NationId(0)), (3_000, NationId(0))],
    )?;
    com_usuario(&mut w, EXIGIDA - 1)?;
    rodar(&mut w)?;
    assert!(convite(&w).is_none());
    assert_eq!(tecnico_da_selecao(&w)?, CoachId(0));
    Ok(())
}

#[test]
fn aceitar_firma_o_contrato_com_posse_no_dia_seguinte() -> TestResult {
    let mut w = mundo(
        VacancyReason::FimDeCiclo,
        [(7_000, NationId(0)), (3_000, NationId(0))],
    )?;
    let usuario = com_usuario(&mut w, 6_000)?;
    rodar(&mut w)?;
    let (id, _) = convite(&w).ok_or(CoreError::InvalidRange)?;
    apply(
        &mut w,
        Command::ResponderInbox {
            id,
            opcao: OPCAO_ACEITAR,
            negociacao: None,
        },
    )?;
    rodar(&mut w)?;
    assert_eq!(w.selecoes.get(NACAO)?.vaga, None);
    assert_eq!(tecnico_da_selecao(&w)?, CoachId(8));
    w.data = w.data.add_days(1)?;
    let comandos = run_national_appointments(&w, 1)?;
    assert!(comandos.is_empty());
    // a `Career` efetiva a posse (aqui, o comando que ela emite)
    let contrato = w
        .contratos
        .iter()
        .find(|(_, c)| c.coach_id == usuario && c.employer == EmployerKind::Selecao(NACAO))
        .map(|(id, _)| id)
        .ok_or(CoreError::InvalidRange)?;
    apply(&mut w, Command::EfetivarContrato { contrato })?;
    assert_eq!(tecnico_da_selecao(&w)?, usuario);
    Ok(())
}

#[test]
fn recusar_grava_o_resfriamento_e_a_ia_assume_na_hora() -> TestResult {
    let mut w = mundo(
        VacancyReason::Demissao,
        [(7_000, NationId(0)), (3_000, NationId(0))],
    )?;
    com_usuario(&mut w, 6_000)?;
    rodar(&mut w)?;
    let (id, _) = convite(&w).ok_or(CoreError::InvalidRange)?;
    apply(
        &mut w,
        Command::ResponderInbox {
            id,
            opcao: OPCAO_RECUSAR,
            negociacao: None,
        },
    )?;
    rodar(&mut w)?;
    let r = SelecaoRules::default();
    assert_eq!(
        w.selecoes.get(NACAO)?.resfriamento,
        Some(NationalCooldown {
            nation: NACAO,
            until: w.data.add_days(i32::from(r.resfriamento_dias))?,
            penalty_bps: r.penalidade_bps,
        })
    );
    assert_eq!(w.selecoes.get(NACAO)?.vaga, None);
    assert_eq!(tecnico_da_selecao(&w)?, CoachId(0));
    Ok(())
}

#[test]
fn convite_expirado_conta_como_recusa() -> TestResult {
    let mut w = mundo(
        VacancyReason::Demissao,
        [(7_000, NationId(0)), (3_000, NationId(0))],
    )?;
    com_usuario(&mut w, 6_000)?;
    rodar(&mut w)?;
    let (id, _) = convite(&w).ok_or(CoreError::InvalidRange)?;
    apply(
        &mut w,
        Command::ExpirarInbox {
            id,
            opcao: OPCAO_RECUSAR,
        },
    )?;
    rodar(&mut w)?;
    assert!(w.selecoes.get(NACAO)?.resfriamento.is_some());
    assert_eq!(tecnico_da_selecao(&w)?, CoachId(0));
    Ok(())
}

#[test]
fn dentro_do_resfriamento_a_chance_de_convite_cai() -> TestResult {
    let cenario = |penalty_bps: u16, ate: i32| -> Result<bool, CoreError> {
        let mut w = mundo(
            VacancyReason::Demissao,
            [(7_000, NationId(0)), (3_000, NationId(0))],
        )?;
        com_usuario(&mut w, 6_000)?;
        w.selecoes.get_mut(NACAO)?.resfriamento = Some(NationalCooldown {
            nation: NACAO,
            until: w.data.add_days(ate)?,
            penalty_bps,
        });
        rodar(&mut w)?;
        Ok(convite(&w).is_some())
    };
    // penalidade total em vigor: nunca convida
    assert!(!cenario(10_000, 30)?);
    // sem penalidade, ou com o resfriamento vencido: convida
    assert!(cenario(0, 30)?);
    assert!(cenario(10_000, 0)?);
    assert!(cenario(10_000, -5)?);
    Ok(())
}

#[test]
fn resposta_invalida_ao_convite_e_erro_sem_panico() -> TestResult {
    let mut w = mundo(
        VacancyReason::Demissao,
        [(7_000, NationId(0)), (3_000, NationId(0))],
    )?;
    com_usuario(&mut w, 6_000)?;
    rodar(&mut w)?;
    let (id, _) = convite(&w).ok_or(CoreError::InvalidRange)?;
    // a opcao Negociar nao existe no convite; item inexistente tambem falha
    let negociar = crate::InboxOptionId(1);
    for (item, opcao) in [(id, negociar), (InboxItemId(99), OPCAO_ACEITAR)] {
        let r = apply(
            &mut w,
            Command::ResponderInbox {
                id: item,
                opcao,
                negociacao: None,
            },
        );
        assert!(matches!(r, Err(CoreError::InboxRespostaInvalida { .. })));
    }
    assert_eq!(
        convite(&w).map(|(_, i)| i.estado),
        Some(InboxStatus::Pendente)
    );
    Ok(())
}

#[test]
fn a_mesma_semente_da_o_mesmo_resultado() -> TestResult {
    let monta = || -> Result<World, CoreError> {
        let mut w = mundo(
            VacancyReason::Demissao,
            [(7_000, NationId(0)), (3_000, NationId(0))],
        )?;
        com_usuario(&mut w, 6_000)?;
        w.selecoes.get_mut(NACAO)?.resfriamento = Some(NationalCooldown {
            nation: NACAO,
            until: w.data.add_days(30)?,
            penalty_bps: 5_000,
        });
        rodar(&mut w)?;
        Ok(w)
    };
    assert_eq!(monta()?, monta()?);
    Ok(())
}

// ---- Story 5.4: clube e selecao ao mesmo tempo ----

use crate::{
    Delegacao, DelegationReason, Fixture, MatchId, MatchResult, System, TipoPartida, UserCommand,
    comandos_confianca, partida_ao_vivo, remuneracao_anual, validar_vinculo,
};

const CLUBE_DO_USUARIO: ClubId = ClubId(2);

/// O usuario comanda `CLUBE_DO_USUARIO` (contrato 20) e a selecao (contrato 8).
fn dupla(w: &mut World) -> Result<CoachId, CoreError> {
    let usuario = com_usuario(w, 6_000)?;
    w.clubes.get_mut(CLUBE_DO_USUARIO)?.tecnico = usuario;
    let c = contrato(20, usuario, EmployerKind::Clube(CLUBE_DO_USUARIO), w)?;
    w.contratos.insert(ContractId(20), c)?;
    w.ids.contract = 21;
    let s = w.contratos.get_mut(ContractId(8))?;
    s.coach_id = usuario;
    s.end_date = w.data.add_days(300)?;
    w.clubes.get_mut(SELECAO)?.tecnico = usuario;
    Ok(usuario)
}

fn jogo(
    w: &mut World,
    dias: i32,
    a: ClubId,
    b: ClubId,
    empate: bool,
) -> Result<MatchId, CoreError> {
    let id = MatchId(w.ids.match_);
    w.ids.match_ += 1;
    let data = w.data.add_days(dias)?;
    w.partidas.insert(
        id,
        Fixture {
            data,
            mandante: a,
            visitante: b,
            tipo: TipoPartida::Liga,
            regras: "padrao".to_owned(),
            fase: None,
            resultado: empate.then_some(MatchResult {
                gols_mandante: 0,
                gols_visitante: 0,
                acrescimos: [0, 0],
                penaltis: None,
                vencedor_desempate: None,
            }),
            notas: Vec::new(),
            publico: 0,
        },
    )?;
    Ok(id)
}

#[test]
fn dupla_funcao_soma_salarios_e_respeita_a_exclusividade() -> TestResult {
    let mut w = mundo(
        VacancyReason::FimDeCiclo,
        [(7_000, NationId(0)), (3_000, NationId(0))],
    )?;
    let usuario = com_usuario(&mut w, 6_000)?;
    let c = contrato(20, usuario, EmployerKind::Clube(CLUBE_DO_USUARIO), &w)?;
    w.contratos.insert(ContractId(20), c)?;
    w.ids.contract = 21;
    rodar(&mut w)?;
    let (id, _) = convite(&w).ok_or(CoreError::InvalidRange)?;
    apply(
        &mut w,
        Command::ResponderInbox {
            id,
            opcao: OPCAO_ACEITAR,
            negociacao: None,
        },
    )?;
    rodar(&mut w)?;
    w.data = w.data.add_days(1)?;
    let do_usuario = |w: &World, f: fn(&EmployerKind) -> bool| {
        w.contratos
            .iter()
            .filter(|(_, c)| c.coach_id == usuario && c.ativo(w.data) && f(&c.employer))
            .count()
    };
    assert_eq!(do_usuario(&w, |e| matches!(e, EmployerKind::Clube(_))), 1);
    assert_eq!(do_usuario(&w, |e| matches!(e, EmployerKind::Selecao(_))), 1);
    let soma: i64 = w
        .contratos
        .iter()
        .filter(|(_, c)| c.coach_id == usuario)
        .map(|(_, c)| c.salary.0)
        .sum();
    assert_eq!(remuneracao_anual(&w, usuario), Money(soma));
    // um terceiro contrato do mesmo tipo nao cabe
    let outra = EmployerKind::Selecao(NationId(9));
    assert!(matches!(
        validar_vinculo(&w, usuario, outra, false, None),
        Err(CoreError::VinculoDuplicado)
    ));
    // exclusividade ativa no clube veda a selecao; o convite chega (item 6
    // de 16/12/2026) para o usuario pedir a liberacao a diretoria
    let mut w = mundo(
        VacancyReason::FimDeCiclo,
        [(7_000, NationId(0)), (3_000, NationId(0))],
    )?;
    let usuario = com_usuario(&mut w, 6_000)?;
    let mut c = contrato(20, usuario, EmployerKind::Clube(CLUBE_DO_USUARIO), &w)?;
    c.exclusive_to_club = true;
    w.contratos.insert(ContractId(20), c)?;
    assert!(matches!(
        validar_vinculo(&w, usuario, EmployerKind::Selecao(NACAO), false, None),
        Err(CoreError::ExclusividadeAtiva)
    ));
    rodar(&mut w)?;
    assert!(convite(&w).is_some());
    Ok(())
}

/// O cargo `contrato` esta no ultimo jogo do ultimato, e o dia termina em empate.
fn demitir_em(w: &mut World, contrato: ContractId, jogando: ClubId) -> TestResult {
    let r = w.regras_carreira()?.confianca.rodadas_protegidas;
    for d in 0..=i32::from(r) {
        jogo(w, d - 40, jogando, ClubId(5), true)?;
    }
    jogo(w, 0, jogando, ClubId(5), true)?;
    let atual = i64::from(w.contratos.get(contrato)?.board_confidence);
    apply(
        w,
        Command::DeltaBoardConfidence {
            contrato,
            delta: 12 - atual,
        },
    )?;
    w.contratos.get_mut(contrato)?.pressure = crate::BoardPressureState::Ultimatum {
        min_points: 3,
        games_remaining: 1,
    };
    for c in comandos_confianca(w)? {
        apply(w, c)?;
    }
    Ok(())
}

#[test]
fn demissao_na_selecao_preserva_o_clube() -> TestResult {
    let mut w = mundo(
        VacancyReason::FimDeCiclo,
        [(7_000, NationId(0)), (3_000, NationId(0))],
    )?;
    dupla(&mut w)?;
    demitir_em(&mut w, ContractId(8), SELECAO)?;
    let selecao = w.contratos.get(ContractId(8))?;
    assert!(!selecao.ativo(w.data));
    assert_eq!(selecao.severance_due, selecao.club_buyout);
    let clube = w.contratos.get(ContractId(20))?;
    assert!(clube.ativo(w.data));
    assert_eq!(clube.severance_due, Money(0));
    assert_eq!(clube.board_confidence, 60);
    Ok(())
}

#[test]
fn demissao_no_clube_preserva_a_selecao() -> TestResult {
    let mut w = mundo(
        VacancyReason::FimDeCiclo,
        [(7_000, NationId(0)), (3_000, NationId(0))],
    )?;
    dupla(&mut w)?;
    demitir_em(&mut w, ContractId(20), CLUBE_DO_USUARIO)?;
    assert!(!w.contratos.get(ContractId(20))?.ativo(w.data));
    let selecao = w.contratos.get(ContractId(8))?;
    assert!(selecao.ativo(w.data));
    assert_eq!(selecao.board_confidence, 60);
    Ok(())
}

/// A `Career` do dia, so as delegacoes.
fn vespera(w: &mut World) -> TestResult {
    for c in (crate::Career { seed: 1 }).try_run(w)? {
        if matches!(c, Command::DefinirDelegacoes(_)) {
            apply(w, c)?;
        }
    }
    Ok(())
}

fn escolher(w: &mut World, m: MatchId) -> Result<(), CoreError> {
    apply(w, Command::Enqueue(UserCommand::EscolherPartida(m)))?;
    for c in crate::cycle::UserCommands.run(w) {
        apply(w, c)?;
    }
    Ok(())
}

#[test]
fn conflito_de_agenda_delega_o_clube_e_escolha_do_usuario_prevalece() -> TestResult {
    let mut w = mundo(
        VacancyReason::FimDeCiclo,
        [(7_000, NationId(0)), (3_000, NationId(0))],
    )?;
    dupla(&mut w)?;
    let amanha = w.data.add_days(1)?;
    let do_clube = jogo(&mut w, 1, CLUBE_DO_USUARIO, ClubId(3), false)?;
    let da_selecao = jogo(&mut w, 1, SELECAO, ClubId(4), false)?;
    let longe = jogo(&mut w, 3, CLUBE_DO_USUARIO, ClubId(3), false)?;

    vespera(&mut w)?;
    let delegacao = Delegacao {
        clube: CLUBE_DO_USUARIO,
        motivo: DelegationReason::ConflitoDeAgenda,
    };
    assert_eq!(w.delegacoes.ativas, vec![(amanha, delegacao)]);
    // a selecao prevalece: uma so partida ao vivo
    assert_eq!(partida_ao_vivo(&w, amanha), Some(da_selecao));

    // so as partidas de hoje e de amanha do usuario valem
    assert!(matches!(
        apply(
            &mut w,
            Command::Enqueue(UserCommand::EscolherPartida(longe))
        ),
        Err(CoreError::InvalidMatchChoice { .. })
    ));
    assert!(matches!(
        apply(
            &mut w,
            Command::Enqueue(UserCommand::EscolherPartida(MatchId(999)))
        ),
        Err(CoreError::InvalidMatchChoice { .. })
    ));

    escolher(&mut w, do_clube)?;
    assert!(w.delegacoes.ativas.is_empty());
    assert_eq!(partida_ao_vivo(&w, amanha), Some(do_clube));
    // a `Career` mantem a escolha enquanto a partida nao foi jogada
    vespera(&mut w)?;
    assert!(w.delegacoes.ativas.is_empty());
    assert_eq!(w.delegacoes.escolhas, vec![do_clube]);

    // jogadas, a escolha e as delegacoes saem
    for m in [do_clube, da_selecao] {
        w.partidas.get_mut(m)?.resultado = jogo_vazio();
    }
    w.data = amanha;
    vespera(&mut w)?;
    assert_eq!(w.delegacoes, Default::default());
    Ok(())
}

fn jogo_vazio() -> Option<MatchResult> {
    Some(MatchResult {
        gols_mandante: 0,
        gols_visitante: 0,
        acrescimos: [0, 0],
        penaltis: None,
        vencedor_desempate: None,
    })
}

/// Item 6 de 16/12/2026: o usuario num clube com contrato exclusivo.
fn exclusivo(w: &mut World, usuario: CoachId, confianca: u8) -> TestResult {
    w.clubes.get_mut(ClubId(2))?.tecnico = usuario;
    let mut c = contrato(9, usuario, EmployerKind::Clube(ClubId(2)), w)?;
    c.exclusive_to_club = true;
    c.board_confidence = confianca;
    w.contratos.insert(ContractId(9), c)?;
    w.ids.contract = 10;
    Ok(())
}

fn liberacao(w: &mut World, usuario: CoachId) -> TestResult {
    for c in crate::career::offers::responder_pedido_exclusividade(w, usuario)? {
        apply(w, c)?;
    }
    Ok(())
}

fn aceitar_na_fila(w: &mut World, id: InboxItemId) -> Result<(), CoreError> {
    apply(
        w,
        Command::Enqueue(crate::UserCommand::Responder {
            id,
            opcao: OPCAO_ACEITAR,
            negociacao: None,
        }),
    )
    .map(drop)
}

#[test]
fn convite_com_contrato_exclusivo_chega_e_a_liberacao_aceita_destrava() -> TestResult {
    let mut w = mundo(
        VacancyReason::Demissao,
        [(7_000, NationId(0)), (3_000, NationId(0))],
    )?;
    let usuario = com_usuario(&mut w, 6_000)?;
    exclusivo(&mut w, usuario, 80)?;
    rodar(&mut w)?;
    let (id, _) = convite(&w).ok_or(CoreError::InvalidRange)?;
    assert_eq!(
        aceitar_na_fila(&mut w, id),
        Err(CoreError::ExclusividadeAtiva)
    );
    liberacao(&mut w, usuario)?;
    assert!(!w.contratos.get(ContractId(9))?.exclusive_to_club);
    assert_eq!(aceitar_na_fila(&mut w, id), Ok(()));
    Ok(())
}

#[test]
fn convite_com_contrato_exclusivo_e_liberacao_recusada_segue_vetado() -> TestResult {
    let mut w = mundo(
        VacancyReason::Demissao,
        [(7_000, NationId(0)), (3_000, NationId(0))],
    )?;
    let usuario = com_usuario(&mut w, 6_000)?;
    exclusivo(&mut w, usuario, 40)?;
    rodar(&mut w)?;
    let (id, _) = convite(&w).ok_or(CoreError::InvalidRange)?;
    liberacao(&mut w, usuario)?;
    let c = w.contratos.get(ContractId(9))?;
    assert!(c.exclusive_to_club);
    assert_eq!(c.board_confidence, 37, "a recusa custa 3 de confianca");
    assert_eq!(
        w.patrimonio.carreira.exclusividade.and_then(|r| r.recusa),
        Some(crate::career::offers::MotivoExclusividade::ConfiancaBaixa {
            confianca: 40,
            minima: 60
        })
    );
    assert_eq!(
        aceitar_na_fila(&mut w, id),
        Err(CoreError::ExclusividadeAtiva)
    );
    Ok(())
}
