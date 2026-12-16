//! Telas de navegacao pelo mundo e pelos arquivos: Saves (FR-20).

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
            title_mono(p, f, "Saves");
            label(p, f, format!("{} save(s) em {place}", list.len()));
        });
        p.spawn(row(8)).with_children(|p| {
            super::filter_box(p, g, f, "Buscar técnico, clube ou pack");
            button(p, f, Kind::Secondary, "Importar", Action::ImportSaves, None);
            if g.career.is_none() {
                let esc = Some((KeyCode::Escape, "Esc"));
                button(p, f, Kind::Ghost, "Voltar", Action::Go(Screen::Title), esc);
            }
        });
    });
    label(
        p,
        f,
        format!(
            "{help} Cada save guarda uma cópia .bak do anterior, aberta sozinha se o arquivo \
             principal estragar."
        ),
    );
    sized_card(p, card_node()).with_children(|p| {
        if list.is_empty() {
            label(p, f, "Nenhum save ainda. Comece um novo jogo.");
        }
        let shown: Vec<_> = list
            .iter()
            .filter(|s| super::passes(g, &[&s.coach, &s.club, &s.pack, &s.slot]))
            .collect();
        if shown.is_empty() && !list.is_empty() {
            label(p, f, "Nenhum save com essa busca.");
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
                            super::pill(p, f, "Aberto", ui::ACCENT());
                        }
                    });
                    label(
                        p,
                        f,
                        format!(
                            "Temporada {} · {} · pack {} · formato {} · arquivo {}{}",
                            s.season,
                            s.date,
                            s.pack.split('+').next().unwrap_or_default(),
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
                    if !here {
                        let load = Action::LoadSave(s.slot.clone());
                        let enter = (i == 0).then_some((KeyCode::Enter, "Enter"));
                        button(p, f, Kind::Primary, "Carregar", load, enter);
                    }
                    let exp = Action::ExportSave(s.slot.clone());
                    button(p, f, Kind::Chip, "Exportar", exp, None);
                    if !here {
                        let del = Action::AskDelete(s.slot.clone());
                        button(p, f, Kind::Chip, "Excluir", del, None);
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
        BackgroundColor(Color::BLACK.with_alpha(0.6)),
        GlobalZIndex(20),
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
        .with_children(|p| {
            overline(p, f, "Excluir save");
            kv(p, f, "Técnico", s.coach.clone());
            kv(p, f, "Clube", s.club.clone());
            kv(p, f, "Data no jogo", s.date.clone());
            body(p, f, "O arquivo some do disco. Não dá para desfazer.");
            p.spawn(Node {
                justify_content: JustifyContent::End,
                ..row(10)
            })
            .with_children(|p| {
                let esc = Some((KeyCode::Escape, "Esc"));
                button(p, f, Kind::Ghost, "Cancelar", Action::Dismiss, esc);
                let enter = Some((KeyCode::Enter, "Enter"));
                let del = Action::DeleteSave(s.slot.clone());
                button(p, f, Kind::Warn, "Excluir", del, enter);
            });
        });
    });
}

/// Clubes por divisao (story 8-4): clique abre a ficha.
pub fn clubs(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let mut list = c.clubs(g.club_division);
    title_mono(p, f, "Clubes");
    let mut divs: Vec<u8> = c.clubs(None).iter().map(|r| r.division).collect();
    divs.dedup();
    let mut items: Vec<(Option<u8>, String, bool)> = divs
        .into_iter()
        .map(|d| (Some(d), super::division_name(d), g.club_division == Some(d)))
        .collect();
    items.push((None, "Todas".into(), g.club_division.is_none()));
    let items: Vec<_> = items
        .iter()
        .map(|(v, n, on)| (*v, n.as_str(), *on))
        .collect();
    super::chips(p, f, &items, |d, _| Action::ClubDivision(d));
    // Story 18.3: com mais de um país ativo, filtra pelo país
    let mut paises: Vec<String> = c.clubs(None).into_iter().map(|r| r.country).collect();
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
        items.push((None, "Todos os países", g.club_country.is_none()));
        super::chips(p, f, &items, |n, _| Action::ClubCountry(n));
        if let Some(n) = &g.club_country {
            list.retain(|r| &r.country == n);
        }
    }
    label(
        p,
        f,
        format!("{} clube(s) · Ctrl+K busca qualquer nome", list.len()),
    );
    let observados = c.watchlist();
    if !observados.is_empty() {
        sized_card(p, card_node()).with_children(|p| {
            overline(p, f, format!("Observados ({})", observados.len()));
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
    super::filter_box(p, g, f, "Filtrar por clube, técnico ou estádio");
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
                ("CLUBE", 0.0, true),
                ("DIVISÃO", 90.0, true),
                ("UF", 40.0, true),
                ("TÉCNICO", 200.0, true),
                ("ESTÁDIO", 200.0, true),
                ("FORÇA", 58.0, true),
            ],
        );
        for r in &list {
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
                    crate::ui::crest(p, f, &r.name, &c.club_colors(r.id.0), 24.0);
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
                        None => body(p, f, "Sem técnico"),
                    });
                p.spawn(super::cell(200.0))
                    .with_children(|p| body(p, f, r.stadium.clone()));
                p.spawn(super::cell(58.0))
                    .with_children(|p| super::badge(p, f, r.strength));
            });
        }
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
    .with_children(|p| crate::ui::txt(p, &f.bold, size, ui::TEXT(), name.to_owned()));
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
    let Some(v) = g.club.and_then(|id| c.club_sheet(id)) else {
        body(p, f, "Clube não encontrado.");
        button(
            p,
            f,
            Kind::Secondary,
            "Voltar à lista",
            Action::Go(Screen::Clubs),
            None,
        );
        return;
    };
    let r = &v.row;
    p.spawn(spaced(10)).with_children(|p| {
        p.spawn(row(14)).with_children(|p| {
            crate::ui::crest(p, f, &r.name, &v.colors, 52.0);
            // story 17.1: as camisas do pack, quando ele traz PNG
            for img in f.camisas.get(&r.name).into_iter().flatten() {
                p.spawn((
                    Node {
                        width: px(40),
                        height: px(40),
                        ..default()
                    },
                    ImageNode::new(img.clone()),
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
        let esc = Some((KeyCode::Escape, "Esc"));
        button(
            p,
            f,
            Kind::Ghost,
            "Todos os clubes",
            Action::Go(Screen::Clubs),
            esc,
        );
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
            overline(p, f, "Fatos");
            p.spawn(spaced(8)).with_children(|p| {
                label(p, f, "Técnico");
                match &r.coach {
                    Some((id, n)) => coach_link(p, f, id.0, n),
                    None => body(p, f, "Sem técnico"),
                }
            });
            kv(p, f, "Estádio", r.stadium.clone());
            kv(p, f, "Capacidade", format!("{} lugares", v.capacity));
            kv(p, f, "Força média", r.strength.to_string());
            // FR-46
            let rec = &v.records;
            overline(p, f, "Recordes");
            kv(p, f, "Títulos", rec.titles.to_string());
            let goleada = rec.biggest_win.clone().unwrap_or_else(|| "—".into());
            kv(p, f, "Maior goleada", goleada);
            let artilheiro = rec
                .top_scorer
                .as_ref()
                .map_or("—".into(), |(n, g)| format!("{n} ({g} gols)"));
            kv(p, f, "Artilheiro histórico", artilheiro);
            kv(
                p,
                f,
                "Maior invencibilidade",
                format!("{} jogos", rec.unbeaten_run),
            );
            overline(p, f, "Competições na temporada");
            for (id, n) in &v.competitions {
                link(p, f, n, Action::OpenCompetition(id.0));
            }
            overline(p, f, "Últimos jogos");
            if v.last_matches.is_empty() {
                label(p, f, "Nenhum jogo nesta temporada ainda.");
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
            overline(p, f, format!("Elenco ({})", v.squad.professionals.len()));
            for pl in &v.squad.professionals {
                p.spawn(spaced(8)).with_children(|p| {
                    p.spawn(row(8)).with_children(|p| {
                        p.spawn(super::cell(44.0))
                            .with_children(|p| super::pill(p, f, pl.pos.clone(), ui::MUTED()));
                        super::player_link(p, f, pl.id, &pl.name);
                        label(p, f, format!("{} anos", pl.age));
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
        BackgroundColor(Color::BLACK.with_alpha(0.6)),
        GlobalZIndex(25),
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
        .insert((super::Scrollable, Action::Noop))
        .with_children(|p| {
            p.spawn(spaced(8)).with_children(|p| {
                overline(p, f, "Buscar jogadores, clubes, técnicos e competições");
                label(p, f, "Esc fecha · Enter abre o primeiro");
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
                label(p, f, "Digite pelo menos 2 letras.");
            } else if hits.is_empty() {
                label(p, f, "Nada encontrado.");
            }
            for (i, h) in hits.iter().enumerate() {
                let (kind, name, sub) = match h {
                    H::Player { name, club, .. } => ("Jogador", name, club.clone()),
                    H::Club { name, .. } => ("Clube", name, None),
                    H::Coach { name, club, .. } => ("Técnico", name, club.clone()),
                    H::Competition { name, .. } => ("Competição", name, None),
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
    let Some(v) = g.coach.and_then(|id| c.coach_sheet(id)) else {
        body(p, f, "Técnico não encontrado.");
        return;
    };
    p.spawn(spaced(10)).with_children(|p| {
        p.spawn(super::col_node(2)).with_children(|p| {
            p.spawn(row(10)).with_children(|p| {
                title_mono(p, f, v.nome.clone());
                if v.usuario {
                    super::pill(p, f, "Você", ui::ACCENT());
                }
            });
            label(p, f, format!("Técnico · {}", v.pais));
        });
        let esc = Some((KeyCode::Escape, "Esc"));
        let go = Action::Go(Screen::Coaches);
        button(p, f, Kind::Ghost, "Ranking de técnicos", go, esc);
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
            overline(p, f, "Fatos");
            p.spawn(spaced(8)).with_children(|p| {
                label(p, f, "Clube");
                match &v.clube {
                    Some((id, n)) => club_link(p, f, id.0, n),
                    None => body(p, f, "Sem clube"),
                }
            });
            if let Some((id, n)) = &v.selecao {
                p.spawn(spaced(8)).with_children(|p| {
                    label(p, f, "Seleção");
                    club_link(p, f, id.0, n);
                });
            }
            let pos = if v.posicao == 0 {
                "Sem cálculo ainda".into()
            } else {
                format!("{}º", v.posicao)
            };
            kv(p, f, "Ranking nacional", pos);
            let rep = format!("{},{}", v.reputacao / 1000, (v.reputacao % 1000) / 100);
            kv(p, f, "Reputação", rep);
            kv(p, f, "Tática", v.tatica.to_string());
            kv(p, f, "Salário de mercado", ui::money(v.salario_mercado.0));
        });
        sized_card(p, super::grow()).with_children(|p| {
            overline(p, f, "Temporadas");
            if v.historico.is_empty() {
                label(p, f, "Nenhuma temporada registrada ainda.");
                return;
            }
            let head = [
                ("Temporada", 0.0),
                ("Vitórias ponderadas", 170.0),
                ("Títulos", 80.0),
                ("Acessos", 80.0),
                ("Superações", 100.0),
            ];
            super::table_head(p, f, &head);
            for d in v.historico.iter().rev() {
                let vp = d.vitorias_ponderadas;
                let cols = [
                    (d.temporada.to_string(), 0.0),
                    (format!("{},{:03}", vp / 1000, (vp % 1000).abs()), 170.0),
                    (d.titulos.to_string(), 80.0),
                    (d.acessos.to_string(), 80.0),
                    (d.superacoes.to_string(), 100.0),
                ];
                super::standing_row(p, f, false, &cols, None);
            }
        });
    });
}

/// Nome da rodada do mata-mata pelo numero de confrontos.
fn round_name(ties: usize, i: usize) -> String {
    match ties {
        1 => "Final".into(),
        2 => "Semifinal".into(),
        4 => "Quartas de final".into(),
        8 => "Oitavas de final".into(),
        _ => format!("Rodada {}", i + 1),
    }
}

/// Um confronto do mata-mata: placar agregado, penaltis e quem passou.
fn tie_row(p: P, f: &Fonts, t: &uaifoot_engine::views::TieView) {
    let score = match (t.volta.is_some(), t.agregado, t.ida.placar) {
        (true, Some([a, b]), _) => format!("{a} x {b}"),
        (false, _, Some([a, b])) => format!("{a} x {b}"),
        _ => "—".into(),
    };
    let pen = t
        .penaltis
        .map(|[a, b]| format!(" (pên. {a}x{b})"))
        .unwrap_or_default();
    p.spawn((
        Node {
            padding: UiRect::axes(px(8), px(5)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            ..super::col_node(2)
        },
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        for i in 0..2 {
            p.spawn(spaced(8)).with_children(|p| {
                let won = t.vencedor == Some(t.clubes[i]);
                p.spawn(row(4)).with_children(|p| {
                    club_link(p, f, t.clubes[i].0, &t.nomes[i]);
                    if won {
                        super::pill(p, f, "passou", ui::ACCENT());
                    }
                });
            });
        }
        crate::ui::txt(p, &f.mono, 13.0, ui::MUTED(), format!("{score}{pen}"));
    });
}

/// A ficha da competicao (story 8-3): cada fase aberta com tabela, grupos ou chave.
pub fn competition_sheet(p: P, g: &Game, f: &Fonts) {
    use uaifoot_engine::views::PhaseSheetView as F;
    let Some(c) = &g.career else { return };
    let Some(v) = g.competition.and_then(|id| c.competition_sheet(id)) else {
        body(p, f, "Competição não encontrada.");
        return;
    };
    let me = c.my_club();
    p.spawn(spaced(10)).with_children(|p| {
        title_mono(p, f, v.nome.clone());
        let esc = Some((KeyCode::Escape, "Esc"));
        let go = Action::Go(Screen::Table);
        button(p, f, Kind::Ghost, "Minhas competições", go, esc);
    });
    if v.fases.is_empty() {
        label(p, f, "Nenhuma fase em andamento agora.");
    }
    competition_records(p, f, &v.recordes);
    if let Some(t) = c.round_team(v.competicao.0) {
        round_team(p, f, &t);
    }
    let wrap = || Node {
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Start,
        row_gap: px(14),
        ..row(14)
    };
    for (i, fase) in v.fases.iter().enumerate() {
        let n = i + 1;
        match fase {
            F::Liga(t) => {
                p.spawn(Node {
                    align_items: AlignItems::Start,
                    ..row(18)
                })
                .with_children(|p| {
                    sized_card(p, super::grow()).with_children(|p| {
                        overline(p, f, format!("Fase {n} · pontos corridos"));
                        let rows: Vec<_> = t.tabela.iter().collect();
                        super::standings(p, g, f, &rows, me, false);
                    });
                    scorers(p, f, &t.artilharia, &t.assistencias);
                });
            }
            F::Grupos(gr) => {
                overline(p, f, format!("Fase {n} · grupos"));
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
                            overline(p, f, format!("Grupo {letter}"));
                            let rows: Vec<_> = grupo.iter().collect();
                            super::standings(p, g, f, &rows, me, false);
                        });
                    }
                    scorers(p, f, &gr.artilharia, &gr.assistencias);
                });
            }
            F::Chave(b) => {
                let sede = b.sede.as_ref().map(|s| format!(" · sede {s}"));
                overline(
                    p,
                    f,
                    format!("Fase {n} · mata-mata{}", sede.unwrap_or_default()),
                );
                p.spawn(wrap()).with_children(|p| {
                    for (k, r) in b.rodadas.iter().enumerate() {
                        sized_card(
                            p,
                            Node {
                                width: px(300),
                                max_width: Val::Percent(100.0),
                                ..card_node()
                            },
                        )
                        .with_children(|p| {
                            overline(p, f, round_name(r.len(), k));
                            for t in r {
                                tie_row(p, f, t);
                            }
                        });
                    }
                });
            }
        }
    }
}

/// Story 8-4: liga ou desliga a observacao do atleta; `atalho` poe o W (so na
/// ficha do jogador, para nao repetir a tecla numa lista).
pub fn watch_button(p: P, c: &Career, f: &Fonts, id: u32, atalho: bool) {
    let (kind, text) = if c.watched(id) {
        (Kind::ChipOn, "Observando")
    } else {
        (Kind::Chip, "Observar")
    };
    let jogador = uaifoot_core::PlayerId(id);
    let act = Action::Clube(uaifoot_core::PedidoClube::AlternarObservado { jogador });
    let key = atalho.then_some((KeyCode::KeyW, "W"));
    button(p, f, kind, text, act, key);
}

/// Os recordes historicos da competicao (FR-46).
fn competition_records(p: P, f: &Fonts, r: &uaifoot_engine::views::CompetitionRecordsView) {
    sized_card(
        p,
        Node {
            width: px(520),
            ..card_node()
        },
    )
    .with_children(|p| {
        overline(p, f, "Recordes");
        let campeao = r
            .most_titles
            .as_ref()
            .map_or("—".into(), |(n, t)| format!("{n} ({t} títulos)"));
        kv(p, f, "Maior campeão", campeao);
        let goleada = r.biggest_win.clone().unwrap_or_else(|| "—".into());
        kv(p, f, "Maior goleada", goleada);
        let artilheiro = r
            .best_season_scorer
            .as_ref()
            .map_or("—".into(), |(n, g, ano)| {
                format!("{n} ({g} gols em {ano})")
            });
        kv(p, f, "Artilheiro de uma temporada", artilheiro);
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
        super::ranking_card(p, f, "Artilharia", "Ninguém marcou ainda.", gols);
        super::ranking_card(p, f, "Assistências", "Nenhuma assistência ainda.", assists);
    });
}

/// A selecao da rodada: as melhores notas do ultimo dia, num 4-3-3.
fn round_team(p: P, f: &Fonts, t: &uaifoot_engine::views::RoundTeamView) {
    use uaifoot_core::Setor;
    sized_card(p, card_node()).with_children(|p| {
        let day = format!("{:02}/{:02}", t.data.day(), t.data.month());
        overline(p, f, format!("Seleção da rodada · {day}"));
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(8),
            ..row(8)
        })
        .with_children(|p| {
            for j in &t.time {
                let pos = match j.setor {
                    Some(Setor::Goleiro) => "GOL",
                    Some(Setor::Defesa) => "DEF",
                    Some(Setor::Meio) => "MEI",
                    _ => "ATA",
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
