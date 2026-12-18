//! Jornadas da frente 14B (sobras de tela da décima quarta rodada): a
//! classificação e a narração do ao vivo compacto, o foco do teclado com
//! diálogo aberto e a tela 83 (atalhos remapeáveis).

use super::{Ui, ate_o_ao_vivo, render, texts};
use crate::ao_vivo::Edit;
use crate::career::Shown;
use crate::{Action, Screen};
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

/// P2 do FR-50: no ao vivo compacto a aba Classificação mostra o clube do
/// usuário e "Tabela completa" abre a classificação ao vivo inteira, com
/// todos os clubes; "Fechar" volta ao jogo.
#[test]
fn compacto_classificacao_pela_aba_e_tabela_completa() {
    let mut ui = ate_o_ao_vivo(7, "14B-tabela");
    // so jogo de liga tem classificacao: os de copa passam direto
    for _ in 0..6 {
        if ui.career().live_table().shown().flatten().is_some() {
            break;
        }
        click!(ui, Action::SkipMatch);
        click!(ui, Action::AfterMatch);
        assert!(
            ui.ate_o_jogo(),
            "a temporada fechou antes de um jogo de liga"
        );
        click!(ui, Action::StartMatch);
    }
    let tabela = ui
        .career()
        .live_table()
        .shown()
        .flatten()
        .expect("sem jogo de liga");
    ui.g.compact = true;
    ui.g.dirty = true;
    click!(ui, Action::Ao(Edit::Panel(2)));
    assert!(ui.shows("Tabela completa"), "a aba sem o acesso à tabela");
    click!(ui, Action::Ao(Edit::Tabela));
    for r in &tabela.agora {
        assert!(ui.shows(&r.nome), "{} fora da tabela completa", r.nome);
    }
    click!(ui, Action::Ao(Edit::Tabela));
    assert!(!ui.g.live.ext.tabela);
    assert_eq!(ui.g.screen, Screen::Live);
}

/// Uma linha de 100 px de largura e 30 de altura com o topo em `y`.
fn linha(world: &mut World, y: f32) -> Entity {
    world
        .spawn((
            Node::default(),
            ComputedNode {
                size: Vec2::new(100.0, 30.0),
                ..default()
            },
            bevy::ui::UiGlobalTransform::from_translation(Vec2::new(50.0, y + 15.0)),
            Visibility::Inherited,
        ))
        .id()
}

/// P2 do FR-50: na narração do compacto a linha que a borda do cartão
/// cortaria fica escondida; as inteiras seguem à vista.
#[test]
fn narracao_so_mostra_linhas_inteiras() {
    let mut world = World::new();
    // a area visivel vai de y 0 a 100
    let area = world
        .spawn((
            crate::screens::LinhasInteiras,
            ComputedNode {
                size: Vec2::new(100.0, 100.0),
                ..default()
            },
            bevy::ui::UiGlobalTransform::from_translation(Vec2::new(50.0, 50.0)),
        ))
        .id();
    let linhas: Vec<Entity> = [0.0, 30.0, 60.0, 90.0]
        .into_iter()
        .map(|y| linha(&mut world, y))
        .collect();
    for &l in &linhas {
        world.entity_mut(area).add_child(l);
    }
    world
        .run_system_once(crate::sistemas::linhas_inteiras)
        .expect("roda");
    let vis: Vec<Visibility> = linhas
        .iter()
        .map(|&l| *world.get::<Visibility>(l).expect("visibilidade"))
        .collect();
    assert_eq!(
        vis,
        [
            Visibility::Inherited,
            Visibility::Inherited,
            Visibility::Inherited,
            Visibility::Hidden
        ],
        "a linha de 90 a 120 passa da borda (100)"
    );
}

/// Um botao visivel de 100x30 px com o topo em `y`, para o `focus_nav`.
fn botao(world: &mut World, a: Action, y: f32) -> Entity {
    world
        .spawn((
            a,
            ComputedNode {
                size: Vec2::new(100.0, 30.0),
                ..default()
            },
            bevy::ui::UiGlobalTransform::from_translation(Vec2::new(200.0, y + 15.0)),
            InheritedVisibility::VISIBLE,
        ))
        .id()
}

/// O mundo do `focus_nav` com a janela e o Tab apertado.
fn mundo_com_tab() -> World {
    let mut world = World::new();
    world.spawn((Window::default(), bevy::window::PrimaryWindow));
    world.insert_resource(crate::Game::new());
    let mut keys = ButtonInput::<KeyCode>::default();
    keys.press(KeyCode::Tab);
    world.insert_resource(keys);
    world
}

/// Um Tab: roda o `focus_nav` e devolve quem ficou com o anel do foco.
fn tab(world: &mut World) -> Entity {
    world
        .run_system_once(crate::focus_nav)
        .expect("focus_nav roda");
    let anel: Vec<Entity> = world
        .query_filtered::<Entity, With<Outline>>()
        .iter(world)
        .collect();
    assert_eq!(anel.len(), 1, "um so foco por vez");
    // o Tab de novo: `just_pressed` precisa de um quadro solto
    let mut k = world.resource_mut::<ButtonInput<KeyCode>>();
    k.release(KeyCode::Tab);
    k.clear();
    k.press(KeyCode::Tab);
    anel[0]
}

/// Seção 1 (NFR-5): com um diálogo aberto sobre outra camada modal (a
/// confirmação sobre a gaveta do jogador), o Tab só anda pelos botões do
/// diálogo de cima: nem a tela nem a gaveta de trás recebem o foco.
#[test]
fn foco_fica_no_dialogo_de_cima() {
    let mut world = mundo_com_tab();
    let tela = botao(&mut world, Action::Go(Screen::Squad), 10.0);
    let gaveta = world.spawn((crate::screens::Modal, GlobalZIndex(20))).id();
    let de_tras = botao(&mut world, Action::Dismiss, 100.0);
    world.entity_mut(gaveta).add_child(de_tras);
    let dialogo = world.spawn((crate::screens::Modal, GlobalZIndex(40))).id();
    let dentro: Vec<Entity> = [300.0, 400.0]
        .into_iter()
        .map(|y| {
            let b = botao(&mut world, Action::Save, y);
            world.entity_mut(dialogo).add_child(b);
            b
        })
        .collect();
    let vistos: Vec<Entity> = (0..4).map(|_| tab(&mut world)).collect();
    assert!(
        !vistos.contains(&tela) && !vistos.contains(&de_tras),
        "o foco saiu do diálogo de cima"
    );
    assert!(dentro.iter().all(|b| vistos.contains(b)));
}

/// Seção 1 (NFR-5): o Tab que leva o foco a um item abaixo da parte visível
/// da lista rola a lista até ele.
#[test]
fn foco_rola_a_lista_ate_o_item() {
    let mut world = mundo_com_tab();
    // a lista mostra de y 0 a 100 de um conteudo de 300
    let lista = world
        .spawn((
            crate::screens::Scrollable,
            ComputedNode {
                size: Vec2::new(300.0, 100.0),
                content_size: Vec2::new(300.0, 300.0),
                ..default()
            },
            bevy::ui::UiGlobalTransform::from_translation(Vec2::new(150.0, 50.0)),
            ScrollPosition::default(),
        ))
        .id();
    let itens: Vec<Entity> = [10.0, 50.0, 200.0]
        .into_iter()
        .map(|y| {
            let b = botao(&mut world, Action::Go(Screen::Squad), y);
            world.entity_mut(lista).add_child(b);
            b
        })
        .collect();
    for _ in 0..2 {
        tab(&mut world);
    }
    let pos = |w: &World| w.get::<ScrollPosition>(lista).expect("rolagem").y;
    assert_eq!(pos(&world), 0.0, "o item a vista nao rola a lista");
    assert_eq!(tab(&mut world), itens[2]);
    // o item vai de 200 a 230: a lista desce 130 para mostrar o fim dele
    assert_eq!(pos(&world), 130.0);
}

/// A tecla do botão do menu que abre `tela`, na tela montada.
fn tecla_do_menu(ui: &Ui, tela: Screen) -> KeyCode {
    let mut world = render(&ui.g);
    let mut q = world.query::<(&crate::ui::Hotkey, &Action)>();
    q.iter(&world)
        .find(|(_, a)| matches!(a, Action::Go(s) if *s == tela))
        .map(|(h, _)| h.0)
        .expect("a tela sem botão no menu")
}

/// Tela 83: Configurações › Atalhos do teclado. Contratações recebe o M,
/// que é do Meu clube: o conflito é avisado e "Trocar os dois" deixa
/// Contratações com M e Meu clube com J, valendo na hora no menu e no `?`.
/// "Restaurar padrões" volta tudo.
#[test]
fn atalhos_remapeaveis_com_conflito_e_restaurar() {
    let mut ui = Ui::new();
    ui.new_career(7, "14B-atalhos");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    click!(ui, Action::Go(Screen::Settings));
    click!(ui, Action::Go(Screen::Atalhos));
    assert!(ui.shows("Atalhos do teclado"));
    click!(ui, Action::Atalho(crate::atalhos::Acao::Trocar(t)) if *t == "contratacoes");
    assert!(ui.shows("Aperte a nova tecla…"));
    // a tecla apertada (o que o `capturar_tecla` repassa)
    ui.g.atalho_tecla(KeyCode::KeyM);
    assert!(ui.shows("M já abre Meu clube"), "{:?}", texts(&ui.g));
    assert!(ui.shows("em conflito"));
    // ainda nada mudou
    assert_eq!(tecla_do_menu(&ui, Screen::Contratacoes), KeyCode::KeyJ);
    click!(ui, Action::Atalho(crate::atalhos::Acao::TrocarOsDois));
    assert_eq!(tecla_do_menu(&ui, Screen::Contratacoes), KeyCode::KeyM);
    assert_eq!(tecla_do_menu(&ui, Screen::MeuClube), KeyCode::KeyJ);
    // o `?` mostra as teclas atuais: a tecla vem antes do nome
    click!(ui, Action::Help);
    let t = texts(&ui.g);
    let antes = |nome: &str| {
        // o `?` e desenhado por ultimo, depois do menu
        let i = t.iter().rposition(|x| x == nome).expect("nome no ?");
        t[i - 1].clone()
    };
    assert_eq!(antes("Contratações"), "M");
    assert_eq!(antes("Meu clube"), "J");
    click!(ui, Action::Help);
    // a tecla fixa do ao vivo nao entra
    click!(ui, Action::Atalho(crate::atalhos::Acao::Trocar(t)) if *t == "substituir");
    ui.g.atalho_tecla(KeyCode::KeyS);
    assert_eq!(crate::atalhos::tecla("substituir"), KeyCode::KeyT);
    click!(ui, Action::Atalho(crate::atalhos::Acao::Restaurar));
    assert_eq!(tecla_do_menu(&ui, Screen::Contratacoes), KeyCode::KeyJ);
    assert_eq!(tecla_do_menu(&ui, Screen::MeuClube), KeyCode::KeyM);
}
