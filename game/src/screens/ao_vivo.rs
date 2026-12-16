//! O desenho do ao vivo fora do campo (logica em `crate::ao_vivo`): a faixa
//! de avisos sob o placar (telas 39, 39b e 75b), a fila de avisos no Tab, a
//! gaveta "Editar time" (37, 38 e 49) e os modais que pausam: lesao (34),
//! penalti a favor (35) e expulsao (36).

use bevy::prelude::*;
use uaifoot_engine::dto::{
    LiveLeftDto, LivePlayerDto, LiveTeamDto, MatchLiveDto, ReorganizeKindDto, ReorganizeOptionDto,
};

use super::lineup::{Look, Mark, pitch, problem_text, reason};
use super::{
    Modal, P, card_node, condition_tone, modal_shadow, overlay, pill, postures, sized_card, spaced,
    styles, tone,
};
use crate::ao_vivo::{ALERT_SECS, Edit, PENALTY_SECS, draft_changes, draft_now};
use crate::ui::{
    self, Fonts, Kind, body, button, col, label, overline, row, segmented, tabs, toggle_chip, txt,
};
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
            margin: UiRect::new(px(22), px(22), px(10), px(0)),
            padding: UiRect::axes(px(14), px(8)),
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
        .with_children(|p| txt(p, &f.bold, 11.0, ui::BG(), a.tag));
        txt(p, &f.bold, 13.0, ui::TEXT(), a.title.clone());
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
            let t = Some((KeyCode::KeyT, "T"));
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
        // o texto da fila e o Tab que a abre (tela 43: "Tab: fila de avisos")
        p.spawn((
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            ao(Edit::AlertList),
            ui::Hotkey(KeyCode::Tab),
        ))
        .with_children(|p| txt(p, &f.regular, 11.0, ui::MUTED(), tail));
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
#[allow(clippy::too_many_arguments)]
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
pub fn injury_modal(p: P, g: &Game, f: &Fonts, m: &MatchLiveDto, team: &LiveTeamDto, hurt: u32) {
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
    let _ = g;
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
                let t2 = Some((KeyCode::KeyT, "T"));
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
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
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
        // o campo compacto de 325 px (312 no celular), o mesmo da Tatica a
        // 1000 px: cabe a etiqueta com nome, condicao e forca sem sobrepor
        p.spawn(Node {
            width: px(if g.phone { 312 } else { 330 }),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|p| {
            let starters: Vec<_> = on.iter().map(|x| &x.player).collect();
            let sugs = &team.suggestions;
            // o nome de cada titular sempre a vista (telas 31, 32 e 49; bug 1
            // de 16/12: so o escolhido mostrava o nome)
            let look = if g.phone {
                Look::phone(452.0)
            } else {
                Look::for_height(470.0)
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
                let tk = Some((KeyCode::KeyT, "T"));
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
    let items: Vec<(&str, Action, bool)> = team
        .formations
        .iter()
        .map(|fm| {
            (
                fm.as_str(),
                ao(Edit::DraftFormation(fm.clone())),
                *fm == draft.formation,
            )
        })
        .collect();
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        ..row(6)
    })
    .with_children(|p| segmented(p, f, &items));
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
    let items: Vec<(&str, Action, bool)> = postures()
        .iter()
        .map(|(_, dto, name)| (*name, ao(Edit::DraftPosture(*dto)), *dto == draft.posture))
        .collect();
    segmented(p, f, &items);
    overline(p, f, tr!("Estilo"));
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(6)
    })
    .with_children(|p| {
        for (st, name) in styles() {
            toggle_chip(
                p,
                f,
                name,
                draft.styles.contains(&st),
                ao(Edit::DraftStyle(st)),
            );
        }
    });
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
