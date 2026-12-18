//! G13 (telas 04, 04b, 51, 61, 104b e 204b): a Caixa de entrada em
//! mestre-detalhe. À esquerda a lista (uma linha por cota de patrocínio e
//! uma por item), com o filtro Pendentes · Urgentes · Todas; à direita o
//! detalhe do escolhido, com os termos e a comparação. No celular a lista e
//! o detalhe são telas separadas, com "‹ Caixa" para voltar.
//!
//! A contagem de "Pendentes" é `Career::pending_count` (C11), a mesma do
//! selo da barra e do Início. Responder mantém a tela, com "Na fila" (frente
//! B); recusar uma oferta de patrocínio pede a confirmação 73.

use crate::career::Career;
use uaifoot_core::gestao::patrocinio::{Cota, valor_total};
use uaifoot_engine::views::inbox::{
    InboxItemDto, InboxKindDto, InboxStatusDto, PatrocinioPendenteView,
};

use super::gestao::nome_cota;
use super::*;
use super::{P, pill, short_date};
use crate::ui::{self, Fonts, Kind, button, col, label, row, txt};
use crate::{Action, Game};

/// O que está aberto no detalhe da Caixa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InboxSel {
    /// As ofertas de uma cota de patrocínio (índice em `Cota::ALL`).
    Cota(u8),
    /// Um item da Caixa.
    Item(u32),
}

/// Uma linha da lista.
struct Linha {
    sel: InboxSel,
    tag: &'static str,
    cor: Color,
    quando: String,
    titulo: String,
    sub: String,
    pendente: bool,
    urgente: bool,
}

/// A linha de uma cota. Responder a uma oferta prende a cota no detalhe
/// (frente B: a tela fica, com "Na fila"), mesmo fora de "Pendentes".
pub fn cota_sel(c: Cota) -> InboxSel {
    InboxSel::Cota(idx(c))
}

fn idx(c: Cota) -> u8 {
    Cota::ALL
        .iter()
        .position(|&k| k == c)
        .and_then(|i| u8::try_from(i).ok())
        .unwrap_or(0)
}

/// O selo do tipo de item.
fn tag_of(k: InboxKindDto) -> (&'static str, Color) {
    match k {
        InboxKindDto::Proposta => (tr!("Proposta"), ui::ACCENT()),
        InboxKindDto::Mercado => (tr!("Mercado"), ui::INFO()),
        InboxKindDto::Diretoria => (tr!("Diretoria"), ui::DANGER()),
        InboxKindDto::ConviteSelecao | InboxKindDto::Convocacao => (tr!("Seleção"), ui::INFO()),
        _ => (tr!("Aviso"), ui::MUTED()),
    }
}

fn dd(d: uaifoot_core::Date) -> String {
    format!("{:02}/{:02}", d.day(), d.month())
}

/// As linhas da lista, no filtro da aba (`0` todas, `1` pendentes, `2`
/// urgentes): as cotas de patrocínio primeiro, depois os itens, os mais
/// novos antes.
fn linhas(
    c: &Career,
    tab: u8,
    ofertas: &[PatrocinioPendenteView],
    pin: Option<InboxSel>,
) -> Vec<Linha> {
    let mut out = Vec::new();
    if tab != 2 {
        for cota in Cota::ALL {
            let da: Vec<_> = ofertas.iter().filter(|o| o.termos.cota == cota).collect();
            let Some(melhor) = da.first() else { continue };
            let aberta = da.iter().any(|o| !o.na_fila);
            if tab == 1 && !aberta && pin != Some(InboxSel::Cota(idx(cota))) {
                continue;
            }
            out.push(Linha {
                sel: InboxSel::Cota(idx(cota)),
                tag: tr!("Patrocínio"),
                cor: ui::WARN(),
                quando: trf!("até {}", dd(melhor.prazo)),
                titulo: nome_cota(cota).to_owned(),
                sub: trf!(
                    "{} ofertas · melhor {}/mês",
                    da.len(),
                    ui::money(melhor.termos.mensal.0)
                ),
                pendente: aberta,
                urgente: false,
            });
        }
    }
    let mut items = c.inbox();
    items.reverse();
    for i in items.iter().take(30) {
        let pendente = i.status == InboxStatusDto::Pending;
        if (tab == 1 && !pendente) || (tab == 2 && !(pendente && i.urgent)) {
            continue;
        }
        let (tag, cor) = tag_of(i.kind);
        let (head, text) = inbox_text(c, i);
        let quando = if pendente {
            trf!("até {}", short_date(&i.deadline))
        } else {
            short_date(&i.created_on)
        };
        out.push(Linha {
            sel: InboxSel::Item(i.item_id),
            tag,
            cor,
            quando,
            titulo: head.to_owned(),
            sub: text,
            pendente,
            urgente: pendente && i.urgent,
        });
    }
    out
}

pub(super) fn inbox(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let ofertas = c.sponsor_offers();
    let todas = linhas(c, 0, &ofertas, None);
    let lista = linhas(c, g.inbox_tab, &ofertas, g.inbox_sel);
    // o escolhido vale enquanto estiver na lista; fora do celular, sem
    // escolha, abre o primeiro
    let escolhido = g
        .inbox_sel
        .filter(|s| lista.iter().any(|l| l.sel == *s))
        .or_else(|| {
            if g.phone {
                None
            } else {
                lista.first().map(|l| l.sel)
            }
        });
    if g.phone
        && let Some(sel) = escolhido
    {
        super::browse::small_link(p, f, tr!("‹ Caixa"), Action::InboxPick(None));
        detalhe(p, g, c, f, sel, &ofertas);
        return;
    }
    if !g.phone {
        p.spawn(col(4)).with_children(|p| {
            ui::heading(p, f, tr!("Caixa de entrada"));
            if !g.compact {
                label(
                    p,
                    f,
                    tr!("Itens urgentes travam o Avançar. Sem resposta no prazo, vale a política padrão."),
                );
            }
        });
    }
    let urgentes = todas.iter().filter(|l| l.urgente).count();
    let abas: Vec<(String, u8)> = [
        (1u8, tr!("Pendentes"), c.pending_count()),
        (2, tr!("Urgentes"), urgentes),
        (0, tr!("Todas"), todas.len()),
    ]
    .into_iter()
    .map(|(t, nome, n)| (format!("{nome} {n}"), t))
    .collect();
    let abas: Vec<_> = abas
        .iter()
        .map(|(s, t)| (s.as_str(), Action::InboxTab(*t), g.inbox_tab == *t))
        .collect();
    if g.phone {
        ui::segmented(p, f, &abas);
        if lista.is_empty() {
            vazio(p, g, f);
        }
        p.spawn(col(6))
            .with_children(|p| lista_itens(p, g, f, &lista, None));
        return;
    }
    p.spawn(Node {
        width: Val::Percent(100.0),
        align_items: AlignItems::Stretch,
        ..row(18)
    })
    .with_children(|p| {
        let largura = if g.compact { 250.0 } else { 430.0 };
        p.spawn(ui::card())
            .insert(Node {
                width: px(largura),
                flex_shrink: 0.0,
                min_height: px(if g.compact { 420.0 } else { 600.0 }),
                padding: UiRect::all(px(14)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(14)),
                ..col(8)
            })
            .with_children(|p| {
                if !g.compact {
                    ui::segmented(p, f, &abas);
                }
                lista_itens(p, g, f, &lista, escolhido);
                p.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                });
                let nota = if g.compact {
                    tr!("Uma linha por cota.")
                } else {
                    tr!("Uma linha por cota; as ofertas ficam no detalhe. Itens respondidos ficam em Todas.")
                };
                txt(p, &f.regular, 12.0, ui::MUTED(), nota);
            });
        p.spawn(ui::card())
            .insert(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                padding: UiRect::all(px(20)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(14)),
                ..col(12)
            })
            .with_children(|p| match escolhido {
                Some(sel) => detalhe(p, g, c, f, sel, &ofertas),
                None => vazio(p, g, f),
            });
    });
}

fn vazio(p: P, g: &Game, f: &Fonts) {
    let (t, x) = if g.inbox_tab == 0 {
        (
            tr!("Nada por aqui ainda"),
            tr!("Propostas, avisos e decisões chegam aqui conforme os dias passam."),
        )
    } else {
        (
            tr!("Nenhuma decisão pendente"),
            tr!("Tudo respondido por enquanto."),
        )
    };
    ui::empty_state(p, f, "caixa", t, x, None);
}

fn lista_itens(p: P, g: &Game, f: &Fonts, lista: &[Linha], escolhido: Option<InboxSel>) {
    for l in lista {
        let on = Some(l.sel) == escolhido;
        let fundo = if on { ui::ELEVATED() } else { Color::NONE };
        p.spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(px(12)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(10)),
                ..col(4)
            },
            BackgroundColor(fundo),
            BorderColor::all(if on { ui::ACCENT() } else { ui::BORDER() }),
            ui::BtnStyle {
                idle: fundo,
                hover: ui::ELEVATED(),
            },
            bevy::picking::hover::Hovered::default(),
            Action::InboxPick(Some(l.sel)),
        ))
        .with_children(|p| {
            if !g.compact || g.phone {
                p.spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..row(8)
                })
                .with_children(|p| {
                    let cor = if l.pendente { l.cor } else { ui::MUTED() };
                    pill(p, f, l.tag.to_uppercase(), cor);
                    let (quando, c) = if l.urgente {
                        (format!("{} · {}", tr!("urgente"), l.quando), ui::WARN())
                    } else {
                        (l.quando.clone(), ui::MUTED())
                    };
                    txt(p, &f.regular, 12.0, c, quando);
                });
            }
            txt(p, &f.bold, 15.0, ui::TEXT(), l.titulo.clone());
            let mut sub: String = l.sub.chars().take(70).collect();
            if sub.len() < l.sub.len() {
                sub.push('…');
            }
            txt(p, &f.regular, 13.0, ui::MUTED(), sub);
        });
    }
}

/// O detalhe do escolhido.
fn detalhe(
    p: P,
    g: &Game,
    c: &Career,
    f: &Fonts,
    sel: InboxSel,
    ofertas: &[PatrocinioPendenteView],
) {
    match sel {
        InboxSel::Cota(i) => {
            if let Some(&cota) = Cota::ALL.get(usize::from(i)) {
                cota_detalhe(p, g, c, f, cota, ofertas);
            }
        }
        InboxSel::Item(id) => {
            if let Some(item) = c.inbox().into_iter().find(|x| x.item_id == id) {
                item_detalhe(p, c, f, &item);
            }
        }
    }
}

/// 04b: as ofertas de uma cota, com os termos da melhor e a comparação.
fn cota_detalhe(
    p: P,
    g: &Game,
    c: &Career,
    f: &Fonts,
    cota: Cota,
    ofertas: &[PatrocinioPendenteView],
) {
    let w = &c.session.sim_state().world;
    let Some(clube) = uaifoot_core::gestao::clube_do_usuario(w) else {
        return;
    };
    let da: Vec<_> = ofertas.iter().filter(|o| o.termos.cota == cota).collect();
    let Some(melhor) = da.first() else { return };
    let faltam = melhor.prazo.days_since(w.data).max(0);
    p.spawn(Node {
        width: Val::Percent(100.0),
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(10)
    })
    .with_children(|p| {
        p.spawn(Node {
            align_items: AlignItems::Center,
            ..row(10)
        })
        .with_children(|p| {
            let t = trf!("Patrocínio {}", nome_cota(cota)).to_uppercase();
            pill(p, f, t, ui::WARN());
            let sub = if g.compact || g.phone {
                trf!("escolha uma · até {}", dd(melhor.prazo))
            } else {
                trf!("{} ofertas para a mesma cota · escolha uma", da.len())
            };
            txt(p, &f.regular, 13.0, ui::MUTED(), sub);
        });
        if !g.compact {
            let t = trf!(
                "Responder até {} · faltam {} dias",
                super::gestao::dd(melhor.prazo),
                faltam
            );
            txt(p, &f.regular, 13.0, ui::MUTED(), t);
        }
    });
    if !g.compact && !g.phone {
        termos(p, f, melhor);
        comparacao(p, f, &da);
    }
    let w = &c.session.sim_state().world;
    for o in &da {
        super::gestao::oferta(p, f, w, clube, o);
    }
    if g.phone {
        return;
    }
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::all(px(12)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..col(2)
        },
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        for t in [
            tr!("Aceitar uma oferta fecha a cota: as outras saem da Caixa.").to_owned(),
            tr!("Recusar tira só aquela marca, que não volta nesta temporada.").to_owned(),
            trf!(
                "Sem resposta até {}, a diretoria assina a melhor da cota.",
                dd(melhor.prazo)
            ),
        ] {
            txt(p, &f.regular, 13.0, ui::TEXT(), t);
        }
    });
}

/// 04: Valor, Duração, Bônus e Multa da melhor oferta da cota.
fn termos(p: P, f: &Fonts, o: &PatrocinioPendenteView) {
    let t = &o.termos;
    let blocos = [
        (
            tr!("Valor"),
            trf!("{}/mês", ui::money(t.mensal.0)),
            trf!("{} no contrato", ui::money(valor_total(t))),
        ),
        (tr!("Duração"), trf!("{} meses", t.meses), o.marca.clone()),
        (
            tr!("Bônus"),
            ui::money(t.bonus.0),
            trf!("terminar até o {}º lugar", t.meta_posicao),
        ),
        (
            tr!("Multa"),
            ui::money(t.multa.0),
            tr!("se você rescindir").to_owned(),
        ),
    ];
    p.spawn(Node {
        width: Val::Percent(100.0),
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(10),
        ..row(10)
    })
    .with_children(|p| {
        for (k, v, s) in blocos {
            p.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_width: px(140),
                    padding: UiRect::all(px(12)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(10)),
                    ..col(4)
                },
                BackgroundColor(ui::ELEVATED()),
                BorderColor::all(ui::BORDER()),
            ))
            .with_children(|p| {
                txt(p, &f.bold, 12.0, ui::MUTED(), k.to_uppercase());
                txt(p, &f.bold, 17.0, ui::TEXT(), v);
                txt(p, &f.regular, 12.0, ui::MUTED(), s);
            });
        }
    });
}

/// 04: "Comparado às outras ofertas": uma barra por oferta, do valor mensal.
fn comparacao(p: P, f: &Fonts, da: &[&PatrocinioPendenteView]) {
    if da.len() < 2 {
        return;
    }
    let max = da
        .iter()
        .map(|o| o.termos.mensal.0)
        .max()
        .unwrap_or(1)
        .max(1);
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
        let t = tr!("Comparado às outras ofertas").to_uppercase();
        txt(p, &f.bold, 12.0, ui::MUTED(), t);
        for o in da {
            p.spawn(Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                ..row(12)
            })
            .with_children(|p| {
                p.spawn(Node {
                    width: px(190),
                    flex_shrink: 0.0,
                    ..default()
                })
                .with_children(|p| txt(p, &f.regular, 13.0, ui::TEXT(), o.marca.clone()));
                // ponytail: f32 so para a largura da barra (UI, fora do motor)
                let pct = (o.termos.mensal.0 * 100 / max) as f32;
                let cor = if o.melhor_da_cota {
                    ui::ACCENT()
                } else {
                    ui::MUTED()
                };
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
                            width: Val::Percent(pct),
                            height: Val::Percent(100.0),
                            border_radius: BorderRadius::all(px(3)),
                            ..default()
                        },
                        BackgroundColor(cor),
                    ));
                });
                p.spawn(Node {
                    width: px(110),
                    flex_shrink: 0.0,
                    ..default()
                })
                .with_children(|p| {
                    txt(p, &f.bold, 13.0, ui::TEXT(), ui::money(o.termos.mensal.0));
                });
            });
        }
    });
}

/// O detalhe de um item da Caixa: o tipo, o prazo, o texto e as respostas;
/// respondido, o que foi decidido.
fn item_detalhe(p: P, c: &Career, f: &Fonts, item: &InboxItemDto) {
    let pendente = item.status == InboxStatusDto::Pending;
    let (tag, cor) = tag_of(item.kind);
    let (head, text) = inbox_text(c, item);
    p.spawn(Node {
        width: Val::Percent(100.0),
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        ..row(10)
    })
    .with_children(|p| {
        p.spawn(Node {
            align_items: AlignItems::Center,
            ..row(8)
        })
        .with_children(|p| {
            pill(p, f, tag.to_uppercase(), cor);
            if pendente && item.urgent {
                pill(p, f, tr!("Urgente"), ui::WARN());
            }
        });
        let when = if pendente {
            trf!("Responder até {}", short_date(&item.deadline))
        } else {
            short_date(&item.created_on)
        };
        txt(p, &f.regular, 13.0, ui::MUTED(), when);
    });
    txt(p, &f.bold, 22.0, ui::TEXT(), head);
    ui::body(p, f, text);
    if !pendente {
        let chosen = item
            .chosen_action_id
            .and_then(|id| item.actions.iter().find(|a| a.action_id == id))
            .map(|a| action_name(&a.label_key));
        let why = match (item.status, chosen) {
            (InboxStatusDto::Queued, Some(a)) => {
                trf!("Resposta enviada: {}. Vale quando o dia virar.", a)
            }
            (InboxStatusDto::Expired, Some(a)) => {
                trf!("O prazo venceu e o auxiliar decidiu: {}.", a)
            }
            (InboxStatusDto::Expired, None) => tr!("O prazo venceu.").into(),
            (_, Some(a)) => trf!("Decisão: {}.", a),
            _ => tr!("Resolvido.").into(),
        };
        txt(p, &f.bold, 14.0, ui::ACCENT(), why);
        return;
    }
    p.spawn(Node {
        width: Val::Percent(100.0),
        justify_content: JustifyContent::End,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(8),
        ..row(10)
    })
    .with_children(|p| {
        // frente C3: o convite com contrato exclusivo pede a liberação antes
        if item.kind == InboxKindDto::ConviteSelecao && c.career_view().exclusividade_pode_pedir {
            button(
                p,
                f,
                Kind::Secondary,
                tr!("Pedir liberação à diretoria"),
                Action::AskExclusivityRelease,
                None,
            );
        }
        // a resposta padrão por último, com o Enter
        let mut acoes: Vec<_> = item.actions.iter().filter(|a| a.direct).collect();
        acoes.sort_by_key(|a| a.is_default);
        for a in acoes {
            let t = action_name(&a.label_key);
            let (kind, key) = if a.is_default {
                (Kind::Primary, Some((KeyCode::Enter, tr!("Enter"))))
            } else if a.label_key == "decline" {
                (Kind::Danger, None)
            } else {
                (Kind::Secondary, None)
            };
            // 71b: empregado, aceitar a proposta de outro clube passa pela
            // confirmação da troca
            let troca = item.kind == InboxKindDto::Proposta
                && a.label_key == "accept"
                && c.my_club().is_some();
            let act = if troca {
                Action::Confirmar(Some(super::Confirmar::AceitarEmprego {
                    item: item.item_id,
                    acao: a.action_id,
                }))
            } else {
                Action::Respond(item.item_id, a.action_id)
            };
            button(p, f, kind, t, act, key);
        }
    });
}

pub(super) fn inbox_text(c: &Career, item: &InboxItemDto) -> (&'static str, String) {
    match item.kind {
        InboxKindDto::Diretoria => (
            tr!("A diretoria quer falar com você"),
            if c.home().confidence.is_some_and(|x| x.goal.is_some()) {
                tr!("A paciência acabou: cumpra a meta curta de pontos ou será demitido.").into()
            } else {
                tr!("Os resultados preocupam. A diretoria cobra reação.").into()
            },
        ),
        InboxKindDto::Proposta => (
            tr!("Proposta de clube"),
            item.offer
                .as_ref()
                .map(|o| {
                    trf!(
                        "{} oferece {} por {} ano(s).",
                        o.club.name,
                        ui::money(o.salary.0),
                        o.duration_years
                    )
                })
                .unwrap_or_default(),
        ),
        InboxKindDto::ConviteSelecao => (
            tr!("Convite da seleção"),
            if c.career_view().exclusividade_ativa {
                tr!("A federação quer você no comando da seleção, mas o seu contrato é exclusivo: peça a liberação à diretoria antes de aceitar.").into()
            } else {
                tr!("A federação quer você no comando da seleção.").into()
            },
        ),
        InboxKindDto::Contrato => match c.career_view().exclusividade_resposta {
            Some(r)
                if format!(
                    "{:04}-{:02}-{:02}",
                    r.data.year(),
                    r.data.month(),
                    r.data.day()
                ) == item.created_on =>
            {
                match r.recusa {
                    None => (
                        tr!("Exclusividade retirada"),
                        tr!("A diretoria liberou você: agora pode acumular uma seleção.").into(),
                    ),
                    Some(m) => (
                        tr!("Exclusividade mantida"),
                        trf!("A diretoria recusou: {}", exclusivity_reason(&m)),
                    ),
                }
            }
            _ => (
                tr!("Resposta da diretoria"),
                tr!("A diretoria não aceitou o pedido de renovação agora.").into(),
            ),
        },
        InboxKindDto::Convocacao => (
            tr!("Data FIFA"),
            tr!("Hora de convocar. O auxiliar sugere a lista padrão.").into(),
        ),
        InboxKindDto::TaxaLicenca => (
            tr!("Licença suspensa"),
            trf!(
                "Sem patrimônio para a taxa anual da licença: até {} pague, ou as propostas seguem vendo o nível abaixo. O pagamento sai assim que houver saldo.",
                fmt_date(&item.deadline)
            ),
        ),
        InboxKindDto::CandidaturaRecusada => (
            tr!("Candidatura recusada"),
            item.offer
                .as_ref()
                .map(|o| {
                    trf!(
                        "{} preferiu outro nome. Reputação, licença e títulos pesam na escolha.",
                        o.club.name
                    )
                })
                .unwrap_or_default(),
        ),
        InboxKindDto::Mercado => mercado::inbox_text(&c.session.sim_state().world, item.item_id),
        _ => (tr!("Aviso"), tr!("Há uma novidade para você.").into()),
    }
}

/// F9 de 16/12: o aviso da resposta nomeia a decisão e o assunto ("Resposta
/// enviada: Aceitar · Proposta de clube."), em vez de só "Resposta enviada.".
/// Lido antes de responder: depois o item já mudou de estado.
pub fn resposta_enviada(c: &Career, item_id: u32, opcao: u8) -> String {
    let Some(item) = c.inbox().into_iter().find(|i| i.item_id == item_id) else {
        return tr!("Resposta enviada.").into();
    };
    let Some(acao) = item.actions.iter().find(|a| a.action_id == opcao) else {
        return tr!("Resposta enviada.").into();
    };
    trf!(
        "Resposta enviada: {} · {}.",
        action_name(&acao.label_key),
        inbox_text(c, &item).0
    )
}

pub(super) fn action_name(key: &str) -> &'static str {
    match key {
        "accept" => tr!("Aceitar"),
        "decline" => tr!("Recusar"),
        "acknowledge" => tr!("Ciente"),
        "counter" => tr!("Contrapropor"),
        "promise" => tr!("Prometer"),
        "sell" => tr!("Colocar à venda"),
        "offerDemand" => tr!("Aceitar o pedido"),
        "withdraw" => tr!("Desistir"),
        "callup" => tr!("Convocar"),
        "grant" => tr!("Atender"),
        "tryoutDefault" => tr!("Aprovar os melhores"),
        "tryoutNone" => tr!("Dispensar todos"),
        _ => tr!("Responder"),
    }
}
