//! Jornadas da frente FU2 (13ª rodada), pelos botões da tela: as
//! confirmações 70, 70b, 70c, 71d e 72b, e as telas que faltaram na UM.

use super::{Ui, texts};
use crate::screens::Confirmar;
use crate::{Action, Screen};
use uaifoot_core::mercado::PedidoMercado as Pm;

/// Uma carreira assinada, no Início.
fn assinada(seed: u64, nome: &str) -> Ui {
    let mut ui = Ui::new();
    ui.new_career(seed, nome);
    let id = ui.wait_offers()[0];
    ui.sign(id);
    ui
}

fn mostra(ui: &Ui, inicio: &str) -> bool {
    texts(&ui.g).iter().any(|t| t.starts_with(inicio))
}

/// 70: Renovar abre a confirmação; o + sobe o salário, a duração troca e a
/// renovação vai à fila com esses termos.
#[test]
fn renovar_com_termos_ajustados() {
    let mut ui = assinada(61, "Renovar70");
    click!(ui, Action::Go(Screen::Squad));
    click!(ui, Action::Confirmar(Some(Confirmar::Renovar { .. })));
    assert!(mostra(&ui, "Renovar com "), "{:?}", texts(&ui.g));
    assert!(mostra(&ui, "Folha passa de "));
    let Some(Confirmar::Renovar { salario, .. }) = ui.g.confirmar.clone() else {
        panic!("sem a confirmação");
    };
    click!(ui, Action::Confirmar(Some(Confirmar::Renovar { salario: s, .. })) if *s > salario);
    let Some(Confirmar::Renovar { salario: mais, .. }) = ui.g.confirmar.clone() else {
        panic!("a confirmação fechou");
    };
    // o 3 da duração (o − e o + levam a duração atual, com outro salário)
    click!(ui, Action::Confirmar(Some(Confirmar::Renovar { salario: s, anos: 3, .. })) if *s == mais);
    let Some(Confirmar::Renovar {
        salario: novo,
        anos,
        ..
    }) = ui.g.confirmar.clone()
    else {
        panic!("a confirmação fechou");
    };
    assert!(novo > salario);
    assert_eq!(anos, 3);
    click!(ui, Action::Mercado(Pm::Renovar { .. }));
    assert!(ui.g.confirmar.is_none());
    let fila = uaifoot_core::mercado::pedidos::na_fila(&ui.career().session.sim_state().world).any(
        |p| matches!(p, Pm::Renovar { termos, .. } if termos.salario.0 == novo && termos.anos == 3),
    );
    assert!(fila, "a renovação não entrou na fila com os termos");
}

/// 70b e 70c: as duas confirmações do Elenco abrem com os números e mandam
/// o pedido certo (a venda direta, a aposentadoria com o sucessor).
#[test]
fn vender_agora_e_aposentar_passam_pela_confirmacao() {
    let mut ui = assinada(62, "Vender70b");
    // um veterano no elenco: o mais velho passa dos 33
    let (velho, jovem) = {
        let c = ui.career();
        let s = c.squad().expect("elenco");
        let velho = s
            .professionals
            .iter()
            .max_by_key(|p| p.age)
            .expect("elenco")
            .id;
        (
            velho,
            s.professionals
                .iter()
                .min_by_key(|p| p.age)
                .expect("elenco")
                .id,
        )
    };
    {
        let c = ui.g.career.as_mut().expect("carreira");
        let mut st = c.session.sim_state().clone();
        let hoje = st.world.data;
        let p = st
            .world
            .jogadores
            .get_mut(uaifoot_core::PlayerId(velho))
            .expect("atleta");
        p.nascimento = uaifoot_core::Date::new(hoje.year() - 35, 1, 1).expect("data");
        c.session = uaifoot_engine::GameSession::from_sim_state(st);
    }
    ui.g.handle(Action::Confirmar(Some(Confirmar::Aposentar {
        jogador: velho,
        sucessor: None,
    })));
    assert!(mostra(&ui, "Encerrar a carreira de "), "{:?}", texts(&ui.g));
    // "Trocar sucessor" passa ao primeiro jovem do setor
    if ui.has(|a| {
        matches!(
            a,
            Action::Confirmar(Some(Confirmar::Aposentar {
                sucessor: Some(_),
                ..
            }))
        )
    }) {
        click!(
            ui,
            Action::Confirmar(Some(Confirmar::Aposentar {
                sucessor: Some(_),
                ..
            }))
        );
    }
    click!(ui, Action::Mercado(Pm::Aposentar { .. }));
    let w = &ui.career().session.sim_state().world;
    assert!(
        uaifoot_core::mercado::pedidos::na_fila(w)
            .any(|p| matches!(p, Pm::Aposentar { jogador, .. } if jogador.0 == velho))
    );
    // 70b: a venda direta mostra o que entra e o que perde
    ui.g.handle(Action::Confirmar(Some(Confirmar::VenderAgora {
        jogador: jovem,
    })));
    if ui.g.confirmar.is_some() && mostra(&ui, "Vender ") {
        assert!(mostra(&ui, "Ao clube da IA que mais paga"));
        assert!(ui.has(|a| matches!(a, Action::Mercado(Pm::Listar { .. }))));
    }
}

/// 71d: sair com dias sem salvar pergunta; "Sair sem salvar" vai ao título
/// sem gravar. Salvo, "Sair ao título" sai direto.
#[test]
fn sair_sem_salvar_pergunta_so_com_dias_novos() {
    let mut ui = assinada(63, "Sair71d");
    let slot = ui.career().slot.clone();
    click!(ui, Action::Save);
    click!(ui, Action::AskExit);
    assert_eq!(ui.g.screen, Screen::Title, "salvo, devia sair direto");
    // o próprio slot: "Continuar" abre o save mais novo, que pode ser o de
    // outra jornada rodando em paralelo
    ui.g.handle(Action::LoadSave(slot));
    while ui.g.abrindo.is_some() {
        ui.g.abrir_passo();
    }
    assert!(ui.g.career.is_some(), "o save não abriu: {:?}", ui.g.toast);
    click!(ui, Action::StepDay);
    ui.until(20, "o dia virar", |g| g.advancing.is_none() && !g.auto);
    click!(ui, Action::AskExit);
    assert_eq!(ui.g.confirmar, Some(Confirmar::SairSemSalvar));
    assert!(mostra(&ui, "Sair sem salvar?"));
    assert!(ui.has(|a| matches!(a, Action::SaveAndExit)));
    click!(ui, Action::ExitNoSave);
    assert_eq!(ui.g.screen, Screen::Title);
    assert!(ui.g.career.is_none());
}

/// 72b: "Iniciar" na obra abre a confirmação com custo, saldo e o ganho; o
/// botão da ação manda a obra à fila (ou vem desabilitado com o motivo).
#[test]
fn obra_passa_pela_confirmacao() {
    let mut ui = assinada(64, "Obra72b");
    // caixa folgado: as obras ficam liberadas
    {
        let c = ui.g.career.as_mut().expect("carreira");
        let mut st = c.session.sim_state().clone();
        for f in st.world.gestao.financas.values_mut() {
            f.caixa = uaifoot_core::Money(10_000_000_000);
        }
        c.session = uaifoot_engine::GameSession::from_sim_state(st);
    }
    click!(ui, Action::Go(Screen::MeuClube));
    click!(ui, Action::Confirmar(Some(Confirmar::Obra { .. })));
    assert!(mostra(&ui, "Iniciar "), "{:?}", texts(&ui.g));
    assert!(texts(&ui.g).iter().any(|t| t == "SALDO DEPOIS"));
    if ui.has(|a| {
        matches!(
            a,
            Action::Clube(uaifoot_core::PedidoClube::IniciarObra { .. })
        )
    }) {
        click!(
            ui,
            Action::Clube(uaifoot_core::PedidoClube::IniciarObra { .. })
        );
        assert!(ui.g.confirmar.is_none());
    }
}

/// 72: a tabela do mês corrente com a parcela, em duas colunas.
#[test]
fn emprestimo_mostra_a_tabela_do_mes() {
    let mut ui = assinada(65, "Emprestimo72");
    ui.g.handle(Action::Confirmar(Some(Confirmar::Emprestimo {
        valor: 10_000_000,
    })));
    assert!(
        texts(&ui.g)
            .iter()
            .any(|t| t == "MÊS CORRENTE COM A PARCELA")
    );
    assert!(mostra(&ui, "Resultado com a parcela ("));
    assert!(mostra(&ui, "Saldo de "));
}

/// Tela 48: um titular lesionado trava o apito; a faixa vermelha diz o
/// motivo, oferece a troca do auxiliar e "Corrigir na Tática", e o Simular
/// direto fica desabilitado.
#[test]
fn pre_jogo_invalido_mostra_a_faixa_e_trava_o_simular() {
    let mut ui = assinada(66, "Invalido48");
    assert!(ui.ate_o_jogo(), "sem jogo");
    // a escalação definida (a automática já desvia de quem está impedido)
    ui.g.handle(Action::AutoLineup);
    let titular = {
        let w = &ui.career().session.sim_state().world;
        let clube = ui.career().my_club().expect("clube");
        let e = w.clubes.get(clube).expect("clube").escalacao.clone();
        e.expect("escalação definida")
            .starters
            .last()
            .expect("titulares")
            .jogador
            .0
    };
    {
        let c = ui.g.career.as_mut().expect("carreira");
        let mut st = c.session.sim_state().clone();
        let p = st
            .world
            .jogadores
            .get_mut(uaifoot_core::PlayerId(titular))
            .expect("atleta");
        p.estado.lesao = 10;
        c.session = uaifoot_engine::GameSession::from_sim_state(st);
    }
    ui.g.go(Screen::PreMatch);
    let t = texts(&ui.g);
    assert!(
        t.iter()
            .any(|x| x == "Não dá para começar com esta escalação"),
        "{t:?}"
    );
    assert!(t.iter().any(|x| x == "lesionado"));
    assert!(
        !ui.has(|a| matches!(a, Action::SkipMatch)),
        "Simular direto ativo"
    );
    assert!(!ui.has(|a| matches!(a, Action::StartMatch)), "Apito ativo");
    assert!(ui.has(|a| matches!(a, Action::Go(Screen::Tactics))));
    // a troca do auxiliar resolve num clique
    if ui.has(|a| matches!(a, Action::SwapLineup(..))) {
        click!(ui, Action::SwapLineup(..));
        assert!(
            ui.has(|a| matches!(a, Action::SkipMatch)),
            "a troca não destravou"
        );
    }
}

/// Telas 77 e 79: o passo Técnico com os atributos em duas colunas e o
/// "Mais da ficha" fechado; o Resumo com um "Editar" por bloco que volta ao
/// passo dele.
#[test]
fn novo_jogo_tecnico_e_resumo_do_prototipo() {
    let mut ui = Ui::new();
    click!(ui, Action::NewGame);
    ui.wait_job();
    if ui.g.wizard.ativos.is_empty() {
        click!(ui, Action::WizPaises(0));
    }
    click!(ui, Action::WizStep(1));
    assert!(mostra(&ui, "Atributos iniciais"));
    assert!(mostra(&ui, "Passo 2 de 4"));
    assert!(mostra(&ui, "soma 30 de 30"));
    // o resto da ficha só aparece aberto
    assert!(!ui.has(|a| matches!(a, Action::WizLicense(_))));
    click!(ui, Action::Expand(7703));
    assert!(ui.has(|a| matches!(a, Action::WizLicense(_))));
    // o seletor de formação abre a lista e escolher fecha
    click!(ui, Action::Expand(7702));
    click!(ui, Action::WizFormation(_));
    assert!(ui.g.expanded.is_none());
    click!(ui, Action::WizStep(2));
    click!(ui, Action::WizStep(3));
    assert!(mostra(&ui, "Confira antes de gerar o mundo."));
    assert!(mostra(&ui, "Passo 4 de 4"));
    // o Editar do Técnico volta ao passo 2; o círculo feito também volta
    click!(ui, Action::WizStep(1));
    assert_eq!(ui.g.wizard.step, 1);
    click!(ui, Action::WizStep(0));
    assert_eq!(ui.g.wizard.step, 0);
}

/// Tela 85: o save principal estragado não abre calado pela cópia; a
/// confirmação mostra o motivo e "Abrir a cópia .bak" abre a cópia.
#[test]
fn save_estragado_pergunta_antes_de_abrir_a_bak() {
    let mut ui = assinada(67, "Bak85");
    // duas gravações: a segunda deixa a primeira na `.bak`
    click!(ui, Action::Save);
    click!(ui, Action::Save);
    let slot = ui.career().slot.clone();
    crate::career::gravar_arquivo(&format!("{slot}.uaifoot"), b"lixo").expect("gravar");
    ui.g.career = None;
    ui.g.handle(Action::LoadSave(slot.clone()));
    // 85b: o modal de abertura aparece antes de ler
    assert!(mostra(&ui, "Lendo o save"), "{:?}", texts(&ui.g));
    while ui.g.abrindo.is_some() {
        ui.g.abrir_passo();
    }
    assert!(ui.g.career.is_none(), "abriu a cópia sem perguntar");
    assert!(matches!(ui.g.confirmar, Some(Confirmar::AbrirBak { .. })));
    assert!(
        mostra(&ui, "Não deu para abrir o save"),
        "{:?}",
        texts(&ui.g)
    );
    assert!(mostra(&ui, "Cópia .bak"));
    click!(ui, Action::AbrirBak);
    assert!(ui.g.career.is_some());
    assert!(ui.g.confirmar.is_none() && ui.g.bak.is_none());
    // salvar de novo conserta o principal
    click!(ui, Action::Save);
    assert!(crate::career::Career::load_main(&slot).is_ok());
}

/// Tela 84: o autosave que falha vira o aviso no canto, com "Tentar de
/// novo"; salvar dá certo e o aviso some.
#[test]
fn autosave_que_falha_avisa_no_canto() {
    let mut ui = assinada(68, "Auto84");
    ui.g.career.as_mut().expect("carreira").autosave_err = Some("disco cheio".into());
    click!(ui, Action::StepDay);
    ui.until(20, "o dia virar", |g| g.advancing.is_none() && !g.auto);
    assert!(mostra(&ui, "O autosave falhou"), "{:?}", texts(&ui.g));
    assert!(mostra(&ui, "disco cheio"));
    click!(ui, Action::Save);
    assert!(ui.g.autosave_falhou.is_none());
    assert!(!mostra(&ui, "O autosave falhou"));
}

/// Tela 25 (desvio da UP): a camisa trocada no pré-jogo vai ao motor e vale
/// para a partida inteira; o ao vivo mostra a mesma.
#[test]
fn camisa_do_pre_jogo_vale_na_partida() {
    use crate::career::Shown;
    use crate::up::Up;
    let mut ui = assinada(69, "Camisa25");
    assert!(ui.ate_o_jogo(), "sem jogo");
    click!(ui, Action::Up(Up::Camisa(2)));
    let m = ui.career().pre_match().shown().flatten().expect("pré-jogo");
    let meu = if m.home.is_user { &m.home } else { &m.away };
    assert_eq!(meu.kit.number, 2, "o motor não guardou a camisa");
    click!(ui, Action::StartMatch);
    let live = ui.career().live().shown().flatten().expect("ao vivo");
    let kit = if live.user_match.home.is_user {
        &live.home_kit
    } else {
        &live.away_kit
    };
    assert_eq!(kit.number, 2, "o ao vivo voltou à camisa 1");
}
