//! G11 (tela 41, 141, 241): a proposta de compra em modal. O valor ao clube
//! com − e +, as parcelas (à vista, 3× ou 6×), a chance de aceitar pela
//! `chance_de_aceite` do motor, a verba e a janela. O contrato do atleta se
//! acerta depois que o clube aceita (o `PedidoMercado::Propor` não leva
//! salário nem anos), então o bloco "Ao jogador" do desenho mostra o que ele
//! ganha hoje e o passo seguinte, sem − e +.

use bevy::prelude::*;
use uaifoot_core::mercado::ofertas::{self, TipoOferta};
use uaifoot_core::mercado::pedidos::PedidoMercado;
use uaifoot_core::{Money, PlayerId};
use uaifoot_engine::views::mercado::{RespostaEstimada, chance_de_aceite};

use super::{P, modal_shadow, overlay, pill};
use crate::ui::{self, Fonts, Kind, button, col, label, row, txt};
use crate::um::{Acao, Proposta};
use crate::{Action, Game};

/// As parcelas que o modal oferece (o motor aceita de 1 a 12).
pub const PARCELAS: [u8; 3] = [1, 3, 6];

/// O passo do − e do +: 5% do pedido do clube, no mínimo R$ 1 mil.
pub fn passo(pedido: Money) -> i64 {
    (pedido.0 / 20).max(100_000)
}

/// O pedido que o "Enviar proposta" manda.
pub fn pedido(r: &Proposta) -> PedidoMercado {
    PedidoMercado::Propor {
        jogador: PlayerId(r.jogador),
        tipo: TipoOferta::Compra,
        valor: r.valor,
        parcelas: r.parcelas,
        revenda_bps: 0,
        bonus: Money::ZERO,
    }
}

/// O modal aberto, se houver.
pub fn modal(p: P, g: &Game, f: &Fonts) {
    let (Some(c), Some(r)) = (&g.career, &g.um.proposta) else {
        return;
    };
    let w = &c.session.sim_state().world;
    let id = PlayerId(r.jogador);
    let Some(d) = c.player(r.jogador).ok() else {
        return;
    };
    let pedido_clube = ofertas::pedido_do_clube(w, id);
    let chance = chance_de_aceite(w, id, TipoOferta::Compra, r.valor, Money::ZERO);
    let verba = c.my_club().map(|k| ofertas::orcamento(w, k));
    // a recusa do motor antes do clique (janela fechada, verba, negociação aberta)
    let recusa = uaifoot_core::mercado::pedidos::validar(w, &pedido(r))
        .err()
        .map(crate::erros::mensagem);
    overlay(p).with_children(|p| {
        p.spawn((
            Node {
                width: px(640),
                max_width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(if g.phone { 16.0 } else { 24.0 })),
                row_gap: px(14),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(14)),
                ..default()
            },
            BackgroundColor(ui::SURFACE()),
            BorderColor::all(ui::BORDER()),
            modal_shadow(),
            Action::Noop,
        ))
        .with_children(|p| {
            p.spawn(Node {
                align_items: AlignItems::Center,
                ..row(12)
            })
            .with_children(|p| {
                pill(p, f, crate::i18n::td(&d.pos).to_owned(), ui::INFO());
                p.spawn(col(2)).with_children(|p| {
                    txt(p, &f.bold, 20.0, ui::TEXT(), trf!("Propor a {}", d.name));
                    let clube = d
                        .club
                        .as_ref()
                        .map_or(tr!("Sem clube").into(), |k| k.name.clone());
                    label(
                        p,
                        f,
                        trf!("{} anos · força {} · {}", d.age, d.overall, clube),
                    );
                });
            });
            p.spawn(Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(10),
                ..row(10)
            })
            .with_children(|p| {
                bloco(p, |p| {
                    txt(
                        p,
                        &f.bold,
                        12.0,
                        ui::MUTED(),
                        tr!("Ao clube").to_uppercase(),
                    );
                    p.spawn(Node {
                        align_items: AlignItems::Center,
                        ..row(10)
                    })
                    .with_children(|p| {
                        let menos = Action::Um(Acao::PropostaValor(-1));
                        if r.valor.0 > 0 {
                            button(p, f, Kind::Secondary, "−", menos, None);
                        } else {
                            ui::button_off(p, f, Kind::Secondary, "−", None, tr!("Já em zero"), "");
                        }
                        txt(p, &f.bold, 18.0, ui::TEXT(), ui::money(r.valor.0));
                        let mais = Action::Um(Acao::PropostaValor(1));
                        button(p, f, Kind::Secondary, "+", mais, None);
                    });
                    label(p, f, trf!("pedido: {}", ui::money(pedido_clube.0)));
                    p.spawn(Node {
                        align_items: AlignItems::Center,
                        flex_wrap: FlexWrap::Wrap,
                        ..row(6)
                    })
                    .with_children(|p| {
                        label(p, f, tr!("Pagamento"));
                        for n in PARCELAS {
                            let t = if n == 1 {
                                tr!("À vista").to_owned()
                            } else {
                                format!("{n}×")
                            };
                            let k = if r.parcelas == n {
                                Kind::ChipOn
                            } else {
                                Kind::Chip
                            };
                            button(p, f, k, &t, Action::Um(Acao::PropostaParcelas(n)), None);
                        }
                    });
                });
                bloco(p, |p| {
                    txt(
                        p,
                        &f.bold,
                        12.0,
                        ui::MUTED(),
                        tr!("Ao jogador").to_uppercase(),
                    );
                    let hoje = w.mercado.contratos.get(&id).map(|k| (k.salario, k.fim));
                    if let Some((s, fim)) = hoje {
                        txt(p, &f.bold, 18.0, ui::TEXT(), trf!("{}/mês", ui::money(s.0)));
                        label(p, f, trf!("ganha hoje · contrato até {}", fim.year()));
                    }
                    label(
                        p,
                        f,
                        tr!("Salário e anos se acertam com ele depois que o clube aceitar."),
                    );
                });
            });
            // chance de aceitar e a verba
            p.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(px(14)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(10)),
                    ..col(8)
                },
                BackgroundColor(ui::ELEVATED()),
                BorderColor::all(ui::BORDER()),
            ))
            .with_children(|p| {
                let (pct, texto, cor) = match chance {
                    Some(k) => {
                        let (t, cor) = match k.resposta {
                            RespostaEstimada::Aceita => (tr!("aceita"), ui::ACCENT()),
                            RespostaEstimada::Contraproposta => {
                                (tr!("contraproposta provável"), ui::WARN())
                            }
                            RespostaEstimada::Recusa => (tr!("recusa"), ui::DANGER_TEXT()),
                        };
                        (k.chance_pct, trf!("Clube: {} · {}%", t, k.chance_pct), cor)
                    }
                    None => (0, tr!("Clube: sem estimativa").to_owned(), ui::MUTED()),
                };
                p.spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    ..row(8)
                })
                .with_children(|p| {
                    txt(
                        p,
                        &f.bold,
                        12.0,
                        ui::MUTED(),
                        tr!("Chance de aceitar").to_uppercase(),
                    );
                    txt(p, &f.bold, 13.0, cor, texto);
                });
                ui::meter(p, pct, cor);
                if let Some(v) = verba {
                    let entrada = Money(r.valor.0 / i64::from(r.parcelas.max(1)));
                    let (t, ok) = if entrada.0 <= v.0 {
                        (
                            trf!(
                                "Verba {}: a entrada de {} cabe.",
                                ui::money(v.0),
                                ui::money(entrada.0)
                            ),
                            true,
                        )
                    } else {
                        (
                            trf!(
                                "Verba {}: faltam {} para a entrada.",
                                ui::money(v.0),
                                ui::money(entrada.0 - v.0)
                            ),
                            false,
                        )
                    };
                    let cor = if ok { ui::TEXT() } else { ui::DANGER_TEXT() };
                    txt(p, &f.regular, 13.0, cor, t);
                }
            });
            if let Some(motivo) = &recusa {
                aviso(p, f, motivo.clone());
            }
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                ..row(10)
            })
            .with_children(|p| {
                let esc = Some((KeyCode::Escape, tr!("Esc")));
                button(p, f, Kind::Ghost, tr!("Cancelar"), Action::Dismiss, esc);
                let t = tr!("Enviar proposta");
                match &recusa {
                    None => {
                        let enter = Some((KeyCode::Enter, tr!("Enter")));
                        let a = Action::Um(Acao::PropostaEnviar);
                        button(p, f, Kind::Primary, t, a, enter);
                    }
                    Some(motivo) => ui::button_off(p, f, Kind::Primary, t, None, motivo, ""),
                }
            });
        });
    });
}

/// Um dos dois blocos lado a lado (no celular, um embaixo do outro).
fn bloco(p: P, corpo: impl FnOnce(P)) {
    p.spawn((
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(240),
            padding: UiRect::all(px(14)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..col(8)
        },
        BackgroundColor(ui::ELEVATED()),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(corpo);
}

/// A faixa âmbar de aviso do desenho.
fn aviso(p: P, f: &Fonts, t: String) {
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::all(px(10)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(ui::WARN().with_alpha(0.1)),
        BorderColor::all(ui::WARN().with_alpha(0.5)),
    ))
    .with_children(|p| txt(p, &f.regular, 13.0, ui::TEXT(), t));
}
