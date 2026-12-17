//! Jornadas da frente 14B (sobras de tela da décima quarta rodada): a
//! classificação e a narração do ao vivo compacto, o foco do teclado com
//! diálogo aberto e a tela 83 (atalhos remapeáveis).

use super::{Ui, ate_o_ao_vivo};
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
