//! Tela 83 (183 no compacto, frente 14B): Configurações › Atalhos do
//! teclado. Cada atalho mostra a tecla e "Trocar"; trocando, a linha espera
//! a tecla nova ("Aperte a nova tecla…", Esc cancela); uma tecla já usada
//! avisa o conflito com "Trocar os dois" e "Cancelar". O estado e as regras
//! ficam em `crate::atalhos`.

use super::*;
use crate::atalhos::{self as at, Acao, Def, Grupo, Pendente};
use crate::ui::{Kind, button, overline};

fn acao(a: Acao) -> Action {
    Action::Atalho(a)
}

/// A tela 83.
pub(super) fn atalhos(p: P, g: &Game, f: &Fonts) {
    let wide = !g.phone && !g.compact;
    browse::crumbs(
        p,
        f,
        tr!("Configurações"),
        Screen::Settings,
        tr!("Atalhos do teclado"),
    );
    if wide {
        title_mono(p, f, tr!("Atalhos do teclado"));
        label(
            p,
            f,
            tr!("Clique em Trocar e aperte a nova tecla. Vale na hora."),
        );
    }
    p.spawn(Node {
        width: Val::Percent(100.0),
        align_items: AlignItems::Start,
        flex_direction: if g.phone {
            FlexDirection::Column
        } else {
            FlexDirection::Row
        },
        column_gap: px(18),
        row_gap: px(18),
        ..default()
    })
    .with_children(|p| {
        let half = |grow: f32| Node {
            flex_grow: grow,
            flex_basis: px(0),
            min_width: px(0),
            width: if g.phone {
                Val::Percent(100.0)
            } else {
                Val::Auto
            },
            ..col(18)
        };
        p.spawn(half(1.3)).with_children(|p| {
            sized_card(p, card_node()).with_children(|p| {
                p.spawn(spaced(12)).with_children(|p| {
                    filter_box(p, g, f, tr!("Filtrar ação ou tecla"));
                    let a = acao(Acao::Restaurar);
                    button(p, f, Kind::Secondary, tr!("Restaurar padrões"), a, None);
                });
                grupo(p, g, f, Grupo::Telas, tr!("Telas"));
            });
        });
        p.spawn(half(1.0)).with_children(|p| {
            for (gr, t) in [
                (Grupo::Acoes, tr!("Ações")),
                (Grupo::AoVivo, tr!("Ao vivo")),
            ] {
                sized_card(p, card_node()).with_children(|p| grupo(p, g, f, gr, t));
            }
            if wide {
                regras(p, f);
            }
        });
    });
}

/// As linhas de um grupo que passam no filtro (pelo nome ou pela tecla).
fn grupo(p: P, g: &Game, f: &Fonts, gr: Grupo, titulo: &str) {
    overline(p, f, titulo);
    let defs: Vec<&Def> = at::DEFS
        .iter()
        .filter(|d| d.grupo == gr && passes(g, &[at::nome(d.id), &at::rotulo(d.id)]))
        .collect();
    if defs.is_empty() {
        label(p, f, tr!("Nenhum atalho com esse filtro."));
    }
    for d in defs {
        linha(p, g, f, d);
        if let Some(c) = g.atalhos.conflito.as_ref().filter(|c| c.id == d.id) {
            aviso(p, f, c);
        }
    }
}

/// Uma linha: o nome, a tecla e "Trocar" (ou "fixa", "em conflito", e a
/// espera da tecla nova com "Esc cancela").
fn linha(p: P, g: &Game, f: &Fonts, d: &Def) {
    let captura = g.atalhos.captura.as_ref().filter(|(id, _)| *id == d.id);
    let conflito = g.atalhos.conflito.as_ref().filter(|c| c.id == d.id);
    let fundo = if captura.is_some() {
        ui::ACCENT().with_alpha(0.10)
    } else if conflito.is_some() {
        ui::WARN().with_alpha(0.12)
    } else {
        Color::NONE
    };
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            min_height: px(40),
            padding: UiRect::axes(px(12), px(6)),
            border: UiRect::bottom(px(1)),
            border_radius: BorderRadius::all(px(6)),
            align_items: AlignItems::Center,
            ..row(12)
        },
        BackgroundColor(fundo),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        p.spawn(Node {
            flex_grow: 1.0,
            min_width: px(0),
            ..default()
        })
        .with_children(|p| txt(p, &f.regular, 14.0, ui::TEXT(), at::nome(d.id)));
        if let Some((_, ks)) = captura {
            espera(p, f, d, ks.len());
            txt(p, &f.regular, 12.0, ui::MUTED(), tr!("Esc cancela"));
            return;
        }
        match conflito {
            Some(c) => {
                let nomes: Vec<String> = c.novas.iter().map(|k| at::nome_da_tecla(*k)).collect();
                tecla_ambar(p, f, &nomes.join(" "));
                txt(p, &f.bold, 12.0, ui::WARN(), tr!("em conflito"));
            }
            None => {
                ui::kbd(p, f, &at::rotulo(d.id));
                if d.fixa {
                    txt(p, &f.regular, 12.0, ui::MUTED(), tr!("fixa"));
                } else {
                    trocar(p, f, acao(Acao::Trocar(d.id)));
                }
            }
        }
    });
}

/// O "Trocar" da linha: texto verde, como no protótipo (não um botão cheio).
fn trocar(p: P, f: &Fonts, a: Action) {
    p.spawn((
        Node {
            padding: UiRect::axes(px(8), px(3)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(Color::NONE),
        ui::BtnStyle {
            idle: Color::NONE,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        a,
    ))
    .with_children(|p| txt(p, &f.bold, 13.0, ui::ACCENT(), tr!("Trocar")));
}

/// O lugar da tecla enquanto espera: "Aperte a nova tecla…" ou, na
/// postura e na velocidade, quantas já foram.
fn espera(p: P, f: &Fonts, d: &Def, feitas: usize) {
    let t = if d.padrao.len() > 1 {
        trf!("Aperte as teclas · {} de {}", feitas + 1, d.padrao.len())
    } else {
        tr!("Aperte a nova tecla…").to_owned()
    };
    p.spawn((
        Node {
            padding: UiRect::axes(px(10), px(4)),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BorderColor::all(ui::ACCENT()),
    ))
    .with_children(|p| txt(p, &f.bold, 13.0, ui::ACCENT(), t));
}

/// A tecla em conflito, em âmbar.
fn tecla_ambar(p: P, f: &Fonts, k: &str) {
    p.spawn((
        Node {
            padding: UiRect::axes(px(6), px(1)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(4)),
            ..default()
        },
        BorderColor::all(ui::WARN()),
    ))
    .with_children(|p| txt(p, &f.bold, 12.0, ui::WARN(), k.to_owned()));
}

/// O aviso do conflito sob a linha (tela 83): quem já usa a tecla e a
/// troca proposta, com "Trocar os dois" e "Cancelar".
fn aviso(p: P, f: &Fonts, c: &Pendente) {
    let tecla = at::nome_da_tecla(c.tecla);
    // a troca proposta: o outro fica com a tecla que este larga
    let mut m = at::ler(at::Mapa::clone);
    let da_pra = m.trocar_os_dois(c.id, c.novas.clone(), c.outro);
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::all(px(12)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            align_items: AlignItems::Center,
            ..row(12)
        },
        BackgroundColor(ui::WARN().with_alpha(0.08)),
        BorderColor::all(ui::WARN().with_alpha(0.6)),
    ))
    .with_children(|p| {
        txt(p, &f.bold, 14.0, ui::WARN(), "▲");
        p.spawn(Node {
            flex_grow: 1.0,
            min_width: px(0),
            ..col(2)
        })
        .with_children(|p| {
            let t = trf!("{} já abre {}", tecla, at::nome(c.outro));
            txt(p, &f.bold, 14.0, ui::TEXT(), t);
            let sub = if da_pra {
                trf!(
                    "Trocar os dois: {} fica com {} e {} com {}?",
                    at::nome(c.id),
                    m.rotulo(c.id),
                    at::nome(c.outro),
                    m.rotulo(c.outro)
                )
            } else {
                tr!("Escolha outra tecla.").to_owned()
            };
            txt(p, &f.regular, 13.0, ui::MUTED(), sub);
        });
        if da_pra {
            let a = acao(Acao::TrocarOsDois);
            button(p, f, Kind::Secondary, tr!("Trocar os dois"), a, None);
        }
        button(
            p,
            f,
            Kind::Ghost,
            tr!("Cancelar"),
            acao(Acao::Cancelar),
            None,
        );
    });
}

/// O cartão "Regras" da tela 83.
fn regras(p: P, f: &Fonts) {
    sized_card(p, card_node()).with_children(|p| {
        txt(p, &f.bold, 16.0, ui::TEXT(), tr!("Regras"));
        for t in [
            tr!("· Espaço, Esc e Tab são fixos: o jogo depende deles."),
            tr!("· Com um modal aberto, só os atalhos dele valem."),
            tr!("· Atalhos ficam no aparelho, fora do save."),
        ] {
            txt(p, &f.regular, 13.0, ui::MUTED(), t);
        }
    });
}
