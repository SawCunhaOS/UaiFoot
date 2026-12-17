//! Jornada UJ do core: ficha do tecnico (Story 4.1) sobre `data/mini`.

// o teste le os fontes do pack em disco, o que o motor nao faz
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_engine::GameEventKind;
use uaifoot_engine::{
    AtributosTecnico, BoardCommentCode, BoardPressureState, ClubGoal, ClubId, CoachId, Controle,
    CoreError, EventPriority, FichaDto, FichaError, FixedSaveOptions, FormationId, GameEvent,
    GameSession, Licenca, Money, NationId, NivelPassado, OPCAO_ACEITAR, OPCAO_CIENTE,
    OPCAO_RECUSAR, PackFiles, PassadoAtleta, PlayStyle, Position, Pretensoes, PropostaView,
    SeasonReport, build_pack, carreira_view, new_game, new_game_com_ficha, previsao_reputacao,
    relatorio_temporada_view, tactics_view,
};
use uaifoot_engine::{ComandoCarreira, CursoTecnico};
use uaifoot_engine::{
    Date, Delegacao, DelegationReason, EmployerKind, Fixture, VacancyReason, World, melhor_lista,
    progresso_selecao_view,
};

type TestResult = Result<(), Box<dyn Error>>;

fn read_dir(dir: &Path, prefix: &str, files: &mut PackFiles) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            read_dir(&entry.path(), &format!("{name}/"), files)?;
        } else {
            files.insert(name, fs::read(entry.path())?);
        }
    }
    Ok(())
}

fn pack() -> Result<Vec<u8>, Box<dyn Error>> {
    let mut files = PackFiles::new();
    read_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini"),
        "",
        &mut files,
    )?;
    Ok(build_pack(&files)?.0)
}

fn opcoes() -> FixedSaveOptions {
    FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: uaifoot_engine::ModoJogo::Carreira,
        selecao_alvo: None,
    }
}

fn ficha() -> FichaDto {
    FichaDto {
        nome: "Tite Junior".to_owned(),
        idade: 45,
        nacionalidade: NationId(0),
        estado_natal: "RS".to_owned(),
        passado: Some(PassadoAtleta {
            posicao: Position::Zag,
            nivel: NivelPassado::Profissional,
        }),
        licenca: Licenca::B,
        estilo: PlayStyle::ToqueCurto,
        formacao_preferida: FormationId("4-3-3".to_owned()),
        pretensoes: Pretensoes {
            salario: Money(5_000_000),
            divisao_minima: 2,
        },
        apresentacao: "Gosto de posse de bola.".to_owned(),
        selecao_alvo: Some(NationId(0)),
        atributos: AtributosTecnico {
            tatica: 8,
            leitura_de_jogo: 6,
            motivacao: 5,
            gestao_de_elenco: 4,
            desenvolvimento: 4,
            negociacao: 3,
            lideranca: 5,
        },
    }
}

fn criar(f: FichaDto) -> Result<GameSession, Box<dyn Error>> {
    Ok(new_game_com_ficha(&pack()?, 42, opcoes(), "padrao", f)?)
}

#[test]
fn previsao_igual_ao_new_game_e_hash_estavel() -> TestResult {
    let sessao = criar(ficha())?;
    let world = &sessao.sim_state().world;
    let regras = &world.conjunto("padrao")?.carreira.reputacao_inicial;
    let prevista = previsao_reputacao(&ficha(), regras)?;
    let (_, coach) = world
        .tecnicos
        .iter()
        .find(|(_, c)| c.controle == Controle::Usuario)
        .ok_or("sem tecnico do usuario")?;
    assert_eq!(coach.reputacao, prevista);
    assert_eq!(coach.objetivo_selecao, Some(NationId(0)));
    assert_eq!(coach.ficha.as_ref(), Some(&ficha()));
    assert_eq!(world.ids.coach as usize, world.tecnicos.len());
    // mesmos insumos, mesmo hash
    assert_eq!(sessao.content_hash()?, criar(ficha())?.content_hash()?);
    Ok(())
}

#[test]
fn nacionalidade_inexistente_e_recusada() -> TestResult {
    let mut f = ficha();
    f.nacionalidade = NationId(99);
    let erro = new_game_com_ficha(&pack()?, 42, opcoes(), "padrao", f).err();
    assert!(matches!(
        erro,
        Some(uaifoot_engine::EngineError::Core(CoreError::Ficha(
            FichaError::SelecaoInexistente { selecao: 99 }
        )))
    ));
    Ok(())
}

#[test]
fn save_e_load_preservam_o_tecnico() -> TestResult {
    let sessao = criar(ficha())?;
    let carregada = uaifoot_engine::load(&sessao.save()?)?;
    let pega = |s: &GameSession| {
        s.sim_state()
            .world
            .tecnicos
            .iter()
            .find(|(_, c)| c.controle == Controle::Usuario)
            .map(|(id, c)| (id, c.clone()))
    };
    assert!(pega(&sessao).is_some());
    assert_eq!(pega(&sessao), pega(&carregada));
    Ok(())
}

#[test]
fn ficha_invalida_nao_cria_jogo() -> TestResult {
    let mut f = ficha();
    f.atributos.tatica = 9;
    let erro = criar(f).err().ok_or("deveria recusar")?;
    assert!(erro.to_string().contains("pontos_invalidos"), "{erro}");
    let mut f = ficha();
    f.selecao_alvo = Some(NationId(99));
    let erro = new_game_com_ficha(&pack()?, 42, opcoes(), "padrao", f).err();
    assert!(matches!(
        erro,
        Some(uaifoot_engine::EngineError::Core(CoreError::Ficha(
            FichaError::SelecaoInexistente { selecao: 99 }
        )))
    ));
    // sem ficha o jogo continua igual: nenhum tecnico de usuario
    let sem = new_game(&pack()?, 42, opcoes())?;
    assert!(
        sem.sim_state()
            .world
            .tecnicos
            .iter()
            .all(|(_, c)| c.controle == Controle::Ia)
    );
    Ok(())
}

// ---- Story 4.2: caixa de entrada e politica padrao ----

use uaifoot_engine::{
    AdvanceOutcome, Command, EventKind, InboxItem, InboxItemId, InboxKind, InboxOption,
    InboxOptionId, InboxStatus, NewEntity, TmpRef, UserCommand, apply, inbox_view,
};

fn opcoes_inbox() -> Vec<InboxOption> {
    vec![
        InboxOption {
            id: InboxOptionId(1),
            padrao: false,
        },
        InboxOption {
            id: InboxOptionId(2),
            padrao: true,
        },
    ]
}

/// Sessao com um item pendente criado via `apply`; prazo em `dias` a partir de hoje.
fn com_item(urgente: bool, dias: i32) -> Result<(GameSession, InboxItemId), Box<dyn Error>> {
    let mut estado = criar(ficha())?.sim_state().clone();
    let prazo = estado.world.data.add_days(dias)?;
    let item = InboxItem {
        id: InboxItemId(0),
        tipo: InboxKind::Proposta,
        criado_em: estado.world.data,
        prazo,
        urgente,
        estado: InboxStatus::Pendente,
        opcoes: opcoes_inbox(),
        proposta: None,
    };
    apply(
        &mut estado.world,
        Command::Create {
            tmp: TmpRef(0),
            entity: NewEntity::Inbox(item),
        },
    )?;
    let id = estado.world.inbox.iter().map(|(i, _)| i).last();
    Ok((GameSession::from_sim_state(estado), id.ok_or("sem item")?))
}

#[test]
fn urgente_pendente_bloqueia_sem_simular() -> TestResult {
    let (mut s, id) = com_item(true, 5)?;
    let data = s.sim_state().world.data;
    let antes = s.content_hash()?;
    assert!(matches!(s.advance()?, AdvanceOutcome::Bloqueado(ids) if ids == [id]));
    assert_eq!(s.sim_state().world.data, data);
    assert_eq!(s.content_hash()?, antes);
    assert_eq!(inbox_view(&s.sim_state().world).bloqueantes, [id]);
    Ok(())
}

#[test]
fn resposta_valida_libera_e_invalida_nao_muda_nada() -> TestResult {
    let (mut s, id) = com_item(true, 5)?;
    let antes = s.content_hash()?;
    for ruim in [
        UserCommand::Responder {
            id,
            opcao: InboxOptionId(9),
            negociacao: None,
        },
        UserCommand::Responder {
            id: InboxItemId(77),
            opcao: InboxOptionId(1),
            negociacao: None,
        },
    ] {
        let erro = s.send(ruim).err().ok_or("deveria recusar")?;
        assert!(
            erro.to_string().contains("inbox.resposta_invalida"),
            "{erro}"
        );
    }
    assert_eq!(s.content_hash()?, antes);
    s.send(UserCommand::Responder {
        id,
        opcao: InboxOptionId(1),
        negociacao: None,
    })?;
    let (eventos, _) = s.advance()?.fechado()?;
    assert_eq!(
        s.sim_state().world.inbox.get(id)?.estado,
        InboxStatus::Respondido(InboxOptionId(1))
    );
    assert!(
        eventos
            .iter()
            .any(|e| e.kind.kind() == EventKind::InboxRespondido)
    );
    // ja resolvido: nova resposta e recusada
    let erro = s.send(UserCommand::Responder {
        id,
        opcao: InboxOptionId(1),
        negociacao: None,
    });
    assert!(matches!(
        erro,
        Err(uaifoot_engine::EngineError::Core(
            uaifoot_engine::CoreError::InboxRespostaInvalida { .. }
        ))
    ));
    Ok(())
}

#[test]
fn prazo_vencido_usa_a_politica_padrao_no_fim_do_dia() -> TestResult {
    let (mut s, id) = com_item(false, 0)?;
    let (eventos, _) = s.advance()?.fechado()?;
    assert_eq!(
        s.sim_state().world.inbox.get(id)?.estado,
        InboxStatus::Expirado(InboxOptionId(2))
    );
    assert!(
        eventos
            .iter()
            .any(|e| e.kind.kind() == EventKind::InboxExpirado)
    );
    Ok(())
}

#[test]
fn caixa_e_deterministica_e_sobrevive_ao_save() -> TestResult {
    let rodar = || -> Result<[u8; 32], Box<dyn Error>> {
        let (mut s, _) = com_item(false, 1)?;
        for _ in 0..3 {
            s.advance()?.fechado()?;
        }
        Ok(s.content_hash()?)
    };
    assert_eq!(rodar()?, rodar()?);
    let (s, _) = com_item(true, 3)?;
    let carregada = uaifoot_engine::load(&s.save()?)?;
    assert_eq!(s.sim_state().world.inbox, carregada.sim_state().world.inbox);
    Ok(())
}

#[test]
fn urgente_vencido_nao_trava_e_expira() -> TestResult {
    let (mut s, id) = com_item(true, 0)?;
    assert!(inbox_view(&s.sim_state().world).bloqueantes.is_empty());
    s.advance()?.fechado()?;
    assert_eq!(
        s.sim_state().world.inbox.get(id)?.estado,
        InboxStatus::Expirado(InboxOptionId(2))
    );
    Ok(())
}

#[test]
fn criacao_invalida_e_recusada_sem_mutar() -> TestResult {
    let mut estado = criar(ficha())?.sim_state().clone();
    let hoje = estado.world.data;
    let ontem = hoje.add_days(-1)?;
    let dup = vec![opcoes_inbox()[0], opcoes_inbox()[0]];
    let casos = [(vec![], hoje), (dup, hoje), (opcoes_inbox(), ontem)];
    for (opcoes, prazo) in casos {
        let item = InboxItem {
            id: InboxItemId(0),
            tipo: InboxKind::Proposta,
            criado_em: hoje,
            prazo,
            urgente: true,
            estado: InboxStatus::Pendente,
            opcoes,
            proposta: None,
        };
        let antes = estado.world.clone();
        let erro = apply(
            &mut estado.world,
            Command::Create {
                tmp: TmpRef(0),
                entity: NewEntity::Inbox(item),
            },
        )
        .err()
        .ok_or("deveria recusar")?;
        assert!(erro.to_string().contains("inbox.item_invalido"), "{erro}");
        assert_eq!(estado.world.inbox, antes.inbox);
        assert_eq!(estado.world.ids.inbox_item, antes.ids.inbox_item);
    }
    Ok(())
}

#[test]
fn segunda_resposta_ao_mesmo_item_e_recusada_no_envio() -> TestResult {
    let (mut s, id) = com_item(true, 5)?;
    let resp = |o| UserCommand::Responder {
        id,
        opcao: InboxOptionId(o),
        negociacao: None,
    };
    s.send(resp(1))?;
    let erro = s.send(resp(2)).err().ok_or("deveria recusar")?;
    assert!(
        erro.to_string().contains("inbox.resposta_invalida"),
        "{erro}"
    );
    Ok(())
}

#[test]
fn run_until_com_urgente_pendente_nao_avanca() -> TestResult {
    let (mut s, _) = com_item(true, 5)?;
    let data = s.sim_state().world.data;
    let alvo = data.add_days(3000)?;
    let dias =
        uaifoot_engine::run_until(&mut s, uaifoot_engine::ModoAvanco::AteData(alvo), |_| {
            std::ops::ControlFlow::Continue(())
        })?;
    assert_eq!(dias, 0);
    assert_eq!(s.sim_state().world.data, data);
    Ok(())
}

#[test]
fn respondido_no_dia_do_prazo_nao_expira() -> TestResult {
    let (mut s, id) = com_item(true, 0)?;
    s.send(UserCommand::Responder {
        id,
        opcao: InboxOptionId(1),
        negociacao: None,
    })?;
    s.advance()?.fechado()?;
    assert_eq!(
        s.sim_state().world.inbox.get(id)?.estado,
        InboxStatus::Respondido(InboxOptionId(1))
    );
    Ok(())
}

// Story 4.4: propostas iniciais e escolha de clube

#[test]
fn carreira_gera_propostas_aceita_e_assume_no_dia_seguinte() -> TestResult {
    use uaifoot_engine::{EmployerKind, OPCAO_ACEITAR, UserCommand, carreira_view, load};
    let mut s = criar(ficha())?;
    s.advance()?;
    let view = carreira_view(&s.sim_state().world);
    assert!((3..=5).contains(&view.propostas.len()));
    assert!(view.contrato.is_none());
    let escolhida = view.propostas.first().ok_or("sem proposta")?;
    s.send(UserCommand::Responder {
        id: escolhida.item,
        opcao: OPCAO_ACEITAR,
        negociacao: None,
    })?;
    s.advance()?;
    let contrato = carreira_view(&s.sim_state().world)
        .contrato
        .ok_or("sem contrato")?;
    assert_eq!(contrato.employer, EmployerKind::Clube(escolhida.clube));
    let coach = s
        .sim_state()
        .world
        .tecnico_do_usuario()
        .ok_or("sem tecnico")?;
    assert_ne!(
        s.sim_state().world.clubes.get(escolhida.clube)?.tecnico,
        coach
    );
    s.advance()?;
    assert_eq!(
        s.sim_state().world.clubes.get(escolhida.clube)?.tecnico,
        coach
    );
    // o save leva o contrato e a posse
    let carregada = load(&s.save()?)?;
    assert_eq!(carregada.content_hash()?, s.content_hash()?);
    Ok(())
}

/// FR-27: ao assinar, o clube passa a ter ao menos a verba de transferências
/// do contrato, já na temporada da assinatura (não só depois da virada).
#[test]
fn contrato_aceito_garante_a_verba_minima_ao_clube() -> TestResult {
    use uaifoot_engine::views::gestao::financas;
    use uaifoot_engine::{OPCAO_ACEITAR, UserCommand, carreira_view};
    let mut s = criar(ficha())?;
    s.advance()?;
    let view = carreira_view(&s.sim_state().world);
    let escolhida = view.propostas.first().ok_or("sem proposta")?;
    let verba = escolhida.termos.orcamento.0;
    assert!(verba > 0, "proposta sem verba");
    s.send(UserCommand::Responder {
        id: escolhida.item,
        opcao: OPCAO_ACEITAR,
        negociacao: None,
    })?;
    s.advance()?;
    s.advance()?;
    let world = &s.sim_state().world;
    assert_eq!(financas::verba_minima(world, escolhida.clube).0, verba);
    assert!(financas::verba(world, escolhida.clube).0 >= verba);
    // a garantia vale já na assinatura, antes da primeira virada
    let garantida = world
        .gestao
        .financas
        .get(&escolhida.clube)
        .map(|f| f.verba_garantida.0);
    assert_eq!(garantida, Some(verba));
    Ok(())
}

#[test]
fn modo_livre_assume_qualquer_clube_no_dia_zero() -> TestResult {
    use uaifoot_engine::{ClubId, ModoJogo, UserCommand};
    let livre = FixedSaveOptions {
        modo: ModoJogo::Livre,
        ..opcoes()
    };
    let mut s = new_game_com_ficha(&pack()?, 42, livre, "padrao", ficha())?;
    s.send(UserCommand::EscolherClube { clube: ClubId(2) })?;
    s.advance()?;
    let coach = s
        .sim_state()
        .world
        .tecnico_do_usuario()
        .ok_or("sem tecnico")?;
    assert_eq!(s.sim_state().world.clubes.get(ClubId(2))?.tecnico, coach);
    let erro = s
        .send(UserCommand::EscolherClube { clube: ClubId(3) })
        .err()
        .ok_or("fora do dia 0")?;
    assert!(
        erro.to_string().contains("escolha_clube_invalida"),
        "{erro}"
    );
    // no modo carreira o comando nunca entra
    let mut c = criar(ficha())?;
    assert!(matches!(
        c.send(UserCommand::EscolherClube { clube: ClubId(2) }),
        Err(uaifoot_engine::EngineError::Core(
            uaifoot_engine::CoreError::EscolhaClubeInvalida {
                motivo: "so no modo livre"
            }
        ))
    ));
    Ok(())
}

#[test]
fn relatorio_de_temporada_vazio_antes_da_virada_e_erro_so_para_tecnico_invalido() -> TestResult {
    let sessao = criar(ficha())?;
    let world = &sessao.sim_state().world;
    let coach = world.tecnico_do_usuario().ok_or("sem tecnico")?;
    assert_eq!(relatorio_temporada_view(world, coach)?, None);
    assert!(matches!(
        relatorio_temporada_view(world, CoachId(9_999)),
        Err(uaifoot_engine::EngineError::Core(
            uaifoot_engine::CoreError::NotFound {
                kind: "CoachId",
                id: 9_999
            }
        ))
    ));
    Ok(())
}

#[test]
fn relatorio_de_temporada_chega_pronto_para_a_ui() -> TestResult {
    let sessao = criar(ficha())?;
    let mut state = sessao.sim_state().clone();
    let coach = state.world.tecnico_do_usuario().ok_or("sem tecnico")?;
    let relatorio = SeasonReport {
        season_year: 2026,
        club_id: ClubId(1),
        grade_tenths: 87,
        goal_achieved: true,
        comments: vec![BoardCommentCode::MetaCumprida],
        next_season_goal: ClubGoal { posicao: 3 },
        renewal_willingness: true,
    };
    state.world.relatorios_temporada.insert(coach, relatorio);
    let sessao = GameSession::from_sim_state(state);
    let v = relatorio_temporada_view(&sessao.sim_state().world, coach)?.ok_or("sem relatorio")?;
    assert_eq!((v.grade_whole, v.grade_decimal), (8, 7));
    assert_eq!(v.comments, [BoardCommentCode::MetaCumprida]);
    assert_eq!(v.next_season_goal.posicao, 3);
    assert!(v.renewal_willingness);
    Ok(())
}

// ---- Story 4.10: jornadas UJ-1 e UJ-3 sobre data/sample ----

fn pack_sample() -> Result<Vec<u8>, Box<dyn Error>> {
    let mut files = PackFiles::new();
    read_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample"),
        "",
        &mut files,
    )?;
    Ok(build_pack(&files)?.0)
}

const SEMENTE: u64 = 42;

/// Brasil em `data/sample`: os clubes dele nao contam como exterior (item 10
/// da 4.3).
const BRASIL: NationId = NationId(2);

/// Jogo novo sobre `data/sample` com uma ficha sem passado como atleta.
fn novo_jogo(seed: u64) -> Result<GameSession, Box<dyn Error>> {
    let mut f = ficha();
    f.passado = None;
    f.licenca = Licenca::C;
    f.nacionalidade = BRASIL;
    Ok(new_game_com_ficha(
        &pack_sample()?,
        seed,
        opcoes(),
        "padrao",
        f,
    )?)
}

fn propostas(s: &GameSession) -> Vec<PropostaView> {
    carreira_view(&s.sim_state().world).propostas
}

/// Avanca um dia guardando os eventos; `Some(ids)` se a caixa bloqueou.
fn dia(
    s: &mut GameSession,
    log: &mut Vec<GameEvent>,
) -> Result<Option<Vec<InboxItemId>>, Box<dyn Error>> {
    let mut resultado = s.advance()?;
    if matches!(resultado, AdvanceOutcome::PreMatch(_)) {
        resultado = s.pular_partida()?;
    }
    match resultado {
        AdvanceOutcome::PreMatch(id) => Err(format!("pre-jogo repetido {id:?}").into()),
        AdvanceOutcome::Bloqueado(ids) => Ok(Some(ids)),
        AdvanceOutcome::DiaFechado { eventos, .. } | AdvanceOutcome::Para { eventos, .. } => {
            log.extend(eventos);
            Ok(None)
        }
    }
}

/// Como [`dia`], mas um bloqueio da caixa e falha imediata.
fn dia_livre(s: &mut GameSession, log: &mut Vec<GameEvent>) -> TestResult {
    match dia(s, log)? {
        None => Ok(()),
        Some(ids) => Err(format!("avanco bloqueado pelos itens {ids:?}").into()),
    }
}

/// Como [`dia`], mas um bloqueio da caixa e respondido com a opcao padrao de
/// cada item (o dia fica para o proximo passo).
fn dia_com_padrao(s: &mut GameSession, log: &mut Vec<GameEvent>) -> TestResult {
    let Some(ids) = dia(s, log)? else {
        return Ok(());
    };
    for id in ids {
        let item = s.sim_state().world.inbox.get(id)?;
        let opcao = item
            .opcoes
            .iter()
            .find(|o| o.padrao)
            .ok_or("item sem padrao")?
            .id;
        s.send(UserCommand::Responder {
            id,
            opcao,
            negociacao: None,
        })?;
    }
    Ok(())
}

/// Avanca ate o tecnico ter propostas pendentes (no maximo `limite` dias).
fn ate_propostas(
    s: &mut GameSession,
    log: &mut Vec<GameEvent>,
    limite: u32,
) -> Result<Vec<PropostaView>, Box<dyn Error>> {
    for _ in 0..limite {
        dia_livre(s, log)?;
        let p = propostas(s);
        if !p.is_empty() {
            return Ok(p);
        }
    }
    Err("sem propostas no prazo".into())
}

/// So Serie D e estaduais (divisao 4 e 5) para quem nao teve passado.
fn confere_levas(p: &[PropostaView]) {
    assert!((3..=5).contains(&p.len()), "{} propostas", p.len());
    assert!(p.iter().all(|x| x.divisao >= 4), "{p:?}");
}

/// Recusa a leva, espera a seguinte e aceita a primeira; devolve o clube
/// assumido. A posse acontece no dia seguinte ao aceite.
fn recusa_e_aceita(
    s: &mut GameSession,
    log: &mut Vec<GameEvent>,
) -> Result<ClubId, Box<dyn Error>> {
    let primeira = ate_propostas(s, log, 3)?;
    confere_levas(&primeira);
    for p in &primeira {
        s.send(UserCommand::Responder {
            id: p.item,
            opcao: OPCAO_RECUSAR,
            negociacao: None,
        })?;
    }
    dia_livre(s, log)?;
    assert!(propostas(s).is_empty(), "recusadas saem da caixa");
    let segunda = ate_propostas(s, log, 30)?;
    confere_levas(&segunda);
    assert!(
        segunda
            .iter()
            .all(|n| primeira.iter().all(|a| a.item != n.item))
    );
    // a Serie D joga o ano todo; um estadual pode acabar antes da demissao
    let escolhida = segunda
        .iter()
        .find(|p| p.divisao == 4)
        .or(segunda.first())
        .ok_or("sem proposta")?;
    s.send(UserCommand::Responder {
        id: escolhida.item,
        opcao: OPCAO_ACEITAR,
        negociacao: None,
    })?;
    dia_livre(s, log)?;
    assert!(carreira_view(&s.sim_state().world).contrato.is_some());
    dia_livre(s, log)?;
    let coach = s
        .sim_state()
        .world
        .tecnico_do_usuario()
        .ok_or("sem tecnico")?;
    assert_eq!(
        s.sim_state().world.clubes.get(escolhida.clube)?.tecnico,
        coach
    );
    Ok(escolhida.clube)
}

/// UJ-1: devolve o hash final e os eventos gerados.
fn run_uj1(seed: u64) -> Result<([u8; 32], Vec<GameEvent>), Box<dyn Error>> {
    let mut s = novo_jogo(seed)?;
    let mut log = Vec::new();
    let clube = recusa_e_aceita(&mut s, &mut log)?;
    // o primeiro jogo do clube ainda nao foi jogado
    let w = &s.sim_state().world;
    let (jogo, data) = w
        .partidas
        .iter()
        .filter(|(_, f)| (f.mandante == clube || f.visitante == clube) && f.resultado.is_none())
        .map(|(id, f)| (id, f.data))
        .min_by_key(|&(id, d)| (d, id))
        .ok_or("sem jogo marcado")?;
    while s.sim_state().world.data <= data {
        let w = &s.sim_state().world;
        // escalavel: a escalacao automatica existe e o comando e aceito
        if w.data == data {
            let e = tactics_view(w, clube, "padrao", None)?
                .automatica
                .ok_or("sem escalacao")?;
            s.send(UserCommand::DefinirEscalacao {
                clube,
                escalacao: e,
            })?;
        }
        dia_livre(&mut s, &mut log)?;
    }
    assert!(s.sim_state().world.partidas.get(jogo)?.resultado.is_some());
    Ok((s.content_hash()?, log))
}

#[test]
fn uj1_carreira_sem_passado_ate_primeiro_jogo() -> TestResult {
    let (hash, eventos) = run_uj1(SEMENTE)?;
    assert!(!eventos.is_empty());
    let (hash_b, eventos_b) = run_uj1(SEMENTE)?;
    assert_eq!(hash, hash_b);
    assert_eq!(eventos, eventos_b);
    Ok(())
}

type Uj3 = ([u8; 32], Vec<GameEvent>, Vec<BoardPressureState>);

/// UJ-3: devolve o hash final, os eventos e as pressoes vistas em ordem.
fn run_uj3(seed: u64) -> Result<Uj3, Box<dyn Error>> {
    let mut s = novo_jogo(seed)?;
    let mut log = Vec::new();
    let clube = recusa_e_aceita(&mut s, &mut log)?;
    let mut pressoes = vec![BoardPressureState::Normal];
    let mut bloqueou = false;
    let mut demitido = false;
    for _ in 0..200 {
        let w = &s.sim_state().world;
        // sequencia ruim legitima: a linha de pernas para o ar, defensor no
        // ataque e atacante na defesa (o goleiro fica: o motor trava goleiro
        // na linha)
        let mut e = tactics_view(w, clube, "padrao", None)?
            .automatica
            .ok_or("sem escalacao")?;
        let ids: Vec<_> = e
            .starters
            .iter()
            .filter(|x| x.celula.is_some())
            .map(|x| x.jogador)
            .collect();
        let linha = e.starters.iter_mut().filter(|x| x.celula.is_some());
        for (slot, &id) in linha.zip(ids.iter().rev()) {
            slot.jogador = id;
        }
        s.send(UserCommand::DefinirEscalacao {
            clube,
            escalacao: e,
        })?;
        let data = s.sim_state().world.data;
        let antes = s.content_hash()?;
        if let Some(ids) = dia(&mut s, &mut log)? {
            // item urgente da diretoria: nada simulado ate responder
            assert_eq!(s.sim_state().world.data, data);
            assert_eq!(s.content_hash()?, antes);
            bloqueou = true;
            for id in ids {
                s.send(UserCommand::Responder {
                    id,
                    opcao: OPCAO_CIENTE,
                    negociacao: None,
                })?;
            }
            continue;
        }
        let w = &s.sim_state().world;
        let coach = w.tecnico_do_usuario().ok_or("sem tecnico")?;
        let (_, c) = w
            .contratos
            .iter()
            .filter(|(_, c)| c.coach_id == coach)
            .max_by_key(|(_, c)| c.start_date)
            .ok_or("sem contrato")?;
        let novo = pressoes.last().map(std::mem::discriminant)
            != Some(std::mem::discriminant(&c.pressure));
        if novo {
            pressoes.push(c.pressure);
        }
        if log.iter().any(
            |e| matches!(e.kind, GameEventKind::TecnicoDemitido { clube: c, .. } if c == clube),
        ) {
            demitido = true;
            assert!(!c.ativo(w.data), "demitido nao fica com contrato vigente");
            break;
        }
    }
    assert!(bloqueou, "bloqueou {pressoes:?}");
    assert!(demitido, "demitido {pressoes:?}");
    assert!(propostas(&s).is_empty());
    let nova = ate_propostas(&mut s, &mut log, 60)?;
    assert!((3..=5).contains(&nova.len()));
    Ok((s.content_hash()?, log, pressoes))
}

#[test]
fn uj3_alerta_ultimato_demissao_e_novas_propostas() -> TestResult {
    let (hash, eventos, pressoes) = run_uj3(SEMENTE)?;
    // ordem das primeiras ocorrencias; recuperacoes entre elas sao toleradas
    let primeira = |f: fn(&BoardPressureState) -> bool| pressoes.iter().position(f);
    let alerta = primeira(|p| matches!(p, BoardPressureState::Alert { .. }));
    let ultimato = primeira(|p| matches!(p, BoardPressureState::Ultimatum { .. }));
    assert_eq!(pressoes.first(), Some(&BoardPressureState::Normal));
    assert!(
        alerta.is_some() && alerta < ultimato,
        "alerta antes do ultimato: {pressoes:?}"
    );
    let tem = |k, p| {
        eventos
            .iter()
            .any(|e| e.kind.kind() == k && e.priority == p)
    };
    assert!(tem(EventKind::ReuniaoDeAlerta, EventPriority::Interrompe));
    assert!(tem(EventKind::UltimatoDado, EventPriority::Interrompe));
    assert!(tem(EventKind::SondagensNoUltimato, EventPriority::Feed));
    assert!(tem(EventKind::TecnicoDemitido, EventPriority::Interrompe));
    let (hash_b, eventos_b, _) = run_uj3(SEMENTE)?;
    assert_eq!(hash, hash_b);
    assert_eq!(eventos, eventos_b);
    Ok(())
}

// ---- Story 5.6: jornada UJ-4 (selecao-alvo, convite menor, convocacao, delegacao) ----

/// A selecao do pack `data/sample` pelo slug de origem.
fn nacao(w: &World, slug: &str) -> Result<NationId, Box<dyn Error>> {
    w.selecoes
        .iter()
        .find(|(_, n)| n.origem.as_ref().is_some_and(|s| s.as_str() == slug))
        .map(|(id, _)| id)
        .ok_or_else(|| format!("sem selecao {slug}").into())
}

/// O primeiro clube de selecao da `nacao`.
fn clube_da(w: &World, nacao: NationId) -> Result<ClubId, Box<dyn Error>> {
    w.clubes
        .iter()
        .find(|(_, c)| c.selecao == Some(nacao))
        .map(|(id, _)| id)
        .ok_or_else(|| "sem clube de selecao".into())
}

/// Muda o mundo da sessao com comandos do nucleo (o roteiro da jornada).
fn aplicar(s: GameSession, comandos: Vec<Command>) -> Result<GameSession, Box<dyn Error>> {
    let mut st = s.sim_state().clone();
    for c in comandos {
        apply(&mut st.world, c)?;
    }
    Ok(GameSession::from_sim_state(st))
}

/// UJ-4: devolve o hash final e os eventos gerados.
fn run_uj4(seed: u64) -> Result<([u8; 32], Vec<GameEvent>), Box<dyn Error>> {
    let mut f = ficha();
    f.passado = None;
    f.licenca = Licenca::C;
    f.selecao_alvo = Some(NationId(2));
    f.nacionalidade = BRASIL;
    let mut s = new_game_com_ficha(&pack_sample()?, seed, opcoes(), "padrao", f)?;
    let mut log = Vec::new();
    let clube = recusa_e_aceita(&mut s, &mut log)?;
    let w = &s.sim_state().world;
    let brasil = nacao(w, "brasil")?;
    let menor = nacao(w, "vanua")?;
    let usuario = w.tecnico_do_usuario().ok_or("sem tecnico")?;

    // a selecao-alvo esta longe: falta reputacao e ninguem observa o tecnico
    let antes = progresso_selecao_view(w)?;
    assert_eq!(antes.alvo.id, brasil.0);
    assert!(
        antes.faltante > 0 && antes.observadoras.is_empty(),
        "{antes:?}"
    );

    // a reputacao sobe, a selecao menor vaga e passa a observar
    let hoje = s.sim_state().world.data;
    let s0 = aplicar(
        s,
        vec![
            Command::DeltaReputacaoTecnico {
                coach: usuario,
                delta: 800,
            },
            Command::AbrirVagaSelecao {
                nacao: menor,
                motivo: VacancyReason::FimDeCiclo,
            },
            // item 10 da 4.3: o convite de selecao pede o curso
            Command::Carreira(ComandoCarreira::IniciarCursoTecnico {
                curso: CursoTecnico::Selecoes,
                custo: Money(0),
                conclusao: hoje,
            }),
            Command::Carreira(ComandoCarreira::ConcluirCursoTecnico(
                CursoTecnico::Selecoes,
            )),
        ],
    )?;
    s = s0;
    let depois = progresso_selecao_view(&s.sim_state().world)?;
    assert_eq!(depois.reputacao_atual, antes.reputacao_atual + 800);
    assert!(depois.faltante > 0 && depois.faltante < antes.faltante);
    assert!(depois.observadoras.iter().any(|o| o.nacao.id == menor.0));
    assert!(depois.observadoras.iter().all(|o| o.nacao.id != brasil.0));

    // o convite chega na Caixa de entrada e o usuario aceita
    let convite = |s: &GameSession| {
        s.sim_state()
            .world
            .inbox
            .iter()
            .find(|(_, i)| i.tipo == InboxKind::ConviteSelecao && i.estado == InboxStatus::Pendente)
            .map(|(id, _)| id)
    };
    let mut item = None;
    for _ in 0..5 {
        dia(&mut s, &mut log)?;
        item = convite(&s);
        if item.is_some() {
            break;
        }
    }
    let item = item.ok_or("sem convite de selecao")?;
    assert!(
        log.iter()
            .any(|e| matches!(e.kind, GameEventKind::ConviteDeSelecao { .. }))
    );
    s.send(UserCommand::Responder {
        id: item,
        opcao: OPCAO_ACEITAR,
        negociacao: None,
    })?;
    for _ in 0..2 {
        dia_livre(&mut s, &mut log)?;
    }
    let w = &s.sim_state().world;
    let vigentes = |e: EmployerKind| {
        w.contratos
            .iter()
            .any(|(_, c)| c.coach_id == usuario && c.employer == e && c.ativo(w.data))
    };
    assert!(vigentes(EmployerKind::Selecao(menor)) && vigentes(EmployerKind::Clube(clube)));
    assert_eq!(w.clubes.get(clube_da(w, menor)?)?.tecnico, usuario);

    // o prazo de convocacao abre antes da janela FIFA de marco: o usuario convoca
    let mut convocou = false;
    for _ in 0..90 {
        let Some(ids) = dia(&mut s, &mut log)? else {
            continue;
        };
        // outro aviso urgente no caminho (a reunião da diretoria, conforme os
        // resultados) fica com a opção padrão
        let w = &s.sim_state().world;
        let outros: Vec<_> = ids
            .iter()
            .filter_map(|&id| w.inbox.get(id).ok().map(|i| (id, i)))
            .filter(|(_, i)| i.tipo != InboxKind::Convocacao)
            .filter_map(|(id, i)| i.opcoes.iter().find(|o| o.padrao).map(|o| (id, o.id)))
            .collect();
        if outros.len() == ids.len() {
            for (id, opcao) in outros {
                s.send(UserCommand::Responder {
                    id,
                    opcao,
                    negociacao: None,
                })?;
            }
            continue;
        }
        {
            let lista = melhor_lista(&s.sim_state().world, menor).ok_or("sem lista")?;
            s.send(UserCommand::Convocar(lista))?;
            convocou = true;
            break;
        }
    }
    assert!(convocou, "o prazo de convocacao nao abriu");
    dia_livre(&mut s, &mut log)?;
    let w = &s.sim_state().world;
    let janela = (Date::new(2027, 3, 18)?, Date::new(2027, 3, 28)?);
    assert!(w.data < janela.0);
    let c = w
        .convocacoes
        .iter()
        .find(|c| c.nation == menor)
        .ok_or("sem convocacao")?;
    assert_eq!((c.from, c.until), janela);
    assert!(!c.players.is_empty());

    // conflito de agenda: a selecao joga no dia do proximo jogo do clube
    let (dia_do_jogo, regras) = {
        let w = &s.sim_state().world;
        w.partidas
            .iter()
            .filter(|(_, f)| {
                (f.mandante == clube || f.visitante == clube)
                    && f.resultado.is_none()
                    && f.data > w.data
            })
            .map(|(_, f)| (f.data, f.regras.clone()))
            .min()
            .ok_or("clube sem proximo jogo")?
    };
    let w = &s.sim_state().world;
    let (a, b) = (clube_da(w, menor)?, clube_da(w, nacao(w, "tahiba")?)?);
    s = aplicar(
        s,
        vec![Command::Create {
            tmp: TmpRef(0),
            entity: NewEntity::Fixture(Fixture {
                data: dia_do_jogo,
                mandante: a,
                visitante: b,
                tipo: uaifoot_engine::TipoPartida::AmistosoSelecao,
                regras,
                fase: None,
                resultado: None,
                notas: Vec::new(),
                publico: 0,
            }),
        }],
    )?;
    // na vespera o auxiliar assume o clube; uma reuniao da diretoria no
    // caminho (pelos resultados do clube, que dependem do mercado da IA)
    // fica com a opcao padrao
    while s.sim_state().world.data < dia_do_jogo {
        dia_com_padrao(&mut s, &mut log)?;
    }
    assert_eq!(
        s.sim_state().world.delegacoes.ativas,
        vec![(
            dia_do_jogo,
            Delegacao {
                clube,
                motivo: DelegationReason::ConflitoDeAgenda
            }
        )]
    );
    dia_livre(&mut s, &mut log)?;
    let w = &s.sim_state().world;
    let jogou = |k: ClubId| {
        w.partidas.iter().any(|(_, f)| {
            f.data == dia_do_jogo && (f.mandante == k || f.visitante == k) && f.resultado.is_some()
        })
    };
    assert!(jogou(clube) && jogou(a), "clube e selecao jogaram no dia");
    Ok((s.content_hash()?, log))
}

#[test]
fn uj_4_selecao_alvo_convite_convocacao_e_delegacao() -> TestResult {
    let (hash, eventos) = run_uj4(SEMENTE)?;
    assert!(!eventos.is_empty());
    let (hash_b, eventos_b) = run_uj4(SEMENTE)?;
    assert_eq!(hash, hash_b);
    assert_eq!(eventos, eventos_b);
    Ok(())
}

/// Pack mini: a folha de cada clube cabe no teto que a IA aceita. A liga de
/// Valdória sem `divisao` caía na divisão padrão (4): a cota de TV da 4ª
/// divisão contra elencos de elite dava folha de até ~10 vezes a cota, e com o teto
/// de folha a IA não contratava ninguém.
#[test]
fn pack_mini_folha_cabe_no_teto_da_ia() -> TestResult {
    use uaifoot_engine::views::gestao::financas;
    let sessao = criar(ficha())?;
    // a liga vale de 2027 em diante (o pack abre em 29/11/2026, fora dela):
    // a conta e a da primeira temporada inteira
    let mut world = sessao.sim_state().world.clone();
    world.season = 2027;
    let world = &world;
    let r = financas::regras(world);
    assert!(!world.gestao.financas.is_empty());
    for &clube in world.gestao.financas.keys() {
        let folha = financas::folha(world, &r, clube);
        let teto = financas::teto_folha(world, clube);
        assert!(
            folha <= teto,
            "{clube:?}: folha {folha:?} acima do teto {teto:?}"
        );
    }
    Ok(())
}
