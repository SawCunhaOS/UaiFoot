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
        };
        responder(&mut w, id, OPCAO_NEGOCIAR, Some(pedido))?;
        dia(&mut w, seed)?;
        Ok(w)
    };
    assert_eq!(corre(7)?, corre(7)?);
    assert_ne!(corre(7)?.inbox, corre(8)?.inbox);
    Ok(())
}

#[test]
fn divisao_do_clube_usa_as_competicoes_vigentes() -> TestResult {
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
            fases: Vec::new(),
        }
    };
    let mut w = world()?;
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
