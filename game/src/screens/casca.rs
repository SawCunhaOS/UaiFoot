//! A casca das telas de carreira: barra lateral (cheia ou trilho), topo com o
//! Avançar, a casca do celular (barra inferior, "Mais" em folha), o popover
//! "Mais" e o overlay de atalhos (`?`).

use super::*;
use crate::career::{Career, Shown};
use crate::ui::{Kind, button, col, crest, row, txt};
use crate::{Action, Game, Screen};

pub(super) fn shell(p: P, g: &Game, f: &Fonts, body_fn: fn(P, &Game, &Fonts)) {
    if g.phone {
        return phone_shell(p, g, f, body_fn);
    }
    p.spawn(Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        ..default()
    })
    .with_children(|p| {
        sidebar(p, g, f);
        p.spawn(Node {
            flex_grow: 1.0,
            // sem isto a coluna cresce ate a largura minima do conteudo (uma
            // tabela larga) e empurra o topo para fora da janela
            min_width: px(0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .with_children(|p| {
            topbar(p, g, f);
            p.spawn((
                Scrollable,
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::new(px(26), px(26), px(22), px(26)),
                    row_gap: px(18),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ScrollPosition(Vec2::new(0.0, g.scroll)),
            ))
            .with_children(|p| {
                // a coluna do conteudo: ate `CONTENT_MAX_W`, centrada na
                // janela larga (o resto da largura nao estica as linhas)
                p.spawn(Node {
                    width: Val::Percent(100.0),
                    min_width: px(0),
                    max_width: px(CONTENT_MAX_W),
                    align_self: AlignSelf::Center,
                    flex_grow: 1.0,
                    flex_shrink: 0.0,
                    ..col(18)
                })
                .with_children(|p| body_fn(p, g, f));
            });
            // "Mais" do trilho (tela 57): o menu como popover sobre o conteudo
            if g.menu {
                more_popover(p, g, f);
            }
        });
    });
}

/// Celular: barra de cima, conteudo e barra de navegacao embaixo. O menu
/// lateral inteiro continua montado (escondido) para os atalhos de teclado e
/// aparece no lugar do conteudo pelo botao Menu.
fn phone_shell(p: P, g: &Game, f: &Fonts, body_fn: fn(P, &Game, &Fonts)) {
    p.spawn(Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        ..default()
    })
    .with_children(|p| {
        topbar(p, g, f);
        p.spawn((
            Scrollable,
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(12)),
                row_gap: px(14),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition(Vec2::new(0.0, g.scroll)),
        ))
        .with_children(|p| body_fn(p, g, f));
        phone_cta(p, g, f);
        bottom_bar(p, g, f);
        // escondido: so pelos atalhos de teclado
        p.spawn(Node {
            display: Display::None,
            ..default()
        })
        .with_children(|p| full_sidebar(p, g, f));
        if g.menu {
            more_sheet(p, g, f);
        }
    });
}

/// Um item do menu (G4, C1): o icone de `assets/icons`, o nome, a tela, a
/// tecla e a contagem de pendencias (selo ambar).
struct NavItem {
    icon: &'static str,
    name: &'static str,
    screen: Screen,
    key: KeyCode,
    hint: &'static str,
    count: usize,
}

/// Os grupos do menu na ordem do prototipo (`NAV` em `gerador/comps.py`).
/// Sem clube ficam so Propostas, Caixa, Tecnicos, Selecao, Carreira e o
/// sistema.
fn nav_groups(c: &Career) -> Vec<(&'static str, Vec<NavItem>)> {
    let has_club = c.my_club().is_some();
    // C11: o mesmo numero do Inicio e da aba "Pendentes" da Caixa
    let pending = c.pending_count();
    let it = |icon, name, screen, key, hint, count| NavItem {
        icon,
        name,
        screen,
        key,
        hint,
        count,
    };
    use KeyCode as K;
    let mut main = vec![if has_club {
        it("inicio", tr!("Início"), Screen::Hub, K::KeyH, "H", 0)
    } else {
        it("inicio", tr!("Propostas"), Screen::Offers, K::KeyH, "H", 0)
    }];
    main.push(it(
        "caixa",
        tr!("Caixa de entrada"),
        Screen::Inbox,
        K::KeyI,
        "I",
        pending,
    ));
    let mut out = Vec::new();
    if has_club {
        main.push(it(
            "calendario",
            tr!("Calendário"),
            Screen::Calendar,
            K::KeyC,
            "C",
            0,
        ));
        out.push((tr!("PRINCIPAL"), main));
        out.push((
            tr!("TIME"),
            vec![
                it("elenco", tr!("Elenco"), Screen::Squad, K::KeyE, "E", 0),
                it("tatica", tr!("Tática"), Screen::Tactics, K::KeyA, "A", 0),
                it(
                    "partidas",
                    tr!("Partidas"),
                    Screen::Matches,
                    K::KeyP,
                    "P",
                    0,
                ),
                it(
                    "treinos",
                    tr!("Treinos & Base"),
                    Screen::Training,
                    K::KeyR,
                    "R",
                    0,
                ),
                it(
                    "financas",
                    tr!("Finanças"),
                    Screen::Finance,
                    K::KeyF,
                    "F",
                    0,
                ),
                it(
                    "meu-clube",
                    tr!("Meu clube"),
                    Screen::MeuClube,
                    K::KeyM,
                    "M",
                    0,
                ),
                it(
                    "contratacoes",
                    tr!("Contratações"),
                    Screen::Contratacoes,
                    K::KeyJ,
                    "J",
                    mercado::decisoes(c),
                ),
            ],
        ));
        out.push((
            tr!("MUNDO"),
            vec![
                it("clubes", tr!("Clubes"), Screen::Clubs, K::KeyB, "B", 0),
                it("feed", tr!("Feed"), Screen::Feed, K::KeyN, "N", 0),
                it(
                    "competicoes",
                    tr!("Competições"),
                    Screen::Table,
                    K::KeyT,
                    "T",
                    0,
                ),
                it(
                    "tecnicos",
                    tr!("Técnicos"),
                    Screen::Coaches,
                    K::KeyO,
                    "O",
                    0,
                ),
            ],
        ));
    } else {
        out.push((tr!("PRINCIPAL"), main));
        out.push((
            tr!("MUNDO"),
            vec![it(
                "tecnicos",
                tr!("Técnicos"),
                Screen::Coaches,
                K::KeyO,
                "O",
                0,
            )],
        ));
    }
    out.push((
        tr!("GESTÃO"),
        vec![
            it("selecao", tr!("Seleção"), Screen::National, K::KeyL, "L", 0),
            it("carreira", tr!("Carreira"), Screen::Career, K::KeyK, "K", 0),
        ],
    ));
    out.push((
        tr!("SISTEMA"),
        vec![
            it("saves", tr!("Saves"), Screen::Saves, K::KeyV, "V", 0),
            it(
                "configuracoes",
                tr!("Configurações"),
                Screen::Settings,
                K::KeyG,
                "G",
                0,
            ),
        ],
    ));
    out
}

/// O selo ambar de pendencias (prototipo: `chip(.., AMBER, solid)`).
pub(super) fn amber_badge(p: P, f: &Fonts, n: usize) {
    p.spawn((
        Node {
            padding: UiRect::axes(px(6), px(1)),
            border_radius: BorderRadius::all(px(5)),
            ..default()
        },
        BackgroundColor(ui::WARN()),
    ))
    .with_children(|p| txt(p, &f.bold, 11.0, ui::BG(), n.to_string()));
}

/// Celular (C4): barra de baixo com 5 itens (Inicio, Caixa, Elenco, Tatica e
/// Mais), icone em cima e nome embaixo.
fn bottom_bar(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let has_club = c.my_club().is_some();
    // C11: o mesmo numero do Inicio e da aba "Pendentes" da Caixa
    let pending = c.pending_count();
    let on = |s: Screen| g.screen == s && !g.menu;
    let mut items: Vec<(&str, &str, Action, bool)> = vec![if has_club {
        (
            "inicio",
            tr!("Início"),
            Action::Go(Screen::Hub),
            on(Screen::Hub),
        )
    } else {
        let a = Action::Go(Screen::Offers);
        ("inicio", tr!("Propostas"), a, on(Screen::Offers))
    }];
    items.push((
        "caixa",
        tr!("Caixa"),
        Action::Go(Screen::Inbox),
        on(Screen::Inbox),
    ));
    if has_club {
        items.push((
            "elenco",
            tr!("Elenco"),
            Action::Go(Screen::Squad),
            on(Screen::Squad),
        ));
        let a = Action::Go(Screen::Tactics);
        items.push(("tatica", tr!("Tática"), a, on(Screen::Tactics)));
    }
    items.push(("mais", tr!("Mais"), Action::Menu, g.menu));
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            height: px(58),
            border: UiRect::top(px(1)),
            ..default()
        },
        BackgroundColor(ui::SURFACE()),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        for (icon, name, action, on) in items {
            let color = if on { ui::ACCENT() } else { ui::MUTED() };
            let badge = matches!(action, Action::Go(Screen::Inbox)) && pending > 0;
            p.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: px(3),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                ui::BtnStyle {
                    idle: Color::NONE,
                    hover: ui::ELEVATED(),
                },
                bevy::picking::hover::Hovered::default(),
                action,
            ))
            .with_children(|p| {
                p.spawn(Node::default()).with_children(|p| {
                    ui::icon(p, f, icon, color, 20.0);
                    if badge {
                        p.spawn(Node {
                            position_type: PositionType::Absolute,
                            left: px(14),
                            top: px(-8),
                            ..default()
                        })
                        .with_children(|p| amber_badge(p, f, pending));
                    }
                });
                txt(p, &f.bold, 11.0, color, name);
            });
        }
    });
}

/// Menu lateral como trilho de icones (janela estreita, mas nao celular: no
/// celular o menu abre inteiro por cima).
fn rail(g: &Game) -> bool {
    g.compact && !g.phone
}

/// Largura da barra lateral (C5: 210 px) e do trilho (C3: 60 px).
const SIDEBAR_W: f32 = 210.0;
const RAIL_W: f32 = 60.0;

/// Um item da barra lateral (C5, prancha 40): icone, nome, selo e tecla; o
/// ativo tem o fundo `ACCENT` 13% e a barra `ACCENT` de 3 px a esquerda.
fn nav(p: P, g: &Game, f: &Fonts, it: &NavItem) {
    let on = g.screen == it.screen && !g.menu;
    let idle = if on {
        ui::ACCENT().with_alpha(0.13)
    } else {
        Color::NONE
    };
    p.spawn((
        Node {
            // prototipo: item de 28 px
            height: px(28),
            padding: UiRect::axes(px(8), px(0)),
            border: UiRect::left(px(3)),
            border_radius: BorderRadius::all(px(6)),
            flex_shrink: 0.0,
            ..row(8)
        },
        BackgroundColor(idle),
        BorderColor::all(if on { ui::ACCENT() } else { Color::NONE }),
        ui::BtnStyle {
            idle,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        ui::Hotkey(it.key),
        Action::Go(it.screen),
    ))
    .with_children(|p| {
        let (font, color, icon) = if on {
            (&f.bold, ui::TEXT(), ui::ACCENT())
        } else {
            (&f.regular, ui::MUTED(), ui::MUTED())
        };
        ui::icon(p, f, it.icon, icon, 16.0);
        p.spawn(Node {
            flex_grow: 1.0,
            ..default()
        })
        .with_children(|p| txt(p, font, 14.0, color, it.name));
        if it.count > 0 {
            amber_badge(p, f, it.count);
        }
        txt(p, &f.bold, 11.0, ui::MUTED(), it.hint);
    });
}

fn group(p: P, f: &Fonts, s: &str) {
    p.spawn(Node {
        margin: UiRect::new(px(10), px(0), px(8), px(3)),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|p| txt(p, &f.bold, 11.0, ui::MUTED(), s));
}

/// A barra lateral: no desktop a completa (C5), na janela estreita o
/// trilho (C3). O celular a mostra inteira pelo "Mais".
fn sidebar(p: P, g: &Game, f: &Fonts) {
    if rail(g) {
        return rail_bar(p, g, f);
    }
    full_sidebar(p, g, f);
}

fn full_sidebar(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    p.spawn((
        Node {
            width: if g.phone || g.menu {
                Val::Percent(100.0)
            } else {
                px(SIDEBAR_W)
            },
            // celular e "Mais": dentro da area que rola, cresce com os itens
            height: if g.phone || g.menu {
                Val::Auto
            } else {
                Val::Percent(100.0)
            },
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(px(10), px(16)),
            row_gap: px(1),
            border: UiRect::right(px(1)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(ui::SURFACE()),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        p.spawn(Node {
            padding: UiRect::new(px(8), px(0), px(0), px(12)),
            ..col(2)
        })
        .with_children(|p| {
            p.spawn(Node {
                align_items: AlignItems::End,
                ..row(6)
            })
            .with_children(|p| {
                txt(p, &f.display, 20.0, ui::ACCENT(), "UaiFoot");
                txt(p, &f.bold, 12.0, ui::MUTED(), "1.0");
            });
            let year = c.date().rsplit('/').next().unwrap_or_default().to_owned();
            txt(p, &f.regular, 12.0, ui::MUTED(), trf!("Temporada {}", year));
        });
        // E4/item 22: em janela baixa (1366x768) a lista rola e o
        // "Salvar"/"Sair ao título" ficam fixos no pe, sempre a vista
        p.spawn((
            Scrollable,
            SideScroll,
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                overflow: Overflow::scroll_y(),
                // a barra de rolagem (6 px) nao cobre as teclas da direita
                padding: UiRect::right(px(8)),
                ..col(1)
            },
        ))
        .with_children(|p| {
            for (name, items) in nav_groups(c) {
                group(p, f, name);
                for it in &items {
                    nav(p, g, f, it);
                }
            }
        });
        p.spawn(Node {
            min_height: px(10),
            ..default()
        });
        save_and_quit(p, f, false);
    });
}

/// "Salvar F5" e "Sair ao título Ctrl+Q" (C2), no pe da barra; no trilho, so
/// os icones.
fn save_and_quit(p: P, f: &Fonts, icons_only: bool) {
    let mut save = p.spawn((
        Node {
            height: px(32),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(7)),
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..row(8)
        },
        BackgroundColor(Color::NONE),
        BorderColor::all(if icons_only {
            Color::NONE
        } else {
            ui::BORDER()
        }),
        ui::BtnStyle {
            idle: Color::NONE,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        ui::Hotkey(KeyCode::F5),
        Action::Save,
    ));
    save.with_children(|p| {
        if icons_only {
            ui::icon(p, f, "saves", ui::MUTED(), 18.0);
            return;
        }
        txt(p, &f.bold, 13.0, ui::MUTED(), tr!("Salvar"));
        ui::kbd(p, f, "F5");
    });
    // Ctrl+Q sai pelo `hotkeys` (o `Hotkey` nao leva modificador)
    p.spawn((
        Node {
            height: px(32),
            padding: UiRect::axes(px(if icons_only { 0 } else { 10 }), px(0)),
            margin: UiRect::top(px(4)),
            border_radius: BorderRadius::all(px(6)),
            justify_content: if icons_only {
                JustifyContent::Center
            } else {
                JustifyContent::Start
            },
            flex_shrink: 0.0,
            ..row(8)
        },
        BackgroundColor(Color::NONE),
        ui::BtnStyle {
            idle: Color::NONE,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        // 71d: com dias sem salvar, pergunta antes
        Action::AskExit,
    ))
    .with_children(|p| {
        ui::icon(
            p,
            f,
            "sair",
            ui::MUTED(),
            if icons_only { 18.0 } else { 14.0 },
        );
        if icons_only {
            return;
        }
        p.spawn(Node {
            flex_grow: 1.0,
            ..default()
        })
        .with_children(|p| txt(p, &f.bold, 13.0, ui::MUTED(), tr!("Sair ao título")));
        txt(p, &f.bold, 11.0, ui::MUTED(), "Ctrl+Q");
    });
}

/// Os itens que o trilho mostra, em grupos (tela 50); o resto fica no "Mais".
const SHOWN: [&[Screen]; 3] = [
    &[Screen::Hub, Screen::Offers, Screen::Inbox, Screen::Calendar],
    &[
        Screen::Squad,
        Screen::Tactics,
        Screen::Matches,
        Screen::Finance,
        Screen::Contratacoes,
    ],
    &[Screen::Table],
];

/// O "Mais" aberto no compacto (tela 57): popover ao lado do trilho com as
/// telas que o trilho nao mostra, cada uma com a tecla; Esc, a propria tecla
/// ou um clique fora fecham. E uma camada [`Modal`]: o foco e as teclas
/// ficam nele enquanto aberto.
fn more_popover(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let rest: Vec<NavItem> = nav_groups(c)
        .into_iter()
        .flat_map(|g| g.1)
        .filter(|it| !SHOWN.iter().any(|grp| grp.contains(&it.screen)))
        .collect();
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        GlobalZIndex(18),
        Modal,
        Action::Menu,
    ))
    .with_children(|p| {
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(8),
                bottom: px(10),
                width: px(260),
                padding: UiRect::all(px(8)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(10)),
                ..col(2)
            },
            BackgroundColor(ui::ELEVATED()),
            BorderColor::all(ui::BORDER()),
            ui::elevation(2),
            // o clique dentro do popover nao chega ao fundo que fecha
            Action::Noop,
        ))
        .with_children(|p| {
            p.spawn(Node {
                padding: UiRect::new(px(4), px(0), px(2), px(6)),
                ..spaced(8)
            })
            .with_children(|p| {
                txt(p, &f.bold, 11.0, ui::MUTED(), tr!("MAIS TELAS"));
                p.spawn((
                    Node::default(),
                    BackgroundColor(Color::NONE),
                    ui::BtnStyle {
                        idle: Color::NONE,
                        hover: ui::SUBTLE(),
                    },
                    bevy::picking::hover::Hovered::default(),
                    ui::Hotkey(KeyCode::Escape),
                    Action::Menu,
                ))
                .with_children(|p| ui::kbd(p, f, tr!("Esc")));
            });
            for it in &rest {
                nav(p, g, f, it);
            }
            p.spawn((
                Node {
                    margin: UiRect::top(px(4)),
                    padding: UiRect::new(px(4), px(0), px(6), px(0)),
                    border: UiRect::top(px(1)),
                    ..default()
                },
                BorderColor::all(ui::BORDER()),
            ))
            .with_children(|p| {
                p.spawn(row(4)).with_children(|p| {
                    // as setas so existem na fonte mono
                    txt(p, &f.mono, 11.0, ui::MUTED(), "↑ ↓");
                    let t = tr!("escolhe · Enter abre · a letra abre direto");
                    txt(p, &f.regular, 11.0, ui::MUTED(), t);
                });
            });
        });
    });
}

/// O "Mais" aberto no celular (tela 67): folha que sobe de baixo, acima da
/// barra de navegacao, com as telas que a barra nao mostra em grade de 3.
fn more_sheet(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    const BAR: [Screen; 4] = [Screen::Hub, Screen::Offers, Screen::Inbox, Screen::Squad];
    let rest: Vec<NavItem> = nav_groups(c)
        .into_iter()
        .flat_map(|g| g.1)
        .filter(|it| !BAR.contains(&it.screen) && it.screen != Screen::Tactics)
        .collect();
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(58),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::End,
            ..default()
        },
        BackgroundColor(ui::SCRIM()),
        GlobalZIndex(18),
        Modal,
        Action::Menu,
    ))
    .with_children(|p| {
        p.spawn((
            Node {
                width: Val::Percent(100.0),
                max_height: Val::Percent(85.0),
                padding: UiRect::new(px(14), px(14), px(8), px(14)),
                border: UiRect::new(px(1), px(1), px(1), px(0)),
                border_radius: BorderRadius::top(px(16)),
                overflow: Overflow::scroll_y(),
                ..col(10)
            },
            BackgroundColor(ui::ELEVATED()),
            BorderColor::all(ui::BORDER()),
            ui::elevation(2),
            Action::Noop,
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: px(40),
                    height: px(4),
                    align_self: AlignSelf::Center,
                    border_radius: BorderRadius::all(px(2)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(ui::MUTED()),
            ));
            p.spawn(spaced(8)).with_children(|p| {
                txt(p, &f.bold, 15.0, ui::TEXT(), tr!("Mais telas"));
                txt(
                    p,
                    &f.regular,
                    11.0,
                    ui::MUTED(),
                    tr!("toque fora para fechar"),
                );
            });
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(8),
                row_gap: px(8),
                ..default()
            })
            .with_children(|p| {
                for it in &rest {
                    p.spawn((
                        Node {
                            // 3 por linha: (100% - 2 vaos de 8) / 3
                            width: Val::Percent(31.5),
                            height: px(74),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            row_gap: px(8),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(10)),
                            ..default()
                        },
                        BackgroundColor(ui::SURFACE()),
                        BorderColor::all(ui::BORDER()),
                        ui::BtnStyle {
                            idle: ui::SURFACE(),
                            hover: ui::SUBTLE(),
                        },
                        bevy::picking::hover::Hovered::default(),
                        Action::Go(it.screen),
                    ))
                    .with_children(|p| {
                        ui::icon(p, f, it.icon, ui::TEXT(), 22.0);
                        // "Treinos & Base" nao cabe no ladrilho: so "Treinos"
                        let name = it.name.split(" & ").next().unwrap_or(it.name);
                        txt(p, &f.bold, 12.0, ui::TEXT(), name);
                    });
                }
            });
        });
    });
}

/// O trilho de 60 px da janela estreita (C3, tela 50): os itens mais usados
/// so com o icone e "Mais" (⋯), que abre o menu inteiro no lugar do
/// conteudo. O menu completo fica montado e escondido para as teclas.
fn rail_bar(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let all: Vec<NavItem> = nav_groups(c).into_iter().flat_map(|g| g.1).collect();
    p.spawn((
        Node {
            width: px(RAIL_W),
            height: Val::Percent(100.0),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::axes(px(8), px(14)),
            row_gap: px(4),
            border: UiRect::right(px(1)),
            ..default()
        },
        BackgroundColor(ui::SURFACE()),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        p.spawn(Node {
            margin: UiRect::bottom(px(8)),
            ..default()
        })
        .with_children(|p| txt(p, &f.display, 20.0, ui::ACCENT(), "U"));
        for (i, group) in SHOWN.iter().enumerate() {
            let items: Vec<&NavItem> = all.iter().filter(|it| group.contains(&it.screen)).collect();
            if items.is_empty() {
                continue;
            }
            if i > 0 {
                rail_sep(p);
            }
            for it in items {
                let on = g.screen == it.screen;
                rail_item(p, f, it.icon, Action::Go(it.screen), on, it.count);
            }
        }
        rail_sep(p);
        rail_item(p, f, "mais", Action::Menu, g.menu, 0);
        p.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        p.spawn(Node {
            width: Val::Percent(100.0),
            ..col(0)
        })
        .with_children(|p| save_and_quit(p, f, true));
        // escondido: as teclas de todas as telas continuam valendo
        p.spawn(Node {
            display: Display::None,
            ..default()
        })
        .with_children(|p| {
            for it in &all {
                nav(p, g, f, it);
            }
        });
    });
}

fn rail_sep(p: P) {
    p.spawn((
        Node {
            width: px(32),
            height: px(1),
            margin: UiRect::vertical(px(4)),
            ..default()
        },
        BackgroundColor(ui::BORDER()),
    ));
}

fn rail_item(p: P, f: &Fonts, icon: &str, action: Action, on: bool, count: usize) {
    let idle = if on {
        ui::ACCENT().with_alpha(0.13)
    } else {
        Color::NONE
    };
    p.spawn((
        Node {
            width: px(44),
            height: px(40),
            border_radius: BorderRadius::all(px(8)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(idle),
        ui::BtnStyle {
            idle,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        action,
    ))
    .with_children(|p| {
        let color = if on { ui::ACCENT() } else { ui::MUTED() };
        ui::icon(p, f, icon, color, 20.0);
        if count > 0 {
            p.spawn(Node {
                position_type: PositionType::Absolute,
                right: px(-2),
                top: px(-4),
                ..default()
            })
            .with_children(|p| amber_badge(p, f, count));
        }
    });
}

/// A barra de cima (C6): Voltar, escudo, nome e data, o proximo jogo e o
/// saldo; a direita o "+1 dia", a acao principal e a ajuda. Na janela
/// estreita somem o proximo jogo e o saldo; no celular a acao principal vai
/// para o botao fixo acima da barra de baixo ([`phone_cta`]).
fn topbar(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let home = c.home();
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            min_height: px(60),
            padding: UiRect::axes(px(if g.phone { 12 } else { 22 }), px(8)),
            border: UiRect::bottom(px(1)),
            flex_shrink: 0.0,
            ..row(12)
        },
        BackgroundColor(ui::SURFACE()),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        if !g.history.is_empty() && !g.phone {
            let bs = Some((KeyCode::Backspace, ""));
            // janela estreita: so a seta, para o topo caber
            let t = if g.compact { "‹" } else { tr!("‹ Voltar") };
            button(p, f, Kind::Ghost, t, Action::Back, bs);
        }
        if let Some(club) = &home.club {
            crest(
                p,
                f,
                &club.name,
                Some(club.id),
                &c.club_colors(club.id),
                30.0,
            );
        }
        p.spawn(col(0)).with_children(|p| {
            let name = home
                .club
                .as_ref()
                .map_or(tr!("Sem clube").into(), |c| c.name.clone());
            txt(p, &f.bold, 15.0, ui::TEXT(), name);
            txt(p, &f.regular, 12.0, ui::MUTED(), c.date());
        });
        if let Some(m) = home.next_match.as_ref().filter(|_| !g.compact) {
            p.spawn((
                Node {
                    padding: UiRect::axes(px(12), px(7)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(7)),
                    ..row(6)
                },
                BorderColor::all(ui::BORDER()),
                BackgroundColor(ui::ELEVATED()),
            ))
            .with_children(|p| {
                let side = if m.home { tr!("Casa") } else { tr!("Fora") };
                let when = short_date(&m.date);
                let t = trf!("Próximo: {} vs {} · {}", side, m.opponent.name, when);
                txt(p, &f.bold, 13.0, ui::TEXT(), t);
            });
        }
        p.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        // C6/C10: "Saldo" e o dinheiro do clube (Caixa e so a de entrada)
        let saldo = uaifoot_engine::views::financas_view(&c.session.sim_state().world)
            .map(|v| v.caixa.0)
            .filter(|_| !g.compact && home.club.is_some());
        if let Some(cents) = saldo {
            p.spawn((
                Node {
                    padding: UiRect::axes(px(12), px(7)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(7)),
                    ..default()
                },
                BorderColor::all(ui::BORDER()),
            ))
            .with_children(|p| {
                let t = trf!("Saldo {}", ui::money(cents));
                txt(p, &f.bold, 13.0, ui::TEXT(), t);
            });
        }
        if !g.phone {
            primary_actions(p, g, f, c, true);
        }
        let help = Some((KeyCode::Slash, ""));
        button(p, f, Kind::Chip, "?", Action::Help, help);
    });
}

/// O "+1 dia" (`with_day`) e a acao principal do momento: Avancar, Parar, Ir
/// para o jogo, Apito inicial, Proxima temporada ou as decisoes pendentes.
fn primary_actions(p: P, g: &Game, f: &Fonts, c: &Career, with_day: bool) {
    let blocking = c.blocking().len();
    let space = Some((KeyCode::Space, tr!("Espaço")));
    // C7: o "+1 dia" fica a vista, desabilitado com o motivo, quando o
    // dia nao pode virar (pre-jogo, jogo do dia, fim da temporada)
    let day_off = |p: P, why: &str| {
        if with_day {
            ui::button_off(p, f, Kind::Secondary, tr!("+1 dia"), Some("D"), why, "");
        }
    };
    if blocking > 0 && g.screen != Screen::Inbox {
        day_off(p, tr!("Responda as decisões pendentes antes"));
        let t = trf!("Decisões pendentes ({})", blocking);
        button(p, f, Kind::Warn, &t, Action::Go(Screen::Inbox), space);
    } else if g.screen == Screen::PreMatch
        && let Some(why) = c
            .pre_match()
            .shown()
            .flatten()
            .as_ref()
            .and_then(block_reason)
    {
        // trava de escalacao: o motor recusaria o apito
        crate::ui::button_off(
            p,
            f,
            Kind::Primary,
            tr!("Apito inicial"),
            None,
            tr!("Escalação inválida"),
            &why,
        );
    } else if g.screen == Screen::PreMatch {
        day_off(p, tr!("Dia de jogo: comece a partida"));
        let a = Action::StartMatch;
        button(p, f, Kind::Primary, tr!("Apito inicial"), a, space);
    } else if c.pre_match().shown().flatten().is_some() {
        day_off(p, tr!("Dia de jogo: comece a partida"));
        let go = Action::Go(Screen::PreMatch);
        button(p, f, Kind::Primary, tr!("Ir para o jogo"), go, space);
    } else if g.screen == Screen::SeasonEnd {
        day_off(p, tr!("A temporada acabou"));
        let a = Action::AfterSeason;
        button(p, f, Kind::Primary, tr!("Próxima temporada"), a, space);
    } else if g.auto {
        day_off(p, tr!("O avanço já está rodando"));
        let a = Action::ToggleAdvance;
        button(p, f, Kind::Secondary, tr!("Parar"), a, space);
    } else if !c.must_choose_offer() && c.offers().free_clubs.is_empty() {
        // modo livre: a escolha so vale no dia zero, entao nada de avancar antes
        if with_day {
            let d = Some((KeyCode::KeyD, "D"));
            button(p, f, Kind::Secondary, tr!("+1 dia"), Action::StepDay, d);
        }
        let a = Action::ToggleAdvance;
        // celular (tela 60): o botao fixo diz ate onde o avanco vai
        let until = c.home().next_match.as_ref().map(|m| short_date(&m.date));
        match until.filter(|_| !with_day) {
            Some(d) => phone_advance(p, f, &trf!("até o jogo · {}", d)),
            None => button(p, f, Kind::Primary, tr!("Avançar"), a, space),
        }
    }
}

/// O Avancar do celular (tela 60): largura cheia, com a sub-linha de ate onde
/// o avanco vai ("até o jogo · 11/01"). Mesma acao e tecla do botao do topo.
fn phone_advance(p: P, f: &Fonts, sub: &str) {
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(px(14), px(8)),
            border_radius: BorderRadius::all(px(10)),
            ..ui::col(1)
        },
        BackgroundColor(ui::ACCENT()),
        ui::BtnStyle {
            idle: ui::ACCENT(),
            hover: ui::ACCENT_HOVER(),
        },
        bevy::picking::hover::Hovered::default(),
        ui::Hotkey(KeyCode::Space),
        Action::ToggleAdvance,
    ))
    .with_children(|p| {
        p.spawn(Node {
            align_self: AlignSelf::Center,
            ..default()
        })
        .with_children(|p| txt(p, &f.bold, 16.0, ui::ON_ACCENT(), tr!("Avançar")));
        p.spawn(Node {
            align_self: AlignSelf::Center,
            ..default()
        })
        .with_children(|p| txt(p, &f.regular, 12.0, ui::ON_ACCENT(), sub));
    });
}

/// Celular (C4): a acao principal num botao fixo de largura cheia, acima da
/// barra de baixo.
fn phone_cta(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    p.spawn(Node {
        width: Val::Percent(100.0),
        padding: UiRect::new(px(12), px(12), px(6), px(8)),
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|p| primary_actions(p, g, f, c, false));
}

/// `?`: os atalhos de teclado (todos tem botao equivalente).
pub(super) fn help_overlay(p: P, f: &Fonts) {
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(ui::SCRIM()),
        GlobalZIndex(20),
        Modal,
        Action::Dismiss,
    ))
    .with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(1060),
                max_width: Val::Percent(96.0),
                max_height: Val::Percent(92.0),
                padding: UiRect::all(px(26)),
                row_gap: px(18),
                ..card_node()
            },
        )
        .insert((Action::Noop, modal_shadow()))
        .with_children(|p| {
            p.spawn(spaced(12)).with_children(|p| {
                txt(p, &f.display, 24.0, ui::TEXT(), tr!("Atalhos"));
                let esc = Some((KeyCode::Escape, tr!("Esc")));
                button(p, f, Kind::Ghost, tr!("Fechar"), Action::Dismiss, esc);
            });
            let telas: [(&str, &str); 18] = [
                ("H", tr!("Início")),
                ("I", tr!("Caixa de entrada")),
                ("C", tr!("Calendário")),
                ("E", tr!("Elenco")),
                ("A", tr!("Tática")),
                ("P", tr!("Partidas")),
                ("R", tr!("Treinos & Base")),
                ("F", tr!("Finanças")),
                ("M", tr!("Meu clube")),
                ("J", tr!("Contratações")),
                ("B", tr!("Clubes")),
                ("N", tr!("Feed")),
                ("T", tr!("Competições")),
                ("O", tr!("Técnicos")),
                ("L", tr!("Seleção")),
                ("K", tr!("Carreira")),
                ("V", tr!("Saves")),
                ("G", tr!("Configurações")),
            ];
            let acoes = [
                (
                    tr!("Espaço"),
                    tr!("botão principal (Avançar, Apito, Continuar)"),
                ),
                ("D", tr!("+1 dia")),
                ("F5", tr!("salvar")),
                ("Ctrl+K", tr!("buscar qualquer nome")),
                (tr!("Esc"), tr!("voltar ou fechar")),
                ("C", tr!("comparar, na ficha do jogador")),
                ("Ctrl+Q", tr!("sair ao título")),
            ];
            let ao_vivo = [
                ("Q W E R Y", tr!("postura")),
                (tr!("Espaço"), tr!("pausar")),
                ("1 2 3", tr!("velocidade")),
                ("T", tr!("substituir")),
                ("F", tr!("outras formações")),
                ("S", tr!("pular para o fim")),
                ("Tab", tr!("fila de avisos")),
            ];
            let column = |p: P, title: Option<&str>, items: &[(&str, &str)]| {
                p.spawn(Node {
                    min_width: px(220),
                    flex_grow: 1.0,
                    ..col(8)
                })
                .with_children(|p| {
                    // a coluna sem titulo continua a anterior (Telas em duas)
                    txt(p, &f.bold, 12.0, ui::MUTED(), title.unwrap_or(" "));
                    for (k, v) in items {
                        p.spawn(row(10)).with_children(|p| {
                            ui::kbd(p, f, k);
                            txt(p, &f.regular, 14.0, ui::TEXT(), *v);
                        });
                    }
                });
            };
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(16),
                align_items: AlignItems::Start,
                ..row(24)
            })
            .with_children(|p| {
                column(p, Some(tr!("TELAS")), &telas[..9]);
                column(p, None, &telas[9..]);
                column(p, Some(tr!("AÇÕES")), &acoes);
                column(p, Some(tr!("AO VIVO")), &ao_vivo);
            });
            p.spawn((
                Node {
                    padding: UiRect::axes(px(12), px(10)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(ui::ELEVATED()),
            ))
            .with_children(|p| {
                let t =
                    tr!("Com um modal aberto, só os atalhos dele valem (ex.: 1 2 3 na preleção).");
                txt(p, &f.regular, 13.0, ui::TEXT(), t);
            });
        });
    });
}
