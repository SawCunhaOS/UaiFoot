//! Tática (telas 08, 47, 53, 53b, 63 e 63b): o campo à esquerda e, à direita,
//! a postura, os estilos, as funções-chave e as tabelas de titulares e
//! reservas (no compacto, em abas Titulares · Reservas · Funções). No celular
//! só o campo; escolher um titular abre a folha "Trocar X" com os reservas.
//!
//! Formação, postura e estilos usam os mesmos componentes da aba Tática da
//! gaveta ao vivo ([`formation_bar`], [`posture_bar`], [`styles_bar`]).

use crate::career::Shown;
use uaifoot_engine::dto::{
    BlockReasonDto, PlayStyleDto, PostureDto, RoleDto, StanceDto, TacticChangeDto,
    TacticsBoardView, TacticsPanelDto, TacticsPlayerDto, TacticsStarterDto,
};

use super::*;
use super::{P, card_node, condition_tone, lineup, pill, sized_card, tactic_menu};
use crate::ui::{self, Fonts, Kind, button, col, label, overline, row, strong, txt};
use crate::{Action, Game};
use uaifoot_engine::Posture;

/// Quantas formações ficam à vista; as outras vão para o menu "···" (B7).
pub const SHOWN_FORMATIONS: usize = 4;

/// O seletor de formação: as primeiras à vista num segmentado e, com mais,
/// o "···" que abre o menu com as outras (telas 08, 53 e 38).
pub fn formation_bar(
    p: P,
    f: &Fonts,
    formations: &[String],
    current: &str,
    shown: usize,
    act: &dyn Fn(String) -> Action,
) {
    // a escolhida fica sempre à vista, mesmo quando é uma das "outras"
    let mut vis: Vec<&String> = formations.iter().take(shown).collect();
    if let Some(cur) = formations.iter().find(|x| *x == current)
        && !vis.contains(&cur)
    {
        vis.pop();
        vis.push(cur);
    }
    let items: Vec<(&str, Action, bool)> = vis
        .iter()
        .map(|x| (x.as_str(), act((*x).clone()), *x == current))
        .collect();
    ui::segmented(p, f, &items);
}

/// A postura num segmentado, igual no pré-jogo e na gaveta ao vivo.
pub fn posture_bar(p: P, f: &Fonts, current: PostureDto, act: &dyn Fn(PostureDto) -> Action) {
    let items: Vec<(&str, Action, bool)> = postures()
        .iter()
        .map(|(_, dto, name)| (*name, act(*dto), *dto == current))
        .collect();
    // no celular as 5 posturas não cabem num segmentado de 360 px: chips
    // que quebram a linha
    if super::phone() {
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(6),
            ..row(6)
        })
        .with_children(|p| {
            for (t, a, on) in items {
                let k = if on { Kind::ChipOn } else { Kind::Chip };
                button(p, f, k, t, a, None);
            }
        });
        return;
    }
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        ..row(6)
    })
    .with_children(|p| ui::segmented(p, f, &items));
}

/// Os estilos: chips liga/desliga com o ✓ (D9), iguais no pré-jogo e ao vivo.
pub fn styles_bar(
    p: P,
    f: &Fonts,
    active: &[PlayStyleDto],
    act: &dyn Fn(PlayStyleDto, bool) -> Action,
) {
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(6)
    })
    .with_children(|p| {
        for (st, name) in styles() {
            let on = active.contains(&st);
            ui::toggle_chip(p, f, name, on, act(st, on));
        }
    });
}

/// As funções-chave na camisa, na ordem do protótipo (C F P E).
fn roles_of(panel: &TacticsPanelDto, id: u32) -> Vec<&'static str> {
    let mut r = Vec::new();
    if panel.captain_id == id {
        r.push("C");
    }
    if panel.free_kick_taker_id == Some(id) {
        r.push("F");
    }
    if panel.penalty_order.first() == Some(&id) {
        r.push("P");
    }
    if panel.corner_taker_id == Some(id) {
        r.push("E");
    }
    r
}

pub(super) fn tactics(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let Some(t) = &c.tactics().shown() else {
        return crate::erros::view_falhou(p, f);
    };
    let Some(panel) = &t.panel else {
        label(p, f, tr!("Sem clube, sem tática."));
        return;
    };
    let kit = c
        .my_club()
        .map_or(ui::ACCENT(), |id| c.shirt_on_grass(id.0));
    let short = |id: u32| {
        t.players
            .iter()
            .find(|p| p.id == id)
            .map_or_else(String::new, |p| {
                format!("{} ({})", p.name, crate::i18n::td(&p.pos))
            })
    };
    header(p, g, f, t, panel, &short);
    let starters: Vec<_> = t.players.iter().filter(|p| p.slot.is_some()).collect();
    let picked_starter = g
        .tactic_pick
        .and_then(|id| starters.iter().find(|p| p.id == id).copied());
    p.spawn(Node {
        width: Val::Percent(100.0),
        align_items: AlignItems::Start,
        flex_wrap: if g.phone {
            FlexWrap::Wrap
        } else {
            FlexWrap::NoWrap
        },
        ..row(18)
    })
    .with_children(|p| {
        let look = if g.phone {
            lineup::Look::phone(480.0)
        } else if g.compact {
            lineup::Look::for_height(470.0)
        } else {
            lineup::Look::for_height(680.0)
        };
        let pad: u8 = if g.phone { 8 } else { 14 };
        sized_card(
            p,
            Node {
                padding: UiRect::all(px(pad)),
                row_gap: px(8),
                flex_shrink: 0.0,
                width: px(look.height * 470.0 / 680.0 + 2.0 * f32::from(pad) + 2.0),
                max_width: Val::Percent(100.0),
                ..card_node()
            },
        )
        .with_children(|p| {
            // item 10: o escudo do clube no canto do seu lado (o de baixo)
            p.spawn(Node::default()).with_children(|p| {
                lineup::pitch(
                    p,
                    f,
                    &starters,
                    &t.grid,
                    kit,
                    look,
                    g.tactic_pick,
                    &|id| Action::TacticPick(id),
                    &|pl| lineup::Mark {
                        yellow: pl.hanging,
                        roles: roles_of(panel, pl.id),
                        fit: lineup::fit_of(pl, &t.problems),
                        ..default()
                    },
                    &[],
                );
                if let Some(id) = c.my_club() {
                    let nome = c.home().club.map(|k| k.name).unwrap_or_default();
                    p.spawn(Node {
                        position_type: PositionType::Absolute,
                        left: px(8),
                        bottom: px(8),
                        ..default()
                    })
                    .with_children(|p| {
                        ui::crest(p, f, &nome, Some(id.0), &c.club_colors(id.0), 30.0);
                    });
                }
            });
            if !g.compact {
                legend(p, f);
            }
        });
        if g.phone {
            phone_below(p, f, t, panel, picked_starter);
            return;
        }
        p.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(0),
            ..col(14)
        })
        .with_children(|p| {
            if g.compact {
                compact_panel(p, g, f, t, panel, picked_starter, &short);
            } else {
                wide_panel(p, g, f, t, panel, picked_starter, &short);
            }
        });
    });
}

/// Título, força por setor com o primeiro problema, e à direita formação,
/// "Escalar melhores" e o menu "···".
fn header(
    p: P,
    g: &Game,
    f: &Fonts,
    t: &TacticsBoardView,
    panel: &TacticsPanelDto,
    short: &dyn Fn(u32) -> String,
) {
    p.spawn(Node {
        width: Val::Percent(100.0),
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::End,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(10),
        ..row(12)
    })
    .with_children(|p| {
        p.spawn(col(4)).with_children(|p| {
            if !g.phone {
                ui::heading(p, f, tr!("Tática"));
            }
            if !g.compact {
                let s = &panel.strength;
                let mut line = trf!(
                    "Força {} · defesa {} · meio {} · ataque {}",
                    s.overall,
                    s.defense,
                    s.midfield,
                    s.attack
                );
                if let Some(pr) = t.problems.first() {
                    line.push_str(" · ");
                    line.push_str(&lineup::problem_text(pr, short));
                }
                label(p, f, line);
            }
        });
        p.spawn(Node {
            align_items: AlignItems::Center,
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(6),
            ..row(10)
        })
        .with_children(|p| {
            let shown = if g.compact { 3 } else { SHOWN_FORMATIONS };
            formation_bar(p, f, &panel.formations, &panel.formation_id, shown, &|id| {
                Action::Tactic(TacticChangeDto::Formacao { formation_id: id })
            });
            if !g.compact {
                button(
                    p,
                    f,
                    Kind::Secondary,
                    tr!("Escalar melhores"),
                    Action::AutoLineup,
                    None,
                );
            }
            // E26: o raro (exportar, importar, rodízio, outras formações) no "···"
            p.spawn(Node::default()).with_children(|p| {
                let kind = if g.tactic_menu {
                    Kind::ChipOn
                } else {
                    Kind::Secondary
                };
                button(p, f, kind, "···", Action::TacticMenu, None);
                if g.tactic_menu {
                    let others: Vec<String> = panel
                        .formations
                        .iter()
                        .filter(|x| **x != panel.formation_id)
                        .skip(if g.compact { 2 } else { SHOWN_FORMATIONS - 1 })
                        .cloned()
                        .collect();
                    tactic_menu(p, f, &others, g.compact);
                }
            });
        });
    });
}

/// A legenda do campo (tela 08): o que é a linha sob o nome e as marcas.
fn legend(p: P, f: &Fonts) {
    p.spawn(Node {
        width: Val::Percent(100.0),
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Center,
        column_gap: px(5),
        ..default()
    })
    .with_children(|p| {
        let t =
            tr!("92% · 74 = condição · força · C capitão · F faltas · P pênaltis · E escanteios ·");
        txt(p, &f.regular, 12.0, ui::MUTED(), t);
        lineup::card_mark(p);
        txt(p, &f.regular, 12.0, ui::MUTED(), tr!("pendurado · + lesão"));
    });
}

/// Um cartão com o rótulo à esquerda e o conteúdo ao lado (Postura).
fn inline_card(p: P, f: &Fonts, title: &str, body: impl FnOnce(P)) {
    sized_card(
        p,
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(8),
            column_gap: px(16),
            padding: UiRect::axes(px(16), px(12)),
            ..card_node()
        },
    )
    .with_children(|p| {
        txt(p, &f.bold, 12.0, ui::MUTED(), title.to_uppercase());
        body(p);
    });
}

/// 08: Postura, Estilos, Funções-chave, Titulares e Reservas.
fn wide_panel(
    p: P,
    g: &Game,
    f: &Fonts,
    t: &TacticsBoardView,
    panel: &TacticsPanelDto,
    picked: Option<&TacticsPlayerDto>,
    short: &dyn Fn(u32) -> String,
) {
    inline_card(p, f, tr!("Postura"), |p| {
        posture_bar(p, f, panel.posture, &|posture| {
            Action::Tactic(TacticChangeDto::Postura { posture })
        });
    });
    inline_card(p, f, tr!("Estilos"), |p| {
        styles_bar(p, f, &panel.styles, &|style, on| {
            Action::Tactic(TacticChangeDto::Estilo { style, active: !on })
        });
    });
    functions_card(p, f, t, panel);
    lineup::problems_card(p, f, &t.problems, short);
    lineup::suggestion_card(p, f, &t.suggestions, short, &|s| {
        Action::SwapLineup(s.out, s.inn, s.moved)
    });
    sized_card(p, card_node()).with_children(|p| {
        players_table(p, g, f, t, panel, true, picked);
        players_table(p, g, f, t, panel, false, picked);
    });
    // a função e as instruções do titular escolhido, depois das tabelas
    if let Some(st) = picked.and_then(|pl| panel.starters.iter().find(|s| s.player_id == pl.id)) {
        sized_card(p, card_node()).with_children(|p| {
            starter_orders(p, f, st, &short(st.player_id), &panel.mark_targets);
        });
    }
}

/// 53: as abas Titulares · Reservas · Funções. Com um titular escolhido no
/// campo, a aba vai para os reservas ("Dassu (MC) escolhido no campo").
fn compact_panel(
    p: P,
    g: &Game,
    f: &Fonts,
    t: &TacticsBoardView,
    panel: &TacticsPanelDto,
    picked: Option<&TacticsPlayerDto>,
    short: &dyn Fn(u32) -> String,
) {
    let tab = if picked.is_some() && g.tactic_tab == 0 {
        1
    } else {
        g.tactic_tab
    };
    sized_card(p, card_node()).with_children(|p| {
        let tabs = [
            (tr!("Titulares"), Action::TacticTab(0), tab == 0),
            (tr!("Reservas"), Action::TacticTab(1), tab == 1),
            (tr!("Funções"), Action::TacticTab(2), tab == 2),
        ];
        ui::tabs(p, f, &tabs);
        match tab {
            1 => {
                if let Some(pl) = picked {
                    let pos = pl.slot.as_ref().map_or(pl.pos.as_str(), |s| s.pos.as_str());
                    let first = pl.name.split_whitespace().next().unwrap_or_default();
                    label(
                        p,
                        f,
                        trf!(
                            "{} ({}) escolhido no campo: clique num reserva para trocar.",
                            first,
                            crate::i18n::td(pos)
                        ),
                    );
                }
                players_table(p, g, f, t, panel, false, picked);
            }
            2 => {
                inline_card(p, f, tr!("Postura"), |p| {
                    posture_bar(p, f, panel.posture, &|posture| {
                        Action::Tactic(TacticChangeDto::Postura { posture })
                    });
                });
                styles_bar(p, f, &panel.styles, &|style, on| {
                    Action::Tactic(TacticChangeDto::Estilo { style, active: !on })
                });
                functions_card(p, f, t, panel);
                button(
                    p,
                    f,
                    Kind::Secondary,
                    tr!("Escalar melhores"),
                    Action::AutoLineup,
                    None,
                );
            }
            _ => {
                players_table(p, g, f, t, panel, true, picked);
                lineup::problems_card(p, f, &t.problems, short);
            }
        }
    });
}

/// 63: abaixo do campo, a formação e a postura; com um titular escolhido, a
/// folha "Trocar X (MC)" com os reservas e "Entrar".
fn phone_below(
    p: P,
    f: &Fonts,
    t: &TacticsBoardView,
    panel: &TacticsPanelDto,
    picked: Option<&TacticsPlayerDto>,
) {
    if let Some(pl) = picked {
        let pos = pl.slot.as_ref().map_or(pl.pos.as_str(), |s| s.pos.as_str());
        super::overlay(p)
            .insert(Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::End,
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .insert(BackgroundColor(Color::NONE))
            .with_children(|p| {
                p.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::all(px(14)),
                        border: UiRect::top(px(1)),
                        border_radius: BorderRadius::top(px(16)),
                        max_height: Val::Percent(55.0),
                        overflow: Overflow::clip_y(),
                        ..col(8)
                    },
                    BackgroundColor(ui::SURFACE()),
                    BorderColor::all(ui::BORDER()),
                    super::modal_shadow(),
                    Action::Noop,
                ))
                .with_children(|p| {
                    p.spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..row(8)
                    })
                    .with_children(|p| {
                        let first = pl.name.split_whitespace().next().unwrap_or_default();
                        let head = trf!("Trocar {} ({})", first, crate::i18n::td(pos));
                        txt(p, &f.bold, 16.0, ui::TEXT(), head);
                        let cond = trf!("cond. {}%", pl.condition);
                        txt(p, &f.regular, 13.0, condition_tone(pl.condition), cond);
                    });
                    for r in bench_for(t, pos).into_iter().take(6) {
                        p.spawn(Node {
                            width: Val::Percent(100.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            ..row(10)
                        })
                        .with_children(|p| {
                            p.spawn(Node {
                                align_items: AlignItems::Center,
                                ..row(10)
                            })
                            .with_children(|p| {
                                pos_pill(p, f, &r.pos);
                                txt(p, &f.bold, 15.0, ui::TEXT(), r.name.clone());
                            });
                            p.spawn(Node {
                                align_items: AlignItems::Center,
                                ..row(10)
                            })
                            .with_children(|p| {
                                super::badge(p, f, r.strength);
                                let a = Action::TacticPick(r.id);
                                button(p, f, Kind::Secondary, tr!("Entrar"), a, None);
                            });
                        });
                    }
                    // Esc (ou o clique no titular de novo) fecha a folha
                    let esc = Some((KeyCode::Escape, tr!("Esc")));
                    button(
                        p,
                        f,
                        Kind::Ghost,
                        tr!("Cancelar"),
                        Action::TacticPick(pl.id),
                        esc,
                    );
                });
            });
        return;
    }
    sized_card(
        p,
        Node {
            width: Val::Percent(100.0),
            ..card_node()
        },
    )
    .with_children(|p| {
        posture_bar(p, f, panel.posture, &|posture| {
            Action::Tactic(TacticChangeDto::Postura { posture })
        });
        button(
            p,
            f,
            Kind::Secondary,
            tr!("Escalar melhores"),
            Action::AutoLineup,
            None,
        );
        label(p, f, tr!("Toque num titular para trocar."));
    });
}

/// Os reservas aptos, os que jogam na `pos` primeiro, depois pela força.
fn bench_for<'a>(t: &'a TacticsBoardView, pos: &str) -> Vec<&'a TacticsPlayerDto> {
    let mut v: Vec<_> = t
        .players
        .iter()
        .filter(|p| p.slot.is_none() && p.block.is_none())
        .collect();
    v.sort_by_key(|p| (p.pos != pos, std::cmp::Reverse(p.strength)));
    v
}

/// O selo da posição (GOL âmbar, defesa azul, meio verde, ataque vermelho).
fn pos_pill(p: P, f: &Fonts, pos: &str) {
    let color = match pos {
        "GOL" => ui::WARN(),
        "ZAG" | "LD" | "LE" | "ADD" | "ADE" | "LIB" => ui::INFO(),
        "VOL" | "MC" | "MD" | "ME" | "MEI" | "MO" => ui::ACCENT(),
        _ => ui::DANGER(),
    };
    p.spawn(Node {
        width: px(44),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|p| pill(p, f, crate::i18n::td(pos).to_owned(), color));
}

/// Funções-chave (tela 08): capitão, faltas e escanteios com a seta para o
/// próximo titular, e os três primeiros da ordem dos pênaltis.
fn functions_card(p: P, f: &Fonts, t: &TacticsBoardView, panel: &TacticsPanelDto) {
    let starters: Vec<u32> = panel.starters.iter().map(|s| s.player_id).collect();
    let name = |id: u32| {
        t.players
            .iter()
            .find(|p| p.id == id)
            .map_or("—".to_owned(), |p| {
                p.name
                    .split_whitespace()
                    .next()
                    .unwrap_or_default()
                    .to_owned()
            })
    };
    sized_card(p, card_node()).with_children(|p| {
        txt(
            p,
            &f.bold,
            12.0,
            ui::MUTED(),
            tr!("Funções-chave").to_uppercase(),
        );
        p.spawn(Node {
            width: Val::Percent(100.0),
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(6),
            ..row(18)
        })
        .with_children(|p| {
            key_role(
                p,
                f,
                tr!("Capitão"),
                Some(panel.captain_id),
                &starters,
                &name,
                &|id| Action::Tactic(TacticChangeDto::Capitao { player_id: id }),
            );
            key_role(
                p,
                f,
                tr!("Faltas"),
                panel.free_kick_taker_id,
                &starters,
                &name,
                &|id| {
                    Action::Tactic(TacticChangeDto::Falta {
                        player_id: Some(id),
                    })
                },
            );
            key_role(
                p,
                f,
                tr!("Escanteios"),
                panel.corner_taker_id,
                &starters,
                &name,
                &|id| {
                    Action::Tactic(TacticChangeDto::Escanteio {
                        player_id: Some(id),
                    })
                },
            );
        });
        penalty_order(p, f, &panel.penalty_order, &name);
    });
}

/// A tabela de titulares (POS · nome · força · condição) ou de reservas;
/// a linha escolhida no campo fica com a borda verde e o clique troca.
fn players_table(
    p: P,
    g: &Game,
    f: &Fonts,
    t: &TacticsBoardView,
    panel: &TacticsPanelDto,
    starters: bool,
    picked: Option<&TacticsPlayerDto>,
) {
    let head = if starters {
        tr!("Titulares").to_uppercase()
    } else {
        match picked {
            Some(pl) if !g.compact => {
                let n = pl.name.split_whitespace().next().unwrap_or_default();
                trf!("Reservas · clique para trocar com {}", n).to_uppercase()
            }
            Some(pl) => {
                let pos = pl.slot.as_ref().map_or(pl.pos.as_str(), |s| s.pos.as_str());
                trf!("Reservas para {}", crate::i18n::td(pos)).to_uppercase()
            }
            None => tr!("Reservas").to_uppercase(),
        }
    };
    let row_node = || Node {
        width: Val::Percent(100.0),
        padding: UiRect::axes(px(10), px(6)),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(8)),
        align_items: AlignItems::Center,
        ..row(10)
    };
    p.spawn(row_node()).with_children(|p| {
        cell_txt(p, f, 44.0, tr!("Pos").to_uppercase());
        p.spawn(Node {
            flex_grow: 1.0,
            ..default()
        })
        .with_children(|p| txt(p, &f.bold, 12.0, ui::MUTED(), head));
        cell_txt(p, f, 50.0, tr!("Força").to_uppercase());
        cell_txt(p, f, 90.0, tr!("Cond.").to_uppercase());
    });
    let list: Vec<&TacticsPlayerDto> = if starters {
        t.players.iter().filter(|p| p.slot.is_some()).collect()
    } else {
        let pos = picked
            .and_then(|pl| pl.slot.as_ref().map(|s| s.pos.clone()))
            .unwrap_or_default();
        let mut v = bench_for(t, &pos);
        v.extend(
            t.players
                .iter()
                .filter(|p| p.slot.is_none() && p.block.is_some()),
        );
        v
    };
    for pl in list {
        let on = g.tactic_pick == Some(pl.id);
        let bg = if on {
            ui::ACCENT().with_alpha(0.10)
        } else {
            Color::NONE
        };
        p.spawn((
            row_node(),
            BackgroundColor(bg),
            BorderColor::all(if on { ui::ACCENT() } else { Color::NONE }),
            ui::BtnStyle {
                idle: bg,
                hover: ui::ELEVATED(),
            },
            bevy::picking::hover::Hovered::default(),
            Action::TacticPick(pl.id),
        ))
        .with_children(|p| {
            let pos = pl.slot.as_ref().map_or(pl.pos.as_str(), |s| s.pos.as_str());
            pos_pill(p, f, pos);
            p.spawn(Node {
                flex_grow: 1.0,
                min_width: px(0),
                align_items: AlignItems::Center,
                ..row(6)
            })
            .with_children(|p| {
                let hurt = matches!(pl.block, Some(BlockReasonDto::Lesionado { .. }));
                let color = if hurt { ui::DANGER() } else { ui::TEXT() };
                txt(p, &f.bold, 14.0, color, pl.name.clone());
                for r in roles_of(panel, pl.id) {
                    lineup_role(p, f, r);
                }
                if pl.hanging {
                    lineup::card_mark(p);
                }
                if let Some(b) = &pl.block {
                    let t = match b {
                        BlockReasonDto::Lesionado { .. } => tr!("lesionado"),
                        BlockReasonDto::Suspenso { .. } => tr!("suspenso"),
                        BlockReasonDto::Convocado => tr!("convocado"),
                        BlockReasonDto::ForaDoClube => tr!("fora do clube"),
                    };
                    pill(p, f, t, ui::DANGER());
                }
            });
            p.spawn(Node {
                width: px(50),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|p| super::badge(p, f, pl.strength));
            p.spawn(Node {
                width: px(90),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                ..row(6)
            })
            .with_children(|p| {
                let tone = condition_tone(pl.condition);
                p.spawn(Node {
                    width: px(40),
                    ..default()
                })
                .with_children(|p| ui::meter(p, pl.condition, tone));
                txt(p, &f.bold, 12.0, tone, format!("{}%", pl.condition));
            });
        });
    }
}

/// O círculo da função (C, F, P, E) ao lado do nome na tabela.
fn lineup_role(p: P, f: &Fonts, r: &str) {
    let color = if r == "C" { ui::WARN() } else { ui::INFO() };
    p.spawn((
        Node {
            width: px(18),
            height: px(18),
            border_radius: BorderRadius::all(px(9)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(color),
    ))
    .with_children(|p| txt(p, &f.bold, 12.0, ui::ink_on(color), r.to_owned()));
}

fn cell_txt(p: P, f: &Fonts, w: f32, s: String) {
    p.spawn(Node {
        width: px(w),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|p| txt(p, &f.bold, 12.0, ui::MUTED(), s));
}

fn styles() -> [(PlayStyleDto, &'static str); 8] {
    [
        (PlayStyleDto::MarcacaoAlta, tr!("Marcação alta")),
        (PlayStyleDto::MarcacaoMedia, tr!("Marcação média")),
        (PlayStyleDto::MarcacaoBaixa, tr!("Marcação baixa")),
        (PlayStyleDto::ToqueCurto, tr!("Toque curto")),
        (PlayStyleDto::BolaLonga, tr!("Bola longa")),
        (PlayStyleDto::ContraAtaque, tr!("Contra-ataque")),
        (PlayStyleDto::AtacarPeloMeio, tr!("Pelo meio")),
        (PlayStyleDto::AtacarPelasLaterais, tr!("Pelas laterais")),
    ]
}

pub(super) fn postures() -> [(Posture, PostureDto, &'static str); 5] {
    [
        (Posture::Retranca, PostureDto::Retranca, tr!("Retranca")),
        (Posture::Defensiva, PostureDto::Defensiva, tr!("Defensiva")),
        (
            Posture::Equilibrada,
            PostureDto::Equilibrada,
            tr!("Equilibrada"),
        ),
        (Posture::Ofensiva, PostureDto::Ofensiva, tr!("Ofensiva")),
        (
            Posture::TudoAoAtaque,
            PostureDto::TudoAoAtaque,
            tr!("Tudo ao ataque"),
        ),
    ]
}

pub(super) fn chips<T: Clone>(
    p: P,
    f: &Fonts,
    items: &[(T, &str, bool)],
    act: impl Fn(T, bool) -> Action,
) {
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(6)
    })
    .with_children(|p| {
        for (v, name, on) in items {
            let kind = if *on { Kind::ChipOn } else { Kind::Chip };
            button(p, f, kind, name, act(v.clone(), *on), None);
        }
    });
}

/// Opcoes liga/desliga (varias ao mesmo tempo), com o chip de ✓ (D9). Para
/// escolher uma entre varias fica o [`chips`].
pub(super) fn toggles<T: Clone>(
    p: P,
    f: &Fonts,
    items: &[(T, &str, bool)],
    act: impl Fn(T, bool) -> Action,
) {
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(6)
    })
    .with_children(|p| {
        for (v, name, on) in items {
            ui::toggle_chip(p, f, name, *on, act(v.clone(), *on));
        }
    });
}

fn roles() -> [(RoleDto, &'static str); 4] {
    [
        (RoleDto::Padrao, tr!("Padrão")),
        (RoleDto::Marcador, tr!("Marcador")),
        (RoleDto::Armador, tr!("Armador")),
        (RoleDto::Finalizador, tr!("Finalizador")),
    ]
}

fn stances() -> [(Option<StanceDto>, &'static str); 3] {
    [
        (None, tr!("Livre")),
        (Some(StanceDto::SubirAoAtaque), tr!("Subir ao ataque")),
        (Some(StanceDto::FicarNaDefesa), tr!("Ficar na defesa")),
    ]
}

/// Funcao e instrucoes do titular escolhido no campo (FR-16).
fn starter_orders(
    p: P,
    f: &Fonts,
    st: &TacticsStarterDto,
    name: &str,
    targets: &[uaifoot_engine::dto::MarkTargetDto],
) {
    let id = st.player_id;
    p.spawn((
        Node {
            padding: UiRect::all(px(10)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..col(8)
        },
        BorderColor::all(ui::WARN().with_alpha(0.6)),
    ))
    .with_children(|p| {
        overline(p, f, tr!("Jogador escolhido"));
        strong(p, f, name.to_owned());
        label(p, f, tr!("Função"));
        let roles: Vec<_> = roles()
            .iter()
            .map(|(r, n)| (*r, *n, st.role == *r))
            .collect();
        chips(p, f, &roles, |role, _| {
            Action::Tactic(TacticChangeDto::Funcao {
                player_id: id,
                role,
            })
        });
        label(p, f, tr!("Postura individual"));
        let stances: Vec<_> = stances()
            .iter()
            .map(|(s, n)| (*s, *n, st.stance == *s))
            .collect();
        let mark_id = st.mark_id;
        chips(p, f, &stances, |stance, _| {
            Action::Tactic(TacticChangeDto::Instrucoes {
                player_id: id,
                stance,
                mark_id,
            })
        });
        label(p, f, tr!("Marcar um adversário"));
        if targets.is_empty() {
            label(p, f, tr!("Sem próximo adversário definido."));
        }
        let mut marks = vec![(None, tr!("Ninguém").to_owned(), st.mark_id.is_none())];
        // ponytail: os 8 primeiros do adversário; a lista toda não cabe no painel
        marks.extend(targets.iter().take(8).map(|t| {
            (
                Some(t.id),
                format!("{} {}", crate::i18n::td(&t.pos), t.name),
                st.mark_id == Some(t.id),
            )
        }));
        let marks: Vec<_> = marks
            .iter()
            .map(|(v, n, on)| (*v, n.as_str(), *on))
            .collect();
        let stance = st.stance;
        chips(p, f, &marks, |mark_id, _| {
            Action::Tactic(TacticChangeDto::Instrucoes {
                player_id: id,
                stance,
                mark_id,
            })
        });
        label(p, f, tr!("Clique em outro jogador para trocar os dois."));
    });
}

/// A ordem dos cobradores de penalti (tela 08): "Pênaltis ① Canto ② Mivel
/// ③ Dassu"; clicar num cobrador o sobe uma posicao na ordem.
fn penalty_order(p: P, f: &Fonts, order: &[u32], name: &dyn Fn(u32) -> String) {
    let up = |i: usize| {
        let mut v = order.to_vec();
        v.swap(i, i.saturating_sub(1));
        Action::Tactic(TacticChangeDto::Penaltis { player_ids: v })
    };
    p.spawn(Node {
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(8)
    })
    .with_children(|p| {
        txt(p, &f.regular, 13.0, ui::MUTED(), tr!("Pênaltis"));
        for (i, &id) in order.iter().take(5).enumerate() {
            p.spawn((
                Node {
                    padding: UiRect::axes(px(6), px(3)),
                    border_radius: BorderRadius::all(px(12)),
                    align_items: AlignItems::Center,
                    ..row(6)
                },
                BackgroundColor(Color::NONE),
                ui::BtnStyle {
                    idle: Color::NONE,
                    hover: ui::ELEVATED(),
                },
                bevy::picking::hover::Hovered::default(),
                up(i),
            ))
            .with_children(|p| {
                p.spawn((
                    Node {
                        width: px(18),
                        height: px(18),
                        border_radius: BorderRadius::all(px(9)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(ui::INFO()),
                ))
                .with_children(|p| {
                    txt(
                        p,
                        &f.bold,
                        12.0,
                        ui::ink_on(ui::INFO()),
                        (i + 1).to_string(),
                    );
                });
                txt(p, &f.bold, 14.0, ui::TEXT(), name(id));
            });
        }
        txt(
            p,
            &f.regular,
            12.0,
            ui::MUTED(),
            tr!("clique para subir na ordem"),
        );
    });
}

fn key_role(
    p: P,
    f: &Fonts,
    role: &str,
    current: Option<u32>,
    starters: &[u32],
    name: &dyn Fn(u32) -> String,
    make: &dyn Fn(u32) -> Action,
) {
    // tela 08: "Capitão Tivel ›" numa linha; a seta passa ao proximo titular
    let n = starters.len();
    let at = current.and_then(|c| starters.iter().position(|&s| s == c));
    p.spawn(Node {
        align_items: AlignItems::Center,
        ..row(8)
    })
    .with_children(|p| {
        txt(p, &f.regular, 13.0, ui::MUTED(), role.to_owned());
        let who = current.map_or(tr!("Ninguém").into(), name);
        txt(p, &f.bold, 14.0, ui::TEXT(), who);
        if n > 0 {
            let next = starters[at.map_or(0, |i| (i + 1) % n)];
            button(p, f, Kind::Chip, "›", make(next), None);
        }
    });
}
