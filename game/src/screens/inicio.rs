//! G5 (telas 03, 50 e 60): o Início. Faixa "Ontem", Decisões pendentes com
//! "Aceitar a melhor", o próximo jogo, confiança e metas, Competições em
//! disputa e as notícias. Só lê a `HomeView` (V3/V8) e o resumo do dia.

use crate::career::{Career, Shown};
use bevy::prelude::*;
use uaifoot_core::PedidoClube;
use uaifoot_core::gestao::patrocinio::{Cota, RespostaPatrocinio};
use uaifoot_engine::views::home::{
    GoalKindDto, GoalStateDto, HomeCompetitionDto, HomeView, TeamAlertKindDto,
};
use uaifoot_engine::views::inbox::{InboxItemDto, InboxStatusDto};

use super::{
    P, card_node, clash_card, day_log, fmt_date, inbox_text, phone, pill, short_date, sized_card,
    standing_row_l, table_head, tone, tone_word, weekday, world_feed, zone_color,
};
use crate::ui::{self, Fonts, Kind, button, col, label, row, txt};
use crate::{Action, Game, Screen};

/// Uma linha ou bloco clicável inteiro (a competição, o aviso do time): o
/// hover pinta o fundo, como os botões.
fn click_area<'a>(
    p: &'a mut ChildSpawnerCommands<'_>,
    node: Node,
    action: Action,
) -> EntityCommands<'a> {
    p.spawn((
        node,
        BackgroundColor(Color::NONE),
        ui::BtnStyle {
            idle: Color::NONE,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        action,
    ))
}

/// O link "Ver todas ›" dos cabeçalhos dos cartões, na cor de destaque.
fn more_link(p: P, f: &Fonts, text: &str, action: Action) {
    click_area(
        p,
        Node {
            padding: UiRect::axes(px(4), px(2)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        action,
    )
    .with_children(|p| txt(p, &f.bold, 13.0, ui::ACCENT(), format!("{text} ›")));
}

/// Cabeçalho de cartão: título à esquerda e, opcional, o link à direita.
fn card_head(p: P, f: &Fonts, title: &str, link: Option<(&str, Action)>) {
    p.spawn(Node {
        width: Val::Percent(100.0),
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        ..row(8)
    })
    .with_children(|p| {
        txt(p, &f.bold, 16.0, ui::TEXT(), title.to_owned());
        if let Some((t, a)) = link {
            more_link(p, f, t, a);
        }
    });
}

/// `AAAA-MM-DD` da View para a data do motor.
fn parse_date(iso: &str) -> Option<uaifoot_engine::Date> {
    let mut it = iso.split('-').map(|x| x.parse::<i32>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    uaifoot_engine::Date::new(y, u8::try_from(m).ok()?, u8::try_from(d).ok()?).ok()
}

/// A colocação do clube na tabela principal do Início ("4º"), quando ele
/// aparece nas linhas dela.
fn position_of(home: &HomeView, club: u32) -> Option<u16> {
    let st = home.main_standings.as_ref()?;
    st.rows
        .iter()
        .find(|r| r.club_id == club)
        .map(|r| r.position)
}

pub(super) fn hub(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let home = c.home();
    let club_name = home
        .club
        .as_ref()
        .map(|c| c.name.clone())
        .unwrap_or_default();
    // 60: no celular o topo já diz o clube; o título sai
    p.spawn(Node {
        display: if g.phone {
            Display::None
        } else {
            Display::Flex
        },
        ..col(4)
    })
    .with_children(|p| {
        ui::heading(p, f, tr!("Início"));
        let (coach, _) = c.coach().unwrap_or_default();
        let league = home
            .competitions
            .first()
            .map(|k| format!(" · {}", k.name))
            .unwrap_or_default();
        label(p, f, trf!("{}{} · técnico {}", club_name, league, coach));
    });
    // story 8.7: o choque de agenda e a convocacao aberta, a um clique
    clash_card(p, c, f);
    if c.callup_open() && c.my_nation().is_some() {
        p.spawn(super::spaced(10)).with_children(|p| {
            ui::body(p, f, tr!("Convocação aberta: escolha a lista da seleção."));
            let go = Action::Go(Screen::National);
            button(p, f, Kind::Secondary, tr!("Convocar"), go, None);
        });
    }
    if g.phone || g.compact {
        // 50 e 60: uma coluna, as decisões primeiro
        decisions(p, g, c, &home, f);
        next_match(p, c, &home, f, true);
        kpis(p, f, &home);
        competitions(p, f, &home, true);
        if !g.phone {
            news(p, c, f);
        }
        return;
    }
    yesterday(p, c, f);
    p.spawn(Node {
        width: Val::Percent(100.0),
        align_items: AlignItems::Start,
        ..row(18)
    })
    .with_children(|p| {
        p.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(0),
            ..col(18)
        })
        .with_children(|p| {
            confidence_goals(p, c, f, &home);
            next_match(p, c, &home, f, false);
            competitions(p, f, &home, false);
            news(p, c, f);
        });
        p.spawn(Node {
            width: px(390),
            flex_shrink: 0.0,
            ..col(18)
        })
        .with_children(|p| {
            decisions(p, g, c, &home, f);
            mini_table(p, f, &home);
        });
    });
}

/// E1: a faixa "Ontem · 01/01" com o resumo do dia anterior e "Ver no Feed".
fn yesterday(p: P, c: &Career, f: &Fonts) {
    let Ok(day) = c.today().add_days(-1) else {
        return;
    };
    let log = day_log(c, day);
    // um resumo por tipo ("2 patrocínio"), com o seu resultado por extenso
    let mut parts: Vec<String> = Vec::new();
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for (tag, text) in &log.lines {
        if *tag == tr!("Seu jogo") {
            parts.push(text.clone());
        } else if let Some(x) = counts.iter_mut().find(|x| x.0 == *tag) {
            x.1 += 1;
        } else {
            counts.push((tag, 1));
        }
    }
    parts.extend(
        counts
            .into_iter()
            .map(|(t, n)| format!("{n} {}", t.to_lowercase())),
    );
    let summary = if parts.is_empty() {
        tr!("Dia tranquilo: nada de novo no clube.").to_owned()
    } else {
        parts.join(" · ")
    };
    sized_card(
        p,
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(px(14), px(10)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(14),
            ..default()
        },
    )
    .with_children(|p| {
        p.spawn(Node {
            align_items: AlignItems::Center,
            flex_shrink: 1.0,
            min_width: px(0),
            ..row(14)
        })
        .with_children(|p| {
            let head = trf!("Ontem · {}", log.date).to_uppercase();
            txt(p, &f.bold, 12.0, ui::ACCENT(), head);
            txt(p, &f.regular, 14.0, ui::TEXT(), summary);
        });
        more_link(p, f, tr!("Ver no Feed"), Action::Go(Screen::Feed));
    });
}

/// O "Aceitar a melhor" do patrocínio: aceita a melhor oferta da cota pela
/// marca (`PedidoClube::ResponderPatrocinio`, decisão 8).
fn accept_sponsor(c: &Career, cota_index: u8, brand: u16) -> Option<Action> {
    let clube = uaifoot_core::gestao::clube_do_usuario(&c.session.sim_state().world)?;
    let cota = *Cota::ALL.get(usize::from(cota_index))?;
    Some(Action::Clube(PedidoClube::ResponderPatrocinio {
        clube,
        cota,
        marca: brand,
        resposta: RespostaPatrocinio::Aceitar,
    }))
}

/// Um bloco das Decisões pendentes: título, linha de baixo e os botões.
fn decision(p: P, f: &Fonts, hot: bool, title: String, sub: String, buttons: impl FnOnce(P)) {
    let bg = if hot {
        ui::WARN().with_alpha(0.14)
    } else {
        ui::ELEVATED()
    };
    let wide = !phone();
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::all(px(12)),
            border_radius: BorderRadius::all(px(8)),
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
            ..default()
        },
        BackgroundColor(bg),
    ))
    .with_children(|p| {
        p.spawn(col(2)).with_children(|p| {
            txt(p, &f.bold, 14.0, ui::TEXT(), title);
            txt(p, &f.regular, 13.0, ui::MUTED(), sub);
        });
        p.spawn(Node {
            flex_wrap: if wide {
                FlexWrap::NoWrap
            } else {
                FlexWrap::Wrap
            },
            row_gap: px(6),
            ..row(8)
        })
        .with_children(buttons);
    });
}

/// "Comparar" abre a Caixa; no celular (60) o rótulo é "Ver".
fn compare_word() -> &'static str {
    if phone() { tr!("Ver") } else { tr!("Comparar") }
}

/// E3: Decisões pendentes. A contagem é a mesma do selo da Caixa
/// (`Career::pending_count`, C11); a melhor oferta de patrocínio e a melhor
/// proposta por um atleta têm "Aceitar a melhor"; os outros itens pendentes
/// vêm com a resposta padrão; os avisos do time fecham o cartão.
fn decisions(p: P, g: &Game, c: &Career, home: &HomeView, f: &Fonts) {
    let n = c.pending_count();
    sized_card(p, card_node()).with_children(|p| {
        p.spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..row(8)
        })
        .with_children(|p| {
            p.spawn(Node {
                align_items: AlignItems::Center,
                ..row(8)
            })
            .with_children(|p| {
                txt(p, &f.bold, 16.0, ui::TEXT(), tr!("Decisões pendentes"));
                if n > 0 {
                    super::amber_badge(p, f, n);
                }
            });
            more_link(p, f, tr!("Ver todas"), Action::Go(Screen::Inbox));
        });
        let mut shown = 0;
        if let Some(s) = &home.best_sponsorship
            && let Some(accept) = accept_sponsor(c, s.cota_index, s.brand_id)
        {
            shown += 1;
            let title = trf!(
                "{} propostas de patrocínio · até {}",
                s.offers_count,
                short_date(&s.deadline)
            );
            let sub = trf!(
                "Melhor: {}, {}/mês por {} meses",
                s.brand,
                ui::money(s.monthly.0),
                s.months
            );
            decision(p, f, true, title, sub, |p| {
                button(p, f, Kind::Warn, tr!("Aceitar a melhor"), accept, None);
                let see = Action::Go(Screen::Inbox);
                button(p, f, Kind::Ghost, compare_word(), see, None);
            });
        }
        if let Some(o) = &home.best_offer {
            shown += 1;
            let title = trf!("{} propostas por {}", o.offers_count, o.player);
            let sub = trf!("Melhor: {}, {}", o.buyer.name, ui::money(o.value.0));
            let accept = Action::Respond(o.item_id, o.accept_action_id);
            decision(p, f, true, title, sub, |p| {
                button(p, f, Kind::Warn, tr!("Aceitar a melhor"), accept, None);
                let see = Action::Go(Screen::Inbox);
                button(p, f, Kind::Ghost, compare_word(), see, None);
            });
        }
        // os outros itens pendentes (urgentes primeiro), com a resposta padrão
        let best = home.best_offer.as_ref().map(|o| o.item_id);
        let mut rest: Vec<InboxItemDto> = c
            .inbox()
            .into_iter()
            .filter(|i| i.status == InboxStatusDto::Pending && Some(i.item_id) != best)
            .collect();
        rest.sort_by_key(|i| (!i.urgent, i.deadline.clone()));
        let room = (if g.phone { 2 } else { 3 }).max(shown) - shown;
        for item in rest.iter().take(room) {
            let (head, text) = inbox_text(c, item);
            let title = trf!("{} · até {}", head, short_date(&item.deadline));
            let def = item.actions.iter().find(|a| a.is_default && a.direct);
            decision(p, f, item.urgent, title, text, |p| match def {
                Some(a) => {
                    let t = super::action_name(&a.label_key);
                    let act = Action::Respond(item.item_id, a.action_id);
                    button(p, f, Kind::Secondary, t, act, None);
                }
                None => {
                    let go = Action::Go(Screen::Inbox);
                    button(p, f, Kind::Secondary, tr!("Responder"), go, None);
                }
            });
        }
        if n == 0 {
            label(
                p,
                f,
                tr!("Nenhuma decisão pendente. Tudo respondido por enquanto."),
            );
        }
        if g.phone || home.team_alerts.is_empty() {
            return;
        }
        txt(
            p,
            &f.bold,
            12.0,
            ui::MUTED(),
            tr!("Avisos do time").to_uppercase(),
        );
        for a in home.team_alerts.iter().take(3) {
            team_alert(p, f, a);
        }
    });
}

/// Um aviso do time: a cor, o atleta com o motivo e "Ver ›" (a ficha).
fn team_alert(p: P, f: &Fonts, a: &uaifoot_engine::views::home::TeamAlertDto) {
    let (color, head, sub) = match a.kind {
        TeamAlertKindDto::HangingYellow => (
            ui::WARN(),
            trf!("{} está pendurado", a.player),
            tr!("Mais um amarelo e fica fora do jogo seguinte").to_owned(),
        ),
        TeamAlertKindDto::Suspended => (
            ui::DANGER(),
            trf!("{} está suspenso", a.player),
            trf!("Cumpre {} jogo(s)", a.amount),
        ),
        TeamAlertKindDto::Injured => (
            ui::DANGER(),
            trf!("{} está lesionado", a.player),
            trf!("Volta em {} dias", a.amount),
        ),
        TeamAlertKindDto::Tired => (
            ui::WARN(),
            trf!("{} está cansado", a.player),
            trf!("Condição {}%", a.amount),
        ),
    };
    click_area(
        p,
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::all(px(10)),
            border_radius: BorderRadius::all(px(8)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..row(10)
        },
        Action::OpenPlayer(a.player_id),
    )
    .insert(BackgroundColor(ui::ELEVATED()))
    .insert(ui::BtnStyle {
        idle: ui::ELEVATED(),
        hover: ui::SUBTLE(),
    })
    .with_children(|p| {
        p.spawn(Node {
            align_items: AlignItems::Center,
            ..row(10)
        })
        .with_children(|p| {
            p.spawn((
                Node {
                    width: px(8),
                    height: px(14),
                    border_radius: BorderRadius::all(px(2)),
                    ..default()
                },
                BackgroundColor(color),
            ));
            p.spawn(col(2)).with_children(|p| {
                txt(p, &f.bold, 14.0, ui::TEXT(), head);
                txt(p, &f.regular, 13.0, ui::MUTED(), sub);
            });
        });
        txt(p, &f.bold, 13.0, ui::ACCENT(), tr!("Ver ›"));
    });
}

/// E4/E5: Diretoria e Torcida com a barra e a tendência da semana, e as
/// metas da temporada com o estado de cada uma (tela 03).
fn confidence_goals(p: P, c: &Career, f: &Fonts, home: &HomeView) {
    let Some(conf) = &home.confidence else { return };
    sized_card(
        p,
        Node {
            flex_direction: FlexDirection::Row,
            column_gap: px(18),
            flex_wrap: FlexWrap::Wrap,
            ..card_node()
        },
    )
    .with_children(|p| {
        for (name, v, before) in [
            (tr!("Diretoria"), conf.board, conf.board_week_ago),
            (tr!("Torcida"), conf.fans, conf.fans_week_ago),
        ] {
            p.spawn(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(150),
                ..col(8)
            })
            .with_children(|p| {
                p.spawn(super::spaced(8)).with_children(|p| {
                    txt(p, &f.bold, 14.0, ui::TEXT(), name);
                    txt(p, &f.bold, 22.0, tone(v), v.to_string());
                });
                ui::meter(p, v, tone(v));
                trend(p, f, v, before);
            });
        }
        p.spawn(Node {
            flex_grow: 1.6,
            flex_basis: px(0),
            min_width: px(220),
            padding: UiRect::left(px(18)),
            border: UiRect::left(px(1)),
            ..col(6)
        })
        .insert(BorderColor::all(ui::BORDER()))
        .with_children(|p| {
            txt(
                p,
                &f.bold,
                12.0,
                ui::MUTED(),
                tr!("Metas da temporada").to_uppercase(),
            );
            if home.goals.is_empty() && home.wage_goal.is_none() {
                label(p, f, tr!("A diretoria ainda não definiu as metas."));
            }
            for m in &home.goals {
                let what = match m.kind {
                    GoalKindDto::Position => trf!("{}: até {}º", m.competition, m.target),
                    GoalKindDto::Advances => {
                        trf!("{}: passar {} fase(s)", m.competition, m.target)
                    }
                };
                goal_line(p, f, what, m.state);
            }
            if let Some(w) = &home.wage_goal {
                let what = trf!("Folha até {}/mês", ui::money(w.cap.0));
                goal_line(p, f, what, w.state);
            }
            // a meta curta da diretoria e as metas dos patrocínios
            if conf.goal.is_some() {
                txt(
                    p,
                    &f.bold,
                    13.0,
                    ui::WARN(),
                    tr!("Sob meta curta da diretoria."),
                );
            }
            sponsor_goals_line(p, f, c);
        });
    });
}

/// N6 da 14D (desenho `ab-01-inicio-metas-resumidas`): as metas dos
/// patrocínios numa linha só, com a soma dos bônus e "Ver todas (N)" para o
/// Meu clube, que lista uma por uma. Listadas aqui (12 no pack de exemplo)
/// empurravam o "Próximo jogo" para baixo da dobra em 1900×1000.
fn sponsor_goals_line(p: P, f: &Fonts, c: &Career) {
    let world = &c.session.sim_state().world;
    let metas: Vec<_> = uaifoot_engine::views::metas_de_patrocinio(world)
        .into_iter()
        .flat_map(|(_, m)| m)
        .collect();
    if metas.is_empty() {
        return;
    }
    let bonus: i64 = metas.iter().map(|m| m.bonus.0).sum();
    p.spawn(Node {
        width: Val::Percent(100.0),
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(8),
        margin: UiRect::top(px(6)),
        ..row(8)
    })
    .with_children(|p| {
        let t = trf!(
            "{} metas de patrocínio · até {} em bônus",
            metas.len(),
            ui::money(bonus)
        );
        txt(p, &f.regular, 13.0, ui::MUTED(), t);
        more_link(
            p,
            f,
            &trf!("Ver todas ({})", metas.len()),
            Action::Go(Screen::MeuClube),
        );
    });
}

/// "▲ boa · +2 na semana": a seta, a palavra do nível e o quanto mudou em
/// 7 dias. A seta vai na fonte mono, a única com ▲ e ▼.
fn trend(p: P, f: &Fonts, v: u8, before: Option<u8>) {
    let word = tone_word(v);
    let (arrow, t) = match before.map(|b| i16::from(v) - i16::from(b)) {
        Some(d) if d > 0 => ("▲", trf!("{} · +{} na semana", word, d)),
        Some(d) if d < 0 => ("▼", trf!("{} · {} na semana", word, d)),
        _ => ("", trf!("{} · estável na semana", word)),
    };
    p.spawn(Node {
        align_items: AlignItems::Center,
        ..row(6)
    })
    .with_children(|p| {
        if !arrow.is_empty() {
            txt(p, &f.mono, 12.0, ui::MUTED(), arrow);
        }
        txt(p, &f.regular, 13.0, ui::MUTED(), t);
    });
}

/// "Escalação ✓ válida": o ✓ é o ícone `check` (a fonte do jogo não tem o
/// glifo); inválida, o botão fica âmbar. Os dois abrem a Tática.
fn lineup_button(p: P, f: &Fonts, ok: bool, tag: &str) {
    if !ok {
        button(p, f, Kind::Warn, tag, Action::Go(Screen::Tactics), None);
        return;
    }
    click_area(
        p,
        Node {
            padding: UiRect::axes(px(14), px(8)),
            border_radius: BorderRadius::all(px(8)),
            align_items: AlignItems::Center,
            ..row(6)
        },
        Action::Go(Screen::Tactics),
    )
    .insert(BackgroundColor(ui::ELEVATED()))
    .insert(ui::BtnStyle {
        idle: ui::ELEVATED(),
        hover: ui::SUBTLE(),
    })
    .with_children(|p| {
        txt(p, &f.bold, 14.0, ui::TEXT(), tr!("Escalação"));
        ui::icon(p, f, "check", ui::ACCENT(), 14.0);
        txt(p, &f.bold, 14.0, ui::TEXT(), tr!("válida"));
    });
}

/// O texto e a cor de um estado de meta.
fn goal_state(s: GoalStateDto) -> (&'static str, Color) {
    match s {
        GoalStateDto::OnTrack => (tr!("no caminho"), ui::ACCENT()),
        GoalStateDto::AtRisk => (tr!("em risco"), ui::WARN()),
        GoalStateDto::Achieved => (tr!("cumprida"), ui::ACCENT()),
        GoalStateDto::Failed => (tr!("perdida"), ui::DANGER()),
    }
}

/// Uma meta: o ponto na cor do estado, o que mede e o estado por extenso.
fn goal_line(p: P, f: &Fonts, what: String, state: GoalStateDto) {
    let (word, color) = goal_state(state);
    p.spawn(Node {
        width: Val::Percent(100.0),
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        ..row(8)
    })
    .with_children(|p| {
        p.spawn(Node {
            align_items: AlignItems::Center,
            ..row(8)
        })
        .with_children(|p| {
            p.spawn((
                Node {
                    width: px(7),
                    height: px(7),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                BackgroundColor(color),
            ));
            txt(p, &f.regular, 14.0, ui::TEXT(), what);
        });
        p.spawn(Node {
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|p| txt(p, &f.bold, 13.0, color, word));
    });
}

/// 50 e 60: Diretoria, Torcida e Metas em três blocos lado a lado.
fn kpis(p: P, f: &Fonts, home: &HomeView) {
    let Some(conf) = &home.confidence else { return };
    let goals: Vec<GoalStateDto> = home
        .goals
        .iter()
        .map(|g| g.state)
        .chain(home.wage_goal.map(|w| w.state))
        .collect();
    let ok = goals
        .iter()
        .filter(|s| matches!(s, GoalStateDto::OnTrack | GoalStateDto::Achieved))
        .count();
    let risk = goals.len() - ok;
    p.spawn(Node {
        width: Val::Percent(100.0),
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(12),
        ..row(12)
    })
    .with_children(|p| {
        for (name, v, before) in [
            (tr!("Diretoria"), conf.board, conf.board_week_ago),
            (tr!("Torcida"), conf.fans, conf.fans_week_ago),
        ] {
            let arrow = match before.map(|b| v.cmp(&b)) {
                Some(std::cmp::Ordering::Greater) => "▲",
                Some(std::cmp::Ordering::Less) => "▼",
                _ => "",
            };
            kpi(
                p,
                f,
                name,
                v.to_string(),
                arrow,
                tone(v),
                tone_word(v).to_owned(),
            );
        }
        if !goals.is_empty() && !phone() {
            let color = if risk > 0 { ui::WARN() } else { ui::ACCENT() };
            let v = trf!("{} de {}", ok, goals.len());
            kpi(p, f, tr!("Metas"), v, "", color, trf!("{} em risco", risk));
        }
    });
}

/// Um bloco do 50/60: o nome, o número com a seta da semana e a palavra.
fn kpi(p: P, f: &Fonts, name: &str, value: String, arrow: &str, color: Color, sub: String) {
    sized_card(
        p,
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(130),
            ..card_node()
        },
    )
    .with_children(|p| {
        txt(p, &f.bold, 12.0, ui::MUTED(), name.to_uppercase());
        p.spawn(Node {
            align_items: AlignItems::Center,
            ..row(6)
        })
        .with_children(|p| {
            txt(p, &f.bold, 24.0, color, value);
            if !arrow.is_empty() {
                txt(p, &f.mono, 20.0, color, arrow.to_owned());
            }
        });
        label(p, f, sub);
    });
}

/// O próximo jogo: os dois escudos grandes (tela 03) ou numa linha (50/60),
/// com a competição, a rodada e os atalhos para a Tática e o adversário.
fn next_match(p: P, c: &Career, home: &HomeView, f: &Fonts, small: bool) {
    let Some(m) = &home.next_match else {
        sized_card(p, card_node()).with_children(|p| {
            txt(
                p,
                &f.bold,
                12.0,
                ui::ACCENT(),
                tr!("Próximo jogo").to_uppercase(),
            );
            label(p, f, tr!("Sem jogo marcado por enquanto."));
        });
        return;
    };
    let Some(me) = &home.club else { return };
    let when = parse_date(&m.date).map_or_else(
        || fmt_date(&m.date),
        |d| format!("{}, {:02}/{:02}", weekday(d, small), d.day(), d.month()),
    );
    let head = trf!("Próximo jogo · {}", when).to_uppercase();
    let round = m.round.map(|r| trf!(" · rodada {}", r)).unwrap_or_default();
    // sem competição é amistoso (frente C3)
    let comp = format!(
        "{}{round}",
        m.competition
            .clone()
            .unwrap_or_else(|| tr!("Amistoso").into())
    );
    let mine = (me.id, me.name.clone());
    let opp = (m.opponent.id, m.opponent.name.clone());
    let letters = ui::letters_for(&mine.1, &opp.1);
    let (a, b) = if m.home { (mine, opp) } else { (opp, mine) };
    let side = |id: u32| {
        let pos = position_of(home, id)
            .map(|x| format!(" · {x}º"))
            .unwrap_or_default();
        trf!("força {}{}", c.club_strength(id), pos)
    };
    sized_card(p, card_node())
        .insert(BorderColor::all(ui::ACCENT().with_alpha(0.6)))
        .with_children(|p| {
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                flex_wrap: FlexWrap::Wrap,
                ..row(8)
            })
            .with_children(|p| {
                p.spawn(row(8)).with_children(|p| {
                    if m.derby {
                        pill(p, f, tr!("CLÁSSICO"), ui::ACCENT());
                    }
                    txt(p, &f.bold, 12.0, ui::ACCENT(), head);
                });
                if !phone() {
                    txt(p, &f.regular, 13.0, ui::MUTED(), comp.clone());
                }
            });
            if small {
                small_match(p, c, f, [&a, &b], letters, &side);
                if phone() {
                    let place = if m.home { tr!("em casa") } else { tr!("fora") };
                    let t = format!("{comp} · {place}");
                    p.spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        ..default()
                    })
                    .with_children(|p| txt(p, &f.regular, 13.0, ui::MUTED(), t));
                }
                return;
            }
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..row(24)
            })
            .with_children(|p| {
                for (i, (id, name)) in [&a, &b].into_iter().enumerate() {
                    if i == 1 {
                        txt(p, &f.regular, 22.0, ui::MUTED(), "×");
                    }
                    p.spawn(Node {
                        width: px(190),
                        align_items: AlignItems::Center,
                        ..col(6)
                    })
                    .with_children(|p| {
                        ui::crest_n(p, f, name, Some(*id), &c.club_colors(*id), 60.0, letters);
                        txt(p, &f.bold, 16.0, ui::TEXT(), name.clone());
                        label(p, f, side(*id));
                    });
                }
            });
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(6),
                ..row(10)
            })
            .with_children(|p| {
                // so a trava invalida (a mesma regra do apito no pre-jogo);
                // aviso de posicao e comum no pack do Brasfoot (frente VI)
                let problemas = c.tactics().shown().map(|t| t.problems);
                let trava = problemas.as_ref().is_none_or(|v| {
                    v.iter()
                        .any(|x| x.severity == uaifoot_engine::dto::SeverityDto::Block)
                });
                let ok = problemas.is_some_and(|v| v.is_empty());
                let tag = if ok {
                    tr!("Escalação válida")
                } else if trava {
                    tr!("Escalação inválida")
                } else {
                    tr!("Escalação com avisos")
                };
                lineup_button(p, f, ok, tag);
                let tac = Action::Go(Screen::Tactics);
                button(
                    p,
                    f,
                    Kind::Secondary,
                    tr!("Ajustar tática"),
                    tac,
                    Some((KeyCode::KeyA, "A")),
                );
                let opp = Action::OpenClub(m.opponent.id);
                button(p, f, Kind::Ghost, tr!("Ver adversário"), opp, None);
            });
        });
}

/// 50/60: o jogo numa linha, escudos de 40 px e "Ajustar tática" à direita.
fn small_match(
    p: P,
    c: &Career,
    f: &Fonts,
    sides: [&(u32, String); 2],
    letters: usize,
    side: &dyn Fn(u32) -> String,
) {
    p.spawn(Node {
        width: Val::Percent(100.0),
        justify_content: if phone() {
            JustifyContent::Center
        } else {
            JustifyContent::SpaceBetween
        },
        align_items: AlignItems::Center,
        ..row(12)
    })
    .with_children(|p| {
        p.spawn(Node {
            align_items: AlignItems::Center,
            ..row(10)
        })
        .with_children(|p| {
            for (i, (id, name)) in sides.into_iter().enumerate() {
                if i == 1 {
                    txt(p, &f.regular, 16.0, ui::MUTED(), "×");
                }
                ui::crest_n(p, f, name, Some(*id), &c.club_colors(*id), 40.0, letters);
                p.spawn(col(2)).with_children(|p| {
                    // celular: só o nome curto, sem a força
                    let short = name.split_whitespace().last().unwrap_or(name).to_owned();
                    let shown = if phone() { short } else { name.clone() };
                    txt(p, &f.bold, 15.0, ui::TEXT(), shown);
                    if !phone() {
                        txt(p, &f.regular, 13.0, ui::MUTED(), side(*id));
                    }
                });
            }
        });
        if !phone() {
            let tac = Action::Go(Screen::Tactics);
            button(
                p,
                f,
                Kind::Secondary,
                tr!("Ajustar tática"),
                tac,
                Some((KeyCode::KeyA, "A")),
            );
        }
    });
}

/// E2: Competições em disputa. Barra na cor do estado, o nome, o próximo
/// jogo (ou a situação), o selo com a posição ou a fase, e o clique abre a
/// ficha da competição.
fn competitions(p: P, f: &Fonts, home: &HomeView, short: bool) {
    if home.competitions.is_empty() {
        return;
    }
    sized_card(p, card_node()).with_children(|p| {
        let title = if short {
            tr!("Competições")
        } else {
            tr!("Competições em disputa")
        };
        card_head(p, f, title, None);
        for k in &home.competitions {
            competition_row(p, f, k);
        }
    });
}

fn competition_row(p: P, f: &Fonts, k: &HomeCompetitionDto) {
    let (bar, tag, tag_color) = if k.eliminated {
        (ui::MUTED(), tr!("eliminado").to_owned(), ui::MUTED())
    } else if let Some(pos) = k.position.filter(|_| !k.knockout) {
        (ui::ACCENT(), trf!("{}º de {}", pos, k.total), ui::ACCENT())
    } else {
        (ui::INFO(), trf!("{}ª fase", k.phase + 1), ui::INFO())
    };
    let sub = match (&k.next_match, k.eliminated) {
        (_, true) => tr!("Fora da disputa nesta temporada").to_owned(),
        (Some(m), _) => {
            let place = if m.home { "C" } else { "F" };
            trf!(
                "Próx.: {} ({}) · {}",
                m.opponent.name,
                place,
                short_date(&m.date)
            )
        }
        (None, _) => tr!("Sem jogo marcado").to_owned(),
    };
    click_area(
        p,
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::new(px(10), px(6), px(8), px(8)),
            border: UiRect::left(px(3)),
            border_radius: BorderRadius::all(px(4)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..row(10)
        },
        Action::OpenCompetition(k.competition_id),
    )
    .insert(BorderColor::all(bar))
    .with_children(|p| {
        p.spawn(Node {
            min_width: px(0),
            flex_shrink: 1.0,
            ..col(2)
        })
        .with_children(|p| {
            txt(p, &f.bold, 15.0, ui::TEXT(), k.name.clone());
            txt(p, &f.regular, 13.0, ui::MUTED(), sub);
        });
        p.spawn(Node {
            align_items: AlignItems::Center,
            flex_shrink: 0.0,
            ..row(10)
        })
        .with_children(|p| {
            pill(p, f, tag, tag_color);
            txt(p, &f.regular, 16.0, ui::MUTED(), "›");
        });
    });
}

/// As notícias do mundo, com "Ver todas ›" para o Feed.
fn news(p: P, c: &Career, f: &Fonts) {
    let items = world_feed(c);
    sized_card(p, card_node()).with_children(|p| {
        card_head(
            p,
            f,
            tr!("Notícias"),
            Some((tr!("Ver todas"), Action::Go(Screen::Feed))),
        );
        if items.is_empty() {
            label(p, f, tr!("Nada rolou ainda. Avance o calendário."));
        }
        for (d, tag, t) in items.into_iter().take(5) {
            p.spawn(Node {
                align_items: AlignItems::Center,
                padding: UiRect::vertical(px(4)),
                ..row(14)
            })
            .with_children(|p| {
                txt(p, &f.regular, 13.0, ui::MUTED(), d);
                pill(p, f, tag.to_uppercase(), ui::INFO());
                txt(p, &f.regular, 14.0, ui::TEXT(), t);
            });
        }
    });
}

/// A tabela curta da competição principal, com "Tabela ›".
fn mini_table(p: P, f: &Fonts, home: &HomeView) {
    let Some(st) = &home.main_standings else {
        return;
    };
    sized_card(p, card_node()).with_children(|p| {
        card_head(
            p,
            f,
            &st.competition_name,
            Some((tr!("Tabela"), Action::Go(Screen::Table))),
        );
        let head = [("#", 30.0), (tr!("Clube"), 0.0), ("J", 34.0), ("P", 34.0)];
        table_head(p, f, &head);
        for r in &st.rows {
            let cols = [
                (r.position.to_string(), 30.0),
                (r.name.clone(), 0.0),
                (r.played.to_string(), 34.0),
                (r.points.to_string(), 34.0),
            ];
            standing_row_l(
                p,
                f,
                r.club_id == st.my_club_id,
                &cols,
                zone_color(r.zone_tone),
                3,
                Some((1, Action::OpenClub(r.club_id))),
            );
        }
    });
}
