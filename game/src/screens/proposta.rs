//! G11 (tela 41, 141, 241): a proposta de compra em modal. O valor ao clube
//! com − e +, as parcelas (à vista, 3× ou 6×), o salário com − e + e os anos
//! de contrato ao jogador, a chance de aceitar dos dois lados (clube pela
//! `chance_de_aceite` do motor, atleta pela `resposta_do_jogador`), a folha
//! contra o teto e a faixa "se aceitarem, ele chega em". O pedido vai como
//! `PedidoMercado::ProporComTermos`: com o clube de acordo, o contrato segue
//! direto ao atleta.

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
/// Os anos de contrato que o modal oferece (o motor aceita de 1 a 5).
pub const ANOS: [u8; 3] = [2, 3, 4];

/// O passo do − e do + (valor e salário): 5% do pedido, no mínimo R$ 1 mil.
pub fn passo(pedido: Money) -> i64 {
    (pedido.0 / 20).max(100_000)
}

/// O pedido que o "Enviar proposta" manda: o valor ao clube e o contrato
/// ao atleta (as luvas que ele pede, para o salário decidir a resposta).
pub fn pedido(w: &uaifoot_core::World, r: &Proposta) -> PedidoMercado {
    let id = PlayerId(r.jogador);
    let luvas = uaifoot_core::gestao::clube_do_usuario(w)
        .map_or(Money::ZERO, |k| ofertas::exigencia(w, id, k).luvas);
    PedidoMercado::ProporComTermos {
        jogador: id,
        tipo: TipoOferta::Compra,
        valor: r.valor,
        parcelas: r.parcelas,
        revenda_bps: 0,
        bonus: Money::ZERO,
        termos: ofertas::TermosJogador {
            salario: r.salario,
            anos: r.anos,
            luvas,
        },
    }
}

/// "alta", "média" ou "baixa" e a cor, para a linha da chance.
fn nivel(n: u8) -> (&'static str, Color) {
    match n {
        2 => (tr!("alta"), ui::ACCENT()),
        1 => (tr!("média"), ui::WARN()),
        _ => (tr!("baixa"), ui::DANGER_TEXT()),
    }
}

/// O bloco − valor + do desenho (valor ao clube, salário ao jogador).
fn ajuste(p: P, f: &Fonts, valor: String, menos: Option<Action>, mais: Action) {
    p.spawn(Node {
        align_items: AlignItems::Center,
        ..row(10)
    })
    .with_children(|p| {
        match menos {
            Some(a) => button(p, f, Kind::Secondary, "−", a, None),
            None => ui::button_off(p, f, Kind::Secondary, "−", None, tr!("Já no mínimo"), ""),
        }
        txt(p, &f.bold, 18.0, ui::TEXT(), valor);
        button(p, f, Kind::Secondary, "+", mais, None);
    });
}

/// O segmentado do desenho: `rotulo` e as opções em chips.
fn segmentado(p: P, f: &Fonts, rotulo: &str, opcoes: &[(String, bool, Action)]) {
    p.spawn(Node {
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        ..row(6)
    })
    .with_children(|p| {
        label(p, f, rotulo);
        for (t, on, a) in opcoes {
            let k = if *on { Kind::ChipOn } else { Kind::Chip };
            button(p, f, k, t, a.clone(), None);
        }
    });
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
    let meu = c.my_club();
    let pede = meu.map(|k| ofertas::exigencia(w, id, k));
    let chance = chance_de_aceite(w, id, TipoOferta::Compra, r.valor, Money::ZERO);
    let pedido = pedido(w, r);
    // a recusa do motor antes do clique (janela fechada, verba, negociação aberta)
    let recusa = uaifoot_core::mercado::pedidos::validar(w, &pedido)
        .err()
        .map(crate::erros::mensagem);
    let termos = match pedido {
        PedidoMercado::ProporComTermos { termos, .. } => Some(termos),
        _ => None,
    };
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
                    let fim = w.mercado.contratos.get(&id).map(|k| k.fim.year());
                    let info = match fim {
                        Some(a) => trf!(
                            "{} anos · força {} · {} · contrato até {}",
                            d.age,
                            d.overall,
                            clube,
                            a
                        ),
                        None => trf!("{} anos · força {} · {}", d.age, d.overall, clube),
                    };
                    label(p, f, info);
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
                    let menos = (r.valor.0 > 0).then_some(Action::Um(Acao::PropostaValor(-1)));
                    let mais = Action::Um(Acao::PropostaValor(1));
                    ajuste(p, f, ui::money(r.valor.0), menos, mais);
                    label(p, f, trf!("pedido: {}", ui::money(pedido_clube.0)));
                    let opcoes: Vec<_> = PARCELAS
                        .iter()
                        .map(|&n| {
                            let t = if n == 1 {
                                tr!("À vista").to_owned()
                            } else {
                                format!("{n}×")
                            };
                            (t, r.parcelas == n, Action::Um(Acao::PropostaParcelas(n)))
                        })
                        .collect();
                    segmentado(p, f, tr!("Pagamento"), &opcoes);
                });
                bloco(p, |p| {
                    txt(
                        p,
                        &f.bold,
                        12.0,
                        ui::MUTED(),
                        tr!("Ao jogador").to_uppercase(),
                    );
                    let passo = passo(pede.map_or(r.salario, |t| t.salario));
                    let menos =
                        (r.salario.0 > passo).then_some(Action::Um(Acao::PropostaSalario(-1)));
                    let mais = Action::Um(Acao::PropostaSalario(1));
                    ajuste(p, f, trf!("{}/mês", ui::money(r.salario.0)), menos, mais);
                    let hoje = w.mercado.contratos.get(&id).map(|k| k.salario);
                    let linha = match (pede, hoje) {
                        (Some(t), Some(s)) => trf!(
                            "pede {} · ganha hoje {}",
                            ui::money(t.salario.0),
                            ui::money(s.0)
                        ),
                        (Some(t), None) => trf!("pede {}", ui::money(t.salario.0)),
                        _ => String::new(),
                    };
                    label(p, f, linha);
                    let opcoes: Vec<_> = ANOS
                        .iter()
                        .map(|&n| {
                            let t = trf!("{} anos", n);
                            (t, r.anos == n, Action::Um(Acao::PropostaAnos(n)))
                        })
                        .collect();
                    segmentado(p, f, tr!("Contrato"), &opcoes);
                });
            });
            // chance de aceitar dos dois lados e a folha contra o teto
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
                let clube = chance.map(|k| match k.resposta {
                    RespostaEstimada::Aceita => 2,
                    RespostaEstimada::Contraproposta => 1,
                    RespostaEstimada::Recusa => 0,
                });
                let jogador =
                    pede.zip(termos).map(|(pede, t)| {
                        match ofertas::resposta_do_jogador(pede, t, id) {
                            Some(true) => 2,
                            Some(false) => 1,
                            None => 0,
                        }
                    });
                // a barra segue o lado mais difícil
                let pct = chance.map_or(100, |k| k.chance_pct);
                let pior = clube.unwrap_or(2).min(jogador.unwrap_or(2));
                let pct = match jogador {
                    Some(0) => pct.min(10),
                    Some(1) => pct.min(60),
                    _ => pct,
                };
                let (_, cor) = nivel(pior);
                let texto = match (clube, jogador) {
                    (Some(a), Some(b)) => {
                        trf!("Clube: {} · Jogador: {}", nivel(a).0, nivel(b).0)
                    }
                    (None, Some(b)) => trf!("Jogador: {}", nivel(b).0),
                    _ => tr!("Clube: sem estimativa").to_owned(),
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
                    txt(p, &f.bold, 13.0, ui::TEXT(), texto);
                });
                ui::meter(p, pct, cor);
                if let Some(k) = meu {
                    let agora = uaifoot_core::mercado::folha_atletas(w, k).unwrap_or(Money::ZERO);
                    let depois = agora.saturating_add(r.salario);
                    let teto = uaifoot_core::gestao::financas::teto_folha(w, k);
                    let pct_teto = if teto.0 > 0 {
                        depois.0.saturating_mul(100) / teto.0
                    } else {
                        0
                    };
                    p.spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..row(8)
                    })
                    .with_children(|p| {
                        txt(
                            p,
                            &f.regular,
                            13.0,
                            ui::TEXT(),
                            trf!(
                                "Folha passa de {} para {} ({}% do teto)",
                                ui::money(agora.0),
                                ui::money(depois.0),
                                pct_teto
                            ),
                        );
                        let (t, cor) = match pct_teto {
                            0..=94 => (tr!("cabe"), ui::ACCENT()),
                            95..=100 => (tr!("no limite"), ui::WARN()),
                            _ => (tr!("estoura"), ui::DANGER_TEXT()),
                        };
                        pill(p, f, t, cor);
                    });
                }
            });
            // a faixa âmbar: a recusa do motor ou quando ele chega
            let chega = meu.map(|k| {
                let o = ofertas::Oferta {
                    jogador: id,
                    vendedor: w.mercado.contratos.get(&id).map(|x| x.clube),
                    comprador: k,
                    tipo: TipoOferta::Compra,
                    valor: r.valor,
                    parcelas: r.parcelas,
                    revenda_bps: 0,
                    bonus: Money::ZERO,
                    etapa: ofertas::Etapa::Pessoal,
                };
                ofertas::data_da_mudanca(w, &o)
            });
            match (&recusa, chega) {
                (Some(motivo), _) => aviso(p, f, motivo.clone()),
                (None, Some(d)) => aviso(
                    p,
                    f,
                    trf!(
                        "Se aceitarem, ele chega em {}.",
                        format!("{:02}/{:02}", d.day(), d.month())
                    ),
                ),
                (None, None) => {}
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
