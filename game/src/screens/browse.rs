//! Telas de navegacao pelo mundo e pelos arquivos: Saves (FR-20).

use crate::career::Shown;
use bevy::prelude::*;

use super::{P, card_node, centered, kv, sized_card, spaced, title_mono};
use crate::career::{self, Career};
use crate::ui::{self, Fonts, Kind, body, button, label, overline, row, strong};
use crate::{Action, Game, Screen};

/// Saves: carregar, exportar, importar e excluir (story 16-2).
pub fn saves(p: P, g: &Game, f: &Fonts) {
    let list = career::list_saves();
    let open = g.career.as_ref().map(|c| c.slot.as_str());
    let (place, help) = career::saves_help();
    p.spawn(spaced(10)).with_children(|p| {
        p.spawn(super::col_node(2)).with_children(|p| {
            title_mono(p, f, tr!("Saves"));
            label(p, f, trf!("{} save(s)", list.len()));
        });
        p.spawn(row(8)).with_children(|p| {
            super::filter_box(p, g, f, tr!("Buscar técnico, clube ou pack"));
            button(
                p,
                f,
                Kind::Secondary,
                tr!("Importar"),
                Action::ImportSaves,
                None,
            );
            if g.career.is_none() {
                let esc = Some((KeyCode::Escape, tr!("Esc")));
                button(
                    p,
                    f,
                    Kind::Ghost,
                    tr!("Voltar"),
                    Action::Go(Screen::Title),
                    esc,
                );
            }
        });
    });
    // E23 (tela 22): a pasta a vista e "Abrir pasta" (no navegador nao ha pasta)
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(px(14), px(10)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            ..super::spaced(12)
        },
        BackgroundColor(ui::SURFACE()),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        let t = trf!(
            "Pasta: {} · cada save guarda uma cópia .bak do anterior",
            place
        );
        crate::ui::txt(p, &f.regular, 13.0, ui::MUTED(), t);
        if cfg!(not(target_arch = "wasm32")) {
            small_link(p, f, tr!("Abrir pasta"), Action::OpenSavesFolder);
        }
    });
    label(p, f, help);
    // story 16.2: todos, só os de "Salvar" ou só os do autosave
    let filtros = [
        (0u8, tr!("Todos"), g.saves_filtro == 0),
        (1, tr!("Manuais"), g.saves_filtro == 1),
        (2, tr!("Autosaves"), g.saves_filtro == 2),
    ];
    super::chips(p, f, &filtros, |n, _| Action::SavesFiltro(n));
    sized_card(p, card_node()).with_children(|p| {
        if list.is_empty() {
            label(p, f, tr!("Nenhum save ainda. Comece um novo jogo."));
        }
        let shown: Vec<_> = list
            .iter()
            .filter(|s| career::passa_filtro(s, g.saves_filtro))
            .filter(|s| super::passes(g, &[&s.coach, &s.club, &s.pack, &s.slot]))
            .collect();
        if shown.is_empty() && !list.is_empty() {
            label(p, f, tr!("Nenhum save com essa busca."));
        }
        for (i, s) in shown.into_iter().enumerate() {
            let here = open == Some(s.slot.as_str());
            p.spawn((
                Node {
                    padding: UiRect::axes(px(8), px(8)),
                    border: UiRect::top(px(1)),
                    ..spaced(10)
                },
                BorderColor::all(ui::BORDER().with_alpha(0.6)),
            ))
            .with_children(|p| {
                p.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    ..super::col_node(2)
                })
                .with_children(|p| {
                    p.spawn(row(8)).with_children(|p| {
                        super::save_crest(p, f, s, 24.0);
                        strong(p, f, format!("{} — {}", s.coach, s.club));
                        if here {
                            super::pill(p, f, tr!("Aberto"), ui::ACCENT());
                        }
                        if !s.compativel() {
                            super::pill(p, f, tr!("Outro formato"), ui::WARN());
                        }
                    });
                    label(
                        p,
                        f,
                        trf!(
                            "Temporada {} · {} · pack {} · formato {} · arquivo {}{}",
                            s.season,
                            s.date,
                            super::pack_curto(&s.pack),
                            if s.format == 0 {
                                "—".to_owned()
                            } else {
                                format!("v{}", s.format)
                            },
                            s.slot,
                            super::auto_tag(s)
                        ),
                    );
                });
                p.spawn(Node {
                    flex_shrink: 0.0,
                    ..row(6)
                })
                .with_children(|p| {
                    if !here && s.compativel() {
                        let load = Action::LoadSave(s.slot.clone());
                        let enter = (i == 0).then_some((KeyCode::Enter, tr!("Enter")));
                        button(p, f, Kind::Primary, tr!("Carregar"), load, enter);
                    } else if !here {
                        // story 16.2: só o compatível carrega; o motivo fica à vista
                        ui::button_off(
                            p,
                            f,
                            Kind::Primary,
                            tr!("Carregar"),
                            None,
                            tr!("Outro formato"),
                            tr!("Gravado por outra versão do jogo; não abre nesta."),
                        );
                    }
                    let exp = Action::ExportSave(s.slot.clone());
                    button(p, f, Kind::Chip, tr!("Exportar"), exp, None);
                    if !here {
                        let del = Action::AskDelete(s.slot.clone());
                        button(p, f, Kind::Chip, tr!("Excluir"), del, None);
                    }
                });
            });
        }
    });
}

/// Saves sem carreira aberta: a mesma lista, centrada, a partir do titulo.
pub fn saves_standalone(p: P, g: &Game, f: &Fonts) {
    centered(p).with_children(|p| {
        p.spawn(Node {
            width: px(900),
            max_width: Val::Percent(100.0),
            max_height: Val::Percent(92.0),
            overflow: Overflow::scroll_y(),
            ..super::col_node(14)
        })
        .insert(super::Scrollable)
        .with_children(|p| saves(p, g, f));
    });
}

/// Confirmacao antes de excluir: nome, clube e data do save.
pub fn delete_dialog(p: P, f: &Fonts, slot: &str) {
    let Some(s) = career::list_saves().into_iter().find(|s| s.slot == slot) else {
        return;
    };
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
        super::Modal,
    ))
    .with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(460),
                max_width: Val::Percent(100.0),
                ..card_node()
            },
        )
        .insert(super::modal_shadow())
        .with_children(|p| {
            overline(p, f, tr!("Excluir save"));
            kv(p, f, tr!("Técnico"), s.coach.clone());
            kv(p, f, tr!("Clube"), s.club.clone());
            kv(p, f, tr!("Data no jogo"), s.date.clone());
            body(p, f, tr!("O arquivo some do disco. Não dá para desfazer."));
            p.spawn(Node {
                justify_content: JustifyContent::End,
                ..row(10)
            })
            .with_children(|p| {
                let esc = Some((KeyCode::Escape, tr!("Esc")));
                button(p, f, Kind::Ghost, tr!("Cancelar"), Action::Dismiss, esc);
                let enter = Some((KeyCode::Enter, tr!("Enter")));
                let del = Action::DeleteSave(s.slot.clone());
                button(p, f, Kind::Warn, tr!("Excluir"), del, enter);
            });
        });
    });
}

/// Clubes por divisao (story 8-4): clique abre a ficha. Plano perf E: uma
/// consulta de clubes por redesenho (divisoes, paises e a lista saem dela) e
/// a tabela mostra uma pagina por vez ([`crate::ESCOLHA_PAGINA`] linhas;
/// "Mostrar mais" acrescenta a seguinte), como a tela 78.
pub fn clubs(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let todos = c.clubs();
    title_mono(p, f, tr!("Clubes"));
    // a consulta vem ordenada por (divisao, nome): o `dedup` basta
    let mut divs: Vec<u8> = todos.iter().map(|r| r.division).collect();
    divs.dedup();
    let mut items: Vec<(Option<u8>, String, bool)> = divs
        .into_iter()
        .map(|d| (Some(d), super::division_name(d), g.club_division == Some(d)))
        .collect();
    items.push((None, tr!("Todas").into(), g.club_division.is_none()));
    let items: Vec<_> = items
        .iter()
        .map(|(v, n, on)| (*v, n.as_str(), *on))
        .collect();
    super::chips(p, f, &items, |d, _| Action::ClubDivision(d));
    // Story 18.3: com mais de um país ativo, filtra pelo país
    let mut paises: Vec<String> = todos.iter().map(|r| r.country.clone()).collect();
    paises.sort();
    paises.dedup();
    if paises.len() > 1 {
        let mut items: Vec<(Option<String>, &str, bool)> = paises
            .iter()
            .map(|n| {
                (
                    Some(n.clone()),
                    n.as_str(),
                    g.club_country.as_ref() == Some(n),
                )
            })
            .collect();
        items.push((None, tr!("Todos os países"), g.club_country.is_none()));
        super::chips(p, f, &items, |n, _| Action::ClubCountry(n));
    }
    let mut list = todos;
    list.retain(|r| {
        g.club_division.is_none_or(|d| d == r.division)
            && (paises.len() <= 1 || g.club_country.as_ref().is_none_or(|n| &r.country == n))
    });
    label(
        p,
        f,
        trf!("{} clube(s) · Ctrl+K busca qualquer nome", list.len()),
    );
    let observados = c.watchlist();
    if !observados.is_empty() {
        sized_card(p, card_node()).with_children(|p| {
            overline(p, f, trf!("Observados ({})", observados.len()));
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(6),
                ..row(16)
            })
            .with_children(|p| {
                for (id, nome, clube) in &observados {
                    p.spawn(row(6)).with_children(|p| {
                        super::player_link(p, f, *id, nome);
                        label(p, f, clube.clone());
                        watch_button(p, c, f, *id, false);
                    });
                }
            });
        });
    }
    super::filter_box(p, g, f, tr!("Filtrar por clube, técnico ou estádio"));
    list.retain(|r| {
        let coach = r.coach.as_ref().map_or("", |c| c.1.as_str());
        super::passes(g, &[&r.name, coach, &r.stadium])
    });
    super::sort_rows(g, &mut list, |r, col| match col {
        0 => super::text(&r.name),
        1 => super::num(r.division),
        2 => super::text(r.state.as_deref().unwrap_or_default()),
        3 => super::text(r.coach.as_ref().map_or("", |c| c.1.as_str())),
        4 => super::text(&r.stadium),
        _ => super::num(r.strength),
    });
    sized_card(
        p,
        Node {
            padding: UiRect::all(px(8)),
            row_gap: px(2),
            ..card_node()
        },
    )
    .with_children(|p| {
        let head = Node {
            padding: UiRect::axes(px(10), px(6)),
            ..row(10)
        };
        super::sort_head(
            p,
            g,
            f,
            head,
            &[
                (tr!("CLUBE"), 0.0, true),
                (tr!("DIVISÃO"), 90.0, true),
                (tr!("UF"), 40.0, true),
                (tr!("TÉCNICO"), 200.0, true),
                (tr!("ESTÁDIO"), 200.0, true),
                (tr!("FORÇA"), 58.0, true),
            ],
        );
        for r in list.iter().take(g.escolha_limite) {
            p.spawn((
                Node {
                    padding: UiRect::axes(px(10), px(5)),
                    border: UiRect::top(px(1)),
                    ..row(10)
                },
                BorderColor::all(ui::BORDER().with_alpha(0.6)),
            ))
            .with_children(|p| {
                p.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    ..row(8)
                })
                .with_children(|p| {
                    crate::ui::crest(p, f, &r.name, Some(r.id.0), &c.club_colors(r.id.0), 24.0);
                    club_link(p, f, r.id.0, &r.name);
                });
                for (t, w) in [
                    (super::division_of(r.division, &r.country), 90.0),
                    (r.state.clone().unwrap_or_default(), 40.0),
                ] {
                    p.spawn(super::cell(w)).with_children(|p| body(p, f, t));
                }
                p.spawn(super::cell(200.0))
                    .with_children(|p| match &r.coach {
                        Some((id, n)) => coach_link(p, f, id.0, n),
                        None => body(p, f, tr!("Sem técnico")),
                    });
                p.spawn(super::cell(200.0))
                    .with_children(|p| body(p, f, r.stadium.clone()));
                p.spawn(super::cell(58.0))
                    .with_children(|p| super::badge(p, f, r.strength));
            });
        }
        let (total, shown) = (list.len(), list.len().min(g.escolha_limite));
        p.spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            padding: UiRect::axes(px(10), px(6)),
            ..row(10)
        })
        .with_children(|p| {
            ui::showing(p, f, shown, total);
            if shown < total {
                let t = trf!(
                    "Mostrar mais {}",
                    (total - shown).min(crate::ESCOLHA_PAGINA)
                );
                button(p, f, Kind::Secondary, &t, Action::EscolhaMais, None);
            }
        });
    });
}

/// Nome clicavel (FR-18): abre a ficha que `action` aponta.
pub fn link(p: P, f: &Fonts, name: &str, action: Action) {
    link_sized(p, f, name, action, 17.0);
}

/// [`link`] no tamanho do texto de tabela.
pub fn small_link(p: P, f: &Fonts, name: &str, action: Action) {
    link_sized(p, f, name, action, 14.0);
}

fn link_sized(p: P, f: &Fonts, name: &str, action: Action, size: f32) {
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
        action,
    ))
    .with_children(|p| ui::link_label(p, &f.bold, size, name.to_owned()));
}

/// O rastro da ficha (C9, tela 31): "Clubes › União Zanto". A lista e um
/// link e responde ao Esc; o Voltar do topo volta ao que veio antes.
pub(super) fn crumbs(p: P, f: &Fonts, list: &str, screen: Screen, name: &str) {
    p.spawn(row(4)).with_children(|p| {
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
            Action::Go(screen),
        ))
        .with_children(|p| crate::ui::txt(p, &f.regular, 13.0, ui::MUTED(), list.to_owned()));
        crate::ui::txt(p, &f.regular, 13.0, ui::MUTED(), "›");
        crate::ui::txt(p, &f.bold, 13.0, ui::TEXT(), name.to_owned());
    });
}

/// Nome de clube que abre a ficha (FR-18).
pub fn club_link(p: P, f: &Fonts, id: u32, name: &str) {
    link(p, f, name, Action::OpenClub(id));
}

pub fn coach_link(p: P, f: &Fonts, id: u32, name: &str) {
    link(p, f, name, Action::OpenCoach(id));
}

/// Nome de competicao: as mencoes trazem so o nome; sem edicao, texto.
pub fn comp_link(p: P, c: &Career, f: &Fonts, name: &str) {
    match c.competition_id(name) {
        Some(id) => small_link(p, f, name, Action::OpenCompetition(id)),
        None => label(p, f, name.to_owned()),
    }
}

/// A ficha do clube: fatos, competicoes, ultimos jogos e elenco.
pub fn club_sheet(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let Some(v) = g.club.and_then(|id| c.club_sheet(id).shown()) else {
        // E27: a view que falhou mostra o motivo, não "não encontrado"
        if g.club.is_some() {
            return crate::erros::view_falhou(p, f);
        }
        body(p, f, tr!("Clube não encontrado."));
        button(
            p,
            f,
            Kind::Secondary,
            tr!("Voltar à lista"),
            Action::Go(Screen::Clubs),
            None,
        );
        return;
    };
    let r = &v.row;
    crumbs(p, f, tr!("Clubes"), Screen::Clubs, &r.name);
    p.spawn(spaced(10)).with_children(|p| {
        p.spawn(row(14)).with_children(|p| {
            crate::ui::crest(p, f, &r.name, Some(r.id.0), &v.colors, 52.0);
            // story 17.1: as camisas do pack, quando ele traz PNG
            for img in f.imagens.camisas(r.id.0) {
                p.spawn((
                    Node {
                        width: px(40),
                        height: px(40),
                        ..default()
                    },
                    ImageNode::new(img),
                ));
            }
            p.spawn(super::col_node(2)).with_children(|p| {
                title_mono(p, f, r.name.clone());
                label(
                    p,
                    f,
                    format!(
                        "{} · {}",
                        super::division_of(r.division, &r.country),
                        r.state.clone().unwrap_or_default()
                    ),
                );
            });
        });
    });
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(18)
    })
    .with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(380),
                max_width: Val::Percent(100.0),
                ..card_node()
            },
        )
        .with_children(|p| {
            overline(p, f, tr!("Fatos"));
            p.spawn(spaced(8)).with_children(|p| {
                label(p, f, tr!("Técnico"));
                match &r.coach {
                    Some((id, n)) => coach_link(p, f, id.0, n),
                    None => body(p, f, tr!("Sem técnico")),
                }
            });
            kv(p, f, tr!("Estádio"), r.stadium.clone());
            kv(p, f, tr!("Capacidade"), trf!("{} lugares", v.capacity));
            kv(p, f, tr!("Força média"), r.strength.to_string());
            // item 19: os rivais e o retrospecto dos classicos
            for (id, n, x) in &v.classicos {
                p.spawn(spaced(8)).with_children(|p| {
                    label(p, f, tr!("Rival"));
                    club_link(p, f, id.0, n);
                });
                let jogos = x.vitorias + x.empates + x.derrotas;
                let t = if jogos == 0 {
                    tr!("Nenhum clássico oficial ainda.").to_owned()
                } else {
                    trf!(
                        "{} clássicos: {}V {}E {}D · gols {}–{}",
                        jogos,
                        x.vitorias,
                        x.empates,
                        x.derrotas,
                        x.gols_pro,
                        x.gols_contra
                    )
                };
                label(p, f, t);
            }
            // FR-46
            let rec = &v.records;
            overline(p, f, tr!("Recordes"));
            kv(p, f, tr!("Títulos"), rec.titles.to_string());
            let goleada = rec.biggest_win.clone().unwrap_or_else(|| "—".into());
            kv(p, f, tr!("Maior goleada"), goleada);
            let artilheiro = rec
                .top_scorer
                .as_ref()
                .map_or("—".into(), |(n, g)| trf!("{} ({} gols)", n, g));
            kv(p, f, tr!("Artilheiro histórico"), artilheiro);
            kv(
                p,
                f,
                tr!("Maior invencibilidade"),
                trf!("{} jogos", rec.unbeaten_run),
            );
            // C1 (tela 45): cada taca com os anos, a da temporada em curso
            // desde o dia em que a competicao acabou
            if let Some(id) = g.club {
                let sala = c.club_trophies(id);
                overline(p, f, trf!("Sala de troféus ({})", sala.titles));
                // frente UP (tela 45): as tacas da sala, e ela inteira num clique
                p.spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: px(6),
                    ..row(6)
                })
                .with_children(|p| {
                    for s in sala.shelves.iter().take(6) {
                        if let Some(k) = s.competition_id {
                            ui::trophy(p, f, k.0, c.trophy_kind(k.0), 28.0);
                        }
                    }
                });
                let a = Action::Go(Screen::ClubTrophies);
                button(p, f, Kind::Secondary, tr!("Ver sala de troféus"), a, None);
            }
            overline(p, f, tr!("Competições na temporada"));
            for (id, n) in &v.competitions {
                link(p, f, n, Action::OpenCompetition(id.0));
            }
            overline(p, f, tr!("Últimos jogos"));
            if v.last_matches.is_empty() {
                label(p, f, tr!("Nenhum jogo nesta temporada ainda."));
            }
            for m in &v.last_matches {
                let (a, b) = m.score;
                let color = match a.cmp(&b) {
                    std::cmp::Ordering::Greater => ui::ACCENT(),
                    std::cmp::Ordering::Less => ui::DANGER(),
                    std::cmp::Ordering::Equal => ui::MUTED(),
                };
                let res = match a.cmp(&b) {
                    std::cmp::Ordering::Greater => "V",
                    std::cmp::Ordering::Less => "D",
                    std::cmp::Ordering::Equal => "E",
                };
                p.spawn(row(8)).with_children(|p| {
                    crate::ui::txt(p, &f.mono, 13.0, color, format!("{res} {a}x{b}"));
                    let side = if m.home { "vs" } else { "@" };
                    club_link(p, f, m.opponent.0.0, &format!("{side} {}", m.opponent.1));
                });
            }
        });
        sized_card(p, super::grow()).with_children(|p| {
            overline(p, f, trf!("Elenco ({})", v.squad.professionals.len()));
            for pl in &v.squad.professionals {
                p.spawn(spaced(8)).with_children(|p| {
                    p.spawn(row(8)).with_children(|p| {
                        p.spawn(super::cell(44.0)).with_children(|p| {
                            super::pill(p, f, crate::i18n::td(&pl.pos), ui::MUTED())
                        });
                        super::player_link(p, f, pl.id, &pl.name);
                        label(p, f, trf!("{} anos", pl.age));
                    });
                    p.spawn(row(8)).with_children(|p| {
                        watch_button(p, c, f, pl.id, false);
                        super::badge(p, f, pl.overall);
                    });
                });
            }
        });
    });
}

/// Ctrl+K: a busca global sobre qualquer tela.
pub fn search_overlay(p: P, g: &Game, f: &Fonts, q: &str) {
    use uaifoot_engine::views::SearchHit as H;
    let Some(c) = &g.career else { return };
    let hits = c.search(q);
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Start,
            padding: UiRect::top(px(80)),
            ..default()
        },
        BackgroundColor(ui::SCRIM()),
        GlobalZIndex(25),
        super::Modal,
        Action::Search,
    ))
    .with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(620),
                max_width: Val::Percent(100.0),
                max_height: Val::Percent(80.0),
                overflow: Overflow::scroll_y(),
                ..card_node()
            },
        )
        // clicar dentro nao fecha
        .insert((super::Scrollable, Action::Noop, super::modal_shadow()))
        .with_children(|p| {
            p.spawn(spaced(8)).with_children(|p| {
                overline(
                    p,
                    f,
                    tr!("Buscar jogadores, clubes, técnicos e competições"),
                );
                label(p, f, tr!("Esc fecha · Enter abre o primeiro"));
            });
            p.spawn((
                Node {
                    padding: UiRect::axes(px(12), px(9)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(8)),
                    ..row(2)
                },
                BackgroundColor(ui::BG()),
                BorderColor::all(ui::ACCENT()),
            ))
            .with_children(|p| {
                crate::ui::txt(p, &f.regular, 16.0, ui::TEXT(), q.to_owned());
                crate::ui::txt(p, &f.regular, 16.0, ui::ACCENT(), "|");
            });
            if q.trim().chars().count() < 2 {
                label(p, f, tr!("Digite pelo menos 2 letras."));
            } else if hits.is_empty() {
                label(p, f, tr!("Nada encontrado."));
            }
            for (i, h) in hits.iter().enumerate() {
                let (kind, name, sub) = match h {
                    H::Player { name, club, .. } => (tr!("Jogador"), name, club.clone()),
                    H::Club { name, .. } => (tr!("Clube"), name, None),
                    H::Coach { name, club, .. } => (tr!("Técnico"), name, club.clone()),
                    H::Competition { name, .. } => (tr!("Competição"), name, None),
                };
                p.spawn((
                    Node {
                        padding: UiRect::axes(px(10), px(6)),
                        border_radius: BorderRadius::all(px(6)),
                        ..spaced(8)
                    },
                    BackgroundColor(Color::NONE),
                    ui::BtnStyle {
                        idle: Color::NONE,
                        hover: ui::ELEVATED(),
                    },
                    bevy::picking::hover::Hovered::default(),
                    Action::SearchPick(i),
                ))
                .with_children(|p| {
                    p.spawn(row(8)).with_children(|p| {
                        strong(p, f, name.clone());
                        if let Some(s) = sub {
                            label(p, f, s);
                        }
                    });
                    super::pill(p, f, kind, ui::INFO());
                });
            }
        });
    });
}

/// A ficha do tecnico (FR-18, story 8-10).
pub fn coach_sheet(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let Some(v) = g.coach.and_then(|id| c.coach_sheet(id).shown()) else {
        if g.coach.is_some() {
            return crate::erros::view_falhou(p, f);
        }
        body(p, f, tr!("Técnico não encontrado."));
        return;
    };
    crumbs(p, f, tr!("Técnicos"), Screen::Coaches, &v.nome);
    p.spawn(spaced(10)).with_children(|p| {
        p.spawn(super::col_node(2)).with_children(|p| {
            p.spawn(row(10)).with_children(|p| {
                title_mono(p, f, v.nome.clone());
                if v.usuario {
                    super::pill(p, f, tr!("Você"), ui::ACCENT());
                }
            });
            label(p, f, trf!("Técnico · {}", v.pais));
        });
    });
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(18)
    })
    .with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(380),
                max_width: Val::Percent(100.0),
                ..card_node()
            },
        )
        .with_children(|p| {
            overline(p, f, tr!("Fatos"));
            p.spawn(spaced(8)).with_children(|p| {
                label(p, f, tr!("Clube"));
                match &v.clube {
                    Some((id, n)) => club_link(p, f, id.0, n),
                    None => body(p, f, tr!("Sem clube")),
                }
            });
            if let Some((id, n)) = &v.selecao {
                p.spawn(spaced(8)).with_children(|p| {
                    label(p, f, tr!("Seleção"));
                    club_link(p, f, id.0, n);
                });
            }
            let pos = if v.posicao == 0 {
                tr!("Sem cálculo ainda").into()
            } else {
                format!("{}º", v.posicao)
            };
            kv(p, f, tr!("Ranking nacional"), pos);
            let rep = ui::decimal(v.reputacao, 3, 1);
            kv(p, f, tr!("Reputação"), rep);
            kv(p, f, tr!("Tática"), v.tatica.to_string());
            kv(
                p,
                f,
                tr!("Salário de mercado"),
                ui::money(v.salario_mercado.0),
            );
            // C1 (item 26, tela 46): quantos titulos e quais, por clube
            if let Some(sala) = c.coach_trophies(v.id.0) {
                overline(p, f, trf!("Títulos ({})", sala.titles));
                if sala.titles == 0 {
                    label(p, f, tr!("Nenhum título ainda."));
                }
                for clube in sala.clubs.iter().filter(|k| !k.titles.is_empty()) {
                    for (ano, comp) in &clube.titles {
                        kv(p, f, &format!("{comp} {ano}"), clube.name.clone());
                    }
                }
                // frente UP (tela 46)
                let a = Action::Go(Screen::CoachTrophies);
                button(p, f, Kind::Secondary, tr!("Ver sala de troféus"), a, None);
            }
        });
        // item 27: de onde vem a pontuacao do ranking, temporada a temporada
        sized_card(p, super::grow()).with_children(|p| {
            p.spawn(spaced(8)).with_children(|p| {
                overline(p, f, tr!("Pontuação no ranking"));
                ui::txt(p, &f.mono, 15.0, ui::ACCENT(), ui::decimal(v.pontos, 3, 1));
            });
            label(
                p,
                f,
                tr!("Resultados (vitória 3, empate 1) e títulos valem conforme o nível da competição; cada temporada vale 60% da seguinte."),
            );
            if v.pontuacao.is_empty() {
                label(p, f, tr!("Nenhuma temporada registrada ainda."));
                return;
            }
            let head = [
                (tr!("Temporada"), 0.0),
                (tr!("Resultados"), 100.0),
                (tr!("Títulos"), 80.0),
                (tr!("Acessos"), 80.0),
                (tr!("Superações"), 100.0),
                (tr!("Peso"), 70.0),
                (tr!("Total"), 80.0),
            ];
            super::table_head(p, f, &head);
            let pts = |x: i64| ui::decimal(x, 3, 1);
            for l in &v.pontuacao {
                let titulos: i64 = l.titulos.iter().map(|(_, x)| x).sum();
                let cols = [
                    (l.temporada.to_string(), 0.0),
                    (pts(l.resultados), 100.0),
                    (pts(titulos), 80.0),
                    (pts(l.acessos), 80.0),
                    (pts(l.superacoes), 100.0),
                    (format!("{}%", l.peso_bps / 100), 70.0),
                    (pts(l.total), 80.0),
                ];
                super::standing_row(p, f, false, &cols, None);
                for (nome, x) in &l.titulos {
                    label(p, f, trf!("{}: {} pts", nome, pts(*x)));
                }
            }
        });
    });
}

/// Nome da rodada do mata-mata pelo numero de confrontos.
/// A ficha da competicao (story 8-3): cada fase aberta com tabela, grupos ou chave.
pub fn competition_sheet(p: P, g: &Game, f: &Fonts) {
    use uaifoot_engine::views::PhaseSheetView as F;
    let Some(c) = &g.career else { return };
    let Some(v) = g.competition.and_then(|id| c.competition_sheet(id).shown()) else {
        if g.competition.is_some() {
            return crate::erros::view_falhou(p, f);
        }
        body(p, f, tr!("Competição não encontrada."));
        return;
    };
    let me = c.my_club();
    crumbs(p, f, tr!("Competições"), Screen::Table, &v.nome);
    p.spawn(row(12)).with_children(|p| {
        let id = v.competicao.0;
        // frente S7 (desenho 17c): a taca do pack em 64 px ao lado do nome
        ui::trophy(p, f, id, c.trophy_kind(id), 64.0);
        title_mono(p, f, v.nome.clone());
    });
    if v.fases.is_empty() {
        label(p, f, tr!("Nenhuma fase em andamento agora."));
    }
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Start,
        row_gap: px(14),
        ..row(14)
    })
    .with_children(|p| {
        edition_status(p, f, &v);
        // stories 8.2 e 8.3 (telas 17 e 17b): o regulamento da definicao
        if let Some(r) = crate::fu3::regulamento(&c.session.sim_state().world, v.competicao.0) {
            sobre(p, f, &r, v.competicao.0);
        }
    });
    competition_records(p, f, &v.recordes);
    if let Some(t) = c.round_team(v.competicao.0).shown().flatten() {
        round_team(p, f, &t);
    }
    let wrap = || Node {
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Start,
        row_gap: px(14),
        ..row(14)
    };
    for (i, fase) in v.fases.iter().enumerate() {
        // C1: o numero da fase na definicao, nao a ordem das abertas
        let n = v.numeros.get(i).copied().unwrap_or(0);
        match fase {
            F::Liga(t) => {
                p.spawn(Node {
                    align_items: AlignItems::Start,
                    ..row(18)
                })
                .with_children(|p| {
                    sized_card(p, super::grow()).with_children(|p| {
                        overline(p, f, trf!("Fase {} · pontos corridos", n));
                        let rows: Vec<_> = t.tabela.iter().collect();
                        super::standings(p, g, f, &rows, me, false);
                    });
                    scorers(p, f, &t.artilharia, &t.assistencias);
                });
            }
            F::Grupos(gr) => {
                overline(p, f, trf!("Fase {} · grupos", n));
                p.spawn(wrap()).with_children(|p| {
                    for (k, grupo) in gr.grupos.iter().enumerate() {
                        let letter = char::from(b'A' + (k % 26) as u8);
                        sized_card(
                            p,
                            Node {
                                width: px(520),
                                max_width: Val::Percent(100.0),
                                ..card_node()
                            },
                        )
                        .with_children(|p| {
                            overline(p, f, trf!("Grupo {}", letter));
                            let rows: Vec<_> = grupo.iter().collect();
                            super::standings(p, g, f, &rows, me, false);
                        });
                    }
                    scorers(p, f, &gr.artilharia, &gr.assistencias);
                });
            }
            F::Chave(b) => {
                let sede = b.sede.as_ref().map(|s| trf!(" · sede {}", s));
                overline(
                    p,
                    f,
                    trf!("Fase {} · mata-mata{}", n, sede.unwrap_or_default()),
                );
                // frente UP (tela 82): a chave em colunas
                super::chave::bracket(p, g, f, b);
            }
        }
    }
}

/// Story 8-4: liga ou desliga a observacao do atleta; `atalho` poe o W (so na
/// ficha do jogador, para nao repetir a tecla numa lista).
pub fn watch_button(p: P, c: &Career, f: &Fonts, id: u32, atalho: bool) {
    let (kind, text) = if c.watched(id) {
        (Kind::ChipOn, tr!("Observando"))
    } else {
        (Kind::Chip, tr!("Observar"))
    };
    let jogador = uaifoot_core::PlayerId(id);
    let act = Action::Clube(uaifoot_core::PedidoClube::AlternarObservado { jogador });
    let key = atalho.then_some((KeyCode::KeyW, "W"));
    button(p, f, kind, text, act, key);
}

/// Frente C1 (item 15): em que pe esta a edicao: o campeao quando acabou,
/// senao a fase atual e as que vem (o mata-mata do estadual com a data).
fn edition_status(p: P, f: &Fonts, v: &uaifoot_engine::views::CompetitionSheetView) {
    let Some(ano) = v.temporada else { return };
    sized_card(
        p,
        Node {
            width: px(520),
            max_width: Val::Percent(100.0),
            ..card_node()
        },
    )
    .with_children(|p| {
        overline(p, f, trf!("Temporada {}", ano));
        if let Some((id, n)) = &v.campeao {
            p.spawn(row(8)).with_children(|p| {
                super::pill(p, f, tr!("Campeão"), ui::WARN());
                club_link(p, f, id.0, n);
            });
            return;
        }
        if let Some(&n) = v.numeros.last() {
            kv(p, f, tr!("Fase atual"), trf!("Fase {}", n));
        }
        for x in &v.proximas {
            let tipo = if x.mata_mata {
                tr!("mata-mata")
            } else {
                tr!("pontos")
            };
            let quando = x
                .datas
                .first()
                .and_then(|d| d.first())
                .map(|d| {
                    let dm = format!("{:02}/{:02}", d.day(), d.month());
                    format!(" · {}", trf!("a partir de {}", dm))
                })
                .unwrap_or_default();
            kv(p, f, &trf!("Fase {}", x.numero), format!("{tipo}{quando}"));
        }
    });
}

/// Stories 8.2 e 8.3 (telas 17 e 17b): o cartão "Sobre" com o formato de
/// cada fase, o desempate, as zonas (a cor repete o texto, nunca o substitui)
/// e as datas; no Estadual, as divisões do estado, que abrem a ficha de cada.
fn sobre(p: P, f: &Fonts, r: &crate::fu3::Regulamento, atual: u32) {
    use uaifoot_core::rules::ZoneKind as Z;
    sized_card(
        p,
        Node {
            width: px(400),
            max_width: Val::Percent(100.0),
            ..card_node()
        },
    )
    .with_children(|p| {
        ui::txt(p, &f.bold, 16.0, ui::TEXT(), tr!("Sobre"));
        for l in &r.linhas {
            let cor = match l.zona {
                Some(Z::Promotion) => ui::ACCENT(),
                Some(Z::Relegation) => ui::DANGER_TEXT(),
                Some(_) => ui::INFO(),
                None => ui::TEXT(),
            };
            p.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(12),
                ..row(0)
            })
            .with_children(|p| {
                label(p, f, l.rotulo.clone());
                ui::txt(p, &f.bold, 13.0, cor, l.valor.clone());
            });
        }
        if let Some(uf) = &r.uf
            && r.divisoes.len() > 1
        {
            p.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: px(12),
                ..row(0)
            })
            .with_children(|p| {
                label(p, f, trf!("Divisões de {}", uf));
                p.spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::End,
                    row_gap: px(6),
                    ..row(6)
                })
                .with_children(|p| {
                    for (id, nome) in &r.divisoes {
                        let k = if *id == atual {
                            Kind::ChipOn
                        } else {
                            Kind::Chip
                        };
                        button(p, f, k, nome, Action::OpenCompetition(*id), None);
                    }
                });
            });
        }
    });
}

fn competition_records(p: P, f: &Fonts, r: &uaifoot_engine::views::CompetitionRecordsView) {
    sized_card(
        p,
        Node {
            width: px(520),
            ..card_node()
        },
    )
    .with_children(|p| {
        overline(p, f, tr!("Recordes"));
        let campeao = r
            .most_titles
            .as_ref()
            .map_or("—".into(), |(n, t)| trf!("{} ({} títulos)", n, t));
        kv(p, f, tr!("Maior campeão"), campeao);
        let goleada = r.biggest_win.clone().unwrap_or_else(|| "—".into());
        kv(p, f, tr!("Maior goleada"), goleada);
        let artilheiro = r
            .best_season_scorer
            .as_ref()
            .map_or("—".into(), |(n, g, ano)| {
                trf!("{} ({} gols em {})", n, g, ano)
            });
        kv(p, f, tr!("Artilheiro de uma temporada"), artilheiro);
    });
}

/// A artilharia e as assistencias (FR-54), dez de cada, clicaveis.
fn scorers(
    p: P,
    f: &Fonts,
    gols: &[uaifoot_engine::views::ScorerView],
    assists: &[uaifoot_engine::views::ScorerView],
) {
    p.spawn(super::col_node(14)).with_children(|p| {
        super::ranking_card(p, f, tr!("Artilharia"), tr!("Ninguém marcou ainda."), gols);
        super::ranking_card(
            p,
            f,
            tr!("Assistências"),
            tr!("Nenhuma assistência ainda."),
            assists,
        );
    });
}

/// A selecao da rodada: as melhores notas do ultimo dia, num 4-3-3.
fn round_team(p: P, f: &Fonts, t: &uaifoot_engine::views::RoundTeamView) {
    use uaifoot_core::Setor;
    sized_card(p, card_node()).with_children(|p| {
        let day = format!("{:02}/{:02}", t.data.day(), t.data.month());
        overline(p, f, trf!("Seleção da rodada · {}", day));
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(8),
            ..row(8)
        })
        .with_children(|p| {
            for j in &t.time {
                let pos = match j.setor {
                    Some(Setor::Goleiro) => tr!("GOL"),
                    Some(Setor::Defesa) => tr!("DEF"),
                    Some(Setor::Meio) => tr!("MEI"),
                    _ => tr!("ATA"),
                };
                p.spawn((
                    Node {
                        width: px(230),
                        padding: UiRect::axes(px(8), px(5)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(8)),
                        ..super::col_node(2)
                    },
                    BorderColor::all(ui::BORDER()),
                ))
                .with_children(|p| {
                    p.spawn(spaced(6)).with_children(|p| {
                        p.spawn(row(6)).with_children(|p| {
                            super::pill(p, f, pos, ui::MUTED());
                            super::player_link(p, f, j.jogador.0, &j.nome);
                        });
                        let s = super::stars(j.meias_estrelas);
                        crate::ui::txt(p, &f.mono, 13.0, ui::WARN(), s);
                    });
                    small_link(p, f, &j.nome_clube, Action::OpenClub(j.clube.0));
                });
            }
        });
    });
}
