//! Frente C1 (item 4 de 16/12/2026): o cartao da competicao que acabou,
//! mostrado na hora e por cima do avanco, antes de qualquer outro dia. Segue
//! o padrao do fim de temporada (tela 29): a faixa com o titulo e os quadros
//! do campeao, do vice, do artilheiro e do melhor tecnico.

use bevy::prelude::*;
use uaifoot_engine::views::CompetitionEndView;

use super::{Modal, P, card_node, modal_shadow, sized_card, spaced};
use crate::ui::{self, Fonts, Kind, button, txt};
use crate::{Action, Game};

/// O trofeu padrao: o icone de competicoes num circulo dourado, como a sala
/// de trofeus (tela 45).
// ponytail: depois da frente BF entrar, trocar por `ui::trophy` (a taca do
// pack, lida sob demanda, com este mesmo padrao quando falta)
fn taca(p: P, f: &Fonts, size: f32) {
    let cor = ui::WARN();
    p.spawn((
        Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.0,
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(size / 2.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(cor.with_alpha(0.16)),
        BorderColor::all(cor.with_alpha(0.6)),
    ))
    .with_children(|c| ui::icon(c, f, "competicoes", cor, size * 0.5));
}

/// Um quadro da linha de baixo: rotulo, valor e a linha de detalhe.
/// No celular os quadros vao de dois em dois.
fn quadro(p: P, f: &Fonts, rotulo: &str, valor: String, detalhe: String, cor: Color) {
    let phone = super::phone();
    p.spawn(Node {
        flex_grow: 1.0,
        flex_basis: if phone { Val::Percent(40.0) } else { px(0) },
        min_width: px(if phone { 0 } else { 140 }),
        padding: UiRect::all(px(if phone { 10 } else { 14 })),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(10)),
        ..super::col(6)
    })
    .insert(BorderColor::all(ui::BORDER()))
    .with_children(|p| {
        txt(p, &f.bold, 12.0, ui::MUTED(), rotulo.to_uppercase());
        txt(p, &f.bold, 17.0, cor, valor);
        if !detalhe.is_empty() {
            txt(p, &f.regular, 13.0, ui::MUTED(), detalhe);
        }
    });
}

/// O modal da competicao encerrada `v`. So "Continuar" (Enter ou Espaco)
/// fecha; "Ver competicao" abre a ficha e fecha junto.
pub fn competition_end_overlay(p: P, g: &Game, f: &Fonts, v: &CompetitionEndView) {
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::BLACK.with_alpha(0.65)),
        GlobalZIndex(20),
        Modal,
        Action::Noop,
    ))
    .with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(if g.phone { 340 } else { 720 }),
                max_width: Val::Percent(96.0),
                max_height: Val::Percent(90.0),
                padding: UiRect::all(px(26)),
                row_gap: px(16),
                overflow: Overflow::clip(),
                ..card_node()
            },
        )
        .insert((Action::Noop, modal_shadow()))
        .with_children(|p| {
            let destaque = if v.user_champion {
                ui::ACCENT()
            } else {
                ui::WARN()
            };
            p.spawn(spaced(16)).with_children(|p| {
                p.spawn(super::col(6)).with_children(|p| {
                    let over = trf!("{} encerrado · temporada {}", v.name, v.season);
                    txt(p, &f.bold, 12.0, destaque, over.to_uppercase());
                    let titulo = if v.user_champion {
                        trf!("Campeão! O {} levou a taça.", v.champion.1)
                    } else {
                        trf!("{} é o campeão", v.champion.1)
                    };
                    let tamanho = if g.phone { 20.0 } else { 26.0 };
                    txt(p, &f.display, tamanho, ui::TEXT(), titulo);
                });
                if !g.phone {
                    taca(p, f, 64.0);
                }
            });
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Stretch,
                row_gap: px(10),
                ..super::row(10)
            })
            .with_children(|p| {
                let tecnico = v
                    .champion_coach
                    .as_ref()
                    .map_or(String::new(), |(_, n)| trf!("técnico {}", n));
                quadro(
                    p,
                    f,
                    tr!("Campeão"),
                    v.champion.1.clone(),
                    tecnico,
                    destaque,
                );
                if let Some((_, n)) = &v.runner_up {
                    quadro(p, f, tr!("Vice"), n.clone(), String::new(), ui::TEXT());
                }
                if let Some((n, clube, gols)) = &v.top_scorer {
                    let d = trf!("{} · {} gols", clube, gols);
                    quadro(p, f, tr!("Artilheiro"), n.clone(), d, ui::TEXT());
                }
                if let Some((_, n, clube)) = &v.best_coach {
                    let d = trf!("{} · melhor aproveitamento", clube);
                    quadro(p, f, tr!("Melhor técnico"), n.clone(), d, ui::TEXT());
                }
            });
            p.spawn(Node {
                justify_content: JustifyContent::End,
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(8),
                ..super::row(10)
            })
            .with_children(|p| {
                let ver = Action::TrophyOpen(v.competition.0);
                button(p, f, Kind::Ghost, tr!("Ver competição"), ver, None);
                let enter = Some((KeyCode::Enter, tr!("Enter")));
                let t = tr!("Continuar");
                button(p, f, Kind::Primary, t, Action::TrophySeen, enter);
            });
        });
    });
}
