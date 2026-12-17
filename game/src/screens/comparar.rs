//! Tela 80 (180, 280): comparar até 3 jogadores lado a lado, sobre a
//! `comparar_view` do motor (os atributos da posição do primeiro, do maior
//! peso ao menor, e o único melhor de cada linha com o ▲ verde). Com 2
//! marcados, a terceira coluna convida a marcar mais um com X.

use bevy::prelude::*;
use uaifoot_core::PlayerId;
use uaifoot_core::rules::Attribute;

use super::{Modal, P, Scrollable, modal_shadow};
use crate::career::Shown;
use crate::ui::{self, Fonts, Kind, button, col, label, row, txt};
use crate::um::{Acao, MAX_COMPARAR};
use crate::{Action, Game};

/// Largura do rótulo da linha e de cada coluna de jogador.
const ROTULO: f32 = 150.0;
const COLUNA: f32 = 250.0;

/// O nome do atributo na tela.
fn nome(a: Attribute) -> &'static str {
    use Attribute as A;
    match a {
        A::Finalizacao => tr!("Finalização"),
        A::Passe => tr!("Passe"),
        A::Drible => tr!("Drible"),
        A::Cruzamento => tr!("Cruzamento"),
        A::Desarme => tr!("Desarme"),
        A::Cabeceio => tr!("Cabeceio"),
        A::Velocidade => tr!("Velocidade"),
        A::Resistencia => tr!("Resistência"),
        A::Forca => tr!("Força"),
        A::Posicionamento | A::PosicionamentoGoleiro => tr!("Posicionamento"),
        A::Decisao => tr!("Decisão"),
        A::Lideranca => tr!("Liderança"),
        A::Temperamento => tr!("Temperamento"),
        A::Reflexo => tr!("Reflexo"),
        A::SaidaDoGol => tr!("Saída do gol"),
    }
}

/// As iniciais do nome, para o círculo do cabeçalho.
fn iniciais(nome: &str) -> String {
    nome.split_whitespace()
        .filter_map(|p| p.chars().next())
        .take(2)
        .collect()
}

/// O modal da tela 80.
pub fn overlay(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let ids: Vec<PlayerId> = g.compare.iter().map(|&i| PlayerId(i)).collect();
    let w = &c.session.sim_state().world;
    let Some(v) = uaifoot_engine::views::comparar::comparar_view(w, &ids)
        .map_err(crate::erros::mensagem)
        .shown()
    else {
        return;
    };
    let cel = g.phone;
    // celular: as colunas encolhem para caber 3 em 360 px
    let (rotulo, coluna) = if cel { (96.0, 82.0) } else { (ROTULO, COLUNA) };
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
        GlobalZIndex(21),
        Modal,
        Action::Dismiss,
    ))
    .with_children(|p| {
        p.spawn((
            Node {
                width: px(rotulo + coluna * MAX_COMPARAR as f32 + 60.0),
                max_width: Val::Percent(96.0),
                max_height: Val::Percent(92.0),
                overflow: Overflow::scroll_y(),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(if cel { 14.0 } else { 26.0 })),
                row_gap: px(6),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(14)),
                ..default()
            },
            BackgroundColor(ui::SURFACE()),
            BorderColor::all(ui::BORDER()),
            Scrollable,
            ScrollPosition(Vec2::new(0.0, g.scroll)),
            Action::Noop,
            modal_shadow(),
        ))
        .with_children(|p| {
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..row(10)
            })
            .with_children(|p| {
                p.spawn(row(10)).with_children(|p| {
                    txt(p, &f.bold, 20.0, ui::TEXT(), tr!("Comparar jogadores"));
                    super::pill(
                        p,
                        f,
                        trf!("{} de {}", v.jogadores.len(), MAX_COMPARAR),
                        ui::MUTED(),
                    );
                });
                p.spawn(row(8)).with_children(|p| {
                    let limpar = Action::Um(Acao::CompararLimpar);
                    button(p, f, Kind::Secondary, tr!("Limpar"), limpar, None);
                    let esc = Some((KeyCode::Escape, tr!("Esc")));
                    button(p, f, Kind::Ghost, tr!("Fechar"), Action::Dismiss, esc);
                });
            });
            // cabeçalho: um bloco por jogador e o convite no lugar vago
            p.spawn(row(0)).with_children(|p| {
                p.spawn(Node {
                    width: px(rotulo),
                    flex_shrink: 0.0,
                    ..default()
                });
                for j in &v.jogadores {
                    p.spawn(Node {
                        width: px(coluna),
                        flex_shrink: 0.0,
                        align_items: AlignItems::Center,
                        ..row(8)
                    })
                    .with_children(|p| {
                        if !cel {
                            p.spawn((
                                Node {
                                    width: px(40),
                                    height: px(40),
                                    flex_shrink: 0.0,
                                    border_radius: BorderRadius::all(px(20)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(ui::ELEVATED()),
                            ))
                            .with_children(|p| {
                                txt(p, &f.bold, 14.0, ui::TEXT(), iniciais(&j.nome));
                            });
                        }
                        p.spawn(Node {
                            min_width: px(0),
                            flex_shrink: 1.0,
                            ..col(2)
                        })
                        .with_children(|p| {
                            let a = Action::OpenPlayer(j.jogador.0);
                            button(p, f, Kind::Ghost, &j.nome, a, None);
                            label(
                                p,
                                f,
                                trf!(
                                    "{} · {} anos · força {}",
                                    crate::i18n::td(&j.pos),
                                    j.idade,
                                    j.forca
                                ),
                            );
                        });
                    });
                }
            });
            let fmt_d = |d: Option<uaifoot_core::Date>| {
                d.map_or_else(|| tr!("Livre").to_owned(), |d| d.year().to_string())
            };
            let linhas_fixas: [(&str, Vec<String>); 3] = [
                (
                    tr!("Valor"),
                    v.jogadores.iter().map(|j| ui::money(j.valor.0)).collect(),
                ),
                (
                    tr!("Salário"),
                    v.jogadores
                        .iter()
                        .map(|j| j.salario.map_or("–".into(), |s| ui::money(s.0)))
                        .collect(),
                ),
                (
                    tr!("Contrato até"),
                    v.jogadores.iter().map(|j| fmt_d(j.contrato_ate)).collect(),
                ),
            ];
            for (k, vals) in linhas_fixas {
                linha(p, f, k, rotulo, coluna, |p, i| {
                    txt(p, &f.bold, 14.0, ui::TEXT(), vals[i].clone());
                }, v.jogadores.len());
            }
            for l in &v.linhas {
                linha(p, f, nome(l.atributo), rotulo, coluna, |p, i| {
                    let val = l.valores[i];
                    let melhor = l.melhor == Some(i);
                    let cor = if melhor { ui::ACCENT() } else { ui::MUTED() };
                    if !cel {
                        p.spawn(Node {
                            width: px(coluna * 0.5),
                            ..default()
                        })
                        .with_children(|p| ui::meter(p, val.min(100), cor));
                    }
                    let t = if melhor {
                        format!("{val} ▲")
                    } else {
                        val.to_string()
                    };
                    let tc = if melhor { ui::ACCENT() } else { ui::TEXT() };
                    txt(p, &f.mono, 14.0, tc, t);
                }, v.jogadores.len());
            }
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(8),
                padding: UiRect::top(px(10)),
                ..row(10)
            })
            .with_children(|p| {
                label(
                    p,
                    f,
                    tr!("▲ verde = melhor entre os comparados. C na Ficha ou no Elenco adiciona o jogador; até 3."),
                );
                if let Some(j) = v.jogadores.last() {
                    let a = Action::OpenPlayer(j.jogador.0);
                    let t = trf!("Abrir ficha de {}", j.nome);
                    button(p, f, Kind::Secondary, &t, a, None);
                }
            });
        });
    });
}

/// Uma linha da tabela: o rótulo, uma célula por jogador e, no lugar vago,
/// o convite a marcar mais um (só na primeira linha, para não repetir).
fn linha(
    p: P,
    f: &Fonts,
    rotulo_txt: &str,
    rotulo: f32,
    coluna: f32,
    celula: impl Fn(P, usize),
    n: usize,
) {
    p.spawn((
        Node {
            padding: UiRect::vertical(px(6)),
            border: UiRect::top(px(1)),
            align_items: AlignItems::Center,
            ..row(0)
        },
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        p.spawn(Node {
            width: px(rotulo),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|p| label(p, f, rotulo_txt));
        for i in 0..n {
            p.spawn(Node {
                width: px(coluna),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                ..row(8)
            })
            .with_children(|p| celula(p, i));
        }
        if n < MAX_COMPARAR {
            p.spawn(Node {
                width: px(coluna),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|p| {
                if rotulo_txt == tr!("Valor") {
                    txt(
                        p,
                        &f.regular,
                        12.0,
                        ui::MUTED(),
                        tr!("+ Marque mais um em Comparar, no Elenco ou na ficha (C)"),
                    );
                }
            });
        }
    });
}
