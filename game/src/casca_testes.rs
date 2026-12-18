//! Testes da casca (frente T): o tema trocado em tempo de execucao, o foco
//! preso no modal (headless, sem janela de verdade) e o arranjo por tamanho
//! de janela.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::{Action, Game, arranjo, screens, ui};

/// Escolher "Claro" nas Configuracoes troca as cores na hora: os tokens e o
/// fundo da tela montada de novo. "Escuro" volta.
#[test]
fn tema_troca_em_tempo_de_execucao() {
    let mut g = Game::new();
    let mut p = g.prefs;
    p.light = true;
    p.system_theme = false;
    g.handle(Action::Prefs(p));
    assert!(g.dirty, "a tela precisa ser montada de novo");
    assert_eq!(ui::BG(), ui::LIGHT.bg);
    assert_eq!(ui::SURFACE(), ui::LIGHT.surface);
    p.light = false;
    g.handle(Action::Prefs(p));
    assert_eq!(ui::BG(), ui::DARK.bg);
    assert_eq!(ui::TEXT(), ui::DARK.text);
}

/// Um botao visivel de 100x30 px em `y`, para o `focus_nav`.
fn botao(world: &mut World, a: Action, y: f32) -> Entity {
    world
        .spawn((
            a,
            ComputedNode {
                size: Vec2::new(100.0, 30.0),
                ..default()
            },
            bevy::ui::UiGlobalTransform::from_translation(Vec2::new(200.0, y)),
            InheritedVisibility::VISIBLE,
        ))
        .id()
}

/// Com um modal aberto, o Tab so anda entre os botoes de dentro dele (C12,
/// NFR-5): o botao da tela de tras nunca recebe o anel do foco.
#[test]
fn foco_fica_preso_no_modal() {
    let mut world = World::new();
    world.spawn((Window::default(), PrimaryWindow));
    world.insert_resource(Game::new());
    let mut keys = ButtonInput::<KeyCode>::default();
    keys.press(KeyCode::Tab);
    world.insert_resource(keys);
    // o botao de tras vem antes na ordem de leitura (mais acima)
    let fora = botao(&mut world, Action::Go(crate::Screen::Squad), 10.0);
    let modal = world.spawn(screens::Modal).id();
    let dentro: Vec<Entity> = [300.0, 400.0]
        .into_iter()
        .map(|y| {
            let b = botao(&mut world, Action::Dismiss, y);
            world.entity_mut(modal).add_child(b);
            b
        })
        .collect();
    let mut vistos = Vec::new();
    for _ in 0..4 {
        world
            .run_system_once(crate::focus_nav)
            .expect("focus_nav roda");
        let com_anel: Vec<Entity> = world
            .query_filtered::<Entity, With<Outline>>()
            .iter(&world)
            .collect();
        assert_eq!(com_anel.len(), 1, "um so foco por vez");
        assert_ne!(com_anel[0], fora, "o foco saiu do modal");
        vistos.push(com_anel[0]);
        // o Tab de novo: `just_pressed` precisa de um quadro solto
        let mut k = world.resource_mut::<ButtonInput<KeyCode>>();
        k.clear();
        k.release(KeyCode::Tab);
        k.clear();
        k.press(KeyCode::Tab);
    }
    // o Tab da a volta dentro do modal, passando pelos dois
    assert!(dentro.iter().all(|b| vistos.contains(b)));
}

/// O arranjo segue a largura logica: celular, compacto, normal e largo, e a
/// escala nunca passa do teto.
#[test]
fn arranjo_por_tamanho_de_janela() {
    let celular = arranjo(360.0, 640.0);
    assert!(celular.phone && celular.compact && !celular.wide);
    let compacto = arranjo(1000.0, 620.0);
    assert!(!compacto.phone && compacto.compact && !compacto.wide);
    let normal = arranjo(1440.0, 900.0);
    assert!(!normal.phone && !normal.compact && !normal.wide);
    for (w, h) in [(1900.0, 1000.0), (2560.0, 1080.0), (3840.0, 2160.0)] {
        let a = arranjo(w, h);
        assert!(a.wide, "{w}x{h} e largo");
        assert!(a.scale <= crate::MAX_SCALE + f32::EPSILON, "{w}x{h}");
    }
    // o piso: nada abaixo de 11 px
    assert!(celular.scale * ui::MIN_FONT >= 11.0 - 1e-3);
}

/// Frente J: fora do Ao vivo a janela economiza quadros (`desktop_app`) e so
/// pede o proximo com algo andando (aqui, o avanco); no Ao vivo, continua.
#[test]
fn economia_de_quadros_fora_do_ao_vivo() {
    use bevy::window::RequestRedraw;
    use bevy::winit::{UpdateMode, WinitSettings};
    let mut world = World::new();
    world.insert_resource(WinitSettings::game());
    world.init_resource::<Messages<RequestRedraw>>();
    let mut g = Game::new();
    g.dirty = false;
    g.toast = None;
    world.insert_resource(g);
    let rodar = |world: &mut World| {
        world.run_system_once(crate::quadros).expect("quadros roda");
        let pedidos = world
            .resource_mut::<Messages<RequestRedraw>>()
            .drain()
            .count();
        (world.resource::<WinitSettings>().focused_mode, pedidos)
    };
    let economia = WinitSettings::desktop_app().focused_mode;
    assert_eq!(rodar(&mut world), (economia, 0), "parado: sem quadro extra");
    world.resource_mut::<Game>().auto = true;
    assert_eq!(rodar(&mut world), (economia, 1), "avancando: pede quadros");
    world.resource_mut::<Game>().screen = crate::Screen::Live;
    assert_eq!(rodar(&mut world).0, UpdateMode::Continuous);
}
