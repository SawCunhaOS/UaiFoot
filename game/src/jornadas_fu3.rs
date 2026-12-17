//! Jornadas da frente FU3 (desvios da UA e o resto da frente única de UI),
//! pelos botões da tela como as do PRD.

use super::{Ui, ate_o_ao_vivo, render};
use crate::ao_vivo::Edit;
use crate::career::Shown;
use crate::{Action, Screen};
use bevy::prelude::*;

/// Tela 55b: no compacto as velocidades e o "Pular" saem do placar e voltam
/// pelo "⋯"; as teclas seguem valendo sem o menu aberto.
#[test]
fn compacto_velocidade_e_pular_pelo_menu_mais() {
    let mut ui = ate_o_ao_vivo(7, "FU3a");
    ui.g.compact = true;
    ui.g.dirty = true;
    assert_eq!(botoes_de_ritmo(&ui), 0, "velocidade a vista no compacto");
    click!(ui, Action::Ao(Edit::Mais));
    assert!(ui.g.live.ext.mais);
    assert_eq!(botoes_de_ritmo(&ui), 4, "o menu ⋯ sem 1×, 2×, 4× e Pular");
    click!(ui, Action::Speed(4));
    assert_eq!(ui.g.live.speed, 4);
    click!(ui, Action::SkipMatch);
    assert_ne!(
        ui.g.screen,
        Screen::Live,
        "o Pular do menu nao fechou o jogo"
    );
}

/// Quantos botoes de velocidade e "Pular" a tela mostra (os nos so de
/// tecla, sem filhos, nao contam).
fn botoes_de_ritmo(ui: &Ui) -> usize {
    let mut world = render(&ui.g);
    let mut q = world.query_filtered::<&Action, With<Children>>();
    q.iter(&world)
        .filter(|a| matches!(a, Action::Speed(_) | Action::SkipMatch))
        .count()
}

/// Tela 64b: no celular a barra de postura fica numa faixa que rola para o
/// lado (nao corta) e volta onde estava depois de remontar.
#[test]
fn celular_postura_numa_faixa_que_rola() {
    let mut ui = ate_o_ao_vivo(7, "FU3b");
    ui.until(30, "time do usuario no ao vivo", |g| {
        g.career
            .as_ref()
            .and_then(|c| c.live().shown().flatten())
            .is_some_and(|m| m.user_team.is_some())
    });
    ui.g.live.paused = true;
    ui.g.compact = true;
    ui.g.phone = true;
    ui.g.live.ext.postura_x = 40.0;
    let mut world = render(&ui.g);
    let mut q = world.query_filtered::<(&ScrollPosition, &Node), With<crate::screens::ScrollX>>();
    let (pos, node) = q
        .single(&world)
        .unwrap_or_else(|e| panic!("sem a faixa da postura ({e}): {:?}", super::texts(&ui.g)));
    assert_eq!(pos.x, 40.0);
    assert_eq!(node.overflow.x, OverflowAxis::Scroll);
    // as cinco posturas seguem clicaveis dentro dela
    assert!(ui.has(|a| matches!(a, Action::Posture(_))));
}
