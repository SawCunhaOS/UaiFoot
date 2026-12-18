use super::*;
use crate::apply;
use crate::entities::{AtributosTecnico, Licenca, NivelPassado, PassadoAtleta, Pretensoes};
use crate::match_sim::tests::world;
use crate::{
    Arena, BoardPressureState, Career, Contract, ContractId, EventPriority, Fixture, GameEventKind,
    InboxItemId, InboxStatus, MatchResult, NameTable, NationId, OPCAO_RECUSAR, OrderKey, Stage,
    System, TipoPartida, World, apply_stage_batch,
};
use uaifoot_rules::{FormationId, PlayStyle};

type TestResult = Result<(), CoreError>;

fn coach_ia(reputacao: u16) -> Coach {
    Coach {
        origem: None,
        nome: NameId(0),
        pais: NationId(0),
        tatica: 5,
        controle: Controle::Ia,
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
    clube: ClubId,
    w: &World,
    confianca: u8,
) -> Result<Contract, CoreError> {
    Ok(Contract {
        id: ContractId(id),
        coach_id: coach,
        employer: EmployerKind::Clube(clube),
        start_date: w.data.add_days(-400)?,
        end_date: w.data.add_days(300)?,
        salary: Money(1_000_000),
        club_buyout: Money(500_000),
        coach_buyout: Money(250_000),
        goal_bonus: Money(0),
        transfer_budget: Money(0),
        autonomy: 50,
        exclusive_to_club: false,
        board_confidence: confianca,
        fan_confidence: 60,
        pressure: BoardPressureState::Normal,
        severance_due: Money(0),
        exit_clause: false,
        buyout_charged: Money(0),
    })
}

/// Oito clubes, cada um com tecnico da IA (reputacao 2.500) e contrato; o do
/// clube 0 com confianca `confianca_0`. Sem partidas.
fn mundo(confianca_0: u8) -> Result<World, CoreError> {
    let mut w = world()?;
    w.partidas = Arena::new();
    for i in 0..8 {
        w.tecnicos.insert(CoachId(i), coach_ia(2_500))?;
        w.clubes.get_mut(ClubId(i))?.tecnico = CoachId(i);
        let confianca = if i == 0 { confianca_0 } else { 60 };
        let c = contrato(i, CoachId(i), ClubId(i), &w, confianca)?;
        w.contratos.insert(ContractId(i), c)?;
    }
    w.ids.coach = 8;
    w.ids.contract = 8;
    Ok(w)
}

/// `n` empates 0 x 0 do clube 0 nos dias anteriores.
fn empates(w: &mut World, n: u32) -> TestResult {
    for k in 1..=n {
        let id = crate::MatchId(w.ids.match_);
        w.ids.match_ += 1;
        let fixture = Fixture {
            data: w.data.add_days(-i32::try_from(k).unwrap_or(1))?,
            mandante: ClubId(0),
            visitante: ClubId(7),
            tipo: TipoPartida::Liga,
            regras: "padrao".to_owned(),
            fase: None,
            resultado: Some(MatchResult {
                gols_mandante: 0,
                gols_visitante: 0,
                acrescimos: [0, 0],
                penaltis: None,
                vencedor_desempate: None,
            }),
            notas: Vec::new(),
            publico: 0,
        };
        w.partidas.insert(id, fixture)?;
    }
    Ok(())
}

fn comandos(w: &World, seed: u64) -> Result<Vec<Command>, CoreError> {
    Career { seed }.try_run(w)
}

/// A `Career` do dia, aplicada na ordem da barreira.
fn rodar(w: &mut World, seed: u64) -> Result<Vec<(EventPriority, GameEventKind)>, CoreError> {
    let mut batch: Vec<(OrderKey, Command)> = (0..)
        .zip(comandos(w, seed)?)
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

fn ativo(w: &World, clube: ClubId) -> Option<Contract> {
    w.contratos
        .iter()
        .map(|(_, c)| *c)
        .find(|c| c.employer == EmployerKind::Clube(clube) && c.ativo(w.data))
}

#[test]
fn demissao_ia_pela_regra_do_usuario_e_reposicao_no_mesmo_ciclo() -> TestResult {
    let mut w = mundo(10)?;
    empates(&mut w, 7)?;
    let eventos = rodar(&mut w, 1)?;
    let velho = *w.contratos.get(ContractId(0))?;
    assert_eq!(velho.end_date, w.data);
    assert_eq!(velho.severance_due, velho.club_buyout);
    let novo = ativo(&w, ClubId(0)).ok_or(CoreError::InvalidRange)?;
    assert_ne!(novo.coach_id, CoachId(0));
    assert_eq!(w.clubes.get(ClubId(0))?.tecnico, novo.coach_id);
    assert_eq!(w.tecnicos.get(novo.coach_id)?.controle, Controle::Ia);
    assert_eq!(novo.start_date, w.data);
    assert!(eventos.contains(&(
        EventPriority::Feed,
        GameEventKind::TecnicoDemitido {
            clube: ClubId(0),
            tecnico: CoachId(0),
            multa: velho.club_buyout,
        }
    )));
    assert!(eventos.contains(&(
        EventPriority::Feed,
        GameEventKind::TecnicoContratado {
            clube: ClubId(0),
            tecnico: novo.coach_id,
        }
    )));
    // o contratado e os 3 do piso: 8 + 1 + 3; o sacado ficou livre (nao conta
    // no mesmo dia, pois ainda comandava o clube no snapshot)
    assert_eq!(w.tecnicos.len(), 12);
    Ok(())
}

#[test]
fn rodadas_protegidas_nao_demitem_tecnico_da_ia() -> TestResult {
    let mut w = mundo(10)?;
    // contrato recem-assinado e so 3 jogos
    w.contratos.get_mut(ContractId(0))?.start_date = w.data.add_days(-5)?;
    empates(&mut w, 3)?;
    let eventos = rodar(&mut w, 1)?;
    assert!(
        !eventos
            .iter()
            .any(|(_, k)| matches!(k, GameEventKind::TecnicoDemitido { .. }))
    );
    assert_eq!(w.clubes.get(ClubId(0))?.tecnico, CoachId(0));
    Ok(())
}

#[test]
fn contrata_o_livre_compativel_e_repoe_o_piso() -> TestResult {
    let mut w = mundo(60)?;
    // livre compativel (reputacao da faixa 4 = 2.500) e livre longe demais
    w.tecnicos.insert(CoachId(20), coach_ia(2_400))?;
    w.tecnicos.insert(CoachId(21), coach_ia(9_900))?;
    w.contratos.get_mut(ContractId(0))?.end_date = w.data;
    let eventos = rodar(&mut w, 1)?;
    assert_eq!(w.clubes.get(ClubId(0))?.tecnico, CoachId(20));
    assert_eq!(ativo(&w, ClubId(0)).map(|c| c.coach_id), Some(CoachId(20)));
    assert!(eventos.contains(&(
        EventPriority::Feed,
        GameEventKind::TecnicoContratado {
            clube: ClubId(0),
            tecnico: CoachId(20),
        }
    )));
    // sobrou 1 livre (21) + o sacado nao conta: gera 2 para chegar a 3
    assert_eq!(w.tecnicos.len(), 10 + 2);
    Ok(())
}

#[test]
fn mercado_escasso_gera_tecnicos_da_ia_e_nome_vazio_e_erro() -> TestResult {
    let mut w = mundo(60)?;
    rodar(&mut w, 1)?;
    assert_eq!(w.tecnicos.len(), 8 + 3);
    assert!(
        w.tecnicos
            .iter()
            .skip(8)
            .all(|(_, t)| t.controle == Controle::Ia && t.ficha.is_none())
    );
    let mut vazio = mundo(60)?;
    vazio.nomes = NameTable::default();
    assert_eq!(comandos(&vazio, 1), Err(CoreError::NameTableVazia));
    Ok(())
}

fn usuario() -> Coach {
    let mut c = coach_ia(3_000);
    c.controle = Controle::Usuario;
    c.ficha = Some(crate::Ficha {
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
    });
    c
}

#[test]
fn vaga_vai_ao_usuario_compativel_e_so_depois_a_ia() -> TestResult {
    let mut w = mundo(60)?;
    w.tecnicos.insert(CoachId(30), usuario())?;
    w.contratos.get_mut(ContractId(0))?.end_date = w.data;
    rodar(&mut w, 1)?;
    // a nova leva do usuario desempregado tambem cria propostas
    let do_clube = |w: &World| -> Vec<InboxItemId> {
        w.inbox
            .iter()
            .filter(|(_, i)| i.proposta.is_some_and(|p| p.clube == ClubId(0)))
            .map(|(id, _)| id)
            .collect()
    };
    let itens = do_clube(&w);
    assert!(!itens.is_empty());
    // a IA espera: o clube segue sem contrato
    assert!(ativo(&w, ClubId(0)).is_none());

    // o usuario recusa; no dia seguinte a vaga vai a um tecnico da IA
    for item in itens {
        let i = w.inbox.get_mut(item)?;
        i.estado = InboxStatus::Respondido(OPCAO_RECUSAR);
        i.proposta = i.proposta.map(|p| crate::Proposta {
            processada: true,
            ..p
        });
    }
    w.data = w.data.add_days(1)?;
    rodar(&mut w, 1)?;
    assert!(ativo(&w, ClubId(0)).is_some());
    Ok(())
}

#[test]
fn a_espera_pelo_usuario_tem_limite() -> TestResult {
    let mut w = mundo(60)?;
    w.tecnicos.insert(CoachId(30), usuario())?;
    w.contratos.get_mut(ContractId(0))?.end_date = w.data;
    rodar(&mut w, 1)?;
    assert!(ativo(&w, ClubId(0)).is_none());
    let espera = i32::from(w.regras_carreira()?.ia.espera_proposta_dias);
    w.data = w.data.add_days(espera)?;
    rodar(&mut w, 1)?;
    assert!(ativo(&w, ClubId(0)).is_some());
    Ok(())
}

#[test]
fn mesma_entrada_gera_os_mesmos_comandos() -> TestResult {
    let mut w = mundo(10)?;
    empates(&mut w, 7)?;
    assert_eq!(comandos(&w, 9)?, comandos(&w, 9)?);
    assert_ne!(comandos(&w, 9)?, comandos(&w, 10)?);
    assert_eq!(
        generate_replacement_coach(&w, 9, 5)?,
        generate_replacement_coach(&w, 9, 5)?
    );
    // um clube nunca contrata o mesmo tecnico que outro no mesmo lote
    for i in 0..3 {
        w.contratos.get_mut(ContractId(i))?.end_date = w.data;
    }
    w.tecnicos.insert(CoachId(20), coach_ia(2_500))?;
    let c = comandos(&w, 9)?;
    let contratados: Vec<_> = c
        .iter()
        .filter_map(|c| match c {
            Command::ContratarTecnicoIa { tecnico, .. } => Some(format!("{tecnico:?}")),
            _ => None,
        })
        .collect();
    let unicos: std::collections::BTreeSet<_> = contratados.iter().collect();
    assert_eq!(contratados.len(), unicos.len());
    Ok(())
}

fn termos(w: &World) -> Result<crate::Termos, CoreError> {
    Ok(termos_de(
        &w.regras_carreira()?.ofertas,
        4,
        Money(1_000_000),
        2,
        Money(0),
    ))
}

#[test]
fn proposta_ao_usuario_so_enquanto_a_vaga_espera() -> TestResult {
    let mut w = mundo(60)?;
    w.tecnicos.insert(CoachId(30), usuario())?;
    // vaga aberta ha mais que a espera: a IA preenche e ninguem propoe nada
    w.contratos.get_mut(ContractId(0))?.end_date = w.data.add_days(-10)?;
    rodar(&mut w, 1)?;
    assert!(ativo(&w, ClubId(0)).is_some());
    assert!(
        !w.inbox
            .iter()
            .any(|(_, i)| i.proposta.is_some_and(|p| p.clube == ClubId(0)))
    );
    Ok(())
}

#[test]
fn contratar_encerra_a_proposta_ainda_aberta() -> TestResult {
    let mut w = mundo(60)?;
    w.tecnicos.insert(CoachId(30), usuario())?;
    w.contratos.get_mut(ContractId(0))?.end_date = w.data;
    rodar(&mut w, 1)?;
    let aberta = |w: &World| {
        w.inbox.iter().any(|(_, i)| {
            i.proposta
                .is_some_and(|p| p.clube == ClubId(0) && !p.processada)
        })
    };
    assert!(aberta(&w));
    let espera = i32::from(w.regras_carreira()?.ia.espera_proposta_dias);
    w.data = w.data.add_days(espera)?;
    rodar(&mut w, 1)?;
    assert!(ativo(&w, ClubId(0)).is_some());
    assert!(!aberta(&w));
    // e sai da mesa: pendente, ficava na tela sem poder ser aceita
    assert!(!w.inbox.iter().any(|(_, i)| {
        i.proposta.is_some_and(|p| p.clube == ClubId(0)) && i.estado == InboxStatus::Pendente
    }));
    Ok(())
}

#[test]
fn contratar_ia_recusa_usuario_empregado_e_clube_ocupado() -> TestResult {
    let mut w = mundo(60)?;
    w.tecnicos.insert(CoachId(30), usuario())?;
    w.tecnicos.insert(CoachId(20), coach_ia(2_500))?;
    w.contratos.get_mut(ContractId(0))?.end_date = w.data;
    let t = termos(&w)?;
    let antes = (
        w.contratos.len(),
        w.clubes.get(ClubId(0))?.tecnico,
        w.ids.contract,
    );
    let casos = [
        (CoachId(30), ClubId(0)), // do usuario
        (CoachId(1), ClubId(0)),  // ja empregado
        (CoachId(20), ClubId(2)), // clube com contrato vivo
    ];
    for (tecnico, clube) in casos {
        let r = apply(
            &mut w,
            Command::ContratarTecnicoIa {
                tecnico: Ref::Id(tecnico),
                clube,
                termos: t,
            },
        );
        assert!(
            matches!(r, Err(CoreError::PropostaInvalida { .. })),
            "{r:?}"
        );
    }
    assert_eq!(
        antes,
        (
            w.contratos.len(),
            w.clubes.get(ClubId(0))?.tecnico,
            w.ids.contract
        )
    );
    Ok(())
}

#[test]
fn tecnico_do_pack_sem_contrato_recebe_o_padrao_sem_evento() -> TestResult {
    let mut w = world()?;
    w.partidas = Arena::new();
    w.tecnicos.insert(CoachId(1), coach_ia(2_500))?;
    w.clubes.get_mut(ClubId(1))?.tecnico = CoachId(1);
    w.ids.coach = 2;
    let eventos = rodar(&mut w, 1)?;
    let c = ativo(&w, ClubId(1)).ok_or(CoreError::InvalidRange)?;
    assert_eq!((c.coach_id, c.start_date), (CoachId(1), w.data));
    assert!(!eventos.iter().any(|(_, k)| matches!(
        k,
        GameEventKind::TecnicoContratado { clube, .. } if *clube == ClubId(1)
    )));
    Ok(())
}

#[test]
fn empate_vai_ao_menor_coach_id_e_salario_alto_exclui() -> TestResult {
    let mut w = mundo(60)?;
    w.tecnicos.insert(CoachId(21), coach_ia(2_500))?;
    w.tecnicos.insert(CoachId(20), coach_ia(2_500))?;
    w.contratos.get_mut(ContractId(0))?.end_date = w.data;
    rodar(&mut w, 1)?;
    assert_eq!(w.clubes.get(ClubId(0))?.tecnico, CoachId(20));

    let f = w
        .regras_carreira()?
        .ofertas
        .faixas
        .get(&4)
        .ok_or(CoreError::InvalidRange)?
        .clone();
    let mut caro = usuario();
    caro.controle = Controle::Ia;
    caro.reputacao = f.reputacao;
    if let Some(fi) = caro.ficha.as_mut() {
        fi.pretensoes.salario = Money(f.orcamento_salarial + 1);
    }
    assert_eq!(compatibilidade(&caro, &f), None);
    if let Some(fi) = caro.ficha.as_mut() {
        fi.pretensoes.salario = Money(f.orcamento_salarial);
    }
    assert_eq!(compatibilidade(&caro, &f), Some(10_000));
    Ok(())
}

#[test]
fn criar_tecnico_com_nome_fora_da_tabela_e_erro() -> TestResult {
    let mut w = mundo(60)?;
    let mut c = coach_ia(2_500);
    c.nome = NameId(9_999);
    let r = apply(
        &mut w,
        Command::Create {
            tmp: TmpRef(0),
            entity: NewEntity::Coach(c),
        },
    );
    assert!(matches!(
        r,
        Err(crate::CoreError::NotFound {
            kind: "NameId",
            id: 9_999
        })
    ));
    assert_eq!(w.ids.coach, 8);
    Ok(())
}

/// O carrossel antes do perf item 2 (Fase 4): `find`/`max` por clube em todos
/// os contratos, laco serial. So para comparar com o atual.
fn carrossel_antigo(world: &World, seed: u64) -> Result<Vec<Command>, CoreError> {
    let Ok(carreira) = world.regras_carreira() else {
        return Ok(Vec::new());
    };
    let (r, ia) = (&carreira.ofertas, &carreira.ia);
    let hoje = world.data;
    let mut comandos = Vec::new();
    let mut vagas = Vec::new();
    let indice = jogos_por_clube(world);
    for (clube_id, clube) in world.clubes.iter() {
        if clube.selecao.is_some() || world.clubes_estrangeiros.contains(&clube_id) {
            continue;
        }
        let Ok(tecnico) = world.tecnicos.get(clube.tecnico) else {
            continue;
        };
        let vigente = world
            .contratos
            .iter()
            .find(|(_, c)| c.end_date > hoje && c.employer == EmployerKind::Clube(clube_id));
        if let Some((id, c)) = vigente {
            if c.coach_id != clube.tecnico
                || c.start_date > hoje
                || tecnico.controle != Controle::Ia
            {
                continue;
            }
            let regras = confianca_do_contrato(world, &indice, id, c, clube_id, true)?;
            if regras
                .iter()
                .any(|c| matches!(c, Command::SackCoach { .. }))
            {
                vagas.push(Vaga {
                    clube: clube_id,
                    desde: hoje,
                });
            }
            comandos.extend(regras);
            continue;
        }
        let ultimo_fim = world
            .contratos
            .iter()
            .filter(|(_, c)| c.employer == EmployerKind::Clube(clube_id))
            .map(|(_, c)| c.end_date)
            .max();
        match ultimo_fim {
            Some(desde) => vagas.push(Vaga {
                clube: clube_id,
                desde,
            }),
            None if tecnico.controle == Controle::Ia => {
                let divisao = divisao_do_clube(world, clube, r);
                if let Some(f) = faixa(r, divisao) {
                    comandos.push(Command::ContratarTecnicoIa {
                        tecnico: Ref::Id(clube.tecnico),
                        clube: clube_id,
                        termos: termos_de(
                            r,
                            divisao,
                            salario_de(r, f, tecnico.reputacao),
                            r.duracao_padrao,
                            Money(f.orcamento_transferencias),
                        ),
                    });
                }
            }
            None => {}
        }
    }
    comandos.extend(preencher_vagas(world, seed, &vagas, r, ia)?);
    Ok(comandos)
}

/// `livres` antes do perf item 2: um `any` em todos os contratos por tecnico.
fn livres_antigo(world: &World) -> Vec<CoachId> {
    let empregados: BTreeSet<CoachId> = world.clubes.iter().map(|(_, c)| c.tecnico).collect();
    world
        .tecnicos
        .iter()
        .filter(|(id, t)| {
            t.controle == Controle::Ia
                && !empregados.contains(id)
                && !world
                    .contratos
                    .iter()
                    .any(|(_, c)| c.coach_id == *id && c.end_date > world.data)
        })
        .map(|(id, _)| id)
        .collect()
}

/// Perf item 2: contratos indexados por clube, laco por clube em paralelo e a
/// lista de jogos so quando precisa dao os mesmos comandos da versao antiga,
/// com confianca de todas as faixas, jogo hoje ou nao, contrato vencido,
/// futuro, de outro tecnico e tecnico do pack sem contrato.
#[test]
fn carrossel_igual_ao_antigo() -> TestResult {
    for confianca in [0u8, 5, 15, 25, 35, 45, 60] {
        for jogos in [0u32, 3, 7] {
            for hoje_joga in [false, true] {
                let mut w = mundo(confianca)?;
                for i in 1..8 {
                    w.contratos.get_mut(ContractId(i))?.board_confidence =
                        confianca.saturating_add(u8::try_from(i * 7).unwrap_or(0));
                }
                // recem-assinado: as rodadas protegidas contam
                w.contratos.get_mut(ContractId(0))?.start_date = w.data.add_days(-20)?;
                empates(&mut w, jogos)?;
                if hoje_joga {
                    let id = crate::MatchId(w.ids.match_);
                    w.ids.match_ += 1;
                    let mut f = w.partidas.iter().next().map(|(_, f)| f.clone());
                    if f.is_none() {
                        empates(&mut w, 1)?;
                        f = w.partidas.iter().last().map(|(_, f)| f.clone());
                    }
                    if let Some(mut f) = f {
                        f.data = w.data;
                        w.partidas.insert(id, f)?;
                    }
                }
                // clube 2: so contrato vencido (vaga); clube 3: contrato futuro
                // de outro tecnico; clube 4: sem contrato (padrao do pack)
                w.contratos.get_mut(ContractId(2))?.end_date = w.data.add_days(-3)?;
                let c3 = w.contratos.get_mut(ContractId(3))?;
                c3.start_date = w.data.add_days(5)?;
                c3.coach_id = CoachId(6);
                w.contratos.get_mut(ContractId(4))?.employer = EmployerKind::Clube(ClubId(60));
                w.tecnicos.insert(CoachId(20), coach_ia(2_500))?;
                for seed in [1, 9] {
                    let novo = run_ai_coach_carousel(&w, seed)?;
                    assert_eq!(
                        novo,
                        carrossel_antigo(&w, seed)?,
                        "confianca {confianca}, {jogos} jogos, hoje {hoje_joga}"
                    );
                    #[cfg(feature = "parallel")]
                    for n in [1, 8] {
                        let com_n =
                            crate::parallel::com_threads(n, || run_ai_coach_carousel(&w, seed))
                                .map_err(|_| CoreError::InvalidRange)??;
                        assert_eq!(com_n, novo, "{n} threads");
                    }
                }
                assert_eq!(livres(&w), livres_antigo(&w));
            }
        }
    }
    Ok(())
}
