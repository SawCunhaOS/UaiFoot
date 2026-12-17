//! O desenho do ao vivo fora do campo (logica em `crate::ao_vivo`): a faixa
//! de avisos sob o placar (telas 39, 39b e 75b), a fila de avisos no Tab, a
//! gaveta "Editar time" (37, 38 e 49) e os modais que pausam: lesao (34),
//! penalti a favor (35) e expulsao (36). Tambem a disputa de penaltis (74) e
//! as linhas do mata-mata (fase, ida ou volta e agregado) do placar.

use bevy::prelude::*;
use uaifoot_engine::dto::{
    KnockoutLegDto, LiveKnockoutDto, LiveLeftDto, LivePlayerDto, LiveShootoutDto,
    LiveShootoutKickDto, LiveTeamDto, MatchLiveDto, ReorganizeKindDto, ReorganizeOptionDto,
    ShootoutOutcomeDto,
};

use super::lineup::{Look, Mark, pitch, problem_text, reason};
use super::{
    Modal, P, card_node, condition_tone, modal_shadow, overlay, pill, sized_card, spaced, tone,
};
use crate::ao_vivo::{ALERT_SECS, Edit, PENALTY_SECS, draft_changes, draft_now};
use crate::career::{Career, Shown};
use crate::ui::{self, Fonts, Kind, body, button, col, label, overline, row, tabs, txt};
use crate::{Action, Game};

fn ao(e: Edit) -> Action {
    Action::Ao(e)
}

/// O nome de um atleta do time do usuario.
fn name_of(team: &LiveTeamDto, id: u32) -> String {
    team.players
        .iter()
        .find(|x| x.player.id == id)
        .map_or_else(String::new, |x| x.player.name.clone())
}

fn pos_chip(p: P, f: &Fonts, pos: &str) {
    pill(p, f, crate::i18n::td(pos), ui::ACCENT());
}

/// A faixa de avisos sob o placar (decisao 3): um aviso por vez, com a
/// classe, o texto, "Trocar · T" quando cabe, "+N na fila · some em 6 s" e o
/// ×. Nunca cobre o campo nem a narracao: ocupa a propria linha.
pub fn strip(p: P, g: &Game, f: &Fonts, m: &MatchLiveDto) {
    let e = &g.live.ext;
    let Some(a) = e.alerts.first() else { return };
    let can = m.user_team.as_ref().is_some_and(|t| t.can_queue);
    p.spawn((
        Node {
            margin: if g.phone {
                UiRect::new(px(12), px(12), px(8), px(0))
            } else {
                UiRect::new(px(22), px(22), px(10), px(0))
            },
            padding: UiRect::axes(px(if g.phone { 10 } else { 14 }), px(8)),
            // celular: uma linha so, como a faixa da tela 64
            flex_wrap: FlexWrap::NoWrap,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            align_items: AlignItems::Center,
            flex_shrink: 0.0,
            ..row(12)
        },
        BackgroundColor(ui::SURFACE()),
        BorderColor::all(a.color.with_alpha(0.6)),
    ))
    .with_children(|p| {
        p.spawn((
            Node {
                width: px(3),
                height: px(22),
                border_radius: BorderRadius::all(px(2)),
                ..default()
            },
            BackgroundColor(a.color),
        ));
        // a etiqueta cheia na cor da classe (telas 39, 39b e 75b)
        p.spawn((
            Node {
                padding: UiRect::axes(px(6), px(1)),
                border_radius: BorderRadius::all(px(4)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(a.color),
        ))
        .with_children(|p| txt(p, &f.bold, 12.0, ui::BG(), a.tag));
        p.spawn(Node {
            flex_shrink: 1.0,
            min_width: px(0),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|p| {
            // celular: a faixa e uma linha (tela 64); o titulo longo corta
            // com reticencias em vez de quebrar
            let t = if g.phone && a.title.chars().count() > 30 {
                format!("{}…", a.title.chars().take(29).collect::<String>())
            } else {
                a.title.clone()
            };
            txt(p, &f.bold, 13.0, ui::TEXT(), t);
        });
        // janela estreita: so o essencial cabe numa linha
        if !g.compact {
            txt(p, &f.regular, 12.0, ui::MUTED(), a.detail.clone());
        }
        p.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        if let Some((out, inn)) = a.swap
            && can
        {
            let t = Some(crate::atalhos::par("substituir"));
            match inn {
                // sugestao do auxiliar: "Trocar" ja poe na fila; "Ver opcoes" abre a gaveta
                Some(inn) => {
                    button(
                        p,
                        f,
                        Kind::Primary,
                        tr!("Trocar"),
                        ao(Edit::Enqueue(out, inn)),
                        t,
                    );
                    let act = ao(Edit::AlertSwap(out));
                    button(p, f, Kind::Ghost, tr!("Ver opções"), act, None);
                }
                None => {
                    button(
                        p,
                        f,
                        Kind::Secondary,
                        tr!("Trocar"),
                        ao(Edit::AlertSwap(out)),
                        t,
                    );
                }
            }
        }
        let rest = e.alerts.len() - 1;
        let tail = if rest > 0 {
            trf!("+{} na fila · some em {} s", rest, ALERT_SECS as u8)
        } else {
            trf!("some em {} s", ALERT_SECS as u8)
        };
        // o texto da fila e o Tab que a abre (tela 43: "Tab: fila de avisos");
        // no celular so o Tab, sem o texto (a faixa e uma linha)
        p.spawn((
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            ao(Edit::AlertList),
            ui::Hotkey(KeyCode::Tab),
        ))
        .with_children(|p| {
            if !g.phone {
                txt(p, &f.regular, 12.0, ui::MUTED(), tail);
            }
        });
        p.spawn((Node::default(), ao(Edit::AlertClose)))
            .with_children(|p| txt(p, &f.bold, 12.0, ui::MUTED(), "×"));
    });
}

/// A fila de avisos (Tab): os que ainda vao passar pela faixa, por cima do
/// canto direito, sem pausar o jogo.
pub fn alert_list(p: P, g: &Game, f: &Fonts) {
    let e = &g.live.ext;
    if !e.list || e.alerts.len() < 2 {
        return;
    }
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: px(22),
            top: px(190),
            width: px(390),
            padding: UiRect::all(px(12)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..col(8)
        },
        BackgroundColor(ui::ELEVATED()),
        BorderColor::all(ui::BORDER()),
        GlobalZIndex(4),
        modal_shadow(),
    ))
    .with_children(|p| {
        overline(p, f, tr!("Fila de avisos · Tab abre"));
        for a in e.alerts.iter().skip(1) {
            p.spawn(row(8)).with_children(|p| {
                pill(p, f, a.tag, a.color);
                txt(p, &f.regular, 13.0, ui::TEXT(), a.title.clone());
            });
        }
    });
}

/// O selo "Jogo pausado" dos modais que esperam a decisao (lesao, expulsao).
fn paused_seal(p: P, f: &Fonts) {
    p.spawn(row(8)).with_children(|p| {
        pill(p, f, tr!("Jogo pausado"), ui::WARN());
        txt(
            p,
            &f.regular,
            13.0,
            ui::MUTED(),
            tr!("o jogo espera a sua decisão"),
        );
    });
}

/// O cartao de modal de 620 px com a borda da classe.
fn modal_card<'a>(p: &'a mut ChildSpawnerCommands<'_>, color: Color) -> EntityCommands<'a> {
    let mut e = sized_card(
        p,
        Node {
            width: px(620),
            max_width: Val::Percent(96.0),
            max_height: Val::Percent(94.0),
            overflow: Overflow::scroll_y(),
            padding: UiRect::all(px(24)),
            row_gap: px(14),
            border: UiRect::all(px(2)),
            ..card_node()
        },
    );
    e.insert((BorderColor::all(color.with_alpha(0.6)), modal_shadow()));
    e
}

fn modal_head(p: P, f: &Fonts, over: String, color: Color, title: String, sub: String) {
    p.spawn(col(4)).with_children(|p| {
        txt(p, &f.bold, 12.0, color, over);
        txt(p, &f.display, 22.0, ui::TEXT(), title);
        if !sub.is_empty() {
            txt(p, &f.regular, 13.0, ui::MUTED(), sub);
        }
    });
}

/// Uma opcao numerada (teclas 1 2 3) com o radio, o titulo, a linha de baixo
/// e, se for o caso, o selo "sugerido".
// os textos e a acao de cada opcao variam; um struct so para isso nao paga
#[expect(
    clippy::too_many_arguments,
    reason = "os textos e a acao de cada opcao variam; um struct so para isso nao paga"
)]
fn option_row(
    p: P,
    f: &Fonts,
    n: usize,
    on: bool,
    title: &str,
    sub: &str,
    tag: Option<&str>,
    act: Action,
) {
    let bg = if on {
        ui::ACCENT().with_alpha(0.12)
    } else {
        ui::ELEVATED()
    };
    let key = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3]
        .get(n)
        .copied();
    let mut e = p.spawn((
        Node {
            padding: UiRect::axes(px(14), px(10)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            align_items: AlignItems::Center,
            ..row(12)
        },
        BackgroundColor(bg),
        BorderColor::all(if on { ui::ACCENT() } else { ui::BORDER() }),
        ui::BtnStyle {
            idle: bg,
            hover: ui::SURFACE(),
        },
        bevy::picking::hover::Hovered::default(),
        act,
    ));
    if let Some(k) = key {
        e.insert(ui::Hotkey(k));
    }
    e.with_children(|p| {
        txt(
            p,
            &f.bold,
            14.0,
            if on { ui::ACCENT() } else { ui::MUTED() },
            if on { "●" } else { "○" },
        );
        p.spawn(Node {
            flex_grow: 1.0,
            ..col(2)
        })
        .with_children(|p| {
            txt(p, &f.bold, 14.0, ui::TEXT(), title.to_owned());
            txt(p, &f.regular, 12.0, ui::MUTED(), sub.to_owned());
        });
        if let Some(t) = tag {
            pill(p, f, t, ui::ACCENT());
        }
        txt(p, &f.mono, 13.0, ui::MUTED(), (n + 1).to_string());
    });
}

/// Lesao que tira de campo (tela 34): pausa ate decidir, tres reservas para
/// entrar, "Decidir depois (fica com 10)" e "Ver todo o banco".
pub fn injury_modal(p: P, f: &Fonts, m: &MatchLiveDto, team: &LiveTeamDto, hurt: u32) {
    let s = &team.substitutions;
    let vaga = team
        .players
        .iter()
        .find(|x| x.player.id == hurt)
        .and_then(|x| x.player.slot.as_ref())
        .map(|sl| sl.pos.clone())
        .unwrap_or_default();
    let can = team.injury.as_ref().is_some_and(|i| i.can_substitute);
    let best = team
        .players
        .iter()
        .find(|x| x.player.id == hurt)
        .and_then(|x| x.best_reserve);
    let mut bench: Vec<&LivePlayerDto> = team
        .players
        .iter()
        .filter(|x| x.player.slot.is_none() && x.player.block.is_none() && x.left.is_none())
        .filter(|x| {
            !team
                .blocked_swaps
                .iter()
                .any(|b| b.out == hurt && b.inn == x.player.id)
        })
        .collect();
    let loss = |x: &LivePlayerDto| {
        x.fits
            .iter()
            .find(|ft| ft.pos == vaga)
            .map_or(100, |ft| ft.loss_percent)
    };
    bench.sort_by_key(|x| {
        (
            Some(x.player.id) != best,
            loss(x),
            std::cmp::Reverse(x.strength),
        )
    });
    let days = team.injury.as_ref().map_or(0, |i| i.days);
    overlay(p).with_children(|p| {
        modal_card(p, ui::DANGER()).with_children(|p| {
            modal_head(
                p,
                f,
                trf!("LESÃO · {}'", m.user_match.minute),
                ui::DANGER(),
                trf!("{} não pode continuar", name_of(team, hurt)),
                trf!("previsão: {} dia(s) fora", days),
            );
            p.spawn(spaced(10)).with_children(|p| {
                paused_seal(p, f);
                let t = trf!(
                    "Trocas: {} de {} · janelas: {} de {}",
                    s.used,
                    s.max,
                    s.windows_used,
                    s.windows_max
                );
                txt(p, &f.regular, 12.0, ui::MUTED(), t);
            });
            if can {
                overline(p, f, tr!("Quem entra?"));
                for (i, x) in bench.iter().take(3).enumerate() {
                    let l = loss(x);
                    let sub = if l == 0 {
                        tr!("mesma posição · entra no lugar direto").to_owned()
                    } else {
                        trf!("perde {}% na vaga", l)
                    };
                    p.spawn((
                        Node {
                            padding: UiRect::axes(px(14), px(10)),
                            border_radius: BorderRadius::all(px(10)),
                            align_items: AlignItems::Center,
                            ..row(12)
                        },
                        BackgroundColor(ui::ELEVATED()),
                    ))
                    .with_children(|p| {
                        pos_chip(p, f, &x.player.pos);
                        p.spawn(Node {
                            flex_grow: 1.0,
                            ..col(2)
                        })
                        .with_children(|p| {
                            txt(p, &f.bold, 14.0, ui::TEXT(), x.player.name.clone());
                            txt(p, &f.regular, 12.0, ui::MUTED(), sub);
                        });
                        txt(p, &f.mono, 13.0, ui::TEXT(), x.strength.to_string());
                        let c = trf!("cond. {}%", x.player.condition);
                        txt(p, &f.regular, 12.0, ui::MUTED(), c);
                        let enter = (i == 0).then_some((KeyCode::Enter, tr!("Enter")));
                        let kind = if i == 0 {
                            Kind::Primary
                        } else {
                            Kind::Secondary
                        };
                        button(
                            p,
                            f,
                            kind,
                            tr!("Entrar"),
                            Action::Sub(hurt, x.player.id),
                            enter,
                        );
                    });
                }
            } else {
                label(p, f, tr!("Sem trocas disponíveis agora."));
            }
            p.spawn(spaced(10)).with_children(|p| {
                let esc = Some((KeyCode::Escape, tr!("Esc")));
                let t = tr!("Decidir depois (fica com 10)");
                button(p, f, Kind::Ghost, t, ao(Edit::InjuryLater(hurt)), esc);
                let t2 = Some(crate::atalhos::par("substituir"));
                button(
                    p,
                    f,
                    Kind::Secondary,
                    tr!("Ver todo o banco"),
                    Action::PickOut(hurt),
                    t2,
                );
            });
        });
    });
}

/// O texto de uma opcao de reorganizacao (tela 36).
fn reorganize_text(o: &ReorganizeOptionDto, in_field: usize) -> (String, String) {
    let who = |n: &Option<String>, pos: &Option<String>| {
        format!(
            "{} ({})",
            n.clone().unwrap_or_default(),
            pos.as_deref().map(crate::i18n::td).unwrap_or_default()
        )
    };
    match o.kind {
        ReorganizeKindDto::Keep => (
            tr!("Manter a formação").into(),
            trf!("{} em campo, ninguém muda", in_field),
        ),
        ReorganizeKindDto::Recompose => (
            if o.in_pos.as_deref() == Some("GOL") {
                tr!("Recompor o gol").into()
            } else {
                tr!("Recompor a defesa").into()
            },
            trf!(
                "Sai {}, entra {} · vai para a fila",
                who(&o.out_name, &o.out_pos),
                who(&o.in_name, &o.in_pos)
            ),
        ),
        ReorganizeKindDto::Attack => (
            tr!("Ir para o ataque").into(),
            tr!("Postura ofensiva, sem troca").into(),
        ),
    }
}

/// Expulsao (tela 36): pausa ate decidir, tres reorganizacoes (1 2 3) com a
/// sugerida marcada, "Decidir depois", "Abrir tatica" e "Aplicar".
pub fn red_modal(p: P, g: &Game, f: &Fonts, team: &LiveTeamDto) {
    let Some((seq, pick)) = g.live.ext.red else {
        return;
    };
    let Some(s) = team.sent_off.as_ref().filter(|s| s.seq == seq) else {
        return;
    };
    let in_field = team
        .players
        .iter()
        .filter(|x| x.player.slot.is_some() && !x.in_treatment)
        .count();
    overlay(p).with_children(|p| {
        modal_card(p, ui::DANGER()).with_children(|p| {
            modal_head(
                p,
                f,
                trf!("EXPULSÃO · {}'", s.minute),
                ui::DANGER(),
                trf!("{} ({}) expulso", s.player_name, crate::i18n::td(&s.pos)),
                trf!("o time fica com {} em campo", in_field),
            );
            paused_seal(p, f);
            overline(p, f, tr!("Como reorganizar? · teclas 1 2 3"));
            for (i, o) in s.options.iter().enumerate() {
                let (t, sub) = reorganize_text(o, in_field);
                let tag = o.suggested.then_some(tr!("sugerido"));
                option_row(p, f, i, i == pick, &t, &sub, tag, ao(Edit::RedPick(i)));
            }
            p.spawn(spaced(10)).with_children(|p| {
                let esc = Some((KeyCode::Escape, tr!("Esc")));
                button(
                    p,
                    f,
                    Kind::Ghost,
                    tr!("Decidir depois"),
                    ao(Edit::RedLater),
                    esc,
                );
                p.spawn(row(10)).with_children(|p| {
                    let a = Some((KeyCode::KeyA, "A"));
                    let t = tr!("Abrir tática");
                    button(p, f, Kind::Secondary, t, ao(Edit::OpenTactic), a);
                    let enter = Some((KeyCode::Enter, tr!("Enter")));
                    button(
                        p,
                        f,
                        Kind::Primary,
                        tr!("Aplicar"),
                        ao(Edit::RedApply),
                        enter,
                    );
                });
            });
        });
    });
}

/// Penalti a favor (tela 35): pausa curta de 5 s, quem bate (1 2 3),
/// "Esperar" e "Cobrar".
pub fn penalty_modal(p: P, g: &Game, f: &Fonts, m: &MatchLiveDto, team: &LiveTeamDto) {
    let Some(pen) = g.live.ext.penalty else {
        return;
    };
    let Some(d) = team.penalty.as_ref() else {
        return;
    };
    let club = if m.user_match.home.is_user {
        &m.user_match.home.club.name
    } else {
        &m.user_match.away.club.name
    };
    overlay(p).with_children(|p| {
        modal_card(p, ui::ACCENT()).with_children(|p| {
            modal_head(
                p,
                f,
                trf!("PÊNALTI · {}'", d.minute),
                ui::ACCENT(),
                trf!("Pênalti para o {}!", club),
                String::new(),
            );
            p.spawn(col(6)).with_children(|p| {
                p.spawn(row(8)).with_children(|p| {
                    pill(p, f, tr!("Pausa curta"), ui::INFO());
                    let t = if pen.hold {
                        tr!("esperando: cobre quando quiser").to_owned()
                    } else {
                        trf!("bate o 1º da ordem em {} s", pen.left.ceil().max(0.0) as u8)
                    };
                    txt(p, &f.regular, 13.0, ui::TEXT(), t);
                });
                let done = 100.0 * (1.0 - pen.left / PENALTY_SECS);
                ui::meter(p, done.clamp(0.0, 100.0) as u8, ui::INFO());
            });
            overline(p, f, tr!("Quem bate? · teclas 1 2 3"));
            for (i, t) in d.takers.iter().enumerate() {
                let sub = match t.order {
                    Some(o) => trf!("{}º da ordem", o),
                    None => tr!("fora da ordem").to_owned(),
                };
                let title = format!("{} · {}", t.name, crate::i18n::td(&t.pos));
                option_row(
                    p,
                    f,
                    i,
                    pen.pick == t.player_id,
                    &title,
                    &sub,
                    None,
                    ao(Edit::PenaltyPick(t.player_id)),
                );
            }
            p.spawn(spaced(10)).with_children(|p| {
                let k = trf!("Goleiro deles: {}", d.keeper_name);
                txt(p, &f.regular, 12.0, ui::MUTED(), k);
                p.spawn(row(10)).with_children(|p| {
                    let esc = Some((KeyCode::Escape, tr!("Esc")));
                    button(
                        p,
                        f,
                        Kind::Ghost,
                        tr!("Esperar"),
                        ao(Edit::PenaltyHold),
                        esc,
                    );
                    let enter = Some((KeyCode::Enter, tr!("Enter")));
                    button(
                        p,
                        f,
                        Kind::Primary,
                        tr!("Cobrar"),
                        ao(Edit::PenaltyKick),
                        enter,
                    );
                });
            });
        });
    });
}

/// Um cartao pequeno de numero (Trocas, Janelas).
fn number_card(p: P, f: &Fonts, title: &str, value: String, sub: String) {
    sized_card(
        p,
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            padding: UiRect::all(px(14)),
            row_gap: px(4),
            ..card_node()
        },
    )
    .with_children(|p| {
        overline(p, f, title);
        txt(p, &f.display, 22.0, ui::TEXT(), value);
        txt(p, &f.regular, 12.0, ui::MUTED(), sub);
    });
}

/// A gaveta "Editar time" sob o placar (G3, telas 37, 38 e 49): abas
/// Substituicoes e Tatica, sem botao de confirmar. A troca vai direto para a
/// fila, com Desfazer; Esc fecha e mantem a fila. Fica dentro da area do
/// jogo, abaixo do placar, a direita.
pub fn drawer(p: P, g: &Game, f: &Fonts, m: &MatchLiveDto, team: &LiveTeamDto, out: Option<u32>) {
    // o resto da tela escurece; o placar fica a vista
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            ..default()
        },
        BackgroundColor(ui::SCRIM()),
        GlobalZIndex(5),
        Action::Noop,
    ));
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: px(0),
            top: px(0),
            bottom: px(0),
            width: if g.compact {
                Val::Percent(100.0)
            } else {
                px(640)
            },
            padding: UiRect::all(px(22)),
            border: UiRect::left(px(1)),
            overflow: Overflow::scroll_y(),
            ..col(14)
        },
        BackgroundColor(ui::SURFACE()),
        BorderColor::all(ui::BORDER()),
        GlobalZIndex(6),
        Modal,
        // ponytail: a roda usa o mesmo `g.scroll` da coluna lateral (escondida
        // atras da gaveta); posicao propria se as duas precisarem conviver
        super::Scrollable,
        ScrollPosition(Vec2::new(0.0, g.scroll)),
        modal_shadow(),
    ))
    .with_children(|p| {
        p.spawn(spaced(10)).with_children(|p| {
            txt(
                p,
                &f.bold,
                12.0,
                ui::ACCENT(),
                tr!("EDITAR TIME · JOGO PAUSADO"),
            );
            let esc = Some((KeyCode::Escape, tr!("Esc")));
            let t = tr!("Fechar e voltar ao jogo");
            button(p, f, Kind::Ghost, t, Action::OpenSubs, esc);
        });
        let tab = g.live.ext.tab;
        p.spawn(Node {
            align_items: AlignItems::End,
            ..row(12)
        })
        .with_children(|p| {
            p.spawn(Node {
                flex_grow: 1.0,
                ..default()
            })
            .with_children(|p| {
                tabs(
                    p,
                    f,
                    &[
                        (tr!("Substituições"), ao(Edit::Tab(0)), tab == 0),
                        (tr!("Tática"), ao(Edit::Tab(1)), tab == 1),
                    ],
                );
            });
            // tela 76: capitao e cobradores no meio do jogo nao tem comando no
            // motor ao vivo; a aba fica visivel e desabilitada com o motivo
            ui::button_off(
                p,
                f,
                Kind::Ghost,
                tr!("Funções"),
                None,
                tr!("Capitão e cobradores mudam na Tática, antes do jogo"),
                "",
            );
        });
        if tab == 1 {
            tactic_tab(p, g, f, team);
        } else {
            subs_tab(p, g, f, m, team, out);
        }
    });
}

/// A aba Substituicoes: o campo, quem sai ou quem entra (com o encaixe), o
/// auxiliar, trocas e janelas e a fila.
fn subs_tab(p: P, g: &Game, f: &Fonts, m: &MatchLiveDto, team: &LiveTeamDto, out: Option<u32>) {
    let s = &team.substitutions;
    let injured = g.live.injury;
    let queued = |id: u32| team.queue.iter().any(|q| q.out_id == id || q.in_id == id);
    // a fila cabe mesmo com o penalti ou a lesao ja respondida (bug 2)
    let motivo = crate::ao_vivo::motivo_sem_troca(team).filter(|_| injured.is_none());
    let can = motivo.is_none() || injured.is_some();
    let on: Vec<&LivePlayerDto> = team
        .players
        .iter()
        .filter(|x| x.player.slot.is_some())
        .collect();
    let bench: Vec<&LivePlayerDto> = team
        .players
        .iter()
        .filter(|x| x.player.slot.is_none() && x.left.is_none() && !queued(x.player.id))
        .collect();
    let out_pl = out.and_then(|o| on.iter().find(|x| x.player.id == o).copied());
    let hint = match out_pl {
        Some(x) => trf!(
            "Quem sai: {} ({}, cond. {}%). A coluna Encaixe diz quanto cada reserva perde na vaga dele.",
            x.player.name,
            x.player
                .slot
                .as_ref()
                .map(|sl| crate::i18n::td(&sl.pos))
                .unwrap_or_default(),
            x.player.condition
        ),
        None => tr!(
            "Clique em quem sai no campo ou na lista. Clicar em quem entra põe a troca na fila."
        )
        .into(),
    };
    body(p, f, hint);
    if out_pl.is_some() {
        let t =
            tr!("Ou clique em outro titular no campo: os dois trocam de vaga, sem gastar troca.");
        txt(p, &f.regular, 12.0, ui::MUTED(), t);
    }
    if !team.empty_cells.is_empty() {
        let t = if out_pl.is_some() {
            tr!("Clique na vaga vazia do campo: ele vai para lá e a vaga dele fica vazia.")
        } else {
            tr!("Para cobrir a vaga vazia, clique num titular e depois nela.")
        };
        txt(p, &f.regular, 12.0, ui::WARN(), t);
    }
    if let Some(w) = &motivo {
        txt(p, &f.bold, 13.0, ui::WARN(), w.clone());
    }
    if let Some(i) = team.injury.as_ref().filter(|_| injured.is_some()) {
        body(
            p,
            f,
            trf!(
                "Fica fora cerca de {} dia(s). Em campo, rende {}% menos.",
                i.days,
                i.sacrifice_loss_percent
            ),
        );
    }
    // a camisa da partida, a mesma dos discos ao vivo
    let kit = super::live_kits(g, m)[usize::from(!m.user_match.home.is_user)];
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(14)
    })
    .with_children(|p| {
        // o minicampo de 276 x 400 (o 270 x 400 do prototipo, decisao 10)
        // com corredores proprios; no celular, o campo da Tatica de 312 px
        p.spawn(Node {
            width: px(if g.phone { 312 } else { 276 }),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|p| {
            let starters: Vec<_> = on.iter().map(|x| &x.player).collect();
            let sugs = &team.suggestions;
            let vagas: Vec<_> = team
                .empty_cells
                .iter()
                .map(|c| {
                    let a = match out {
                        Some(o) if team.can_queue => ao(Edit::OcuparVaga(o, c.col, c.row)),
                        _ => Action::Noop,
                    };
                    (*c, a)
                })
                .collect();
            // o nome de cada titular sempre a vista (telas 31, 32 e 49; bug 1
            // de 16/12: so o escolhido mostrava o nome)
            let look = if g.phone {
                Look::phone(452.0)
            } else {
                Look::drawer()
            };
            pitch(
                p,
                f,
                &starters,
                &team.grid,
                kit,
                look,
                out,
                // com um titular escolhido, clicar em outro troca as vagas dos
                // dois (bug 5); a lista ao lado so escolhe quem sai
                &|id| match out {
                    Some(o) if o != id && team.can_queue => ao(Edit::Swap(o, id)),
                    _ => Action::PickOut(id),
                },
                &|pl| Mark {
                    yellow: team
                        .players
                        .iter()
                        .any(|x| x.player.id == pl.id && x.yellow_cards > 0),
                    // a condicao ja vem na linha da camisa; a nota so marca
                    // quem o auxiliar sugere trocar
                    note: sugs
                        .iter()
                        .any(|s| s.out == pl.id)
                        .then(|| (tr!("trocar?").to_owned(), ui::WARN())),
                    ..default()
                },
                // achado 6: a vaga do expulso recebe o titular escolhido;
                // reserva nao entra nela (a lista ao lado nao a oferece)
                &vagas,
            );
        });
        p.spawn(Node {
            flex_grow: 1.0,
            ..col(4)
        })
        .with_children(|p| {
            p.spawn(spaced(8)).with_children(|p| {
                overline(p, f, tr!("Sai"));
                overline(p, f, tr!("Cond. · For."));
            });
            for x in &on {
                let id = x.player.id;
                let act = if queued(id) || x.in_treatment {
                    Action::Noop
                } else {
                    Action::PickOut(id)
                };
                let c = x.player.condition;
                let linha = if out == Some(id) {
                    Linha::Escolhida
                } else {
                    Linha::Normal
                };
                let right = (format!("{c}% · {}", x.strength), condition_tone(c));
                list_row(p, f, x, right, None, act, linha);
            }
            // quem ja saiu fica na lista, apagado e sem clique (bug 3)
            for x in team.players.iter().filter(|x| x.left.is_some()) {
                let (t, cor) = match x.left {
                    Some(LiveLeftDto::SentOff) => (tr!("expulso"), ui::DANGER()),
                    Some(LiveLeftDto::Injured) => (tr!("lesionado"), ui::DANGER()),
                    _ => (tr!("substituído"), ui::MUTED()),
                };
                let why = (x.left == Some(LiveLeftDto::SentOff))
                    .then(|| tr!("■ cartão vermelho").to_owned());
                list_row(
                    p,
                    f,
                    x,
                    (t.to_owned(), cor),
                    why,
                    Action::Noop,
                    Linha::Travada,
                );
            }
            let Some(o) = out_pl else { return };
            let vaga = o
                .player
                .slot
                .as_ref()
                .map(|sl| sl.pos.clone())
                .unwrap_or_default();
            p.spawn(Node {
                margin: UiRect::top(px(8)),
                ..spaced(8)
            })
            .with_children(|p| {
                overline(p, f, trf!("Entra no {}", crate::i18n::td(&vaga)));
                overline(p, f, tr!("Cond. · Encaixe · For."));
            });
            let name = |id: u32| name_of(team, id);
            // o melhor encaixe primeiro; as travadas por ultimo
            let mut bench = bench.clone();
            bench.sort_by_key(|x| {
                let travada = team
                    .blocked_swaps
                    .iter()
                    .any(|b| b.out == o.player.id && b.inn == x.player.id);
                let perda = x
                    .fits
                    .iter()
                    .find(|ft| ft.pos == vaga)
                    .map_or(100, |ft| ft.loss_percent);
                (travada, perda, std::cmp::Reverse(x.strength))
            });
            for x in &bench {
                let id = x.player.id;
                let trava = team
                    .blocked_swaps
                    .iter()
                    .find(|b| b.out == o.player.id && b.inn == id);
                let fit = x.fits.iter().find(|ft| ft.pos == vaga);
                let (encaixe, cor) = match fit.map(|ft| ft.loss_percent) {
                    Some(0) => (tr!("Natural").to_owned(), ui::ACCENT()),
                    Some(l) => (format!("−{l}%"), ui::WARN()),
                    None => (String::new(), ui::MUTED()),
                };
                let right = (
                    format!("{}% · {encaixe} · {}", x.player.condition, x.strength),
                    cor,
                );
                let why = trava.map(|b| trf!("Troca travada: {}", problem_text(&b.problem, &name)));
                let act = match injured {
                    _ if !can || x.player.block.is_some() || trava.is_some() => Action::Noop,
                    // na lesao a troca e a resposta: entra ja
                    Some(h) if h == o.player.id => Action::Sub(h, id),
                    _ => ao(Edit::Enqueue(o.player.id, id)),
                };
                let linha = if trava.is_some() {
                    Linha::Travada
                } else {
                    Linha::Normal
                };
                list_row(p, f, x, right, why, act, linha);
            }
        });
    });
    // o auxiliar: a troca que ele indica para quem sai (ou a primeira)
    if can
        && let Some(sg) = team
            .suggestions
            .iter()
            .find(|sg| out.is_none_or(|o| sg.out == o) && !queued(sg.out))
    {
        sized_card(p, card_node()).with_children(|p| {
            p.spawn(spaced(8)).with_children(|p| {
                txt(p, &f.bold, 12.0, ui::ACCENT(), tr!("AUXILIAR SUGERE"));
                txt(p, &f.regular, 12.0, ui::MUTED(), reason(sg));
            });
            let line = |p: P, n: &str, who: String| {
                p.spawn(row(10)).with_children(|p| {
                    txt(p, &f.regular, 13.0, ui::MUTED(), n.to_owned());
                    txt(p, &f.bold, 14.0, ui::TEXT(), who);
                });
            };
            line(p, tr!("Sai"), name_of(team, sg.out));
            line(p, tr!("Entra"), name_of(team, sg.inn));
            p.spawn(spaced(8)).with_children(|p| {
                let t = tr!("Vai para a fila: entra na próxima bola parada");
                txt(p, &f.regular, 12.0, ui::MUTED(), t);
                let tk = Some(crate::atalhos::par("substituir"));
                button(
                    p,
                    f,
                    Kind::Primary,
                    tr!("Trocar"),
                    ao(Edit::Enqueue(sg.out, sg.inn)),
                    tk,
                );
            });
        });
    }
    p.spawn(row(12)).with_children(|p| {
        let usadas = u16::from(s.used) + team.queue.len() as u16;
        number_card(
            p,
            f,
            tr!("Trocas"),
            trf!("{} de {}", usadas, s.max),
            tr!("contando as da fila").into(),
        );
        let sub = if s.half_time_counts_window {
            tr!("o intervalo conta")
        } else {
            tr!("o intervalo não conta")
        };
        number_card(
            p,
            f,
            tr!("Janelas"),
            trf!("{} de {}", s.windows_used, s.windows_max),
            sub.into(),
        );
    });
    queue_card(p, f, m, team);
    p.spawn(spaced(10)).with_children(|p| {
        txt(
            p,
            &f.regular,
            12.0,
            ui::MUTED(),
            tr!("Esc fecha e mantém a fila. Sem botão de confirmar."),
        );
        if let Some(h) = injured {
            p.spawn(row(8)).with_children(|p| {
                let x = Some((KeyCode::KeyX, "X"));
                button(
                    p,
                    f,
                    Kind::Secondary,
                    tr!("Seguir no sacrifício"),
                    Action::PlayHurt(h),
                    x,
                );
                let t = tr!("Decidir depois (fica com 10)");
                button(p, f, Kind::Ghost, t, ao(Edit::InjuryLater(h)), None);
            });
        }
    });
}

/// Como a linha da gaveta aparece.
#[derive(Clone, Copy, PartialEq)]
enum Linha {
    Normal,
    /// Quem sai, escolhido.
    Escolhida,
    /// A troca trava: a linha fica apagada com o motivo (tela 49; o texto
    /// nunca tem alfa, D1, entao o apagado e a cor `MUTED`).
    Travada,
}

/// Uma linha de atleta na gaveta: posicao, nome, o valor a direita (com a
/// cor) e, se a troca trava, o motivo embaixo.
fn list_row(
    p: P,
    f: &Fonts,
    x: &LivePlayerDto,
    right: (String, Color),
    why: Option<String>,
    act: Action,
    linha: Linha,
) {
    let off = linha == Linha::Travada;
    let bg = if linha == Linha::Escolhida {
        ui::ACCENT().with_alpha(0.12)
    } else {
        Color::NONE
    };
    p.spawn((
        Node {
            padding: UiRect::axes(px(8), px(6)),
            border_radius: BorderRadius::all(px(8)),
            ..col(2)
        },
        BackgroundColor(bg),
        ui::BtnStyle {
            idle: bg,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        act,
    ))
    .with_children(|p| {
        p.spawn(spaced(8)).with_children(|p| {
            p.spawn(row(8)).with_children(|p| {
                pos_chip(p, f, &x.player.pos);
                let ink = if off { ui::MUTED() } else { ui::TEXT() };
                txt(p, &f.bold, 13.0, ink, x.player.name.clone());
            });
            txt(
                p,
                &f.mono,
                12.0,
                if off { ui::MUTED() } else { right.1 },
                right.0,
            );
        });
        if let Some(w) = why {
            txt(p, &f.regular, 12.0, ui::DANGER(), format!("! {w}"));
        }
    });
}

/// "Fila de trocas": as pendentes, com Desfazer e ×, e as ja feitas.
fn queue_card(p: P, f: &Fonts, m: &MatchLiveDto, team: &LiveTeamDto) {
    let user = if m.user_match.home.is_user {
        &m.user_match.home.club.name
    } else {
        &m.user_match.away.club.name
    };
    let feitas: Vec<_> = m
        .events
        .iter()
        .filter(|e| e.kind == "substituicaoFeita" && e.club_name.as_ref() == Some(user))
        .collect();
    if team.queue.is_empty() && feitas.is_empty() {
        return;
    }
    sized_card(p, card_node()).with_children(|p| {
        p.spawn(spaced(8)).with_children(|p| {
            overline(p, f, tr!("Fila de trocas"));
            let t = if team.dead_ball {
                tr!("a bola está parada: entram no próximo lance")
            } else {
                tr!("entram na próxima bola parada")
            };
            txt(p, &f.regular, 12.0, ui::MUTED(), t);
        });
        for (i, q) in team.queue.iter().enumerate() {
            p.spawn(spaced(8)).with_children(|p| {
                p.spawn(row(8)).with_children(|p| {
                    pill(p, f, (i + 1).to_string(), ui::ACCENT());
                    txt(p, &f.bold, 14.0, ui::TEXT(), q.out_name.clone());
                    txt(p, &f.bold, 14.0, ui::ACCENT(), format!("→ {}", q.in_name));
                    txt(p, &f.regular, 12.0, ui::MUTED(), crate::i18n::td(&q.in_pos));
                });
                p.spawn(row(6)).with_children(|p| {
                    let undo = ao(Edit::Unqueue(q.out_id));
                    button(p, f, Kind::Ghost, tr!("Desfazer"), undo.clone(), None);
                    button(p, f, Kind::Ghost, "×", undo, None);
                });
            });
        }
        for e in feitas {
            let t = format!(
                "✓ {}' · {} → {}",
                e.minute.unwrap_or(0),
                e.player_name.clone().unwrap_or_default(),
                e.other_name.clone().unwrap_or_default()
            );
            txt(p, &f.regular, 12.0, ui::MUTED(), t);
        }
    });
}

/// A aba Tatica (tela 38): formacao, postura e estilos em rascunho, a previa
/// "O que muda" do motor e Aplicar.
fn tactic_tab(p: P, g: &Game, f: &Fonts, team: &LiveTeamDto) {
    let Some(now) = draft_now(g) else { return };
    let draft = g.live.ext.draft.clone().unwrap_or_else(|| now.clone());
    p.spawn(spaced(8)).with_children(|p| {
        overline(p, f, tr!("Formação"));
        let t = trf!("atual {}", now.formation);
        txt(p, &f.regular, 12.0, ui::MUTED(), t);
    });
    // item 11: os mesmos componentes da Tatica do pre-jogo
    super::tatica::formation_bar(
        p,
        f,
        &team.formations,
        &draft.formation,
        team.formations.len(),
        &|fm| ao(Edit::DraftFormation(fm)),
    );
    p.spawn(spaced(8)).with_children(|p| {
        overline(p, f, tr!("Postura"));
        txt(
            p,
            &f.regular,
            12.0,
            ui::MUTED(),
            tr!("muda já, sem gastar janela"),
        );
    });
    super::tatica::posture_bar(p, f, draft.posture, &|dto| ao(Edit::DraftPosture(dto)));
    overline(p, f, tr!("Estilos"));
    super::tatica::styles_bar(p, f, &draft.styles, &|st, _| ao(Edit::DraftStyle(st)));
    let changes = draft_changes(&now, &draft);
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("O que muda"));
        if changes.is_empty() {
            label(
                p,
                f,
                tr!("Nada mudou ainda: escolha formação, postura ou estilo."),
            );
            return;
        }
        let previa = g
            .career
            .as_ref()
            .map(|c| uaifoot_engine::views::tactics::live_tactic_preview(&c.session, &changes));
        match previa {
            Some(Ok(Some(v))) => {
                for (n, sc) in [
                    (tr!("Ataque"), v.attack),
                    (tr!("Meio"), v.midfield),
                    (tr!("Defesa"), v.defense),
                ] {
                    p.spawn(spaced(10)).with_children(|p| {
                        txt(p, &f.regular, 13.0, ui::TEXT(), n);
                        p.spawn(Node {
                            width: px(200),
                            ..default()
                        })
                        .with_children(|p| ui::meter(p, sc.after, tone(sc.after)));
                        let color = match sc.after.cmp(&sc.before) {
                            std::cmp::Ordering::Greater => ui::ACCENT(),
                            std::cmp::Ordering::Less => ui::WARN(),
                            std::cmp::Ordering::Equal => ui::MUTED(),
                        };
                        txt(
                            p,
                            &f.bold,
                            13.0,
                            color,
                            format!("{} → {}", sc.before, sc.after),
                        );
                    });
                }
            }
            Some(Err(e)) => txt(p, &f.regular, 13.0, ui::DANGER(), e.to_string()),
            _ => {}
        }
    });
    p.spawn(spaced(10)).with_children(|p| {
        button(
            p,
            f,
            Kind::Ghost,
            tr!("Voltar ao que estava"),
            ao(Edit::ResetDraft),
            None,
        );
        let enter = Some((KeyCode::Enter, tr!("Enter")));
        if changes.is_empty() {
            ui::button_off(
                p,
                f,
                Kind::Primary,
                tr!("Aplicar"),
                Some(tr!("Enter")),
                tr!("Nada a aplicar"),
                "",
            );
        } else {
            button(
                p,
                f,
                Kind::Primary,
                tr!("Aplicar"),
                ao(Edit::ApplyDraft),
                enter,
            );
        }
    });
}

/// 4.3, item 4: o nome da fase do mata-mata, contado da final para tras
/// (`rounds_total - round`): Final, Semifinal, Quartas, Oitavas; antes
/// disso, "Nª fase".
pub fn knockout_phase(k: &LiveKnockoutDto) -> String {
    match k.rounds_total.saturating_sub(k.round) {
        0 => tr!("Final").into(),
        1 => tr!("Semifinal").into(),
        2 => tr!("Quartas de final").into(),
        3 => tr!("Oitavas de final").into(),
        _ => trf!("{}ª fase", k.round),
    }
}

/// A linha de cima do placar no mata-mata: fase e jogo ("Quartas de final ·
/// volta").
pub fn knockout_title(k: &LiveKnockoutDto) -> String {
    let leg = match k.leg {
        KnockoutLegDto::Single => tr!("jogo único"),
        KnockoutLegDto::First => tr!("ida"),
        KnockoutLegDto::Second => tr!("volta"),
    };
    format!("{} · {leg}", knockout_phase(k))
}

/// A linha de baixo: o placar da ida e o agregado na volta, e o que o
/// empate faz neste jogo (vale na ida; pênaltis no jogo que decide).
pub fn knockout_detail(k: &LiveKnockoutDto) -> String {
    let mut parts = Vec::new();
    if let Some((a, b)) = k.first_leg {
        parts.push(trf!("Ida {} × {}", a, b));
    }
    if let Some((a, b)) = k.aggregate {
        parts.push(trf!("agregado {} × {}", a, b));
    }
    match (k.leg, k.decisive) {
        (KnockoutLegDto::First, _) => parts.push(tr!("o empate vale").into()),
        (_, true) => parts.push(tr!("empate vai aos pênaltis").into()),
        _ => {}
    }
    parts.join(" · ")
}

/// A frase de uma cobranca da disputa (a narracao e da UI, AD-6).
pub fn shootout_line(k: &LiveShootoutKickDto) -> String {
    match k.outcome {
        ShootoutOutcomeDto::Scored => trf!(
            "{} bate firme e marca: {} vai para um lado, a bola para o outro.",
            k.taker_name,
            k.keeper_name
        ),
        ShootoutOutcomeDto::Saved => {
            trf!("{} defende a cobrança de {}!", k.keeper_name, k.taker_name)
        }
        ShootoutOutcomeDto::Missed => trf!("{} manda para fora!", k.taker_name),
    }
}

/// O circulo de uma cobranca: ✓ verde, × vermelho, vazio a bater e o anel
/// de quem bate agora.
fn kick_dot(p: P, f: &Fonts, outcome: Option<&ShootoutOutcomeDto>, next: bool) {
    let (color, mark) = match outcome {
        Some(ShootoutOutcomeDto::Scored) => (ui::ACCENT(), "✓"),
        Some(_) => (ui::DANGER(), "×"),
        None => (ui::BORDER(), ""),
    };
    let size = if next { 32.0 } else { 26.0 };
    p.spawn((
        Node {
            width: px(size),
            height: px(size),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(if outcome.is_some() {
            color.with_alpha(0.15)
        } else {
            Color::NONE
        }),
        BorderColor::all(if next { ui::ACCENT() } else { color }),
    ))
    .with_children(|p| {
        if !mark.is_empty() {
            txt(p, &f.bold, 13.0, color, mark);
        }
    });
}

/// A disputa de penaltis (tela 74; 174 no compacto e 274, a folha, no
/// celular): placar com as cobrancas de cada lado, o cartao de quem bate
/// agora com o peso da cobranca, a narracao da ultima, a ordem dos
/// batedores (mudavel antes da 1a cobranca do usuario), o ritmo de 2 s e
/// "Pular para o fim" / "Cobrar". So comeca com o "Cobrar" (4.3, item 6).
pub fn shootout_modal(p: P, g: &Game, c: &Career, f: &Fonts, m: &MatchLiveDto) {
    let (Some(d), Some(s)) = (g.live.ext.shootout.as_ref(), m.shootout.as_ref()) else {
        return;
    };
    let u = &m.user_match;
    let user_home = u.home.is_user;
    let sides = [(&u.home, true), (&u.away, false)];
    let taken = |home: bool| s.kicks.iter().filter(|k| k.home == home).count();
    let goals = |home: bool| if home { s.score.0 } else { s.score.1 };
    let round = s.kicks.len() / 2 + 1;
    let phone = g.phone;
    overlay(p).with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(640),
                max_width: Val::Percent(96.0),
                max_height: Val::Percent(94.0),
                overflow: Overflow::clip(),
                padding: UiRect::all(px(if phone { 16 } else { 24 })),
                row_gap: px(14),
                border: UiRect::all(px(2)),
                ..card_node()
            },
        )
        .insert((
            BorderColor::all(ui::ACCENT().with_alpha(0.6)),
            modal_shadow(),
        ))
        .with_children(|p| {
            p.spawn(spaced(8)).with_children(|p| {
                let t = trf!(
                    "DISPUTA DE PÊNALTIS · {} × {} NO TEMPO NORMAL",
                    u.home.goals,
                    u.away.goals
                );
                txt(p, &f.bold, 12.0, ui::ACCENT(), t);
                if s.winner_home.is_none() {
                    txt(
                        p,
                        &f.regular,
                        13.0,
                        ui::MUTED(),
                        trf!("{}ª cobrança", round),
                    );
                }
            });
            // os dois lados: escudo, nome, as cobrancas e o placar
            for (side, home) in sides {
                let next = s.next_home == Some(home);
                let mine: Vec<&ShootoutOutcomeDto> = s
                    .kicks
                    .iter()
                    .filter(|k| k.home == home)
                    .map(|k| &k.outcome)
                    .collect();
                p.spawn(Node {
                    align_items: AlignItems::Center,
                    ..row(12)
                })
                .with_children(|p| {
                    ui::crest_n(
                        p,
                        f,
                        &side.club.name,
                        Some(side.club.id),
                        &c.club_colors(side.club.id),
                        36.0,
                        ui::letters_for(&u.home.club.name, &u.away.club.name),
                    );
                    if !phone {
                        p.spawn(Node {
                            width: px(190),
                            ..row(8)
                        })
                        .with_children(|p| {
                            txt(p, &f.bold, 15.0, ui::TEXT(), side.club.name.clone());
                            if side.is_user {
                                pill(p, f, tr!("Você"), ui::ACCENT());
                            }
                        });
                    }
                    p.spawn(Node {
                        flex_grow: 1.0,
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: px(6),
                        align_items: AlignItems::Center,
                        ..row(8)
                    })
                    .with_children(|p| {
                        let total = usize::from(s.series).max(mine.len() + usize::from(next));
                        for i in 0..total {
                            kick_dot(p, f, mine.get(i).copied(), next && i == mine.len());
                        }
                    });
                    let color = match s.winner_home {
                        Some(w) if w == home => ui::ACCENT(),
                        _ => ui::TEXT(),
                    };
                    txt(p, &f.display, 30.0, color, goals(home).to_string());
                });
            }
            // a ultima cobranca narrada
            if let Some(k) = s.kicks.last() {
                let color = if k.outcome == ShootoutOutcomeDto::Scored {
                    ui::ACCENT()
                } else {
                    ui::DANGER_TEXT()
                };
                p.spawn(row(8)).with_children(|p| {
                    let tag = match k.outcome {
                        ShootoutOutcomeDto::Scored => tr!("GOL"),
                        ShootoutOutcomeDto::Saved => tr!("DEFESA"),
                        ShootoutOutcomeDto::Missed => tr!("FORA"),
                    };
                    pill(p, f, tag, color);
                    txt(p, &f.regular, 14.0, ui::TEXT(), shootout_line(k));
                });
            }
            shootout_focus(p, g, f, m, s, user_home, &taken, &goals);
            shootout_order(
                p,
                f,
                s,
                (user_home, taken(user_home), phone),
                g.live.ext.movido,
            );
            // o ritmo: parado ate o "Cobrar"; depois 2 s por cobranca
            if s.winner_home.is_none() {
                p.spawn(col(6)).with_children(|p| {
                    p.spawn(row(8)).with_children(|p| {
                        if d.auto {
                            pill(p, f, tr!("Pausa curta"), ui::INFO());
                            let t = trf!(
                                "bate em {} s · cada cobrança espera {} s",
                                d.left.ceil().max(0.0) as u8,
                                crate::ao_vivo::KICK_SECS as u8
                            );
                            txt(p, &f.regular, 13.0, ui::TEXT(), t);
                        } else {
                            pill(p, f, tr!("Jogo pausado"), ui::WARN());
                            let t = if s.kicks.is_empty() {
                                tr!("a disputa começa quando você mandar")
                            } else {
                                tr!("a próxima cobrança espera você")
                            };
                            txt(p, &f.regular, 13.0, ui::TEXT(), t);
                        }
                    });
                    if d.auto {
                        let done = 100.0 * (1.0 - d.left / crate::ao_vivo::KICK_SECS);
                        ui::meter(p, done.clamp(0.0, 100.0) as u8, ui::INFO());
                    }
                });
            }
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(8),
                ..spaced(10)
            })
            .with_children(|p| {
                if !phone {
                    let t = if s.winner_home.is_some() {
                        String::new()
                    } else {
                        tr!("Se empatar: alternadas.").into()
                    };
                    txt(p, &f.regular, 13.0, ui::MUTED(), t);
                }
                p.spawn(row(10)).with_children(|p| {
                    if s.winner_home.is_some() {
                        let enter = Some((KeyCode::Enter, tr!("Enter")));
                        let a = ao(Edit::ShootoutEnd);
                        button(p, f, Kind::Primary, tr!("Ver pós-jogo"), a, enter);
                        return;
                    }
                    let skip = Some((KeyCode::KeyS, "S"));
                    let a = ao(Edit::ShootoutSkip);
                    // celular: "Pular", para caber ao lado do "Cobrar"
                    let t = if g.phone {
                        tr!("Pular")
                    } else {
                        tr!("Pular para o fim")
                    };
                    button(p, f, Kind::Ghost, t, a, skip);
                    let t = if s.kicks.is_empty() {
                        tr!("Começar a disputa")
                    } else {
                        tr!("Cobrar")
                    };
                    let sp = Some((KeyCode::Space, tr!("Espaço")));
                    button(p, f, Kind::Primary, t, ao(Edit::ShootoutKick), sp);
                });
            });
        });
    });
}

/// O cartao do meio: quem passou (no fim) ou quem bate agora e o peso da
/// cobranca ("precisa marcar", "marca e classifica").
// os fechos de contagem vem do modal; juntar num struct nao paga
#[expect(
    clippy::too_many_arguments,
    reason = "os fechos de contagem vem do modal; juntar num struct nao paga"
)]
fn shootout_focus(
    p: P,
    g: &Game,
    f: &Fonts,
    m: &MatchLiveDto,
    s: &LiveShootoutDto,
    user_home: bool,
    taken: &dyn Fn(bool) -> usize,
    goals: &dyn Fn(bool) -> u8,
) {
    let u = &m.user_match;
    let club = |home: bool| {
        if home {
            u.home.club.name.clone()
        } else {
            u.away.club.name.clone()
        }
    };
    let (border, title, sub, number) = if let Some(w) = s.winner_home {
        let won = w == user_home;
        let t = trf!(
            "{} passa: {} × {} nos pênaltis",
            club(w),
            s.score.0,
            s.score.1
        );
        let sub = if won {
            tr!("A classificação é sua.").to_owned()
        } else {
            tr!("Fim da linha nesta competição.").to_owned()
        };
        (if won { ui::ACCENT() } else { ui::DANGER() }, t, sub, None)
    } else {
        // antes do sorteio de quem comeca, o cartao mostra o 1o da ordem
        let home = s.next_home.unwrap_or(user_home);
        let n = |h: bool| u8::try_from(taken(h)).unwrap_or(u8::MAX);
        let stake =
            crate::ao_vivo::stake((n(home), goals(home)), (n(!home), goals(!home)), s.series);
        let ours = home == user_home;
        if ours {
            let next = s
                .user_order
                .get(taken(user_home) % s.user_order.len().max(1))
                .cloned();
            let name = next.as_ref().map_or_else(String::new, |t| t.name.clone());
            let number = next.as_ref().and_then(|t| shirt_number(g, t.player_id));
            let title = match stake {
                crate::ao_vivo::Stake::PrecisaMarcar => trf!("{} precisa marcar", name),
                crate::ao_vivo::Stake::GolVence => trf!("{} marca e classifica", name),
                crate::ao_vivo::Stake::Aberta => trf!("{} bate agora", name),
            };
            let sub = match stake {
                crate::ao_vivo::Stake::PrecisaMarcar => trf!("Se perder, o {} passa.", club(!home)),
                crate::ao_vivo::Stake::GolVence => tr!("O gol fecha a disputa.").into(),
                crate::ao_vivo::Stake::Aberta => {
                    if s.next_home.is_none() {
                        tr!("O sorteio decide quem começa na 1ª cobrança.").into()
                    } else {
                        tr!("Cada gol conta: a série é de 5.").into()
                    }
                }
            };
            (ui::WARN(), title, sub, number.or(Some(0)))
        } else {
            let title = trf!("Vez do {}", club(home));
            let sub = match stake {
                crate::ao_vivo::Stake::GolVence => tr!("Se marcar, eles passam.").into(),
                crate::ao_vivo::Stake::PrecisaMarcar => tr!("Se errar, você passa.").into(),
                crate::ao_vivo::Stake::Aberta => tr!("O seu goleiro tenta a defesa.").into(),
            };
            (ui::BORDER(), title, sub, None)
        }
    };
    p.spawn((
        Node {
            padding: UiRect::all(px(14)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            align_items: AlignItems::Center,
            ..row(14)
        },
        BackgroundColor(border.with_alpha(0.08)),
        BorderColor::all(border.with_alpha(0.5)),
    ))
    .with_children(|p| {
        if let Some(n) = number {
            // a camisa do batedor com o numero (tela 74)
            p.spawn((
                Node {
                    width: px(44),
                    height: px(44),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                ImageNode::new(f.shirt.clone()).with_color(ui::INFO()),
            ))
            .with_children(|p| {
                if n > 0 {
                    txt(p, &f.bold, 15.0, ui::ON_PITCH, n.to_string());
                }
            });
        }
        p.spawn(col(4)).with_children(|p| {
            txt(p, &f.display, 18.0, ui::TEXT(), title);
            txt(p, &f.regular, 13.0, ui::MUTED(), sub);
        });
    });
}

/// O numero da camisa de um atleta do usuario nesta partida.
fn shirt_number(g: &Game, id: u32) -> Option<u8> {
    let c = g.career.as_ref()?;
    let s = c.squad().shown()?;
    s.professionals.iter().find(|p| p.id == id)?.shirt_number
}

/// "Ordem dos batedores": a posicao, o nome e o que cada um fez; antes da
/// 1a cobranca do usuario, ▲ ▼ mudam a ordem (todos os 11 a vista), depois
/// so os que ja bateram ou estao na serie.
fn shootout_order(
    p: P,
    f: &Fonts,
    s: &LiveShootoutDto,
    (user_home, done, phone): (bool, usize, bool),
    moved: Option<u32>,
) {
    if s.user_order.is_empty() {
        return;
    }
    let ours: Vec<&LiveShootoutKickDto> = s.kicks.iter().filter(|k| k.home == user_home).collect();
    let next = (s.next_home == Some(user_home) || s.next_home.is_none()) && s.winner_home.is_none();
    let rows = if s.can_reorder {
        s.user_order.len()
    } else {
        s.user_order
            .len()
            .min(usize::from(s.series).max(done + usize::from(next)))
    };
    // a lista e o que encolhe (e rola) quando a janela e baixa: o placar, a
    // vez e o "Cobrar" ficam sempre a vista
    sized_card(
        p,
        Node {
            padding: UiRect::all(px(14)),
            row_gap: px(6),
            min_height: px(0),
            overflow: Overflow::scroll_y(),
            ..card_node()
        },
    )
    .insert(super::Scrollable)
    .with_children(|p| {
        p.spawn(spaced(8)).with_children(|p| {
            overline(p, f, tr!("Ordem dos batedores"));
            let t = if s.can_reorder {
                tr!("▲ ▼ mudam a ordem antes da 1ª cobrança")
            } else {
                tr!("vem da Tática › Funções")
            };
            if !phone || s.can_reorder {
                txt(p, &f.regular, 12.0, ui::MUTED(), t);
            }
        });
        let n = s.user_order.len();
        for (i, t) in s.user_order.iter().take(rows).enumerate() {
            // o que ele fez na ultima vez que bateu (alternadas repetem a fila)
            let feito = ours.iter().rev().find(|k| k.taker_id == t.player_id);
            let agora = next && i == done % n;
            // 74b: o batedor que acabou de mudar de lugar fica em destaque
            let movido = s.can_reorder && moved == Some(t.player_id);
            p.spawn((
                Node {
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(if movido { 6 } else { 0 }), px(3)),
                    border: UiRect::all(px(if movido { 1 } else { 0 })),
                    border_radius: BorderRadius::all(px(6)),
                    ..row(10)
                },
                BackgroundColor(if movido {
                    ui::ACCENT().with_alpha(0.12)
                } else {
                    Color::NONE
                }),
                BorderColor::all(ui::ACCENT()),
            ))
            .with_children(|p| {
                txt(p, &f.bold, 13.0, ui::MUTED(), (i + 1).to_string());
                pos_chip(p, f, &t.pos);
                p.spawn(Node {
                    flex_grow: 1.0,
                    ..row(0)
                })
                .with_children(|p| txt(p, &f.bold, 14.0, ui::TEXT(), t.name.clone()));
                match feito.map(|k| &k.outcome) {
                    Some(ShootoutOutcomeDto::Scored) => pill(p, f, tr!("convertido"), ui::ACCENT()),
                    Some(_) => pill(p, f, tr!("perdeu"), ui::DANGER_TEXT()),
                    None if agora => pill(p, f, tr!("bate agora"), ui::WARN()),
                    None => {}
                }
                if s.can_reorder {
                    let up = ao(Edit::ShootoutMove(t.player_id, true));
                    let down = ao(Edit::ShootoutMove(t.player_id, false));
                    if i > 0 {
                        button(p, f, Kind::Chip, "▲", up, None);
                    } else {
                        p.spawn(Node {
                            width: px(36),
                            ..default()
                        });
                    }
                    if i + 1 < n {
                        button(p, f, Kind::Chip, "▼", down, None);
                    } else {
                        p.spawn(Node {
                            width: px(36),
                            ..default()
                        });
                    }
                }
            });
        }
    });
}

/// O ao vivo no compacto (tela 55) e no celular (64): o campo na largura
/// toda; a postura num segmentado, a formacao (abre a gaveta na Tatica) e
/// "Substituir" numa linha; e um painel com abas no lugar da coluna da
/// direita, com a narracao, os outros jogos, a classificacao ao vivo e as
/// estatisticas. No celular o "Substituir" fica fixo embaixo.
pub fn narrow(p: P, g: &Game, c: &Career, f: &Fonts, m: &MatchLiveDto) {
    let team = m.user_team.as_ref();
    let phone = g.phone;
    p.spawn(Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        flex_direction: FlexDirection::Column,
        ..default()
    })
    .with_children(|p| {
        p.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_height: px(0),
            padding: UiRect::axes(px(if phone { 12 } else { 16 }), px(10)),
            overflow: Overflow::clip(),
            ..col(10)
        })
        .with_children(|p| {
            // o campo: no compacto fica com a sobra; no celular, em pe, dita
            // a propria altura
            p.spawn(Node {
                flex_grow: if phone { 0.0 } else { 1.0 },
                flex_shrink: if phone { 0.0 } else { 1.0 },
                flex_basis: if phone { Val::Auto } else { px(0) },
                min_height: px(0),
                justify_content: JustifyContent::Center,
                ..col(0)
            })
            .with_children(|p| super::pitch(p, f, g, m));
            if let Some(t) = team {
                narrow_controls(p, g, f, t);
            }
            narrow_panel(p, g, c, f, m);
        });
        if phone && let Some(t) = team {
            p.spawn((
                Node {
                    padding: UiRect::axes(px(12), px(10)),
                    border: UiRect::top(px(1)),
                    flex_shrink: 0.0,
                    ..col(0)
                },
                BackgroundColor(ui::SURFACE()),
                BorderColor::all(ui::BORDER()),
            ))
            .with_children(|p| sub_button(p, f, t, true));
        }
        // G3: a gaveta "Editar time" abre por cima, como no desktop
        if let (Some(t), Some(out)) = (team, g.live.subs) {
            let out = out.or(g.live.injury);
            drawer(p, g, f, m, t, out);
        }
    });
}

/// "Substituir": a gaveta, ou desabilitado com o motivo real.
fn sub_button(p: P, f: &Fonts, t: &LiveTeamDto, wide: bool) {
    let label = if wide {
        tr!("Substituir").to_owned()
    } else {
        trf!(
            "Substituir · {}",
            t.substitutions.max.saturating_sub(t.substitutions.used)
        )
    };
    let key = if wide {
        None
    } else {
        Some(crate::atalhos::par("substituir"))
    };
    let mut wrap = p.spawn(Node {
        flex_grow: if wide { 1.0 } else { 0.0 },
        ..col(0)
    });
    wrap.with_children(|p| {
        if t.can_queue {
            button(p, f, Kind::Primary, &label, Action::OpenSubs, key);
        } else {
            let why = crate::ao_vivo::motivo_sem_troca(t).unwrap_or_default();
            ui::button_off(p, f, Kind::Primary, &label, key.map(|k| k.1), &why, "");
        }
    });
    if wide {
        wrap.insert(ui::Hotkey(crate::atalhos::tecla("substituir")));
    }
}

/// A postura num segmentado (Q W E R Y seguem valendo), "Formação F" e
/// "Substituir T" (o celular tem o botao fixo embaixo).
fn narrow_controls(p: P, g: &Game, f: &Fonts, t: &LiveTeamDto) {
    p.spawn(Node {
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        ..super::spaced(8)
    })
    .with_children(|p| {
        let items: Vec<(&str, Action, bool)> = super::postures()
            .iter()
            .map(|(posture, dto, name)| (*name, Action::Posture(*posture), t.posture == *dto))
            .collect();
        if g.phone {
            // FU3 (tela 64b): no celular a postura rola para o lado em vez de
            // cortar; a posicao volta de `postura_x` a cada remontagem
            p.spawn((
                Node {
                    flex_shrink: 1.0,
                    min_width: px(0),
                    max_width: Val::Percent(100.0),
                    overflow: Overflow::scroll_x(),
                    ..row(0)
                },
                ScrollPosition(Vec2::new(g.live.ext.postura_x, 0.0)),
                super::ScrollX,
            ))
            .with_children(|p| {
                p.spawn(Node {
                    flex_shrink: 0.0,
                    ..row(0)
                })
                .with_children(|p| ui::segmented(p, f, &items));
            });
        } else {
            p.spawn(row(0))
                .with_children(|p| ui::segmented(p, f, &items));
        }
        for (k, (posture, ..)) in crate::atalhos::teclas("postura")
            .into_iter()
            .zip(super::postures())
        {
            p.spawn((Node::default(), ui::Hotkey(k), Action::Posture(posture)));
        }
        if !g.phone {
            p.spawn(row(8)).with_children(|p| {
                let fk = Some((KeyCode::KeyF, "F"));
                let a = ao(Edit::OpenTactic);
                button(p, f, Kind::Secondary, tr!("Formação"), a, fk);
                sub_button(p, f, t, false);
            });
        }
    });
}

/// Os lances do painel (o "Lances" da tela 64): minuto e texto, o mais
/// novo em cima, sem o cartao e o titulo da coluna do desktop.
fn lances(p: P, f: &Fonts, m: &MatchLiveDto) {
    let mut any = false;
    for e in m.events.iter().rev().take(30) {
        let Some((t, color)) = super::event_text(m, e) else {
            continue;
        };
        any = true;
        let min = e.minute.map(|x| format!("{x}'")).unwrap_or_default();
        p.spawn(row(10)).with_children(|p| {
            p.spawn(super::cell(32.0))
                .with_children(|p| txt(p, &f.bold, 13.0, ui::ACCENT(), min));
            txt(p, &f.bold, 13.0, color, t);
        });
    }
    if !any {
        txt(p, &f.regular, 13.0, ui::MUTED(), tr!("A bola vai rolar."));
    }
}

/// O painel com abas sob o campo (55: Lance a lance, Jogos agora,
/// Classificacao e Estatisticas; 64: Lances, Estatisticas e Tabela).
fn narrow_panel(p: P, g: &Game, c: &Career, f: &Fonts, m: &MatchLiveDto) {
    let on = g.live.ext.panel;
    // (rotulo, aba): o celular junta os jogos agora a classificacao
    let abas: &[(&str, u8)] = if g.phone {
        &[
            (tr!("Lances"), 0),
            (tr!("Estatísticas"), 3),
            (tr!("Tabela"), 2),
        ]
    } else {
        &[
            (tr!("Lance a lance"), 0),
            (tr!("Jogos agora"), 1),
            (tr!("Classificação"), 2),
            (tr!("Estatísticas"), 3),
        ]
    };
    let items: Vec<(&str, Action, bool)> = abas
        .iter()
        .map(|&(t, i)| (t, ao(Edit::Panel(i)), on == i))
        .collect();
    // compacto: um cartao de altura fixa; celular: as abas soltas, como na
    // tela 64, com a sobra da altura
    let mut panel = if g.phone {
        p.spawn(Node {
            flex_grow: 1.0,
            min_height: px(0),
            row_gap: px(6),
            ..col(0)
        })
    } else {
        sized_card(
            p,
            Node {
                height: px(176),
                flex_shrink: 0.0,
                padding: UiRect::axes(px(14), px(8)),
                row_gap: px(6),
                ..card_node()
            },
        )
    };
    panel.with_children(|p| {
        ui::tabs(p, f, &items);
        let mut lista = p.spawn((
            super::Scrollable,
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                overflow: Overflow::scroll_y(),
                ..col(8)
            },
            // o redesenho de cada minuto nao volta a lista ao topo
            ScrollPosition(Vec2::new(0.0, g.scroll)),
        ));
        // 14B (P2 do FR-50): a narracao mostra so lances inteiros, sem a
        // ultima linha cortada pela borda do cartao
        if on == 0 {
            lista.insert(super::LinhasInteiras);
        }
        lista.with_children(|p| match on {
            1 => super::round_scores(p, c, f, m, 12),
            2 => {
                tabela_resumo(p, c, f, g.phone);
                if g.phone {
                    super::round_scores(p, c, f, m, 12);
                }
            }
            3 => super::stats(p, f, m),
            _ => lances(p, f, m),
        });
    });
}

/// 14B: a aba Classificacao do compacto e do celular. O cartao baixo nao
/// cabe a tabela inteira: mostra o clube do usuario entre o de cima e o de
/// baixo, e "Tabela completa" abre a classificacao ao vivo num modal.
fn tabela_resumo(p: P, c: &Career, f: &Fonts, phone: bool) {
    if c.live_table().shown().flatten().is_none() {
        txt(
            p,
            &f.regular,
            13.0,
            ui::MUTED(),
            tr!("Jogo de mata-mata: sem classificação."),
        );
        return;
    }
    // no celular as linhas viram cartoes: o botao vem antes, a vista
    let tabela_completa = |p: P| {
        let a = ao(Edit::Tabela);
        button(p, f, Kind::Secondary, tr!("Tabela completa"), a, None);
    };
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..if phone { col(8) } else { row(12) }
    })
    .with_children(|p| {
        if phone {
            tabela_completa(p);
        }
        p.spawn(Node {
            flex_grow: 1.0,
            min_width: px(0),
            width: if phone {
                Val::Percent(100.0)
            } else {
                Val::Auto
            },
            ..col(0)
        })
        .with_children(|p| super::live_table_rows(p, c, f, Some(3)));
        if !phone {
            tabela_completa(p);
        }
    });
}

/// 14B: a classificacao ao vivo inteira sobre o ao vivo compacto, aberta
/// pela aba Classificacao. Esc ou "Fechar" voltam ao jogo.
pub fn tabela_modal(p: P, g: &Game, c: &Career, f: &Fonts) {
    if !g.live.ext.tabela {
        return;
    }
    overlay(p).with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(560),
                max_width: Val::Percent(94.0),
                max_height: Val::Percent(90.0),
                padding: UiRect::all(px(16)),
                row_gap: px(10),
                ..card_node()
            },
        )
        .insert((Action::Noop, modal_shadow()))
        .with_children(|p| {
            p.spawn(spaced(12)).with_children(|p| {
                txt(
                    p,
                    &f.display,
                    20.0,
                    ui::TEXT(),
                    tr!("Classificação ao vivo"),
                );
                let esc = Some((KeyCode::Escape, tr!("Esc")));
                button(p, f, Kind::Ghost, tr!("Fechar"), ao(Edit::Tabela), esc);
            });
            p.spawn((
                super::Scrollable,
                Node {
                    flex_shrink: 1.0,
                    min_height: px(0),
                    overflow: Overflow::scroll_y(),
                    ..col(0)
                },
                ScrollPosition::default(),
            ))
            .with_children(|p| super::live_table_rows(p, c, f, None));
        });
    });
}
