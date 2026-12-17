//! Partidas: a lista dos jogos do clube na temporada.

use super::*;
use crate::Game;
use crate::career::Shown;
use crate::ui::{label, row, txt};

pub(super) fn matches(p: P, g: &Game, f: &Fonts) {
    use uaifoot_engine::CalendarEntryKind as K;
    let Some(c) = &g.career else { return };
    let me = c.my_club().map(|x| x.0);
    let year = c.session.sim_state().world.data.year();
    title_mono(p, f, trf!("Partidas — temporada {}", year));
    let (mut v, mut e, mut d) = (0, 0, 0);
    // plano perf E: a temporada numa consulta so (eram 25 meses do Calendario)
    let mut rows = Vec::new();
    for x in c.season_matches().shown().unwrap_or_default() {
        let K::Match {
            mandante,
            visitante,
            nomes: [casa, fora],
            placar,
            ..
        } = x.kind
        else {
            continue;
        };
        if let (Some([a, b]), Some(me)) = (placar, me) {
            let (mine, theirs) = if mandante.0 == me { (a, b) } else { (b, a) };
            match mine.cmp(&theirs) {
                std::cmp::Ordering::Greater => v += 1,
                std::cmp::Ordering::Equal => e += 1,
                std::cmp::Ordering::Less => d += 1,
            }
        }
        let date = format!(
            "{:04}-{:02}-{:02}",
            x.data.year(),
            x.data.month(),
            x.data.day()
        );
        let comp = x.competicao.unwrap_or_default();
        rows.push((date, comp, (mandante.0, casa), (visitante.0, fora), placar));
    }
    label(p, f, trf!("{} jogos · {}V {}E {}D", rows.len(), v, e, d));
    filter_box(p, g, f, tr!("Filtrar por clube ou competição"));
    rows.retain(|(_, comp, h, a, _)| passes(g, &[comp, &h.1, &a.1]));
    sized_card(p, card_node()).with_children(|p| {
        if rows.is_empty() {
            label(p, f, tr!("Nenhuma partida marcada nesta temporada."));
        }
        for (date, comp, home, away, placar) in rows {
            p.spawn(row(14)).with_children(|p| {
                p.spawn(cell(64.0))
                    .with_children(|p| txt(p, &f.mono, 13.0, ui::MUTED(), short_date(&date)));
                p.spawn(cell(230.0))
                    .with_children(|p| browse::comp_link(p, c, f, &comp));
                let score = placar.map_or("—".into(), |[a, b]| format!("{a} x {b}"));
                p.spawn(Node {
                    flex_grow: 1.0,
                    ..row(10)
                })
                .with_children(|p| {
                    browse::club_link(p, f, home.0, &home.1);
                    txt(p, &f.mono, 15.0, ui::ACCENT(), score);
                    browse::club_link(p, f, away.0, &away.1);
                });
            });
        }
    });
}
