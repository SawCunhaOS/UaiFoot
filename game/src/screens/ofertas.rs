//! Propostas de emprego: a lista de clubes que oferecem vaga ao técnico, a
//! divisão de cada um e o diálogo de aceite (ação irreversível).

use super::*;
use crate::ui::{Kind, body, button, col, crest, label, overline, row, strong, txt};
use crate::{Action, Game};

/// Story 18.3: a divisão no país do clube; fora do Brasil, pelo número.
// ponytail: o Brasil pelo nome do pack; um nome de divisão por liga quando
// outro pack trouxer séries próprias
pub(super) fn division_of(d: u8, country: &str) -> String {
    match country {
        "Brasil" | "" => division_name(d),
        _ => trf!("Divisão {} · {}", d, country),
    }
}

pub(super) fn division_name(d: u8) -> String {
    match d {
        1..=4 => trf!("Série {}", ["A", "B", "C", "D"][usize::from(d - 1)]),
        _ => tr!("Estadual").into(),
    }
}

/// Modo livre: o catalogo de clubes por divisao; um clique assume o clube.
pub(super) fn offers(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let o = c.offers();
    title_mono(p, f, tr!("Mercado de técnicos"));
    if !o.free_clubs.is_empty() {
        return novo_jogo::escolha(p, g, f);
    }
    if o.pending_response {
        body(
            p,
            f,
            tr!("Resposta enviada. A posse (ou a resposta da diretoria) sai quando o dia virar."),
        );
        return;
    }
    if o.offers.is_empty() {
        body(
            p,
            f,
            tr!("Nenhuma proposta na mesa. Avance os dias: os clubes ligam quando há vaga."),
        );
        return;
    }
    label(
        p,
        f,
        tr!(
            "Escolha onde começar. Compare a força do elenco com a meta: a diretoria cobra o que prometeu."
        ),
    );
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(16),
        ..row(16)
    })
    .with_children(|p| {
        let keys = [
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::Digit5,
        ];
        let hints = ["1", "2", "3", "4", "5"];
        for (i, offer) in o.offers.iter().enumerate() {
            sized_card(
                p,
                Node {
                    width: px(270),
                    max_width: Val::Percent(100.0),
                    ..card_node()
                },
            )
            .with_children(|p| {
                p.spawn(row(12)).with_children(|p| {
                    crest(
                        p,
                        f,
                        &offer.club.name,
                        Some(offer.club.id),
                        &c.club_colors(offer.club.id),
                        44.0,
                    );
                    p.spawn(Node {
                        flex_shrink: 1.0,
                        ..col(2)
                    })
                    .with_children(|p| {
                        strong(p, f, offer.club.name.clone());
                        let pais = c.club_country(offer.club.id);
                        label(p, f, division_of(offer.division, &pais));
                    });
                });
                // os selos no tamanho do texto, lado a lado
                p.spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: px(6),
                    ..row(6)
                })
                .with_children(|p| {
                    if offer.round > 0 {
                        pill(p, f, tr!("Contraproposta da diretoria"), ui::INFO());
                    }
                    // decisão de 16/12 (item 9): vaga real ou convite com técnico no cargo
                    if offer.real_vacancy {
                        pill(p, f, tr!("Vaga aberta"), ui::ACCENT());
                    } else {
                        pill(p, f, tr!("Convite: o técnico atual sai"), ui::MUTED());
                    }
                });
                kv(
                    p,
                    f,
                    tr!("Força do elenco"),
                    c.club_strength(offer.club.id).to_string(),
                );
                kv(
                    p,
                    f,
                    tr!("Meta"),
                    trf!("Terminar até {}º", offer.goal_position),
                );
                kv(p, f, tr!("Salário"), ui::money(offer.salary.0));
                // E25: o salário contra a média dos técnicos da mesma divisão
                if let Some(media) = offer.division_avg_salary.filter(|m| m.0 > 0) {
                    let pct = (offer.salary.0 - media.0) * 100 / media.0;
                    let t = if pct >= 0 {
                        trf!("+{}% da média da divisão", pct)
                    } else {
                        trf!("{}% da média da divisão", pct)
                    };
                    txt(p, &f.regular, 12.0, ui::MUTED(), t);
                }
                kv(
                    p,
                    f,
                    tr!("Contrato"),
                    trf!("{} ano(s)", offer.duration_years),
                );
                kv(p, f, tr!("Verba"), ui::money(offer.transfer_budget.0));
                // item 6: a exclusividade e negociavel na contraproposta
                let excl = c
                    .career_view()
                    .propostas
                    .into_iter()
                    .find(|x| x.item.0 == offer.item_id)
                    .and_then(|x| x.sem_exclusividade);
                if let Some(livre) = excl {
                    pill(p, f, tr!("Exclusividade"), ui::WARN());
                    label(p, f, exclusivity_hint());
                    if let Err(m) = livre {
                        label(
                            p,
                            f,
                            trf!("A diretoria não abre mão: {}", exclusivity_reason(&m)),
                        );
                    }
                }
                let key = keys.get(i).map(|k| (*k, hints[i]));
                button(
                    p,
                    f,
                    Kind::Primary,
                    tr!("Aceitar"),
                    Action::AskAccept(offer.item_id),
                    key,
                );
                p.spawn(row(8)).with_children(|p| {
                    if offer.negotiable {
                        let id = offer.item_id;
                        button(
                            p,
                            f,
                            Kind::Secondary,
                            tr!("Negociar"),
                            Action::Negotiate(id),
                            None,
                        );
                    }
                    if offer.negotiable && matches!(excl, Some(Ok(()))) {
                        let a = Action::NegotiateNoExclusivity(offer.item_id);
                        button(p, f, Kind::Chip, tr!("Sem exclusividade (−10%)"), a, None);
                    }
                    button(
                        p,
                        f,
                        Kind::Ghost,
                        tr!("Recusar"),
                        Action::Refuse(offer.item_id),
                        None,
                    );
                });
            });
        }
    });
}

/// Dialogo da acao irreversivel: valores e consequencia antes de assinar.
pub(super) fn accept_dialog(p: P, g: &Game, f: &Fonts, id: u32) {
    let Some(c) = &g.career else { return };
    let offers = c.offers();
    let Some(o) = offers.offers.iter().find(|o| o.item_id == id) else {
        return;
    };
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
                width: px(460),
                max_width: Val::Percent(100.0),
                ..card_node()
            },
        )
        .insert(modal_shadow())
        .with_children(|p| {
            overline(p, f, tr!("Confirmar proposta"));
            p.spawn(row(12)).with_children(|p| {
                crest(
                    p,
                    f,
                    &o.club.name,
                    Some(o.club.id),
                    &c.club_colors(o.club.id),
                    40.0,
                );
                p.spawn(col(2)).with_children(|p| {
                    strong(p, f, o.club.name.clone());
                    label(p, f, division_of(o.division, &c.club_country(o.club.id)));
                });
            });
            kv(p, f, tr!("Meta"), trf!("Terminar até {}º", o.goal_position));
            kv(p, f, tr!("Salário"), ui::money(o.salary.0));
            kv(p, f, tr!("Contrato"), trf!("{} ano(s)", o.duration_years));
            body(
                p,
                f,
                tr!("Ao assinar, as outras propostas são recusadas e a posse sai no dia seguinte."),
            );
            p.spawn(Node {
                justify_content: JustifyContent::End,
                ..row(10)
            })
            .with_children(|p| {
                let esc = Some((KeyCode::Escape, tr!("Esc")));
                button(p, f, Kind::Ghost, tr!("Cancelar"), Action::Dismiss, esc);
                let enter = Some((KeyCode::Enter, tr!("Enter")));
                button(
                    p,
                    f,
                    Kind::Primary,
                    tr!("Assinar"),
                    Action::Accept(id),
                    enter,
                );
            });
        });
    });
}
