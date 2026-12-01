//! Jornada UJ do core: ficha do tecnico (Story 4.1) sobre `data/mini`.

// o teste le os fontes do pack em disco, o que o motor nao faz
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::error::Error;
use std::fs;
use std::path::Path;

use uaifoot_engine::{
    AtributosTecnico, BoardCommentCode, ClubGoal, ClubId, CoachId, Controle, CoreError, FichaDto,
    FichaError, FixedSaveOptions, FormationId, GameSession, Licenca, Money, NationId, NivelPassado,
    PackFiles, PassadoAtleta, PlayStyle, Position, Pretensoes, SeasonReport, build_pack, new_game,
    new_game_com_ficha, previsao_reputacao, relatorio_temporada_view,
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
    assert!(erro.is_err());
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
    assert!(
        c.send(UserCommand::EscolherClube { clube: ClubId(2) })
            .is_err()
    );
    Ok(())
}

#[test]
fn relatorio_de_temporada_vazio_antes_da_virada_e_erro_so_para_tecnico_invalido() -> TestResult {
    let sessao = criar(ficha())?;
    let world = &sessao.sim_state().world;
    let coach = world.tecnico_do_usuario().ok_or("sem tecnico")?;
    assert_eq!(relatorio_temporada_view(world, coach)?, None);
    assert!(relatorio_temporada_view(world, CoachId(9_999)).is_err());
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
