use uaifoot_rules::{FormationId, PlayStyle};

use super::*;
use crate::entities::{AtributosTecnico, Coach, Licenca, NivelPassado, PassadoAtleta, Pretensoes};
use crate::match_sim::tests::world;
use crate::{EmployerKind, NameId, NationId, UserCommand, apply, run_day};

type TestResult = Result<(), CoreError>;

const USUARIO: CoachId = CoachId(100);

fn ficha(passado: bool) -> Ficha {
    Ficha {
        nome: "Tite".to_owned(),
        idade: 45,
        nacionalidade: NationId(0),
        estado_natal: "RS".to_owned(),
        passado: passado.then_some(PassadoAtleta {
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
    }
}

fn mundo(passado: bool, modo: ModoJogo) -> Result<World, CoreError> {
    let mut w = world()?;
    w.modo = modo;
    let coach = Coach {
        origem: None,
        nome: NameId(0),
        pais: NationId(0),
        tatica: 5,
        controle: Controle::Usuario,
        ficha: Some(ficha(passado)),
        reputacao: 3_000,
        objetivo_selecao: None,
        fidelidade: 10_000,
        salario_mercado: Default::default(),
        ranking: Default::default(),
    };
    w.tecnicos.insert(USUARIO, coach)?;
    w.ids.coach = 101;
    Ok(w)
}

fn dia(w: &mut World, seed: u64) -> TestResult {
    run_day(w, &[&Career { seed }])?;
    Ok(())
}

fn propostas(w: &World) -> Vec<(InboxItemId, InboxItem)> {
    w.inbox
        .iter()
        .filter(|(_, i)| i.proposta.is_some())
        .map(|(id, i)| (id, i.clone()))
        .collect()
}

fn responder(
    w: &mut World,
    id: InboxItemId,
    opcao: InboxOptionId,
    negociacao: Option<Negociacao>,
) -> Result<(), CoreError> {
    apply(
        w,
        Command::Enqueue(UserCommand::Responder {
            id,
            opcao,
            negociacao,
        }),
    )?;
    w.comandos_do_usuario.clear();
    apply(
        w,
        Command::ResponderInbox {
            id,
            opcao,
            negociacao,
        },
    )?;
    Ok(())
}

#[test]
fn leva_do_dia_zero_tem_de_3_a_5_propostas_validas() -> TestResult {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    dia(&mut w, 7)?;
    let lista = propostas(&w);
    assert!((3..=5).contains(&lista.len()), "{}", lista.len());
    let mut clubes = Vec::new();
    for (_, item) in &lista {
        let p = item.proposta.ok_or(CoreError::InvalidRange)?;
        assert_eq!(item.estado, InboxStatus::Pendente);
        assert!((1..=4).contains(&p.termos.duracao_anos));
        assert!(p.termos.salario > Money::ZERO && p.termos.multa_clube > Money::ZERO);
        assert_eq!(p.rodada, 0);
        assert!(item.tem_opcao(OPCAO_NEGOCIAR));
        clubes.push(p.clube);
    }
    clubes.sort();
    clubes.dedup();
    assert_eq!(clubes.len(), lista.len());
    // so uma leva por vez
    dia(&mut w, 7)?;
    assert_eq!(propostas(&w).len(), lista.len());
    Ok(())
}

#[test]
fn sem_passado_so_serie_d_e_estaduais() -> TestResult {
    // todos os clubes da fixture caem na divisao padrao
    let divisao = |w: &mut World, d: u8| -> TestResult {
        let r = &mut w
            .regras
            .get_mut("padrao")
            .ok_or(CoreError::InvalidRange)?
            .carreira
            .ofertas;
        r.divisao_padrao = d;
        Ok(())
    };
    let mut elite = mundo(false, ModoJogo::Carreira)?;
    divisao(&mut elite, 1)?;
    dia(&mut elite, 7)?;
    assert!(propostas(&elite).is_empty());
    let mut baixa = mundo(false, ModoJogo::Carreira)?;
    divisao(&mut baixa, 5)?;
    dia(&mut baixa, 7)?;
    assert!((3..=5).contains(&propostas(&baixa).len()));
    // com passado, a elite tambem oferece
    let mut veterano = mundo(true, ModoJogo::Carreira)?;
    divisao(&mut veterano, 1)?;
    dia(&mut veterano, 7)?;
    assert!((3..=5).contains(&propostas(&veterano).len()));
    Ok(())
}

#[test]
fn estado_natal_poe_o_clube_na_frente() -> TestResult {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    let r = &mut w
        .regras
        .get_mut("padrao")
        .ok_or(CoreError::InvalidRange)?
        .carreira
        .ofertas;
    r.afinidade_igual = 0;
    r.afinidade_familia = 0;
    w.clubes.get_mut(ClubId(5))?.estado = Some("RS".to_owned());
    dia(&mut w, 7)?;
    let primeiro = propostas(&w)
        .first()
        .and_then(|(_, i)| i.proposta)
        .map(|p| p.clube);
    assert_eq!(primeiro, Some(ClubId(5)));
    Ok(())
}

/// Story 18.3 (AD-20): o clube do pais do tecnico vem na frente.
#[test]
fn pais_natal_poe_o_clube_na_frente() -> TestResult {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    let r = &mut w
        .regras
        .get_mut("padrao")
        .ok_or(CoreError::InvalidRange)?
        .carreira
        .ofertas;
    r.afinidade_igual = 0;
    r.afinidade_familia = 0;
    if let Some(f) = w.tecnicos.get_mut(USUARIO)?.ficha.as_mut() {
        f.nacionalidade = NationId(1);
    }
    w.clubes.get_mut(ClubId(5))?.pais = NationId(1);
    dia(&mut w, 7)?;
    let primeiro = propostas(&w)
        .first()
        .and_then(|(_, i)| i.proposta)
        .map(|p| p.clube);
    assert_eq!(primeiro, Some(ClubId(5)));
    Ok(())
}

#[test]
fn aceite_firma_contrato_expira_as_outras_e_assume_em_d_mais_1() -> TestResult {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    dia(&mut w, 7)?;
    let lista = propostas(&w);
    let (escolhida, item) = lista.first().ok_or(CoreError::InvalidRange)?.clone();
    let clube = item.proposta.ok_or(CoreError::InvalidRange)?.clube;
    let antigo = w.clubes.get(clube)?.tecnico;
    responder(&mut w, escolhida, OPCAO_ACEITAR, None)?;
    let dia_do_aceite = w.data;
    dia(&mut w, 7)?;
    let (_, contrato) = w.contratos.iter().next().ok_or(CoreError::InvalidRange)?;
    assert_eq!(contrato.employer, EmployerKind::Clube(clube));
    assert_eq!(contrato.coach_id, USUARIO);
    assert_eq!(contrato.start_date, dia_do_aceite.add_days(1)?);
    let t = item.proposta.ok_or(CoreError::InvalidRange)?.termos;
    assert_eq!(
        contrato.end_date,
        contrato
            .start_date
            .add_days(365 * i32::from(t.duracao_anos))?
    );
    assert_eq!(
        (
            contrato.salary,
            contrato.club_buyout,
            contrato.coach_buyout,
            contrato.goal_bonus
        ),
        (t.salario, t.multa_clube, t.multa_tecnico, t.bonus_meta)
    );
    assert_eq!(
        (
            contrato.transfer_budget,
            contrato.autonomy,
            contrato.exclusive_to_club
        ),
        (t.orcamento, t.autonomia, t.exclusividade)
    );
    assert_eq!(w.clubes.get(clube)?.tecnico, antigo, "ainda nao assumiu");
    for (id, i) in propostas(&w) {
        if id != escolhida {
            assert_eq!(i.estado, InboxStatus::Expirado(OPCAO_RECUSAR));
        }
    }
    dia(&mut w, 7)?;
    assert_eq!(w.clubes.get(clube)?.tecnico, USUARIO);
    // empregado: nenhuma leva nova, nem depois de muito tempo
    let total = propostas(&w).len();
    for _ in 0..30 {
        dia(&mut w, 7)?;
    }
    assert_eq!(propostas(&w).len(), total);
    Ok(())
}

#[test]
fn negociar_contrapoe_dentro_da_tolerancia_e_retira_na_ruptura() -> TestResult {
    let r = OfertasRules::default();
    let mut w = mundo(true, ModoJogo::Carreira)?;
    dia(&mut w, 7)?;
    let (id, item) = propostas(&w)
        .first()
        .ok_or(CoreError::InvalidRange)?
        .clone();
    let p = item.proposta.ok_or(CoreError::InvalidRange)?;
    let antes = propostas(&w).len();
    // pedido pequeno: a diretoria concede
    let pedido = Negociacao {
        salario: Money(p.termos.salario.0 + bps(p.termos.salario.0, 500)),
        duracao_anos: 3,
        orcamento: p.termos.orcamento,
        sem_exclusividade: false,
    };
    responder(&mut w, id, OPCAO_NEGOCIAR, Some(pedido))?;
    dia(&mut w, 7)?;
    let lista = propostas(&w);
    assert_eq!(lista.len(), antes + 1);
    let (_, contra) = lista.last().ok_or(CoreError::InvalidRange)?;
    let c = contra.proposta.ok_or(CoreError::InvalidRange)?;
    assert_eq!((c.rodada, c.clube), (1, p.clube));
    assert_eq!(c.termos.salario, pedido.salario);
    assert_eq!(c.termos.duracao_anos, 3);
    assert_eq!(contra.estado, InboxStatus::Pendente);
    // pedido acima da tolerancia: a contraproposta fica no teto
    let (id2, _) = lista.last().ok_or(CoreError::InvalidRange)?.clone();
    let ousado = Negociacao {
        salario: Money(c.termos.salario.0 + bps(c.termos.salario.0, 3_000)),
        duracao_anos: 3,
        orcamento: c.termos.orcamento,
        sem_exclusividade: false,
    };
    responder(&mut w, id2, OPCAO_NEGOCIAR, Some(ousado))?;
    dia(&mut w, 7)?;
    let (_, ultima) = propostas(&w).last().ok_or(CoreError::InvalidRange)?.clone();
    let u = ultima.proposta.ok_or(CoreError::InvalidRange)?;
    assert_eq!(u.rodada, 2);
    assert_eq!(
        u.termos.salario.0,
        c.termos.salario.0 + bps(c.termos.salario.0, r.tolerancia_salario_bps)
    );
    // na terceira rodada a diretoria nao negocia mais
    assert!(!ultima.tem_opcao(OPCAO_NEGOCIAR));
    // pedido absurdo: retira, sem contraproposta
    let mut w2 = mundo(true, ModoJogo::Carreira)?;
    dia(&mut w2, 7)?;
    let (id3, item3) = propostas(&w2)
        .first()
        .ok_or(CoreError::InvalidRange)?
        .clone();
    let p3 = item3.proposta.ok_or(CoreError::InvalidRange)?;
    let n = propostas(&w2).len();
    let absurdo = Negociacao {
        salario: Money(p3.termos.salario.0 * 3),
        duracao_anos: 2,
        orcamento: p3.termos.orcamento,
        sem_exclusividade: false,
    };
    responder(&mut w2, id3, OPCAO_NEGOCIAR, Some(absurdo))?;
    dia(&mut w2, 7)?;
    assert_eq!(propostas(&w2).len(), n);
    Ok(())
}

#[test]
fn recusar_todas_espera_ate_a_nova_leva() -> TestResult {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    dia(&mut w, 7)?;
    let primeira = propostas(&w);
    for (id, _) in &primeira {
        responder(&mut w, *id, OPCAO_RECUSAR, None)?;
    }
    let r = OfertasRules::default();
    // dias 1..nova_leva_dias-1 depois da leva: nada novo
    for _ in 1..r.nova_leva_dias {
        dia(&mut w, 7)?;
        assert_eq!(propostas(&w).len(), primeira.len());
    }
    dia(&mut w, 7)?;
    assert!(propostas(&w).len() > primeira.len());
    assert!(w.contratos.is_empty());
    Ok(())
}

#[test]
fn proposta_ignorada_expira_como_recusa_e_depois_vem_nova_leva() -> TestResult {
    let r = OfertasRules::default();
    let mut w = mundo(true, ModoJogo::Carreira)?;
    let sistemas: [&dyn System; 2] = [&Career { seed: 7 }, &crate::cycle::ExpiracaoInbox];
    run_day(&mut w, &sistemas)?;
    assert!(w.inbox_bloqueante().is_empty());
    let primeira = propostas(&w);
    for _ in 0..r.prazo_dias {
        run_day(&mut w, &sistemas)?;
    }
    for (_, i) in propostas(&w).iter().take(primeira.len()) {
        assert_eq!(i.estado, InboxStatus::Expirado(OPCAO_RECUSAR));
    }
    assert_eq!(propostas(&w).len(), primeira.len());
    for _ in r.prazo_dias..r.nova_leva_dias {
        run_day(&mut w, &sistemas)?;
    }
    assert!(propostas(&w).len() > primeira.len());
    Ok(())
}

#[test]
fn orcamento_pedido_tem_teto_e_ruptura() -> TestResult {
    let r = OfertasRules::default();
    let pedir = |bps_acima: u16| -> Result<(usize, usize, Option<Proposta>, Money), CoreError> {
        let mut w = mundo(true, ModoJogo::Carreira)?;
        dia(&mut w, 7)?;
        let (id, item) = propostas(&w)
            .first()
            .ok_or(CoreError::InvalidRange)?
            .clone();
        let t = item.proposta.ok_or(CoreError::InvalidRange)?.termos;
        let antes = propostas(&w).len();
        let pedido = Negociacao {
            salario: t.salario,
            duracao_anos: t.duracao_anos,
            orcamento: Money(t.orcamento.0 + bps(t.orcamento.0, bps_acima)),
            sem_exclusividade: false,
        };
        responder(&mut w, id, OPCAO_NEGOCIAR, Some(pedido))?;
        dia(&mut w, 7)?;
        let lista = propostas(&w);
        let ultima = lista.last().and_then(|(_, i)| i.proposta);
        Ok((antes, lista.len(), ultima, t.orcamento))
    };
    let (antes, depois, ultima, o) = pedir(4_000)?;
    assert_eq!(depois, antes + 1);
    let u = ultima.ok_or(CoreError::InvalidRange)?;
    assert_eq!(
        u.termos.orcamento.0,
        o.0 + bps(o.0, r.tolerancia_orcamento_bps)
    );
    let (antes, depois, ..) = pedir(6_000)?;
    assert_eq!(depois, antes);
    Ok(())
}

#[test]
fn negociacao_fora_das_faixas_e_recusada() -> TestResult {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    dia(&mut w, 7)?;
    let (id, item) = propostas(&w)
        .first()
        .ok_or(CoreError::InvalidRange)?
        .clone();
    let p = item.proposta.ok_or(CoreError::InvalidRange)?;
    let bom = Negociacao {
        salario: p.termos.salario,
        duracao_anos: 2,
        orcamento: p.termos.orcamento,
        sem_exclusividade: false,
    };
    let enviar = |w: &mut World, opcao, negociacao| {
        apply(
            w,
            Command::Enqueue(UserCommand::Responder {
                id,
                opcao,
                negociacao,
            }),
        )
    };
    for ruim in [
        Negociacao {
            duracao_anos: 5,
            ..bom
        },
        Negociacao {
            duracao_anos: 0,
            ..bom
        },
        Negociacao {
            salario: Money::ZERO,
            ..bom
        },
    ] {
        let erro = enviar(&mut w, OPCAO_NEGOCIAR, Some(ruim));
        assert!(matches!(erro, Err(CoreError::NegociacaoInvalida { .. })));
    }
    assert!(matches!(
        enviar(&mut w, OPCAO_NEGOCIAR, None),
        Err(CoreError::NegociacaoInvalida { .. })
    ));
    assert!(matches!(
        enviar(&mut w, OPCAO_ACEITAR, Some(bom)),
        Err(CoreError::NegociacaoInvalida { .. })
    ));
    assert!(w.comandos_do_usuario.is_empty());
    assert!(enviar(&mut w, OPCAO_NEGOCIAR, Some(bom)).is_ok());
    Ok(())
}

#[test]
fn escolher_clube_so_no_modo_livre_e_no_dia_zero() -> TestResult {
    let escolher = |w: &mut World| {
        apply(
            w,
            Command::Enqueue(UserCommand::EscolherClube { clube: ClubId(3) }),
        )
    };
    let recusa = |r: Result<_, CoreError>| matches!(r, Err(CoreError::EscolhaClubeInvalida { .. }));
    let mut carreira = mundo(true, ModoJogo::Carreira)?;
    assert!(recusa(escolher(&mut carreira)));
    assert!(carreira.comandos_do_usuario.is_empty());

    let mut livre = mundo(true, ModoJogo::Livre)?;
    escolher(&mut livre)?;
    // a segunda escolha na fila e recusada
    assert!(recusa(escolher(&mut livre)));
    apply(&mut livre, Command::EscolherClube { clube: ClubId(3) })?;
    assert_eq!(livre.clubes.get(ClubId(3))?.tecnico, USUARIO);
    let (_, c) = livre
        .contratos
        .iter()
        .next()
        .ok_or(CoreError::InvalidRange)?;
    assert_eq!(c.employer, EmployerKind::Clube(ClubId(3)));
    assert_eq!(c.start_date, livre.data);
    let r = OfertasRules::default();
    let f = faixa(&r, r.divisao_padrao).ok_or(CoreError::InvalidRange)?;
    let t = termos_de(
        &r,
        r.divisao_padrao,
        salario_de(&r, f, 3_000),
        r.duracao_padrao,
        Money(f.orcamento_transferencias),
    );
    assert_eq!(
        c.end_date,
        c.start_date.add_days(365 * i32::from(t.duracao_anos))?
    );
    assert_eq!(
        (c.salary, c.club_buyout, c.coach_buyout, c.goal_bonus),
        (t.salario, t.multa_clube, t.multa_tecnico, t.bonus_meta)
    );
    assert_eq!(
        (c.transfer_budget, c.autonomy, c.exclusive_to_club),
        (t.orcamento, t.autonomia, t.exclusividade)
    );
    let antes = livre.clone();
    assert!(recusa(apply(
        &mut livre,
        Command::EscolherClube { clube: ClubId(4) }
    )));
    assert_eq!(livre, antes);

    let mut tarde = mundo(true, ModoJogo::Livre)?;
    dia(&mut tarde, 7)?;
    assert!(propostas(&tarde).is_empty(), "o modo livre nao tem leva");
    assert!(recusa(escolher(&mut tarde)));
    Ok(())
}

#[test]
fn determinism_same_seed_same_offers_and_counteroffers() -> TestResult {
    let corre = |seed| -> Result<World, CoreError> {
        let mut w = mundo(true, ModoJogo::Carreira)?;
        dia(&mut w, seed)?;
        let (id, item) = propostas(&w)
            .first()
            .ok_or(CoreError::InvalidRange)?
            .clone();
        let t = item.proposta.ok_or(CoreError::InvalidRange)?.termos;
        let pedido = Negociacao {
            salario: Money(t.salario.0 + 1),
            duracao_anos: 4,
            orcamento: t.orcamento,
            sem_exclusividade: false,
        };
        responder(&mut w, id, OPCAO_NEGOCIAR, Some(pedido))?;
        dia(&mut w, seed)?;
        Ok(w)
    };
    assert_eq!(corre(7)?, corre(7)?);
    assert_ne!(corre(7)?.inbox, corre(8)?.inbox);
    Ok(())
}

/// Origens `a`..`e` nos clubes 0..5 e cinco competições, uma encerrada.
pub(crate) fn com_competicoes(w: &mut World) -> TestResult {
    use crate::Competition;
    use crate::Slug;
    use uaifoot_rules::CompetitionDef;
    let slug = |s: &str| Slug::try_from(s.to_owned());
    let def = |id: &str, serie: Option<&str>, estado: Option<&str>, de, ate, clubes: &[&str]| {
        CompetitionDef {
            id: id.to_owned(),
            nome: id.to_owned(),
            regras: "padrao".to_owned(),
            participantes: clubes.iter().map(|c| (*c).to_owned()).collect(),
            estado: estado.map(str::to_owned),
            serie: serie.map(str::to_owned),
            renovacao: None,
            valid_from: de,
            valid_until: ate,
            var_disponivel: false,
            var_padrao_ativo: false,
            impedimento_semiautomatico: false,
            var_revisa_escanteio: false,
            window: None,
            world_cup_pause: false,
            exclude_continental: false,
            virada: None,
            divisao: None,
            fases: Vec::new(),
        }
    };
    for (n, o) in ["a", "b", "c", "d", "e"].into_iter().enumerate() {
        w.clubes.get_mut(ClubId(n as u32))?.origem = Some(slug(o)?);
    }
    let defs = [
        // a: serie A e estadual; b: so estadual; c: serie B vigente e serie A encerrada
        def("serie-a-2027", Some("serie-a"), None, 2027, None, &["a"]),
        def("estadual-rs", None, Some("RS"), 2027, None, &["a", "b"]),
        def("serie-b", None, None, 2027, None, &["c"]),
        def(
            "serie-a-velha",
            Some("serie-a"),
            None,
            2020,
            Some(2026),
            &["c"],
        ),
        // d: so numa competicao sem serie conhecida nem estado
        def("copa", None, None, 2027, None, &["d"]),
    ];
    for (n, d) in (0..).zip(defs) {
        w.competicoes.insert(
            crate::CompetitionId(n),
            Competition {
                origem: None,
                def: d,
            },
        )?;
    }
    Ok(())
}

#[test]
fn divisao_do_clube_usa_as_competicoes_vigentes() -> TestResult {
    let mut w = world()?;
    com_competicoes(&mut w)?;
    let r = OfertasRules::default();
    let div = |w: &World, c: u32| -> Result<u8, CoreError> {
        Ok(divisao_do_clube(w, w.clubes.get(ClubId(c))?, &r))
    };
    assert_eq!(div(&w, 0)?, 1, "o minimo entre serie A e estadual");
    assert_eq!(div(&w, 1)?, r.divisao_estadual);
    assert_eq!(div(&w, 2)?, 2, "a serie A encerrada nao conta");
    assert_eq!(div(&w, 3)?, r.divisao_padrao);
    assert_eq!(div(&w, 4)?, r.divisao_padrao, "sem competicao");
    Ok(())
}

// ---- contrato e troca de clube (4.7) ----

const IA: CoachId = CoachId(200);

/// Contrato de `coach` que vale hoje e acaba em `dias`.
fn contrato_de(
    w: &mut World,
    coach: CoachId,
    employer: EmployerKind,
    dias: i32,
    salario: i64,
) -> Result<ContractId, CoreError> {
    let id = ContractId(w.ids.contract);
    w.contratos.insert(
        id,
        Contract {
            id,
            coach_id: coach,
            employer,
            start_date: w.data,
            end_date: w.data.add_days(dias)?,
            salary: Money(salario),
            club_buyout: Money(salario / 2),
            coach_buyout: Money(salario / 4),
            goal_bonus: Money(0),
            transfer_budget: Money(0),
            autonomy: 50,
            exclusive_to_club: false,
            board_confidence: 60,
            fan_confidence: 60,
            pressure: crate::BoardPressureState::Normal,
            severance_due: Money(0),
            exit_clause: false,
            buyout_charged: Money(0),
        },
    )?;
    w.ids.contract += 1;
    Ok(id)
}

/// Usuario empregado no clube 0; o clube 1 acabou de demitir o tecnico da IA.
fn empregado() -> Result<(World, ContractId), CoreError> {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    w.clubes.get_mut(ClubId(0))?.tecnico = USUARIO;
    let meu = contrato_de(
        &mut w,
        USUARIO,
        EmployerKind::Clube(ClubId(0)),
        730,
        36_000_000,
    )?;
    let demitido = contrato_de(&mut w, IA, EmployerKind::Clube(ClubId(1)), 0, 36_000_000)?;
    w.contratos.get_mut(demitido)?.severance_due = Money(1);
    Ok((w, meu))
}

fn proposta_do_clube(w: &World, clube: ClubId) -> Option<(InboxItemId, Proposta)> {
    propostas(w)
        .into_iter()
        .filter_map(|(id, i)| i.proposta.map(|p| (id, p)))
        .find(|(_, p)| p.clube == clube && !p.processada)
}

#[test]
fn troca_de_empregado_negocia_multa_reduz_fidelidade_e_assume_em_d_mais_1() -> TestResult {
    let (mut w, meu) = empregado()?;
    dia(&mut w, 7)?;
    let (item, p) = proposta_do_clube(&w, ClubId(1)).ok_or(CoreError::InvalidRange)?;
    let multa = w.contratos.get(meu)?.club_buyout;
    assert_eq!(p.multa_troca, Some(multa));
    dia(&mut w, 7)?;
    assert_eq!(propostas(&w).len(), 1, "uma proposta por clube");

    // negociar: a diretoria cede desconto na multa
    let pedido = Negociacao {
        salario: p.termos.salario,
        duracao_anos: p.termos.duracao_anos,
        orcamento: p.termos.orcamento,
        sem_exclusividade: false,
    };
    responder(&mut w, item, OPCAO_NEGOCIAR, Some(pedido))?;
    dia(&mut w, 7)?;
    let (item, contra) = proposta_do_clube(&w, ClubId(1)).ok_or(CoreError::InvalidRange)?;
    assert_eq!(contra.rodada, 1);
    let esperada = multa.0 - multa.0 * 2_000 / 10_000;
    assert_eq!(contra.multa_troca, Some(Money(esperada)));
    assert_eq!(w.tecnicos.get(USUARIO)?.fidelidade, 10_000);

    responder(&mut w, item, OPCAO_ACEITAR, None)?;
    let aceite = w.data;
    dia(&mut w, 7)?;
    let velho = *w.contratos.get(meu)?;
    assert_eq!(
        velho.end_date,
        aceite.add_days(1)?,
        "acaba onde o novo comeca"
    );
    assert_eq!(velho.buyout_charged, Money(esperada));
    assert_eq!(w.tecnicos.get(USUARIO)?.fidelidade, 8_500);
    let (_, novo) = w
        .contratos
        .iter()
        .find(|(_, c)| c.employer == EmployerKind::Clube(ClubId(1)) && c.coach_id == USUARIO)
        .ok_or(CoreError::InvalidRange)?;
    assert_eq!(novo.start_date, aceite.add_days(1)?);
    assert_ne!(
        w.clubes.get(ClubId(1))?.tecnico,
        USUARIO,
        "so no dia seguinte"
    );
    dia(&mut w, 7)?;
    assert_eq!(w.clubes.get(ClubId(1))?.tecnico, USUARIO);
    assert!(
        w.contratos
            .iter()
            .filter(|(_, c)| c.coach_id == USUARIO && c.ativo(w.data))
            .count()
            == 1
    );
    Ok(())
}

#[test]
fn proposta_a_empregado_e_deterministica() -> TestResult {
    let run = || -> Result<Vec<Proposta>, CoreError> {
        let (mut w, _) = empregado()?;
        dia(&mut w, 7)?;
        Ok(propostas(&w)
            .into_iter()
            .filter_map(|(_, i)| i.proposta)
            .collect())
    };
    assert_eq!(run()?, run()?);
    Ok(())
}

#[test]
fn exclusividade_veda_selecao_e_um_vinculo_de_cada_tipo() -> TestResult {
    let (mut w, meu) = empregado()?;
    let selecao = EmployerKind::Selecao(NationId(0));
    assert_eq!(validar_vinculo(&w, USUARIO, selecao, false, None), Ok(()));
    w.contratos.get_mut(meu)?.exclusive_to_club = true;
    assert_eq!(
        validar_vinculo(&w, USUARIO, selecao, false, None),
        Err(CoreError::ExclusividadeAtiva)
    );
    assert_eq!(
        validar_vinculo(&w, USUARIO, EmployerKind::Clube(ClubId(2)), false, None),
        Err(CoreError::VinculoDuplicado)
    );
    assert_eq!(
        validar_vinculo(
            &w,
            USUARIO,
            EmployerKind::Clube(ClubId(2)),
            false,
            Some(meu)
        ),
        Ok(())
    );
    // com selecao ativa, contrato de clube exclusivo e vetado
    let (mut w, meu) = empregado()?;
    contrato_de(&mut w, USUARIO, selecao, 365, 1_000)?;
    assert_eq!(
        validar_vinculo(&w, USUARIO, EmployerKind::Clube(ClubId(2)), true, Some(meu)),
        Err(CoreError::ExclusividadeAtiva)
    );
    Ok(())
}

#[test]
fn sem_tratativa_com_selecao_nao_ha_proposta_exclusiva() -> TestResult {
    let preparar = |com_selecao: bool| -> Result<World, CoreError> {
        let (mut w, _) = empregado()?;
        let r = &mut w
            .regras
            .get_mut("padrao")
            .ok_or(CoreError::InvalidRange)?
            .carreira
            .ofertas;
        r.divisao_padrao = 1;
        w.tecnicos.get_mut(USUARIO)?.reputacao = 9_000;
        if com_selecao {
            contrato_de(
                &mut w,
                USUARIO,
                EmployerKind::Selecao(NationId(0)),
                365,
                1_000,
            )?;
        }
        dia(&mut w, 7)?;
        Ok(w)
    };
    assert!(proposta_do_clube(&preparar(false)?, ClubId(1)).is_some());
    assert!(proposta_do_clube(&preparar(true)?, ClubId(1)).is_none());
    Ok(())
}

fn relatorio(querer: bool) -> crate::SeasonReport {
    crate::SeasonReport {
        season_year: 2026,
        club_id: ClubId(0),
        grade_tenths: 80,
        goal_achieved: true,
        comments: Vec::new(),
        next_season_goal: crate::ClubGoal { posicao: 4 },
        renewal_willingness: querer,
    }
}

fn pedir_renovacao(w: &mut World, salario: i64) -> TestResult {
    for c in request_contract_renewal(w, USUARIO, Money(salario)) {
        apply(w, c)?;
    }
    Ok(())
}

#[test]
fn renovacao_aceita_contrapoe_ou_recusa_pela_caixa_de_entrada() -> TestResult {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    w.clubes.get_mut(ClubId(0))?.tecnico = USUARIO;
    let meu = contrato_de(
        &mut w,
        USUARIO,
        EmployerKind::Clube(ClubId(0)),
        100,
        20_000_000,
    )?;
    w.relatorios_temporada.insert(USUARIO, relatorio(true));

    // dentro da tolerancia: aceite com o salario pedido
    pedir_renovacao(&mut w, 22_000_000)?;
    let (item, p) = proposta_do_clube(&w, ClubId(0)).ok_or(CoreError::InvalidRange)?;
    assert_eq!(p.termos.salario, Money(22_000_000));
    assert_eq!(p.multa_troca, None);

    // aceitar renova: o novo contrato nasce em D+1 e herda a confianca
    w.contratos.get_mut(meu)?.board_confidence = 77;
    responder(&mut w, item, OPCAO_ACEITAR, None)?;
    dia(&mut w, 7)?;
    let velho = *w.contratos.get(meu)?;
    assert_eq!(velho.buyout_charged, Money(0));
    let (_, novo) = w
        .contratos
        .iter()
        .find(|(id, c)| *id != meu && c.coach_id == USUARIO)
        .ok_or(CoreError::InvalidRange)?;
    assert_eq!(
        (novo.salary, novo.board_confidence),
        (Money(22_000_000), 77)
    );
    assert_eq!(velho.end_date, novo.start_date);
    assert_eq!(w.tecnicos.get(USUARIO)?.fidelidade, 10_000);

    // alem da tolerancia: contraproposta no teto; alem da ruptura: recusa
    let mut w = mundo(true, ModoJogo::Carreira)?;
    contrato_de(
        &mut w,
        USUARIO,
        EmployerKind::Clube(ClubId(0)),
        100,
        20_000_000,
    )?;
    w.relatorios_temporada.insert(USUARIO, relatorio(true));
    pedir_renovacao(&mut w, 25_000_000)?;
    let (_, contra) = proposta_do_clube(&w, ClubId(0)).ok_or(CoreError::InvalidRange)?;
    assert_eq!(contra.termos.salario, Money(23_000_000));
    let mut w = mundo(true, ModoJogo::Carreira)?;
    contrato_de(
        &mut w,
        USUARIO,
        EmployerKind::Clube(ClubId(0)),
        100,
        20_000_000,
    )?;
    w.relatorios_temporada.insert(USUARIO, relatorio(true));
    pedir_renovacao(&mut w, 31_000_000)?;
    assert!(proposta_do_clube(&w, ClubId(0)).is_none());
    assert_eq!(
        w.inbox
            .iter()
            .filter(|(_, i)| i.tipo == InboxKind::Contrato)
            .count(),
        1
    );

    // nota ruim: recusa mesmo com pedido modesto
    let mut w = mundo(true, ModoJogo::Carreira)?;
    contrato_de(
        &mut w,
        USUARIO,
        EmployerKind::Clube(ClubId(0)),
        100,
        20_000_000,
    )?;
    w.relatorios_temporada.insert(USUARIO, relatorio(false));
    pedir_renovacao(&mut w, 20_000_000)?;
    assert!(proposta_do_clube(&w, ClubId(0)).is_none());

    // sem vinculo: o pedido e invalido
    let w = mundo(true, ModoJogo::Carreira)?;
    let mut w = w;
    assert_eq!(
        apply(
            &mut w,
            Command::Enqueue(UserCommand::PedirRenovacaoOuAumento { salario: Money(1) })
        ),
        Err(CoreError::AcaoInvalida {
            motivo: "sem contrato de clube"
        })
    );
    Ok(())
}

#[test]
fn demissao_exige_confirmacao_com_a_multa_e_a_cobra_salvo_clausula() -> TestResult {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    let id = contrato_de(
        &mut w,
        USUARIO,
        EmployerKind::Clube(ClubId(0)),
        730,
        1_000_000,
    )?;
    // base 250_000, teto 50% do salario = 500_000
    assert_eq!(
        request_resignation(&w, USUARIO, false),
        Err(CoreError::ConfirmacaoNecessaria {
            multa: Money(250_000)
        })
    );
    assert_eq!(
        apply(
            &mut w,
            Command::Enqueue(UserCommand::PedirDemissao { confirmado: false })
        ),
        Err(CoreError::ConfirmacaoNecessaria {
            multa: Money(250_000)
        })
    );
    // FR-57: a multa sai do patrimonio; sem saldo, recusa com o que falta
    w.patrimonio.saldo = Money(100_000);
    let falta = Err(CoreError::SaldoInsuficiente {
        falta: Money(150_000),
    });
    assert_eq!(resignation(&w, USUARIO, true), falta.clone());
    assert_eq!(
        apply(
            &mut w,
            Command::Enqueue(UserCommand::PedirDemissao { confirmado: true })
        ),
        falta.clone().map(|_| crate::Applied::Nothing)
    );
    assert_eq!(
        apply(&mut w, Command::RescindirContrato { contrato: id }),
        falta.clone().map(|_| crate::Applied::Nothing)
    );
    assert!(w.contratos.get(id)?.ativo(w.data));
    w.patrimonio.saldo = Money(300_000);
    assert_eq!(
        resignation(&w, USUARIO, true),
        Ok(ResignResult::Resigned {
            penalty_charged: Money(250_000)
        })
    );
    for c in request_resignation(&w, USUARIO, true)? {
        apply(&mut w, c)?;
    }
    let c = *w.contratos.get(id)?;
    assert_eq!((c.end_date, c.buyout_charged), (w.data, Money(250_000)));
    assert_eq!(w.patrimonio.saldo, Money(50_000));
    assert_eq!(
        w.patrimonio.extrato.last().map(|l| (l.origem, l.valor)),
        Some((
            crate::OrigemLancamento::MultaRescisoria(ClubId(0)),
            Money(-250_000)
        ))
    );

    // multa proporcional ao que falta
    let mut w = mundo(true, ModoJogo::Carreira)?;
    let id = contrato_de(
        &mut w,
        USUARIO,
        EmployerKind::Clube(ClubId(0)),
        730,
        1_000_000,
    )?;
    w.data = w.data.add_days(365)?;
    let multa = w
        .contratos
        .get(id)?
        .multa_proporcional(Money(250_000), w.data, 5_000);
    assert_eq!(multa, Money(125_000));

    // clausula de saida: sem multa
    let mut w = mundo(true, ModoJogo::Carreira)?;
    let id = contrato_de(
        &mut w,
        USUARIO,
        EmployerKind::Clube(ClubId(0)),
        730,
        1_000_000,
    )?;
    w.contratos.get_mut(id)?.exit_clause = true;
    assert_eq!(
        resignation(&w, USUARIO, false),
        Ok(ResignResult::NeedsConfirmation {
            penalty: Money(0),
            waived_by_exit_clause: true
        })
    );
    for c in request_resignation(&w, USUARIO, true)? {
        apply(&mut w, c)?;
    }
    assert_eq!(w.contratos.get(id)?.buyout_charged, Money(0));

    // sem contrato: acao invalida
    let w = mundo(true, ModoJogo::Carreira)?;
    assert!(matches!(
        request_resignation(&w, USUARIO, true),
        Err(CoreError::AcaoInvalida { .. })
    ));
    Ok(())
}

// ---- revisao da 4.7 ----

fn proposta_manual(clube: u32, exclusiva: bool, multa: Option<Money>) -> Proposta {
    let r = uaifoot_rules::OfertasRules::default();
    let mut termos = termos_de(&r, 4, Money(1_000), 2, Money(0));
    termos.exclusividade = exclusiva;
    Proposta {
        clube: ClubId(clube),
        divisao: 4,
        meta_posicao: 4,
        termos,
        rodada: 0,
        pedido: None,
        processada: false,
        multa_troca: multa,
    }
}

/// Cria o item da proposta, ja respondido com `Aceitar`.
fn aceitar_manual(w: &mut World, p: Proposta) -> Result<InboxItemId, CoreError> {
    let id = InboxItemId(w.ids.inbox_item);
    let item = InboxItem {
        id,
        tipo: InboxKind::Proposta,
        criado_em: w.data,
        prazo: w.data.add_days(7)?,
        urgente: false,
        estado: InboxStatus::Pendente,
        opcoes: opcoes_da_proposta(false),
        proposta: Some(p),
    };
    apply(w, criar(0, item))?;
    responder(w, id, OPCAO_ACEITAR, None)?;
    Ok(id)
}

fn contratos_do(w: &World, coach: CoachId) -> usize {
    w.contratos
        .iter()
        .filter(|(_, c)| c.coach_id == coach)
        .count()
}

#[test]
fn proposta_recusada_nao_volta_no_dia_seguinte() -> TestResult {
    let (mut w, _) = empregado()?;
    dia(&mut w, 7)?;
    let (item, _) = proposta_do_clube(&w, ClubId(1)).ok_or(CoreError::InvalidRange)?;
    responder(&mut w, item, OPCAO_RECUSAR, None)?;
    dia(&mut w, 7)?;
    dia(&mut w, 7)?;
    assert_eq!(propostas(&w).len(), 1);
    assert!(proposta_do_clube(&w, ClubId(1)).is_none());
    Ok(())
}

#[test]
fn modo_livre_nao_recebe_proposta_de_empregado() -> TestResult {
    let (mut w, _) = empregado()?;
    w.modo = ModoJogo::Livre;
    dia(&mut w, 7)?;
    assert!(propostas(&w).is_empty());
    Ok(())
}

#[test]
fn rescindir_recusa_contrato_que_nao_comecou_ou_acabou() -> TestResult {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    let futuro = contrato_de(&mut w, USUARIO, EmployerKind::Clube(ClubId(0)), 100, 1_000)?;
    w.contratos.get_mut(futuro)?.start_date = w.data.add_days(5)?;
    let antes = *w.contratos.get(futuro)?;
    let erro = apply(&mut w, Command::RescindirContrato { contrato: futuro });
    assert!(matches!(erro, Err(CoreError::AcaoInvalida { .. })));
    assert_eq!(*w.contratos.get(futuro)?, antes);
    let acabado = contrato_de(&mut w, USUARIO, EmployerKind::Clube(ClubId(1)), 0, 1_000)?;
    let erro = apply(&mut w, Command::RescindirContrato { contrato: acabado });
    assert!(matches!(erro, Err(CoreError::AcaoInvalida { .. })));
    Ok(())
}

/// Tela 71: pedir demissao derruba a reputacao pela regra do pack.
#[test]
fn reputacao_cai_ao_pedir_demissao() -> TestResult {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    let id = contrato_de(&mut w, USUARIO, EmployerKind::Clube(ClubId(0)), 730, 0)?;
    w.tecnicos.get_mut(USUARIO)?.reputacao = 1_700;
    apply(&mut w, Command::RescindirContrato { contrato: id })?;
    let queda = w.regras_carreira()?.ofertas.reputacao_demissao_bps;
    assert_eq!(queda, 200);
    assert_eq!(w.tecnicos.get(USUARIO)?.reputacao, 1_500);
    Ok(())
}

#[test]
fn fila_do_usuario_executa_demissao_e_renovacao_no_dia() -> TestResult {
    use crate::cycle::UserCommands;
    // demissao confirmada
    let mut w = mundo(true, ModoJogo::Carreira)?;
    let id = contrato_de(
        &mut w,
        USUARIO,
        EmployerKind::Clube(ClubId(0)),
        730,
        1_000_000,
    )?;
    let hoje = w.data;
    w.patrimonio.saldo = Money(250_000);
    apply(
        &mut w,
        Command::Enqueue(UserCommand::PedirDemissao { confirmado: true }),
    )?;
    run_day(&mut w, &[&UserCommands, &Career { seed: 7 }])?;
    let c = *w.contratos.get(id)?;
    assert_eq!((c.end_date, c.buyout_charged), (hoje, Money(250_000)));
    assert!(w.comandos_do_usuario.is_empty());

    // renovacao: a resposta da diretoria cai na caixa de entrada
    let mut w = mundo(true, ModoJogo::Carreira)?;
    contrato_de(
        &mut w,
        USUARIO,
        EmployerKind::Clube(ClubId(0)),
        100,
        20_000_000,
    )?;
    w.relatorios_temporada.insert(USUARIO, relatorio(true));
    apply(
        &mut w,
        Command::Enqueue(UserCommand::PedirRenovacaoOuAumento {
            salario: Money(22_000_000),
        }),
    )?;
    run_day(&mut w, &[&UserCommands, &Career { seed: 7 }])?;
    let (_, p) = proposta_do_clube(&w, ClubId(0)).ok_or(CoreError::InvalidRange)?;
    assert_eq!(p.termos.salario, Money(22_000_000));
    Ok(())
}

#[test]
fn pedidos_invalidos_sao_recusados_ao_entrar_na_fila() -> TestResult {
    let enfileira = |w: &mut World, c| apply(w, Command::Enqueue(c));
    let renovar = |s| UserCommand::PedirRenovacaoOuAumento { salario: Money(s) };
    let mut w = mundo(true, ModoJogo::Carreira)?;
    contrato_de(
        &mut w,
        USUARIO,
        EmployerKind::Clube(ClubId(0)),
        100,
        20_000_000,
    )?;
    w.relatorios_temporada.insert(USUARIO, relatorio(true));
    for s in [0, -5] {
        assert!(matches!(
            enfileira(&mut w, renovar(s)),
            Err(CoreError::AcaoInvalida { .. })
        ));
    }
    assert!(enfileira(&mut w, renovar(21_000_000)).is_ok());
    assert!(matches!(
        enfileira(&mut w, renovar(21_000_000)),
        Err(CoreError::AcaoInvalida { .. })
    ));
    // com proposta aberta
    w.comandos_do_usuario.clear();
    pedir_renovacao(&mut w, 21_000_000)?;
    assert!(matches!(
        enfileira(&mut w, renovar(21_000_000)),
        Err(CoreError::AcaoInvalida { .. })
    ));
    // demissao em duplicidade
    w.patrimonio.saldo = Money(10_000_000);
    let pedir = UserCommand::PedirDemissao { confirmado: true };
    assert!(enfileira(&mut w, pedir.clone()).is_ok());
    assert!(matches!(
        enfileira(&mut w, pedir),
        Err(CoreError::AcaoInvalida { .. })
    ));
    Ok(())
}

#[test]
fn aceitar_empregado_sem_multa_ou_com_exclusividade_nao_firma() -> TestResult {
    let (mut w, _) = empregado()?;
    let n = contratos_do(&w, USUARIO);
    let item = aceitar_manual(&mut w, proposta_manual(2, false, None))?;
    assert_eq!(
        apply(&mut w, Command::AceitarProposta { item }),
        Err(CoreError::PropostaInvalida {
            motivo: "tecnico ja tem contrato"
        })
    );
    assert_eq!(contratos_do(&w, USUARIO), n);

    contrato_de(
        &mut w,
        USUARIO,
        EmployerKind::Selecao(NationId(0)),
        365,
        1_000,
    )?;
    let n = contratos_do(&w, USUARIO);
    let item = aceitar_manual(&mut w, proposta_manual(3, true, Some(Money(10))))?;
    assert_eq!(
        apply(&mut w, Command::AceitarProposta { item }),
        Err(CoreError::ExclusividadeAtiva)
    );
    assert_eq!(contratos_do(&w, USUARIO), n);
    Ok(())
}

#[test]
fn fidelidade_para_em_zero_apos_trocas_repetidas() -> TestResult {
    let (mut w, _) = empregado()?;
    w.tecnicos.get_mut(USUARIO)?.fidelidade = 2_000;
    for (n, clube) in [(1, 2), (2, 3)] {
        let item = aceitar_manual(&mut w, proposta_manual(clube, false, Some(Money(10))))?;
        apply(&mut w, Command::AceitarProposta { item })?;
        let esperada = if n == 1 { 500 } else { 0 };
        assert_eq!(w.tecnicos.get(USUARIO)?.fidelidade, esperada);
        // o novo contrato passa a valer
        w.data = w.data.add_days(1)?;
    }
    Ok(())
}

#[test]
fn itens_de_produtores_diferentes_nao_repetem_tmp_no_lote() -> Result<(), CoreError> {
    let dia = Date::new(2027, 4, 10)?;
    let item = |tipo| InboxItem {
        id: InboxItemId(0),
        tipo,
        criado_em: dia,
        prazo: dia,
        urgente: true,
        estado: InboxStatus::Pendente,
        opcoes: Vec::new(),
        proposta: None,
    };
    let criar = |tmp, tipo| Command::Create {
        tmp: TmpRef(tmp),
        entity: NewEntity::Inbox(item(tipo)),
    };
    // proposta a empregado e alerta da diretoria, ambos com `TmpRef(0)`
    let mut lote = vec![
        criar(0, InboxKind::Proposta),
        Command::ZerarDiasDesdeAutosave,
        criar(0, InboxKind::Diretoria),
    ];
    super::renumerar_itens(&mut lote);
    let tmps: Vec<u32> = lote
        .iter()
        .filter_map(|c| match c {
            Command::Create { tmp, .. } => Some(tmp.0),
            _ => None,
        })
        .collect();
    assert_eq!(tmps, [0, 1]);
    Ok(())
}

/// FR-57: no dia 1 entra a parcela de cada contrato (clube e selecao); o bonus
/// da meta cumprida entra uma vez; o saldo nunca fica negativo.
#[test]
fn patrimonio_recebe_salario_mensal_e_bonus_uma_vez() -> TestResult {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    // a taxa anual da licenca B sai no mesmo dia 1 (Story 14.2)
    let taxa = w.regras_carreira()?.licenca.taxa_anual.b;
    w.data = Date::new(2027, 1, 31)?;
    let clube = contrato_de(
        &mut w,
        USUARIO,
        EmployerKind::Clube(ClubId(0)),
        730,
        12_000_001,
    )?;
    w.contratos.get_mut(clube)?.goal_bonus = Money(500_000);
    contrato_de(
        &mut w,
        USUARIO,
        EmployerKind::Selecao(NationId(0)),
        730,
        1_200,
    )?;
    // fora do dia 1 nada entra
    for c in crate::comandos_patrimonio(&w)? {
        apply(&mut w, c)?;
    }
    assert_eq!(w.patrimonio.saldo, Money(0));
    w.data = w.data.add_days(1)?;
    for c in crate::comandos_patrimonio(&w)? {
        apply(&mut w, c)?;
    }
    assert_eq!(w.patrimonio.saldo, Money(1_000_000 + 100 - taxa));
    assert_eq!(w.patrimonio.extrato_da_temporada(w.season).count(), 3);

    w.relatorios_temporada.insert(USUARIO, relatorio(true));
    w.data = w.data.add_days(1)?;
    for _ in 0..2 {
        for c in crate::comandos_patrimonio(&w)? {
            apply(&mut w, c)?;
        }
    }
    assert_eq!(w.patrimonio.saldo, Money(1_500_000 + 100 - taxa));

    // debito maior que o saldo: recusado e nada muda
    let antes = w.patrimonio.clone();
    assert_eq!(
        apply(
            &mut w,
            Command::LancarPatrimonio {
                origem: crate::OrigemLancamento::MultaRescisoria(ClubId(0)),
                valor: Money(-1_500_101 + taxa),
            }
        ),
        Err(CoreError::SaldoInsuficiente { falta: Money(1) })
    );
    assert_eq!(w.patrimonio, antes);
    Ok(())
}

/// Story 14.2 / FR-57: a taxa anual sai no dia 1 enquanto empregado; sem saldo
/// a licenca fica suspensa (propostas veem o nivel abaixo) com aviso e prazo,
/// e o primeiro saldo que a cobre a paga e levanta a suspensao.
#[test]
fn taxa_da_licenca_suspende_sem_saldo_e_volta_ao_pagar() -> TestResult {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    w.data = Date::new(2027, 2, 28)?;
    contrato_de(&mut w, USUARIO, EmployerKind::Clube(ClubId(0)), 730, 0)?;
    let taxa_b = w.regras_carreira()?.licenca.taxa_anual.b;
    w.data = w.data.add_days(1)?;
    for c in crate::comandos_patrimonio(&w)? {
        apply(&mut w, c)?;
    }
    let pendente = w.patrimonio.taxa_pendente.ok_or(CoreError::InvalidRange)?;
    assert_eq!(
        (pendente.licenca, pendente.valor),
        (Licenca::B, Money(taxa_b))
    );
    assert_eq!(crate::licenca_efetiva(&w, USUARIO), Some(Licenca::C));
    let aviso = w
        .inbox
        .iter()
        .find(|(_, i)| i.tipo == InboxKind::TaxaLicenca)
        .map(|(_, i)| i.prazo)
        .ok_or(CoreError::InvalidRange)?;
    assert!(aviso > w.data);
    // a divisao 1 exige B: suspensa, a proposta nao vem
    let mut r = w
        .regras
        .values()
        .next()
        .cloned()
        .ok_or(CoreError::InvalidRange)?;
    r.carreira.licenca.minima_por_divisao.insert(1, 1);
    w.regras.insert(r.id.clone(), r);
    assert!(!crate::licenca_basta(&w, USUARIO, 1));
    assert!(crate::licenca_basta(&w, USUARIO, 2));

    // o dia seguinte com saldo paga uma vez so
    w.data = w.data.add_days(1)?;
    w.patrimonio.saldo = Money(taxa_b + 7);
    for _ in 0..2 {
        for c in crate::comandos_patrimonio(&w)? {
            apply(&mut w, c)?;
        }
    }
    assert_eq!(w.patrimonio.saldo, Money(7));
    assert!(w.patrimonio.taxa_pendente.is_none());
    assert!(crate::licenca_basta(&w, USUARIO, 1));
    Ok(())
}

/// Story 14.2: o curso sai do patrimonio (sem saldo, recusa com o que falta)
/// e, ao concluir, sobe a licenca, os atributos e a reputacao.
#[test]
fn curso_de_licenca_pago_pelo_tecnico_sobe_a_licenca() -> TestResult {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    let r = w.regras_carreira()?.licenca.clone();
    let custo = r.curso_custo.a;
    w.patrimonio.saldo = Money(custo - 1);
    assert_eq!(
        apply(&mut w, Command::Enqueue(UserCommand::InscreverCurso)),
        Err(CoreError::CursoRecusado(crate::RecusaCurso::SemDinheiro {
            falta: Money(1)
        }))
    );
    w.patrimonio.saldo = Money(custo);
    apply(&mut w, Command::Enqueue(UserCommand::InscreverCurso))?;
    let rep = w.tecnicos.get(USUARIO)?.reputacao;
    run_day(&mut w, &[&crate::cycle::UserCommands])?;
    assert_eq!(w.patrimonio.saldo, Money(0));
    let curso = w.patrimonio.curso.ok_or(CoreError::InvalidRange)?;
    assert_eq!(curso.destino, Licenca::A);
    // curso em andamento: outro e recusado
    assert!(matches!(
        apply(&mut w, Command::Enqueue(UserCommand::InscreverCurso)),
        Err(crate::CoreError::CursoRecusado(
            crate::RecusaCurso::EmAndamento
        ))
    ));

    w.data = curso.conclusao;
    for c in crate::comandos_patrimonio(&w)? {
        apply(&mut w, c)?;
    }
    let t = w.tecnicos.get(USUARIO)?;
    let f = t.ficha.as_ref().ok_or(CoreError::InvalidRange)?;
    assert_eq!(f.licenca, Licenca::A);
    assert_eq!(f.atributos.tatica, 5 + r.curso_pontos_atributo);
    assert_eq!(t.tatica, f.atributos.tatica);
    assert!(t.reputacao > rep);
    assert!(w.patrimonio.curso.is_none());
    Ok(())
}

// ---- vagas reais primeiro (decisao de 16/12/2026, item 9) ----

/// Os clubes da leva que a `Career` pediria hoje, na ordem da caixa.
fn leva_de(w: &World, seed: u64) -> Result<Vec<ClubId>, CoreError> {
    Ok(comandos_carreira(w, seed)?
        .into_iter()
        .filter_map(|c| match c {
            Command::Create {
                entity: NewEntity::Inbox(i),
                ..
            } => i.proposta.map(|p| p.clube),
            _ => None,
        })
        .collect())
}

/// O tecnico da IA do clube `k` com a diretoria abaixo do limiar de alerta.
fn ameacado(w: &mut World, k: u32) -> TestResult {
    let c = contrato_de(w, IA, EmployerKind::Clube(ClubId(k)), 365, 36_000_000)?;
    w.contratos.get_mut(c)?.board_confidence = 10;
    Ok(())
}

#[test]
fn com_vagas_reais_suficientes_a_leva_so_tem_vagas_reais() -> TestResult {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    for k in 2..8 {
        ameacado(&mut w, k)?;
    }
    let reais = clubes_com_vaga_real(&w);
    assert_eq!(reais.len(), 6);
    let leva = leva_de(&w, 7)?;
    assert!((3..=5).contains(&leva.len()), "{leva:?}");
    assert!(leva.iter().all(|k| reais.contains(k)), "{leva:?}");
    // a mesma seed repete a leva
    assert_eq!(leva, leva_de(&w, 7)?);
    Ok(())
}

#[test]
fn com_poucas_vagas_reais_os_convites_completam() -> TestResult {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    // clube 7 sem tecnico (o contrato acabou hoje) e clube 6 ameacado
    contrato_de(&mut w, IA, EmployerKind::Clube(ClubId(7)), 0, 36_000_000)?;
    ameacado(&mut w, 6)?;
    let reais = clubes_com_vaga_real(&w);
    assert_eq!(reais, [ClubId(6), ClubId(7)].into());
    let leva = leva_de(&w, 7)?;
    assert!((3..=5).contains(&leva.len()), "{leva:?}");
    let (primeiros, convites) = leva.split_at(2);
    assert!(primeiros.iter().all(|k| reais.contains(k)), "{leva:?}");
    assert!(convites.iter().all(|k| !reais.contains(k)), "{leva:?}");
    Ok(())
}

// ---- item 5 de 16/12/2026: clubes de outros paises na leva ----

#[test]
fn vagas_estrangeiras_crescem_com_a_reputacao() {
    let r = OfertasRules::default();
    assert_eq!(vagas_estrangeiras(&r, 3_999, 4), 0);
    assert_eq!(vagas_estrangeiras(&r, 4_000, 4), 1);
    assert_eq!(vagas_estrangeiras(&r, 7_000, 4), 1);
    assert_eq!(vagas_estrangeiras(&r, 10_000, 4), 2);
    assert_eq!(vagas_estrangeiras(&r, 10_000, 0), 0);
}

/// Os clubes 4 a 7 passam a ser de outro pais; o tecnico, de reputacao `rep`,
/// tem o curso do exterior (item 10 da 4.3).
fn mundo_com_estrangeiros(rep: u16) -> Result<World, CoreError> {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    for k in 4..8 {
        w.clubes.get_mut(ClubId(k))?.pais = NationId(1);
    }
    w.tecnicos.get_mut(USUARIO)?.reputacao = rep;
    w.patrimonio
        .cursos
        .concluidos
        .push(crate::CursoTecnico::Exterior);
    Ok(w)
}

/// Item 10 da 4.3: sem o curso do exterior, nenhum clube de fora na leva.
#[test]
fn sem_o_curso_do_exterior_a_leva_so_traz_clubes_do_pais() -> TestResult {
    for seed in 1..=5u64 {
        let mut w = mundo_com_estrangeiros(9_000)?;
        w.patrimonio.cursos.concluidos.clear();
        let leva = leva_de(&w, seed)?;
        assert!(
            leva.iter()
                .all(|k| w.clubes.get(*k).is_ok_and(|c| c.pais == NationId(0))),
            "seed {seed}: {leva:?}"
        );
    }
    Ok(())
}

#[test]
fn tecnico_de_reputacao_alta_recebe_clubes_de_fora() -> TestResult {
    for seed in 1..=5u64 {
        let w = mundo_com_estrangeiros(9_000)?;
        let leva = leva_de(&w, seed)?;
        let r = OfertasRules::default();
        let fora = leva
            .iter()
            .filter(|k| w.clubes.get(**k).is_ok_and(|c| c.pais == NationId(1)))
            .count();
        assert!(
            fora >= vagas_estrangeiras(&r, 9_000, leva.len()),
            "seed {seed}: {leva:?}"
        );
    }
    Ok(())
}

#[test]
fn com_vagas_reais_bastantes_a_cota_estrangeira_nao_traz_convites() -> TestResult {
    let mut w = mundo_com_estrangeiros(9_000)?;
    for k in 0..4 {
        ameacado(&mut w, k)?;
    }
    // so ha vagas reais em casa (clubes 0 a 3); n <= 4, entao nenhum convite
    let leva = leva_de(&w, 7)?;
    let reais = clubes_com_vaga_real(&w);
    if leva.len() <= reais.len() {
        assert!(leva.iter().all(|k| reais.contains(k)), "{leva:?}");
    }
    Ok(())
}

#[test]
fn escolher_leva_respeita_cota_e_vagas_reais() {
    // (convite, estrangeiro) na ordem da leva
    let c = [(false, false), (false, false), (true, false), (true, true)];
    // 3 vagas, 2 reais: o convite estrangeiro toma a vaga de convite
    assert_eq!(escolher_leva(&c, 3, 1), vec![true, true, false, true]);
    // 2 vagas e 2 reais: nada de convite, nem estrangeiro
    assert_eq!(escolher_leva(&c, 2, 1), vec![true, true, false, false]);
    // sem cota, a ordem pura
    assert_eq!(escolher_leva(&c, 3, 0), vec![true, true, true, false]);
}

// ---- item 6 de 16/12/2026: negociar a exclusividade ----

fn proposta_elite() -> Proposta {
    let r = OfertasRules::default();
    Proposta {
        clube: ClubId(1),
        divisao: 1,
        meta_posicao: 4,
        termos: termos_de(&r, 1, Money(100_000_000), 2, Money(1_000)),
        rodada: 0,
        pedido: None,
        processada: false,
        multa_troca: None,
    }
}

#[test]
fn contraproposta_sem_exclusividade_aceita_com_desconto() -> TestResult {
    let r = OfertasRules::default();
    let p = proposta_elite();
    assert!(p.termos.exclusividade);
    let pedido = Negociacao {
        salario: Money(100_000_000),
        duracao_anos: 2,
        orcamento: Money(1_000),
        sem_exclusividade: true,
    };
    let Contraoferta::Contra(t) = contraproposta(&r, &p, &pedido, 8_000) else {
        return Err(CoreError::InvalidRange);
    };
    assert!(!t.exclusividade);
    assert_eq!(t.salario, Money(90_000_000), "10% de desconto");
    Ok(())
}

#[test]
fn contraproposta_sem_exclusividade_recusada_mantem_a_clausula() -> TestResult {
    let r = OfertasRules::default();
    let p = proposta_elite();
    let pedido = Negociacao {
        salario: Money(100_000_000),
        duracao_anos: 2,
        orcamento: Money(1_000),
        sem_exclusividade: true,
    };
    let Contraoferta::Contra(t) = contraproposta(&r, &p, &pedido, 7_999) else {
        return Err(CoreError::InvalidRange);
    };
    assert!(t.exclusividade);
    assert_eq!(t.salario, Money(100_000_000));
    assert_eq!(
        sem_exclusividade_na_proposta(&r, 1, 7_999),
        Err(MotivoExclusividade::ReputacaoBaixa {
            reputacao: 7_999,
            minima: 8_000
        })
    );
    Ok(())
}

fn pedir_liberacao(w: &mut World) -> Result<(), CoreError> {
    apply(w, Command::Enqueue(UserCommand::PedirFimExclusividade)).map(drop)
}

#[test]
fn liberacao_no_meio_do_contrato_responde_no_dia_seguinte() -> TestResult {
    use crate::cycle::UserCommands;
    let (mut w, meu) = empregado()?;
    w.contratos.get_mut(meu)?.exclusive_to_club = true;
    pedir_liberacao(&mut w)?;
    // na fila, ainda exclusivo
    assert!(w.contratos.get(meu)?.exclusive_to_club);
    run_day(&mut w, &[&UserCommands, &Career { seed: 7 }])?;
    assert!(!w.contratos.get(meu)?.exclusive_to_club);
    assert!(w.inbox.iter().any(|(_, i)| i.tipo == InboxKind::Contrato));
    // sem a clausula, nao ha o que pedir
    assert!(pedir_liberacao(&mut w).is_err());
    Ok(())
}

#[test]
fn liberacao_recusada_derruba_a_confianca_e_impoe_intervalo() -> TestResult {
    use crate::cycle::UserCommands;
    let (mut w, meu) = empregado()?;
    w.contratos.get_mut(meu)?.exclusive_to_club = true;
    w.contratos.get_mut(meu)?.board_confidence = 50;
    pedir_liberacao(&mut w)?;
    assert!(
        pedir_liberacao(&mut w).is_err(),
        "um pedido por vez na fila"
    );
    run_day(&mut w, &[&UserCommands, &Career { seed: 7 }])?;
    let c = *w.contratos.get(meu)?;
    assert!(c.exclusive_to_club);
    assert!(c.board_confidence < 50);
    assert!(pedir_liberacao(&mut w).is_err(), "intervalo apos a recusa");
    let livre = proximo_pedido_exclusividade(&w, meu)?.ok_or(CoreError::InvalidRange)?;
    w.data = livre;
    pedir_liberacao(&mut w)?;
    Ok(())
}

// ---- perf item F: índices do dia ----

/// Sistema de teste: na leitura da etapa, compara cada consulta feita pelo
/// índice com a mesma consulta num clone (sem índice, logo por varredura).
struct SondaDeIndices;

impl System for SondaDeIndices {
    fn stage(&self) -> crate::Stage {
        crate::Stage::Aggregate
    }
    fn tag(&self) -> crate::SystemTag {
        crate::SystemTag::Financas
    }
    fn run(&self, _: &World) -> Vec<Command> {
        Vec::new()
    }
    fn try_run(&self, w: &World) -> Result<Vec<Command>, CoreError> {
        use crate::gestao::{clube_do_usuario, patrocinio, prioridade_do_clube};
        // sem índice a sonda compararia a varredura com ela mesma
        w.indices.get().ok_or(CoreError::InvalidRange)?;
        let sem = w.clone();
        let r = w.regras_carreira()?.ofertas.clone();
        let ids = patrocinio::mapa_de_origem(w);
        let ids_sem = patrocinio::mapa_de_origem(&sem);
        let mut iguais = w.tecnico_do_usuario() == sem.tecnico_do_usuario()
            && clube_do_usuario(w) == clube_do_usuario(&sem);
        for (id, c) in w.clubes.iter() {
            iguais &= divisao_do_clube(w, c, &r) == divisao_do_clube(&sem, c, &r)
                && prioridade_do_clube(w, id) == prioridade_do_clube(&sem, id)
                && patrocinio::competicoes_do_clube_em(w, &ids, id)
                    == patrocinio::competicoes_do_clube_em(&sem, &ids_sem, id);
        }
        if iguais {
            Ok(Vec::new())
        } else {
            Err(CoreError::InvalidRange)
        }
    }
}

#[test]
fn indices_do_dia_batem_com_a_varredura_apos_contrato_e_virada() -> TestResult {
    let mut w = mundo(true, ModoJogo::Carreira)?;
    com_competicoes(&mut w)?;
    let career = Career { seed: 7 };
    let dia_com_sonda = |w: &mut World| run_day(w, &[&career, &SondaDeIndices]).map(|_| ());
    dia_com_sonda(&mut w)?;
    // fora da leitura da etapa o mundo fica sem índice
    assert!(w.indices.get().is_none());
    assert_eq!(crate::gestao::clube_do_usuario(&w), None);

    // mudança de contrato: o usuário aceita uma proposta e assume em D+1
    let (escolhida, _) = propostas(&w)
        .first()
        .ok_or(CoreError::InvalidRange)?
        .clone();
    responder(&mut w, escolhida, OPCAO_ACEITAR, None)?;
    dia_com_sonda(&mut w)?;
    dia_com_sonda(&mut w)?;
    assert!(crate::gestao::clube_do_usuario(&w).is_some());

    // virada: a temporada muda e a serie A encerrada volta a valer para `c`
    let c = w.clubes.get(ClubId(2))?.clone();
    let r = w.regras_carreira()?.ofertas.clone();
    let antes = divisao_do_clube(&w, &c, &r);
    w.season = 2026;
    dia_com_sonda(&mut w)?;
    assert_ne!(divisao_do_clube(&w, &c, &r), antes);
    Ok(())
}
