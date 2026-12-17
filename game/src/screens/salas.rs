//! Frente UP (G15, itens 7 e 8 da 4.3): as salas de trofeus do clube (tela
//! 45) e do tecnico (tela 46), sobre `club_trophy_room_view` e
//! `coach_trophy_room_view` (V10). Cada estante leva a taca do pack
//! (`ui::trophy`), com o padrao do tipo quando falta.

use bevy::prelude::*;
use uaifoot_engine::views::TrophyKind;

use super::{P, card_node, grow, pill, sized_card, spaced, title_mono};
use crate::ui::{self, Fonts, body, label, overline, row, strong, txt};
use crate::{Action, Game, Screen};

/// Anos a vista na estante antes do "+N" (tela 45).
const ANOS_NA_ESTANTE: usize = 6;

/// O rastro "Lista › Nome › Sala de troféus": a lista e o nome sao links; o
/// Esc volta a ficha.
fn rastro(p: P, f: &Fonts, lista: (&str, Screen), nome: (&str, Action)) {
    p.spawn(row(4)).with_children(|p| {
        super::browse::small_link(p, f, lista.0, Action::Go(lista.1));
        txt(p, &f.regular, 13.0, ui::MUTED(), "›");
        p.spawn((
            Node {
                padding: UiRect::axes(px(4), px(1)),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            ui::BtnStyle {
                idle: Color::NONE,
                hover: ui::ELEVATED(),
            },
            bevy::picking::hover::Hovered::default(),
            crate::Hotkey(KeyCode::Escape),
            nome.1,
        ))
        .with_children(|p| txt(p, &f.regular, 13.0, ui::MUTED(), nome.0.to_owned()));
        txt(p, &f.regular, 13.0, ui::MUTED(), "›");
        txt(p, &f.bold, 13.0, ui::TEXT(), tr!("Sala de troféus"));
    });
}

/// Um numero do cabecalho: rotulo, valor e a linha de baixo (tela 45).
fn numero(p: P, f: &Fonts, rotulo: &str, valor: String, detalhe: String, cor: Color) {
    p.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            min_width: px(if super::phone() { 0 } else { 130 }),
            flex_grow: if super::phone() { 1.0 } else { 0.0 },
            padding: UiRect::all(px(12)),
            row_gap: px(4),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        txt(p, &f.bold, 12.0, ui::MUTED(), rotulo.to_uppercase());
        txt(p, &f.bold, 24.0, cor, valor);
        if !detalhe.is_empty() {
            label(p, f, detalhe);
        }
    });
}

/// Tela 45: a sala de trofeus do clube em `Game::club`.
pub fn club_room(p: P, g: &Game, f: &Fonts) {
    let (Some(c), Some(id)) = (&g.career, g.club) else {
        return;
    };
    let sala = c.club_trophies(id);
    rastro(
        p,
        f,
        (tr!("Clubes"), Screen::Clubs),
        (&sala.name, Action::OpenClub(id)),
    );
    sized_card(
        p,
        Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            row_gap: px(12),
            column_gap: px(12),
            ..card_node()
        },
    )
    .with_children(|p| {
        p.spawn(row(14)).with_children(|p| {
            ui::crest(p, f, &sala.name, Some(id), &c.club_colors(id), 52.0);
            p.spawn(super::col_node(2)).with_children(|p| {
                title_mono(p, f, sala.name.clone());
                if let Some(ano) = sala.founded {
                    label(p, f, trf!("fundado em {}", ano));
                }
            });
        });
        p.spawn(row(10)).with_children(|p| {
            let idade = sala
                .founded
                .map(|a| trf!("em {} anos", c.today().year() as u16 - a.min(9999)))
                .unwrap_or_default();
            numero(
                p,
                f,
                tr!("Títulos"),
                sala.titles.to_string(),
                idade,
                ui::WARN(),
            );
            numero(
                p,
                f,
                tr!("Vices"),
                sala.runners_up.to_string(),
                String::new(),
                ui::TEXT(),
            );
            let (ano, comp) = sala
                .last_title
                .clone()
                .map_or(("—".to_owned(), String::new()), |(a, n)| {
                    (a.to_string(), n)
                });
            numero(p, f, tr!("Último"), ano, comp, ui::TEXT());
        });
    });
    if sala.shelves.is_empty() {
        ui::empty_state(
            p,
            f,
            "competicoes",
            tr!("Nenhum título ainda"),
            tr!("Os títulos entram aqui no dia em que a competição acaba."),
            None,
        );
        return;
    }
    p.spawn(Node {
        align_items: AlignItems::Start,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(16),
        ..row(16)
    })
    .with_children(|p| {
        // as estantes, duas por linha no desktop
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            flex_grow: 2.0,
            flex_basis: if super::phone() {
                Val::Percent(100.0)
            } else {
                px(0)
            },
            row_gap: px(12),
            ..row(12)
        })
        .with_children(|p| {
            for s in &sala.shelves {
                sized_card(
                    p,
                    Node {
                        flex_grow: 1.0,
                        flex_basis: if super::phone() {
                            Val::Percent(100.0)
                        } else {
                            px(300)
                        },
                        ..card_node()
                    },
                )
                .with_children(|p| {
                    p.spawn(row(12)).with_children(|p| {
                        let n = s.years.len();
                        match s.competition_id {
                            Some(k) => ui::trophy(p, f, k.0, c.trophy_kind(k.0), 48.0),
                            None => ui::trophy(p, f, u32::MAX, ui::Taca::Copa, 48.0),
                        }
                        p.spawn(super::col_node(2)).with_children(|p| {
                            strong(p, f, s.competition.clone());
                            label(p, f, trf!("{}× títulos", n));
                        });
                    });
                    p.spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: px(6),
                        ..row(6)
                    })
                    .with_children(|p| {
                        for a in s.years.iter().take(ANOS_NA_ESTANTE) {
                            pill(p, f, a.to_string(), ui::WARN());
                        }
                        if s.years.len() > ANOS_NA_ESTANTE {
                            label(p, f, format!("+{}", s.years.len() - ANOS_NA_ESTANTE));
                        }
                    });
                });
            }
        });
        // a linha do tempo, com os vices
        if !super::phone() {
            sized_card(p, grow()).with_children(|p| {
                strong(p, f, tr!("Linha do tempo"));
                for t in &sala.timeline {
                    p.spawn(row(12)).with_children(|p| {
                        txt(p, &f.mono, 13.0, ui::MUTED(), t.year.to_string());
                        let (cor, quem) = match t.kind {
                            TrophyKind::Champion => (ui::WARN(), tr!("Campeão")),
                            TrophyKind::RunnerUp => (ui::MUTED(), tr!("Vice")),
                        };
                        pill(p, f, quem, cor);
                        body(p, f, t.competition.clone());
                    });
                }
            });
        }
    });
}

/// Tela 46: a sala de trofeus do tecnico em `Game::coach`.
pub fn coach_room(p: P, g: &Game, f: &Fonts) {
    let (Some(c), Some(id)) = (&g.career, g.coach) else {
        return;
    };
    let Some(sala) = c.coach_trophies(id) else {
        body(p, f, tr!("Técnico não encontrado."));
        return;
    };
    let nome = c.coach_sheet(id).map(|v| v.nome).unwrap_or_default();
    rastro(
        p,
        f,
        (tr!("Técnicos"), Screen::Coaches),
        (&nome, Action::OpenCoach(id)),
    );
    sized_card(
        p,
        Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            row_gap: px(12),
            column_gap: px(12),
            ..card_node()
        },
    )
    .with_children(|p| {
        title_mono(p, f, nome.clone());
        p.spawn(row(10)).with_children(|p| {
            let com = sala.clubs.iter().filter(|k| !k.titles.is_empty()).count();
            numero(
                p,
                f,
                tr!("Títulos"),
                sala.titles.to_string(),
                trf!("em {} clubes", com),
                ui::WARN(),
            );
            numero(
                p,
                f,
                tr!("Prêmios"),
                sala.awards.len().to_string(),
                tr!("individuais").to_owned(),
                ui::TEXT(),
            );
            numero(
                p,
                f,
                tr!("Acessos"),
                sala.promotions.to_string(),
                String::new(),
                ui::TEXT(),
            );
        });
    });
    p.spawn(Node {
        align_items: AlignItems::Start,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(16),
        ..row(16)
    })
    .with_children(|p| {
        p.spawn(Node {
            flex_direction: FlexDirection::Column,
            flex_grow: 2.0,
            flex_basis: if super::phone() {
                Val::Percent(100.0)
            } else {
                px(0)
            },
            row_gap: px(10),
            ..default()
        })
        .with_children(|p| {
            overline(p, f, tr!("Títulos por clube"));
            for k in &sala.clubs {
                sized_card(p, card_node()).with_children(|p| {
                    p.spawn(spaced(10)).with_children(|p| {
                        p.spawn(row(10)).with_children(|p| {
                            let cores = c.club_colors(k.club.0);
                            ui::crest(p, f, &k.name, Some(k.club.0), &cores, 36.0);
                            p.spawn(super::col_node(2)).with_children(|p| {
                                super::browse::club_link(p, f, k.club.0, &k.name);
                                let de = k.from.map(|a| a.to_string()).unwrap_or_default();
                                let ate = k.to.map_or(tr!("hoje").to_owned(), |a| a.to_string());
                                label(p, f, format!("{de} – {ate}"));
                            });
                        });
                        txt(p, &f.bold, 20.0, ui::WARN(), k.titles.len().to_string());
                    });
                    if k.titles.is_empty() {
                        label(p, f, tr!("Sem títulos"));
                    }
                    p.spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: px(6),
                        ..row(6)
                    })
                    .with_children(|p| {
                        for (ano, comp) in &k.titles {
                            pill(p, f, format!("{comp} {ano}"), ui::WARN());
                        }
                    });
                });
            }
        });
        sized_card(p, grow()).with_children(|p| {
            strong(p, f, tr!("Prêmios individuais"));
            if sala.awards.is_empty() {
                label(p, f, tr!("Nenhum prêmio ainda."));
            }
            for a in &sala.awards {
                p.spawn(super::col_node(2)).with_children(|p| {
                    body(
                        p,
                        f,
                        format!("{} {}", super::premio_nome(a.tipo), a.temporada),
                    );
                    if let Some(v) = &a.vinculo {
                        label(p, f, v.clone());
                    }
                });
            }
        });
    });
}
