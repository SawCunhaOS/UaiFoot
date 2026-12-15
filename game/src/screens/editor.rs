//! Editor de packs (épico 15): packs instalados no topo, abas de clubes,
//! jogadores e competições, lista com busca à esquerda e o registro à direita.

use bevy::prelude::*;
use uaifoot_engine::{PackEditor, Pagina};

use super::{P, card_node, sized_card, title_mono};
use crate::editor::{Ed, PAGE};
use crate::ui::{self, Fonts, Kind, body, button, col, label, overline, row, strong};
use crate::{Action, Game};

pub fn editor(p: P, g: &Game, f: &Fonts) {
    p.spawn(Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        padding: UiRect::all(px(if g.phone { 10 } else { 24 })),
        overflow: Overflow::scroll_y(),
        ..col(12)
    })
    .insert(super::Scrollable)
    .with_children(|p| {
        p.spawn(super::spaced(10)).with_children(|p| {
            title_mono(p, f, "Editor de packs");
            p.spawn(row(8)).with_children(|p| {
                let esc = Some((KeyCode::Escape, "Esc"));
                button(
                    p,
                    f,
                    Kind::Ghost,
                    "Voltar",
                    Action::Go(crate::Screen::Title),
                    esc,
                );
            });
        });
        packs(p, g, f);
        let Some(ed) = &g.editor.ed else {
            body(
                p,
                f,
                "Escolha um pack para abrir. Os editados valem só para jogos novos.",
            );
            return;
        };
        status(p, f, ed);
        let tabs = [
            (0u8, format!("Clubes ({})", ed.clubes("", 0, 0).total)),
            (1, format!("Jogadores ({})", ed.jogadores("", 0, 0).total)),
            (
                2,
                format!("Competições ({})", ed.competicoes("", 0, 0).total),
            ),
        ];
        let items: Vec<_> = tabs
            .iter()
            .map(|(t, n)| (*t, n.as_str(), g.editor.tab == *t))
            .collect();
        super::chips(p, f, &items, |t, _| Action::Ed(Ed::Tab(t)));
        // sem escolha, o detalhe mostra o primeiro da lista
        let mut first = None;
        p.spawn(Node {
            align_items: AlignItems::Start,
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(12),
            ..row(12)
        })
        .with_children(|p| {
            p.spawn(Node {
                width: px(420),
                max_width: Val::Percent(100.0),
                ..col(8)
            })
            .with_children(|p| list(p, g, f, ed, &mut first));
            sized_card(
                p,
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(420),
                    ..card_node()
                },
            )
            .with_children(|p| detail(p, g, f, ed, g.editor.sel.as_ref().or(first.as_ref())));
        });
    });
}

fn packs(p: P, g: &Game, f: &Fonts) {
    let names: Vec<String> = g
        .editor
        .packs
        .iter()
        .map(|n| {
            if n.is_empty() {
                "Exemplo (embutido)".to_owned()
            } else {
                n.trim_end_matches(".uaipack").to_owned()
            }
        })
        .collect();
    let items: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(i, n)| (i, n.as_str(), g.editor.open == Some(i)))
        .collect();
    p.spawn(row(10)).with_children(|p| {
        label(p, f, "Packs instalados");
        button(p, f, Kind::Chip, "Importar", Action::ImportSaves, None);
    });
    super::chips(p, f, &items, |i, _| Action::Ed(Ed::Open(i)));
}

/// Válido ou o erro exato do `pack validate`, com ícone além da cor.
fn status(p: P, f: &Fonts, ed: &PackEditor) {
    p.spawn(row(8)).with_children(|p| {
        match ed.problema() {
            None => ui::txt(p, &f.bold, 15.0, ui::ACCENT(), "Válido: pode exportar"),
            Some(e) => ui::txt(p, &f.bold, 15.0, ui::WARN(), format!("Com erro: {e}")),
        }
        label(p, f, ed.origem.clone());
    });
}

fn list(p: P, g: &Game, f: &Fonts, ed: &PackEditor, first: &mut Option<String>) {
    super::filter_box(p, g, f, "Buscar por nome ou id");
    let st = &g.editor;
    let tab = st.tab;
    let rows: Pagina<(String, String, String)> = {
        let page = |total: usize| st.page.min(total.saturating_sub(1) / PAGE) * PAGE;
        match tab {
            0 => {
                let total = ed.clubes(&g.filter, 0, 0).total;
                let pg = ed.clubes(&g.filter, page(total), PAGE);
                map(pg, |c| {
                    let uf = c.uf.unwrap_or_default();
                    (
                        c.id,
                        c.nome,
                        format!("{uf} · {}+{}", c.profissionais, c.juniores),
                    )
                })
            }
            1 => {
                let total = ed.jogadores(&g.filter, 0, 0).total;
                let pg = ed.jogadores(&g.filter, page(total), PAGE);
                map(pg, |j| {
                    let pos = j.posicao.map_or("—".into(), pos_name);
                    let jr = if j.junior { " · júnior" } else { "" };
                    (j.id, j.nome, format!("{pos} · {}{jr}", j.clube_nome))
                })
            }
            _ => {
                let total = ed.competicoes(&g.filter, 0, 0).total;
                let pg = ed.competicoes(&g.filter, page(total), PAGE);
                map(pg, |c| {
                    let info = format!("{} clubes · {} fase(s)", c.participantes, c.fases);
                    (c.id, c.nome, info)
                })
            }
        }
    };
    first.clone_from(&rows.itens.first().map(|r| r.0.clone()));
    let start = st.page.min(rows.total.saturating_sub(1) / PAGE) * PAGE;
    p.spawn(super::spaced(8)).with_children(|p| {
        let last = (start + rows.itens.len()).min(rows.total);
        label(p, f, format!("{}–{last} de {}", start + 1, rows.total));
        p.spawn(row(6)).with_children(|p| {
            button(p, f, Kind::Chip, "◀", Action::Ed(Ed::Page(-1)), None);
            button(p, f, Kind::Chip, "▶", Action::Ed(Ed::Page(1)), None);
        });
    });
    sized_card(
        p,
        Node {
            padding: UiRect::all(px(6)),
            row_gap: px(0),
            ..card_node()
        },
    )
    .with_children(|p| {
        for (id, nome, info) in rows.itens {
            let on = st.sel.as_ref().or(first.as_ref()) == Some(&id);
            let bg = if on { ui::ELEVATED() } else { Color::NONE };
            p.spawn((
                Node {
                    padding: UiRect::axes(px(8), px(5)),
                    border_radius: BorderRadius::all(px(6)),
                    ..super::spaced(8)
                },
                BackgroundColor(bg),
                ui::BtnStyle {
                    idle: bg,
                    hover: ui::ELEVATED(),
                },
                bevy::picking::hover::Hovered::default(),
                Action::Ed(Ed::Pick(tab, id)),
            ))
            .with_children(|p| {
                strong(p, f, nome);
                label(p, f, info);
            });
        }
    });
}

fn map<T, U>(pg: Pagina<T>, f: impl Fn(T) -> U) -> Pagina<U> {
    Pagina {
        total: pg.total,
        itens: pg.itens.into_iter().map(f).collect(),
    }
}

fn detail(p: P, g: &Game, f: &Fonts, ed: &PackEditor, sel: Option<&String>) {
    let st = &g.editor;
    let Some(id) = sel else {
        body(p, f, "Nada encontrado.");
        return;
    };
    match st.tab {
        0 => {
            let Some(c) = ed.clube(id) else { return };
            overline(p, f, format!("Clube · id {} (não muda)", c.id));
            super::kv(p, f, "Nome", c.nome.clone());
            super::kv(p, f, "UF", c.estado.clone().unwrap_or("—".into()));
            super::kv(p, f, "Estádio", c.estadio.clone());
            super::kv(p, f, "Técnico", c.tecnico.nome.clone());
            let elenco = format!(
                "{} profissionais, {} juniores",
                c.profissionais.len(),
                c.juniores.len()
            );
            super::kv(p, f, "Elenco", elenco);
        }
        1 => {
            let Some((c, j, junior)) = ed.jogador(id) else {
                return;
            };
            overline(p, f, format!("Jogador · id {} (não muda)", j.id));
            super::kv(p, f, "Nome", j.nome.clone());
            super::kv(p, f, "Nascimento", j.nascimento.clone());
            let lugar = if junior { "juniores" } else { "profissionais" };
            super::kv(p, f, "Clube", format!("{} ({lugar})", c.nome));
            let pos: Vec<String> = j.posicoes.keys().map(|&p| pos_name(p)).collect();
            super::kv(p, f, "Posições", pos.join(", "));
        }
        _ => {
            let Some(c) = ed.competicao(id) else { return };
            overline(p, f, format!("Competição · id {} (não muda)", c.id));
            super::kv(p, f, "Nome", c.nome.clone());
            super::kv(p, f, "Participantes", c.participantes.len().to_string());
            super::kv(p, f, "Fases", c.fases.len().to_string());
        }
    }
}

pub fn pos_name(p: uaifoot_engine::Position) -> String {
    format!("{p:?}").to_uppercase()
}
