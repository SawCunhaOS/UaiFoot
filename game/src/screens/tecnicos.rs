//! Técnicos: o ranking nacional de técnicos com o menu de táticas.

use super::*;
use crate::ui::{Kind, button, col, label, row, txt};
use crate::{Action, Game};
use uaifoot_engine::dto::TacticChangeDto;

pub(super) fn coaches(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    title_mono(p, f, tr!("Técnicos — ranking nacional"));
    label(
        p,
        f,
        tr!("Atualizado no início de cada mês pelos resultados e pela reputação."),
    );
    filter_box(p, g, f, tr!("Filtrar por técnico ou clube"));
    let club_name = |x: &crate::career::CoachRow| {
        x.club
            .as_ref()
            .map_or(tr!("Sem clube"), |c| &c.1)
            .to_owned()
    };
    let mut list: Vec<_> = c
        .coaches()
        .into_iter()
        .filter(|x| passes(g, &[&x.name, &club_name(x)]))
        .collect();
    sort_rows(g, &mut list, |x, col| match col {
        // sem posicao (0) vai para o fim
        0 => num(if x.pos == 0 { u32::MAX } else { x.pos }),
        1 => num(x.var),
        2 => text(&x.name),
        3 => text(&club_name(x)),
        4 => num(x.rep),
        _ => num(x.salary),
    });
    // N8 da 14D (tela 218): no celular, um cartão por técnico; a tabela de
    // seis colunas quebrava cada linha em quatro soltas
    let mut wrap = if g.phone {
        p.spawn(Node {
            width: Val::Percent(100.0),
            ..col(8)
        })
    } else {
        sized_card(p, card_node())
    };
    wrap.with_children(|p| {
        let head = [
            ("#", 34.0, true),
            ("Δ", 34.0, true),
            (tr!("Técnico"), 0.0, true),
            (tr!("Clube"), 220.0, true),
            (tr!("Rep."), 54.0, true),
            (tr!("Salário"), 120.0, true),
        ];
        sort_head(p, g, f, standing_node(), &head);
        // E20 (tela 18): sem filtro nem ordem, os 5 primeiros, "··· N técnicos"
        // e o seu entorno (2 acima e 2 abaixo); o resto pelo filtro
        let mine = list.iter().position(|x| x.me);
        let gap = match mine {
            Some(i) if g.sort.is_none() && g.filter.trim().is_empty() && i > 7 => Some((5, i - 2)),
            _ => None,
        };
        let hidden = gap.map_or(0, |(a, b)| b - a);
        let around = mine.map_or(0, |i| i + 3);
        for (i, x) in list.into_iter().enumerate() {
            if let Some((a, b)) = gap {
                if i == a {
                    coach_gap(p, f, hidden);
                }
                if (a..b).contains(&i) || i >= around {
                    continue;
                }
            }
            if g.phone {
                phone_card(p, f, &x);
                continue;
            }
            let bg = if x.me {
                ui::ACCENT().with_alpha(0.13)
            } else {
                Color::NONE
            };
            p.spawn((standing_node(), BackgroundColor(bg)))
                .with_children(|p| {
                    let pos = if x.pos == 0 {
                        "—".into()
                    } else {
                        x.pos.to_string()
                    };
                    let delta = match x.var {
                        0 => "-".into(),
                        v => format!("{v:+}"),
                    };
                    for (t, w) in [(pos, 34.0), (delta, 34.0)] {
                        p.spawn(cell(w))
                            .with_children(|p| txt(p, &f.regular, 14.0, ui::TEXT(), t));
                    }
                    p.spawn(cell(0.0)).with_children(|p| {
                        browse::small_link(p, f, &x.name, Action::OpenCoach(x.id));
                    });
                    p.spawn(cell(220.0)).with_children(|p| match &x.club {
                        Some((id, n)) => browse::small_link(p, f, n, Action::OpenClub(*id)),
                        None => label(p, f, tr!("Sem clube")),
                    });
                    let rep = if x.rep == 0 {
                        "—".into()
                    } else {
                        ui::decimal(x.rep, 3, 1)
                    };
                    let sal = if x.salary == 0 {
                        "—".into()
                    } else {
                        ui::money(x.salary)
                    };
                    for (t, w) in [(rep, 54.0), (sal, 120.0)] {
                        p.spawn(cell(w))
                            .with_children(|p| txt(p, &f.regular, 14.0, ui::TEXT(), t));
                    }
                });
        }
    });
}

/// O menu "···" da Tatica (E26): exportar, importar e o rodizio, abaixo do
/// botao, alinhado a direita. Esc ou um item fecha.
pub(super) fn tactic_menu(p: P, f: &Fonts, others: &[String], compact: bool) {
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(100.0),
            right: px(0),
            width: px(260),
            margin: UiRect::top(px(6)),
            padding: UiRect::all(px(6)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..col(2)
        },
        BackgroundColor(ui::SUBTLE()),
        BorderColor::all(ui::BORDER()),
        GlobalZIndex(25),
        Modal,
        modal_shadow(),
    ))
    .with_children(|p| {
        let r = Some((KeyCode::KeyR, "R"));
        for (t, a, k) in [
            (tr!("Exportar tática"), Action::ExportTactic, None),
            (tr!("Importar tática"), Action::ImportTactic, None),
            (tr!("Sugestão de rodízio"), Action::Rotation, r),
        ] {
            let mut e = p.spawn((
                Node {
                    padding: UiRect::axes(px(12), px(9)),
                    border_radius: BorderRadius::all(px(6)),
                    ..spaced(12)
                },
                BackgroundColor(Color::NONE),
                ui::BtnStyle {
                    idle: Color::NONE,
                    hover: ui::ELEVATED(),
                },
                bevy::picking::hover::Hovered::default(),
                a,
            ));
            if let Some((code, _)) = k {
                e.insert(crate::Hotkey(code));
            }
            e.with_children(|p| {
                txt(p, &f.regular, 14.0, ui::TEXT(), t);
                if let Some((_, hint)) = k {
                    ui::kbd(p, f, hint);
                }
            });
        }
        // B7: as formações que não cabem à vista
        if !others.is_empty() {
            txt(p, &f.regular, 12.0, ui::MUTED(), tr!("Outras formações"));
            let items: Vec<(&str, Action, bool)> = others
                .iter()
                .map(|x| {
                    let a = Action::Tactic(TacticChangeDto::Formacao {
                        formation_id: x.clone(),
                    });
                    (x.as_str(), a, false)
                })
                .collect();
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(6),
                ..row(6)
            })
            .with_children(|p| {
                for (t, a, _) in items {
                    button(p, f, Kind::Chip, t, a, None);
                }
            });
        }
        // no compacto, "Escalar melhores" também vem no menu
        if compact {
            button(
                p,
                f,
                Kind::Secondary,
                tr!("Escalar melhores"),
                Action::AutoLineup,
                None,
            );
        }
        // Esc fecha sem escolher
        p.spawn((
            Node {
                display: Display::None,
                ..default()
            },
            crate::Hotkey(KeyCode::Escape),
            Action::TacticMenu,
        ));
    });
}

/// A linha "··· N técnicos" entre o topo do ranking e o seu entorno.
fn coach_gap(p: P, f: &Fonts, hidden: usize) {
    p.spawn((standing_node(), BackgroundColor(ui::SURFACE())))
        .with_children(|p| {
            p.spawn(cell(68.0))
                .with_children(|p| txt(p, &f.bold, 14.0, ui::MUTED(), "···"));
            p.spawn(cell(0.0)).with_children(|p| {
                let t = trf!("{} técnicos · filtre ou ordene para ver todos", hidden);
                txt(p, &f.regular, 13.0, ui::MUTED(), t);
            });
        });
}

/// 218: o técnico no celular, como o cartão do Elenco (E7): posição, iniciais,
/// nome com o clube embaixo e a reputação à direita; o cartão abre a ficha.
fn phone_card(p: P, f: &Fonts, x: &crate::career::CoachRow) {
    let me = x.me;
    sized_card(
        p,
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::all(px(12)),
            align_items: AlignItems::Center,
            column_gap: px(12),
            flex_direction: FlexDirection::Row,
            ..card_node()
        },
    )
    .insert((
        ui::BtnStyle {
            idle: if me {
                ui::ACCENT().with_alpha(0.13)
            } else {
                ui::SURFACE()
            },
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        Action::OpenCoach(x.id),
    ))
    .with_children(|p| {
        let pos = if x.pos == 0 {
            "—".into()
        } else {
            x.pos.to_string()
        };
        p.spawn(Node {
            width: px(30),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|p| txt(p, &f.bold, 15.0, ui::ACCENT(), pos));
        p.spawn((
            Node {
                width: px(30),
                height: px(30),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px(15)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(ui::ELEVATED()),
        ))
        .with_children(|p| txt(p, &f.bold, 11.0, ui::MUTED(), ui::initials(&x.name, 2)));
        p.spawn(Node {
            flex_grow: 1.0,
            min_width: px(0),
            ..col(2)
        })
        .with_children(|p| {
            txt(p, &f.bold, 15.0, ui::TEXT(), x.name.clone());
            let club = x.club.as_ref().map_or(tr!("Sem clube"), |c| &c.1);
            txt(p, &f.regular, 13.0, ui::MUTED(), club.to_owned());
        });
        let rep = if x.rep == 0 {
            "—".into()
        } else {
            ui::decimal(x.rep, 3, 1)
        };
        p.spawn(Node {
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|p| txt(p, &f.bold, 16.0, ui::TEXT(), rep));
    });
}
