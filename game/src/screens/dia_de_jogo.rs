//! Frente UP (G7 e G10 da 4.3): o que faltava no pre-jogo (tela 25: a
//! camisa, a forca por setor, a chance pelo motor e o banco), o cartao
//! "Efeitos" do pos-jogo (tela 28) e a demissao como modal sobre o Inicio
//! (tela 30).

use bevy::prelude::*;
use uaifoot_engine::views::partida_extras::{LadoExtrasView, PreJogoExtrasView};

use super::{Modal, P, card_node, grow, modal_shadow, sized_card, spaced};
use crate::ui::{self, Fonts, Kind, body, button, label, row, strong, txt};
use crate::up::Up;
use crate::{Action, Game};

/// A camisa desenhada (a mesma do gramado da Tatica), de `lado` px.
fn camisa(p: P, f: &Fonts, cor: Color, lado: f32) {
    p.spawn(Node {
        width: px(lado),
        height: px(lado),
        ..default()
    })
    .with_children(|p| {
        let n = || Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        };
        p.spawn((n(), ImageNode::new(f.shirt.clone()).with_color(cor)));
        p.spawn((
            n(),
            ImageNode::new(f.shirt_line.clone()).with_color(ui::BORDER()),
        ));
    });
}

/// Tela 25: as camisas do clube do usuario, a escolhida com contorno verde.
/// A escolha vale para o gramado ao vivo (`live_kits`); o rival se ajusta.
pub fn camisas(p: P, g: &Game, f: &Fonts, clube: u32, kit: &str) {
    let Some(c) = &g.career else { return };
    let opcoes = c.shirt_options(clube, Some(kit).filter(|k| !k.is_empty()));
    let atual =
        g.up.camisa
            .clone()
            .or_else(|| opcoes.first().cloned())
            .unwrap_or_default();
    p.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::End,
        row_gap: px(4),
        ..default()
    })
    .with_children(|p| {
        label(p, f, tr!("Camisa"));
        p.spawn(row(4)).with_children(|p| {
            let mut vistas: Vec<&String> = Vec::new();
            for o in &opcoes {
                if vistas.contains(&o) {
                    continue;
                }
                vistas.push(o);
                let marcada = o.eq_ignore_ascii_case(&atual);
                p.spawn((
                    Node {
                        padding: UiRect::all(px(3)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(6)),
                        ..default()
                    },
                    BorderColor::all(if marcada { ui::ACCENT() } else { ui::BORDER() }),
                    BackgroundColor(ui::ELEVATED()),
                    ui::BtnStyle {
                        idle: ui::ELEVATED(),
                        hover: ui::SUBTLE(),
                    },
                    bevy::picking::hover::Hovered::default(),
                    Action::Up(Up::Camisa(o.clone())),
                ))
                .with_children(|p| camisa(p, f, ui::hex(o), 22.0));
            }
        });
    });
}

/// Uma barra de setor: os dois numeros e as duas barras (tela 25).
fn setor(p: P, f: &Fonts, nome: &str, a: u8, b: u8, cores: [Color; 2]) {
    p.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(2),
        width: Val::Percent(100.0),
        ..default()
    })
    .with_children(|p| {
        label(p, f, nome);
        p.spawn(Node {
            align_items: AlignItems::Center,
            width: Val::Percent(100.0),
            ..row(8)
        })
        .with_children(|p| {
            txt(p, &f.mono, 13.0, ui::TEXT(), a.to_string());
            for (v, cor) in [(a, cores[0]), (b, cores[1])] {
                p.spawn((
                    Node {
                        flex_grow: 1.0,
                        height: px(6),
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(ui::SUBTLE()),
                ))
                .with_children(|p| {
                    p.spawn((
                        Node {
                            width: Val::Percent(f32::from(v.min(100))),
                            height: Val::Percent(100.0),
                            border_radius: BorderRadius::all(px(3)),
                            ..default()
                        },
                        BackgroundColor(cor),
                    ));
                });
            }
            txt(p, &f.mono, 13.0, ui::TEXT(), b.to_string());
        });
    });
}

/// A forca media dos titulares de um lado (as tres linhas juntas).
fn forca(l: &LadoExtrasView) -> u16 {
    let s = &l.setores;
    (u16::from(s.defesa) + u16::from(s.meio) + u16::from(s.ataque)) / 3
}

/// Tela 25, a coluna do meio: "63 × 72", as barras por setor e a chance pelo
/// motor. `cores` sao as camisas dos dois lados (mandante, visitante).
pub fn centro(p: P, f: &Fonts, x: &PreJogoExtrasView, cores: [Color; 2]) {
    let [a, b] = &x.lados;
    sized_card(p, card_node()).with_children(|p| {
        p.spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            width: Val::Percent(100.0),
            ..default()
        })
        .with_children(|p| {
            let placar = format!("{} × {}", forca(a), forca(b));
            txt(p, &f.display, 28.0, ui::TEXT(), placar);
            label(p, f, tr!("força dos titulares"));
        });
        setor(
            p,
            f,
            tr!("Defesa"),
            a.setores.defesa,
            b.setores.defesa,
            cores,
        );
        setor(p, f, tr!("Meio"), a.setores.meio, b.setores.meio, cores);
        setor(
            p,
            f,
            tr!("Ataque"),
            a.setores.ataque,
            b.setores.ataque,
            cores,
        );
    });
    if let Some(ch) = &x.chance {
        sized_card(p, card_node()).with_children(|p| {
            label(p, f, tr!("Chance pelo motor"));
            p.spawn(Node {
                justify_content: JustifyContent::SpaceEvenly,
                width: Val::Percent(100.0),
                ..row(8)
            })
            .with_children(|p| {
                for (v, nome, cor) in [
                    (ch.vitoria, tr!("vitória"), ui::ACCENT()),
                    (ch.empate, tr!("empate"), ui::TEXT()),
                    (ch.derrota, tr!("derrota"), ui::DANGER()),
                ] {
                    p.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|p| {
                        txt(p, &f.bold, 16.0, cor, format!("{v}%"));
                        label(p, f, nome);
                    });
                }
            });
        });
    }
}

/// Tela 25: "▸ Banco (7) nomes..." no pe do cartao de cada time; aberto, a
/// lista com a posicao e a forca.
pub fn banco(p: P, g: &Game, f: &Fonts, l: &LadoExtrasView, lado: usize) {
    let aberto = g.up.banco == Some(lado);
    p.spawn((
        Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            width: Val::Percent(100.0),
            padding: UiRect::axes(px(10), px(8)),
            border_radius: BorderRadius::all(px(6)),
            ..row(8)
        },
        BackgroundColor(ui::ELEVATED()),
        ui::BtnStyle {
            idle: ui::ELEVATED(),
            hover: ui::SUBTLE(),
        },
        bevy::picking::hover::Hovered::default(),
        Action::Up(Up::Banco(lado)),
    ))
    .with_children(|p| {
        p.spawn(row(8)).with_children(|p| {
            let seta = if aberto { "▾" } else { "▸" };
            strong(p, f, trf!("{} Banco ({})", seta, l.banco.len()));
            if !aberto {
                let nomes: Vec<&str> = l.banco.iter().take(4).map(|r| r.nome.as_str()).collect();
                let mais = if l.banco.len() > 4 { "..." } else { "" };
                label(p, f, format!("{}{mais}", nomes.join(", ")));
            }
        });
        let acao = if aberto { tr!("fechar") } else { tr!("abrir") };
        txt(p, &f.bold, 13.0, ui::ACCENT(), acao);
    });
    if aberto {
        for r in &l.banco {
            p.spawn(spaced(8)).with_children(|p| {
                p.spawn(row(8)).with_children(|p| {
                    super::pill(p, f, crate::i18n::td(&r.pos), ui::MUTED());
                    super::player_link(p, f, r.jogador.0, &r.nome);
                });
                txt(p, &f.mono, 13.0, ui::TEXT(), r.forca.to_string());
            });
        }
    }
}

/// Tela 28: o cartao "Efeitos" (torcida, diretoria, bilheteria, lesoes).
pub fn efeitos(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let Some(e) = c.match_effects() else { return };
    let delta = |p: P, v: Option<i16>| match v {
        Some(d) if d > 0 => txt(p, &f.bold, 13.0, ui::ACCENT(), format!("▲ +{d}")),
        Some(d) if d < 0 => txt(p, &f.bold, 13.0, ui::DANGER(), format!("▼ {d}")),
        Some(_) => txt(p, &f.bold, 13.0, ui::MUTED(), "= 0"),
        None => txt(p, &f.bold, 13.0, ui::MUTED(), "—"),
    };
    sized_card(p, card_node()).with_children(|p| {
        strong(p, f, tr!("Efeitos"));
        p.spawn(spaced(8)).with_children(|p| {
            body(p, f, tr!("Torcida"));
            delta(p, e.torcida);
        });
        p.spawn(spaced(8)).with_children(|p| {
            body(p, f, tr!("Diretoria"));
            delta(p, e.diretoria);
        });
        p.spawn(spaced(8)).with_children(|p| {
            body(p, f, tr!("Bilheteria"));
            match e.bilheteria {
                Some(m) => txt(p, &f.bold, 13.0, ui::ACCENT(), ui::money(m.0)),
                None => label(p, f, tr!("fora de casa")),
            }
        });
        p.spawn(spaced(8)).with_children(|p| {
            body(p, f, tr!("Lesões"));
            if e.lesoes.is_empty() {
                txt(p, &f.bold, 13.0, ui::TEXT(), tr!("nenhuma"));
            }
        });
        for l in &e.lesoes {
            p.spawn(spaced(8)).with_children(|p| {
                super::player_link(p, f, l.jogador.0, &l.nome);
                label(p, f, trf!("{}' · {} dias fora", l.minuto, l.dias));
            });
        }
    });
}

/// Tela 30: a demissao como modal sobre o Inicio: o motivo, os numeros e
/// "Procurar clube" (Enter) ou "Ver carreira".
pub fn demissao(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let v = c.dismissal();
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
    ))
    .with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(600),
                max_width: Val::Percent(94.0),
                padding: UiRect::all(px(24)),
                row_gap: px(16),
                ..card_node()
            },
        )
        .insert((BorderColor::all(ui::DANGER()), modal_shadow()))
        .with_children(|p| {
            p.spawn(row(14)).with_children(|p| {
                p.spawn((
                    Node {
                        width: px(48),
                        height: px(48),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(24)),
                        ..default()
                    },
                    BorderColor::all(ui::DANGER()),
                ))
                .with_children(|p| txt(p, &f.bold, 22.0, ui::DANGER(), "!"));
                p.spawn(super::col_node(2)).with_children(|p| {
                    txt(p, &f.bold, 12.0, ui::DANGER(), tr!("DIRETORIA"));
                    let t = if super::phone() { 20.0 } else { 24.0 };
                    txt(p, &f.bold, t, ui::TEXT(), tr!("Você foi demitido"));
                });
            });
            let clube = v.club.as_ref().map(|k| k.name.clone()).unwrap_or_default();
            body(p, f, motivo(&v.reason_key));
            body(
                p,
                f,
                trf!(
                    "O {} agradece o trabalho e paga a multa do contrato.",
                    clube
                ),
            );
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(10),
                ..row(10)
            })
            .with_children(|p| {
                let caixa = |p: P, rotulo: &str, valor: String, cor: Color| {
                    p.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            flex_grow: 1.0,
                            min_width: px(150),
                            padding: UiRect::all(px(14)),
                            row_gap: px(6),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(10)),
                            ..default()
                        },
                        BorderColor::all(ui::BORDER()),
                    ))
                    .with_children(|p| {
                        txt(p, &f.bold, 12.0, ui::MUTED(), rotulo.to_uppercase());
                        txt(p, &f.bold, 22.0, cor, valor);
                    });
                };
                caixa(
                    p,
                    tr!("Multa recebida"),
                    ui::money(v.severance_cents.0),
                    ui::TEXT(),
                );
                let rep = |r: u8| ui::decimal(u16::from(r) / 2, 1, 1);
                let seta = format!("{} → {}", rep(v.reputation_before), rep(v.reputation_after));
                let cor = if v.reputation_delta < 0 {
                    ui::DANGER()
                } else {
                    ui::TEXT()
                };
                caixa(p, tr!("Reputação"), seta, cor);
            });
            p.spawn(spaced(10)).with_children(|p| {
                let k = Action::Go(crate::Screen::Career);
                button(p, f, Kind::Secondary, tr!("Ver carreira"), k, None);
                let enter = Some((KeyCode::Enter, "Enter"));
                let a = Action::AfterSeason;
                button(p, f, Kind::Primary, tr!("Procurar clube"), a, enter);
            });
        });
    });
}

/// O motivo da demissao pela chave do motor.
fn motivo(k: &str) -> &'static str {
    match k {
        "ultimatoFalhou" => tr!("A diretoria deu um ultimato e o time não respondeu."),
        _ => tr!("A confiança da diretoria caiu abaixo do limite."),
    }
}

/// Tela 25: as tres colunas (time, centro, time) quando o motor tem os
/// extras; `cartao` desenha o cartao de um time.
pub fn tres_colunas(
    p: P,
    x: Option<&PreJogoExtrasView>,
    f: &Fonts,
    cores: [Color; 2],
    cartao: impl Fn(P, usize),
) {
    p.spawn(Node {
        align_items: AlignItems::Start,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(16),
        ..row(16)
    })
    .with_children(|p| {
        p.spawn(grow()).with_children(|p| cartao(p, 0));
        if let Some(x) = x {
            p.spawn(Node {
                flex_direction: FlexDirection::Column,
                width: if super::phone() {
                    Val::Percent(100.0)
                } else {
                    px(250)
                },
                row_gap: px(12),
                ..default()
            })
            .with_children(|p| centro(p, f, x, cores));
        }
        p.spawn(grow()).with_children(|p| cartao(p, 1));
    });
}
