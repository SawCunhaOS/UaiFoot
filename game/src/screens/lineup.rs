//! O campo de escalacao (Tatica e substituicoes ao vivo) e as sugestoes do
//! auxiliar. O auxiliar so indica: cada troca e um clique do tecnico.

use bevy::prelude::*;
use uaifoot_engine::dto::{LiveTeamDto, TacticsPlayerDto};

use super::{P, card_node, cell, overlay, pill, sized_card, spaced, tone};
use crate::ui::{self, Fonts, Kind, body, button, col, heading, label, overline, row, txt};
use crate::{Action, Game};

/// Condicao abaixo da qual o auxiliar pede a troca.
const TIRED: u8 = 70;

/// Uma troca indicada pelo auxiliar: quem sai, quem entra e por que.
pub struct Suggestion {
    pub out: u32,
    pub inn: u32,
    pub reason: String,
}

/// O que o disco mostra alem do nome: cartao e uma linha de nota.
#[derive(Default)]
pub struct Mark {
    pub yellow: bool,
    pub note: Option<(String, Color)>,
}

/// O melhor reserva para a vaga de `out`: mesma posicao da celula, depois
/// forca e condicao.
pub fn best_for(
    out: &TacticsPlayerDto,
    bench: &[&TacticsPlayerDto],
    strength: &dyn Fn(u32) -> u8,
    taken: &[u32],
) -> Option<u32> {
    let pos = out.slot.as_ref().map_or(&out.pos, |s| &s.pos);
    bench
        .iter()
        .filter(|b| b.block.is_none() && !taken.contains(&b.id))
        .max_by_key(|b| (b.pos == *pos, strength(b.id), b.condition))
        .map(|b| b.id)
}

/// O motivo para tirar o titular, ou `None` se ele esta bem.
fn problem(pl: &TacticsPlayerDto, yellow: bool) -> Option<String> {
    if pl.block.is_some() {
        return Some(tr!("indisponível").into());
    }
    if pl.condition < TIRED {
        return Some(trf!("cansado ({}%)", pl.condition));
    }
    let loss = pl.slot.as_ref().map_or(0, |s| s.loss_percent);
    if loss >= 10 {
        return Some(trf!("fora de posição (−{}%)", loss));
    }
    yellow.then(|| tr!("pendurado com amarelo").into())
}

/// Ate 3 trocas: titulares com problema e o melhor reserva de cada vaga, se
/// ele estiver mais inteiro.
pub fn suggestions(
    starters: &[&TacticsPlayerDto],
    bench: &[&TacticsPlayerDto],
    strength: &dyn Fn(u32) -> u8,
    yellow: &dyn Fn(u32) -> bool,
) -> Vec<Suggestion> {
    let mut out = Vec::new();
    let mut taken = Vec::new();
    let mut worst: Vec<_> = starters
        .iter()
        .filter_map(|s| Some((*s, problem(s, yellow(s.id))?)))
        .collect();
    worst.sort_by_key(|(s, _)| s.condition);
    for (s, reason) in worst {
        let Some(inn) = best_for(s, bench, strength, &taken) else {
            continue;
        };
        let fresh = bench
            .iter()
            .find(|b| b.id == inn)
            .map_or(0, |b| b.condition);
        if fresh < TIRED.max(s.condition) {
            continue;
        }
        taken.push(inn);
        out.push(Suggestion {
            out: s.id,
            inn,
            reason,
        });
        if out.len() == 3 {
            break;
        }
    }
    out
}

/// O campo com os titulares na formacao. `act` e o clique em cada um.
#[allow(clippy::too_many_arguments)]
pub fn pitch(
    p: P,
    f: &Fonts,
    starters: &[&TacticsPlayerDto],
    grid: &[Vec<String>],
    kit: Color,
    height: f32,
    picked: Option<u32>,
    act: &dyn Fn(u32) -> Action,
    mark: &dyn Fn(&TacticsPlayerDto) -> Mark,
) {
    let rows = grid.len().max(1) as f32;
    let cols = grid.first().map_or(5, Vec::len).max(1) as f32;
    p.spawn((
        Node {
            flex_grow: 1.0,
            height: px(height),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(12)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(ui::PITCH),
        BorderColor::all(ui::LINE),
    ))
    .with_children(|p| {
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(50.0),
                width: Val::Percent(100.0),
                height: px(2),
                ..default()
            },
            BackgroundColor(ui::LINE),
        ));
        for pl in starters {
            let Some(slot) = &pl.slot else { continue };
            // linha 0 = ataque, em cima; sem celula = o gol, embaixo
            let (x, y) = match &slot.cell {
                Some(cl) => (
                    (f32::from(cl.col) + 0.5) / cols * 100.0,
                    (rows - 0.5 - f32::from(cl.row)) / (rows + 1.0) * 100.0,
                ),
                None => (50.0, (rows + 0.5) / (rows + 1.0) * 100.0),
            };
            let m = mark(pl);
            let is_picked = picked == Some(pl.id);
            p.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(x),
                    top: Val::Percent(y),
                    width: px(120),
                    margin: UiRect::new(px(-60), px(0), px(-26), px(0)),
                    align_items: AlignItems::Center,
                    ..col(2)
                },
                act(pl.id),
            ))
            .with_children(|p| {
                let (ring, w) = if is_picked {
                    (ui::WARN(), 4)
                } else {
                    (Color::WHITE.with_alpha(0.85), 2)
                };
                p.spawn((
                    Node {
                        width: px(30),
                        height: px(30),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(px(15)),
                        border: UiRect::all(px(w)),
                        ..default()
                    },
                    BackgroundColor(kit),
                    BorderColor::all(ring),
                ))
                .with_children(|p| {
                    let n = pl.shirt_number.map(|n| n.to_string()).unwrap_or_default();
                    txt(p, &f.mono, 12.0, ui::ink_on(kit), n);
                    if m.yellow {
                        p.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                right: px(-7),
                                top: px(-7),
                                width: px(8),
                                height: px(11),
                                border: UiRect::all(px(1)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(1.0, 0.85, 0.1)),
                            BorderColor::all(Color::BLACK),
                        ));
                    }
                });
                let short = pl
                    .name
                    .split_whitespace()
                    .next()
                    .unwrap_or_default()
                    .to_owned();
                txt(p, &f.bold, 13.0, Color::WHITE, short);
                let (s, color) = if slot.loss_percent > 0 {
                    (
                        format!("{} −{}%", crate::i18n::td(&slot.pos), slot.loss_percent),
                        ui::WARN(),
                    )
                } else {
                    (crate::i18n::td(&slot.pos).to_owned(), ui::TEXT())
                };
                txt(p, &f.mono, 11.0, color, s);
                if let Some((t, c)) = m.note {
                    txt(p, &f.bold, 11.0, c, t);
                }
            });
        }
    });
}

/// Uma linha de reserva: posicao, nome, condicao e, se houver, a dica do
/// auxiliar ("Auxiliar:").
pub fn bench_row(
    p: P,
    f: &Fonts,
    pl: &TacticsPlayerDto,
    picked: bool,
    right: String,
    star: Option<String>,
    act: Action,
) {
    let bg = if picked {
        ui::WARN().with_alpha(0.18)
    } else if star.is_some() {
        ui::ACCENT().with_alpha(0.10)
    } else {
        Color::NONE
    };
    p.spawn((
        Node {
            padding: UiRect::axes(px(6), px(3)),
            border_radius: BorderRadius::all(px(8)),
            ..col(1)
        },
        BackgroundColor(bg),
        ui::BtnStyle {
            idle: bg,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        act,
    ))
    .with_children(|p| {
        p.spawn(spaced(8)).with_children(|p| {
            p.spawn(row(8)).with_children(|p| {
                p.spawn(cell(40.0))
                    .with_children(|p| pill(p, f, crate::i18n::td(&pl.pos), ui::MUTED()));
                txt(p, &f.regular, 15.0, ui::TEXT(), pl.name.clone());
                if pl.block.is_some() {
                    txt(p, &f.bold, 11.0, ui::DANGER(), tr!("indisponível"));
                }
            });
            txt(p, &f.mono, 12.0, tone(pl.condition), right);
        });
        if let Some(s) = star {
            txt(p, &f.bold, 12.0, ui::ACCENT(), trf!("Auxiliar: {}", s));
        }
    });
}

/// O card "Auxiliar sugere": uma troca por linha, cada uma um clique.
pub fn suggestion_card(
    p: P,
    f: &Fonts,
    sugs: &[Suggestion],
    name: &dyn Fn(u32) -> String,
    act: &dyn Fn(&Suggestion) -> Action,
) {
    if sugs.is_empty() {
        return;
    }
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("Auxiliar sugere"));
        label(p, f, tr!("Só indica: a troca acontece quando você clica."));
        for s in sugs {
            p.spawn(spaced(8)).with_children(|p| {
                p.spawn(col(0)).with_children(|p| {
                    txt(
                        p,
                        &f.bold,
                        14.0,
                        ui::TEXT(),
                        format!("{} ⇄ {}", name(s.out), name(s.inn)),
                    );
                    txt(p, &f.regular, 13.0, ui::WARN(), s.reason.clone());
                });
                button(p, f, Kind::Chip, tr!("Trocar"), act(s), None);
            });
        }
    });
}

/// A tela de substituicao ao vivo, no intervalo, na lesao e na expulsao:
/// o campo com os titulares, os reservas ao lado e as dicas do auxiliar.
pub fn live_board(p: P, g: &Game, f: &Fonts, team: &LiveTeamDto, out: Option<u32>) {
    let kit = g
        .career
        .as_ref()
        .and_then(|c| c.my_club().map(|id| ui::hex(&c.club_colors(id.0).0)))
        .unwrap_or(ui::ACCENT());
    let on: Vec<_> = team
        .players
        .iter()
        .filter(|x| x.player.slot.is_some())
        .collect();
    let bench: Vec<_> = team
        .players
        .iter()
        .filter(|x| x.player.slot.is_none())
        .collect();
    let starters: Vec<_> = on.iter().map(|x| &x.player).collect();
    let reserves: Vec<_> = bench.iter().map(|x| &x.player).collect();
    let strength = |id: u32| {
        team.players
            .iter()
            .find(|x| x.player.id == id)
            .map_or(0, |x| x.strength)
    };
    let yellow = |id: u32| {
        team.players
            .iter()
            .any(|x| x.player.id == id && x.yellow_cards > 0)
    };
    let name = |id: u32| {
        team.players
            .iter()
            .find(|x| x.player.id == id)
            .map_or_else(String::new, |x| x.player.name.clone())
    };
    let s = &team.substitutions;
    let can = team.can_intervene && s.can_substitute && s.used < s.max;
    let injured = g.live.injury;
    let sugs = if can {
        suggestions(&starters, &reserves, &strength, &yellow)
    } else {
        Vec::new()
    };
    let best = out.and_then(|o| {
        let pl = starters.iter().find(|x| x.id == o)?;
        best_for(pl, &reserves, &strength, &[])
    });
    overlay(p).insert(GlobalZIndex(8)).with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(980),
                max_width: Val::Percent(96.0),
                max_height: Val::Percent(94.0),
                overflow: Overflow::scroll_y(),
                ..card_node()
            },
        )
        .insert(Action::Noop)
        .with_children(|p| {
            p.spawn(spaced(10)).with_children(|p| {
                p.spawn(col(2)).with_children(|p| {
                    let title = if injured.is_some() {
                        trf!("Lesão: {} sentiu", name(injured.unwrap_or_default()))
                    } else if let Some(r) = &g.live.red {
                        trf!("{} expulso: reorganize o time", r)
                    } else {
                        tr!("Substituições").into()
                    };
                    heading(p, f, title);
                    let hint = match out {
                        Some(o) => trf!("Sai {}. Clique no reserva que entra.", name(o)),
                        None => tr!("Clique em quem sai no campo e depois no reserva.").into(),
                    };
                    label(p, f, hint);
                });
                pill(
                    p,
                    f,
                    trf!("Trocas {}/{}", s.used, s.max),
                    if can { ui::ACCENT() } else { ui::DANGER() },
                );
            });
            if let Some(i) = team.injury.as_ref().filter(|_| injured.is_some()) {
                body(
                    p,
                    f,
                    trf!(
                        "Fica fora cerca de {} dia(s). Em campo, rende {}% menos.",
                        i.days,
                        i.sacrifice_loss_percent
                    ),
                );
            }
            p.spawn(Node {
                align_items: AlignItems::Start,
                ..row(16)
            })
            .with_children(|p| {
                pitch(
                    p,
                    f,
                    &starters,
                    &team.grid,
                    kit,
                    400.0,
                    out,
                    &|id| Action::PickOut(id),
                    &|pl| {
                        let cond = pl.condition;
                        let note = if sugs.iter().any(|s| s.out == pl.id) {
                            (trf!("{}% · trocar?", cond), ui::WARN())
                        } else {
                            (format!("{cond}%"), tone(cond))
                        };
                        Mark {
                            yellow: yellow(pl.id),
                            note: Some(note),
                        }
                    },
                );
                p.spawn(Node {
                    width: px(340),
                    flex_shrink: 0.0,
                    ..col(4)
                })
                .with_children(|p| {
                    overline(p, f, tr!("Reservas"));
                    for pl in &bench {
                        let id = pl.player.id;
                        let star = if best == Some(id) {
                            Some(tr!("melhor opção para a vaga").to_owned())
                        } else {
                            sugs.iter()
                                .find(|s| s.inn == id)
                                .map(|s| trf!("no lugar de {}: {}", name(s.out), s.reason))
                        };
                        let act = match out {
                            Some(o) if can && pl.player.block.is_none() => Action::Sub(o, id),
                            _ => Action::Noop,
                        };
                        let right = format!("{}% · {}", pl.player.condition, pl.strength);
                        bench_row(p, f, &pl.player, false, right, star, act);
                    }
                });
            });
            if can {
                suggestion_card(p, f, &sugs, &name, &|s| Action::Sub(s.out, s.inn));
            } else {
                label(p, f, tr!("Sem trocas disponíveis agora."));
            }
            p.spawn(Node {
                justify_content: JustifyContent::End,
                ..row(10)
            })
            .with_children(|p| match injured {
                Some(pl) => {
                    let x = Some((KeyCode::KeyX, "X"));
                    let t = tr!("Seguir no sacrifício");
                    button(p, f, Kind::Secondary, t, Action::PlayHurt(pl), x);
                }
                None => {
                    let esc = Some((KeyCode::Escape, tr!("Esc")));
                    button(p, f, Kind::Primary, tr!("Fechar"), Action::OpenSubs, esc);
                }
            });
        });
    });
}
