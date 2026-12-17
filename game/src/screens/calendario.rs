//! Calendário: a grade do mês com os compromissos do clube (jogos, janelas e
//! datas do motor) em cada célula.

use super::*;
use crate::career::{Career, Shown};
use crate::ui::{Kind, button, col, label, overline, row, txt};
use crate::{Action, Game};

fn weekdays() -> [&'static str; 7] {
    ["dom", "seg", "ter", "qua", "qui", "sex", tr!("sáb")]
}
fn months() -> [&'static str; 12] {
    [
        tr!("Janeiro"),
        tr!("Fevereiro"),
        tr!("Março"),
        tr!("Abril"),
        tr!("Maio"),
        tr!("Junho"),
        tr!("Julho"),
        tr!("Agosto"),
        tr!("Setembro"),
        tr!("Outubro"),
        tr!("Novembro"),
        tr!("Dezembro"),
    ]
}

pub(super) fn calendar(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let Some(v) = c.calendar(g.cal_offset).shown() else {
        return crate::erros::view_falhou(p, f);
    };
    let me = c.my_club();
    p.spawn(spaced(10)).with_children(|p| {
        let month = months()[usize::from(v.month.clamp(1, 12) - 1)];
        title_mono(p, f, trf!("Calendário — {} {}", month, v.year));
        p.spawn(row(8)).with_children(|p| {
            let l = Some((KeyCode::ArrowLeft, "<"));
            button(
                p,
                f,
                Kind::Chip,
                tr!("‹ Mês anterior"),
                Action::CalMonth(-1),
                l,
            );
            button(
                p,
                f,
                Kind::Chip,
                tr!("Hoje"),
                Action::CalMonth(-g.cal_offset),
                None,
            );
            let r = Some((KeyCode::ArrowRight, ">"));
            button(
                p,
                f,
                Kind::Chip,
                tr!("Próximo mês ›"),
                Action::CalMonth(1),
                r,
            );
        });
    });
    let today_day = v
        .today
        .as_deref()
        .and_then(|t| v.days.iter().find(|d| d.date == t))
        .map(|d| d.day);
    // o dia do detalhe: o escolhido, hoje se e este mes, ou o dia 1
    let sel = match g.cal_day {
        0 => today_day.unwrap_or(1),
        d => d,
    };
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(16)
    })
    .with_children(|p| {
        sized_card(p, grow()).with_children(|p| {
            // N8 da 14D: no celular a linha quebra e o detalhe fica abaixo
            let dica = if g.phone {
                tr!("Borda grossa: o dia aberto no detalhe abaixo.")
            } else {
                tr!("Borda grossa: o dia aberto no detalhe ao lado.")
            };
            label(p, f, dica);
            p.spawn(row(6)).with_children(|p| {
                for wd in weekdays() {
                    p.spawn(Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        justify_content: JustifyContent::Center,
                        ..default()
                    })
                    .with_children(|p| txt(p, &f.bold, 12.0, ui::MUTED(), wd.to_uppercase()));
                }
            });
            let first = v.days.first().map_or(0, |d| usize::from(d.weekday % 7));
            let cells: Vec<Option<&uaifoot_engine::views::calendar::CalendarDayEntry>> =
                std::iter::repeat_n(None, first)
                    .chain(v.days.iter().map(Some))
                    .collect();
            for week in cells.chunks(7) {
                p.spawn(row(6)).with_children(|p| {
                    for i in 0..7 {
                        let d = week.get(i).copied().flatten();
                        cal_cell(p, f, d, me, sel, today_day, g.compact);
                    }
                });
            }
            p.spawn(row(14)).with_children(|p| {
                for (name, color) in [
                    (tr!("C em casa"), ui::ACCENT()),
                    (tr!("F fora"), ui::INFO()),
                    (tr!("Data FIFA / prazo"), ui::WARN()),
                ] {
                    pill(p, f, name, color);
                }
                let t = tr!("sigla do adversário · nome inteiro na dica");
                txt(p, &f.regular, 12.0, ui::MUTED(), t);
            });
        });
        p.spawn(Node {
            width: px(320),
            max_width: Val::Percent(100.0),
            ..col(14)
        })
        .with_children(|p| {
            sized_card(p, card_node()).with_children(|p| {
                let day = v.days.iter().find(|d| d.day == sel);
                p.spawn(spaced(8)).with_children(|p| {
                    overline(p, f, tr!("Detalhe do dia"));
                    if let Some(d) = day {
                        let wd = weekdays()[usize::from(d.weekday % 7)];
                        txt(
                            p,
                            &f.mono,
                            13.0,
                            ui::INFO(),
                            format!("{wd} {}", fmt_date(&d.date)),
                        );
                    }
                });
                match day.filter(|d| !d.events.is_empty()) {
                    None => label(p, f, tr!("Nenhum compromisso oficial neste dia.")),
                    Some(d) => {
                        for e in &d.events {
                            commitment(p, c, f, e, me);
                        }
                    }
                }
            });
            sized_card(p, card_node()).with_children(|p| {
                p.spawn(spaced(8)).with_children(|p| {
                    overline(p, f, tr!("Próximos compromissos"));
                    label(p, f, format!("{}", v.upcoming.len()));
                });
                if v.upcoming.is_empty() {
                    label(p, f, tr!("Nada marcado por enquanto."));
                }
                for e in v.upcoming.iter().take(5) {
                    p.spawn(row(10)).with_children(|p| {
                        txt(p, &f.mono, 12.0, ui::MUTED(), short_date(&e.date));
                        commitment(p, c, f, e, me);
                    });
                }
            });
        });
    });
}

/// Rotulo curto do compromisso: `(C) Rival`, `(F) Rival`, data FIFA, prazo.
fn commitment_label(
    e: &uaifoot_engine::views::calendar::UpcomingCommitment,
    me: Option<uaifoot_engine::ClubId>,
) -> (String, Color) {
    use uaifoot_engine::views::calendar::CommitmentKind as K;
    match (&e.kind, &e.matchup) {
        (K::FifaDate, _) => (tr!("Data FIFA").into(), ui::WARN()),
        (K::BoardDeadline, _) => (tr!("Prazo da diretoria").into(), ui::WARN()),
        (_, Some(m)) => {
            let home = Some(m.home.id) == me.map(|x| x.0);
            let rival = if home { &m.away.name } else { &m.home.name };
            let side = if home { "C" } else { "F" };
            let color = if home { ui::ACCENT() } else { ui::INFO() };
            match m.score {
                Some([a, b]) => (format!("({side}) {rival} {a}x{b}"), color),
                None => (format!("({side}) {rival}"), color),
            }
        }
        (K::ConditionalMatch, None) => (tr!("Se classificar").into(), ui::MUTED()),
        (_, None) => (tr!("A definir").into(), ui::MUTED()),
    }
}

/// Um compromisso com o adversario e a competicao clicaveis (FR-18).
fn commitment(
    p: P,
    c: &Career,
    f: &Fonts,
    e: &uaifoot_engine::views::calendar::UpcomingCommitment,
    me: Option<uaifoot_engine::ClubId>,
) {
    let (t, color) = commitment_label(e, me);
    p.spawn(col(2)).with_children(|p| {
        match &e.matchup {
            Some(m) => {
                let home = Some(m.home.id) == me.map(|x| x.0);
                let rival = if home { &m.away } else { &m.home };
                p.spawn(row(4)).with_children(|p| {
                    let side = if home { "(C)" } else { "(F)" };
                    txt(p, &f.bold, 14.0, color, side);
                    browse::small_link(p, f, &rival.name, Action::OpenClub(rival.id));
                    if let Some([a, b]) = m.score {
                        txt(p, &f.mono, 14.0, color, format!("{a}x{b}"));
                    }
                });
            }
            None => txt(p, &f.bold, 14.0, color, t),
        }
        match &e.competition {
            Some(comp) => browse::comp_link(p, c, f, comp),
            // item 28: jogo sem competicao e amistoso
            None if e.matchup.is_some() => label(p, f, tr!("Amistoso")),
            None => {}
        }
    });
}

fn cal_cell(
    p: P,
    f: &Fonts,
    d: Option<&uaifoot_engine::views::calendar::CalendarDayEntry>,
    me: Option<uaifoot_engine::ClubId>,
    sel: u8,
    today: Option<u8>,
    compact: bool,
) {
    let node = Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(62),
        padding: UiRect::all(px(6)),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(8)),
        overflow: Overflow::clip(),
        ..col(3)
    };
    let Some(d) = d else {
        p.spawn(node);
        return;
    };
    let on = d.day == sel;
    // o dia aberto tem a borda grossa: a forma marca, nao so a cor
    let node = Node {
        border: UiRect::all(px(if on { 3 } else { 1 })),
        ..node
    };
    let idle = if on { ui::SUBTLE() } else { ui::BG() };
    p.spawn((
        node,
        BackgroundColor(idle),
        BorderColor::all(if today == Some(d.day) || on {
            ui::ACCENT()
        } else {
            ui::BORDER()
        }),
        ui::BtnStyle {
            idle,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        Action::CalDay(d.day),
    ))
    .with_children(|p| {
        p.spawn(spaced(4)).with_children(|p| {
            txt(p, &f.bold, 13.0, ui::TEXT(), d.day.to_string());
            if today == Some(d.day) {
                txt(p, &f.bold, 12.0, ui::ACCENT(), tr!("HOJE"));
            }
        });
        // E21: chip com C/F e a sigla do adversario; o nome inteiro fica na dica
        for e in d.events.iter().take(2) {
            let (_, color) = commitment_label(e, me);
            p.spawn((
                Node {
                    padding: UiRect::axes(px(4), px(1)),
                    border_radius: BorderRadius::all(px(4)),
                    align_items: AlignItems::Center,
                    column_gap: px(4),
                    align_self: AlignSelf::Start,
                    ..default()
                },
                BackgroundColor(color.with_alpha(0.16)),
            ))
            .with_children(|p| match &e.matchup {
                Some(m) => {
                    let home = Some(m.home.id) == me.map(|x| x.0);
                    let rival = if home { &m.away.name } else { &m.home.name };
                    p.spawn((
                        Node {
                            width: px(14),
                            height: px(14),
                            border_radius: BorderRadius::all(px(3)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(color),
                    ))
                    .with_children(|p| {
                        let side = if home { tr!("C") } else { tr!("F") };
                        txt(p, &f.bold, 10.0, ui::ink_on(color), side);
                    });
                    let mut t = ui::initials(rival, 3);
                    if let Some([a, b]) = m.score {
                        t = format!("{t} {a}x{b}");
                    }
                    txt(p, &f.bold, 12.0, color, t);
                }
                None => {
                    let (t, color) = commitment_label(e, me);
                    let short: String = t.chars().take(if compact { 9 } else { 15 }).collect();
                    txt(p, &f.bold, 12.0, color, short);
                }
            });
        }
        let full: Vec<String> = d.events.iter().map(|e| commitment_label(e, me).0).collect();
        if !full.is_empty() {
            ui::tip_node(p, f, &full.join(" · "), "");
        }
    });
}
