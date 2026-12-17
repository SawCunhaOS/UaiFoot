//! A tela do jogo ao vivo (o campo, o placar, lances, estatísticas, os
//! jogos da rodada, a tabela ao vivo, o modal de gol e o intervalo). A lógica
//! da partida fica em `crate::ao_vivo`; avisos e gaveta em `screens::ao_vivo`.

use super::*;
use crate::career::{Career, Shown};
use crate::ui::{Kind, body, button, col, crest, heading, label, overline, row, strong, txt};
use crate::{Action, Ball, Disc, Game, GoalFlash};
use uaifoot_engine::Prelecao;
use uaifoot_engine::dto::{LiveSideDto, MatchEventDto, MatchLiveDto};

/// Lado (0 casa, 1 fora) do clube do lance.
fn side_of(m: &MatchLiveDto, e: &MatchEventDto) -> Option<usize> {
    let club = e.club_name.as_deref()?;
    if club == m.user_match.home.club.name {
        Some(0)
    } else if club == m.user_match.away.club.name {
        Some(1)
    } else {
        None
    }
}

/// O lado (0 casa, 1 fora) a favor de quem o gol conta. O motor manda no
/// gol contra o clube de quem fez contra (achado 1 de 17/12/2026: a
/// narracao e a festa iam para o lado errado), entao o lado vira.
pub fn lado_do_gol(m: &MatchLiveDto, e: &MatchEventDto) -> Option<usize> {
    let lado = side_of(m, e)?;
    Some(if e.kind == "golContraMarcado" {
        1 - lado
    } else {
        lado
    })
}

/// O texto do gol contra: quem fez, de que clube, e para quem o gol conta.
pub fn texto_gol_contra(m: &MatchLiveDto, e: &MatchEventDto) -> String {
    let who = e.player_name.clone().unwrap_or_default();
    let club = e.club_name.clone().unwrap_or_default();
    let favor = match lado_do_gol(m, e) {
        Some(0) => m.user_match.home.club.name.clone(),
        Some(_) => m.user_match.away.club.name.clone(),
        None => String::new(),
    };
    trf!("Gol contra de {} ({}): gol do {}", who, club, favor)
}

/// Segundos que o gol segura o jogo (pulavel em "Pular").
pub const GOAL_PAUSE: f32 = 3.0;

/// Passa ao campo os lances novos do motor: a bola vai ao jogador do lance.
pub fn follow_ball(g: &mut Game) {
    let Some(m) = g.career.as_ref().and_then(|c| c.live().shown().flatten()) else {
        return;
    };
    let new: Vec<&MatchEventDto> = m
        .events
        .iter()
        .filter(|e| g.live.last_seq.is_none_or(|s| e.seq > s))
        .collect();
    // a escalacao, a formacao e a postura de agora do time do usuario
    if let (Some(t), Some(p)) = (&m.user_team, &mut g.live.pitch) {
        let side = usize::from(!m.user_match.home.is_user);
        let team: Vec<_> = t
            .players
            .iter()
            .filter(|lp| lp.player.slot.is_some())
            .map(|lp| crate::pitch::member(&lp.player))
            .collect();
        p.set_team(side, &team, crate::pitch::posture_shift(&t.posture));
    }
    // FR-55: apito no inicio de cada tempo, no intervalo e no fim
    {
        use crate::audio::Sfx;
        use uaifoot_engine::dto::MatchPhaseDto as F;
        let fase = m.user_match.phase;
        if g.live.phase != Some(fase) {
            let antes = g.live.phase.replace(fase);
            let som = match fase {
                F::HalfTime | F::ExtraHalfTime => Some(Sfx::Intervalo),
                F::Finished => antes.map(|_| Sfx::Fim),
                F::FirstHalf | F::SecondHalf | F::ExtraFirstHalf | F::ExtraSecondHalf => {
                    Some(Sfx::Apito)
                }
                F::Penalties | F::NotPlayed => None,
            };
            if let Some(s) = som {
                g.som(s);
            }
        }
    }
    // G2: os avisos que nao pausam vao para a faixa sob o placar
    let novos: Vec<MatchEventDto> = new.iter().map(|e| (*e).clone()).collect();
    crate::ao_vivo::ingest(g, &m, &novos);
    let Some(last) = new.last() else { return };
    g.live.last_seq = Some(last.seq);
    for e in &new {
        if let Some(p) = &mut g.live.pitch {
            p.on_event(&e.kind, e.player_id, e.other_id, e.sent_off);
        }
        match e.kind.as_str() {
            "golMarcado" | "golContraMarcado" => {
                // item 6: o gol a favor festeja; o do adversario tem som proprio,
                // mais contido (o mesmo lado que o modal do gol usa)
                let side = lado_do_gol(&m, e).unwrap_or(0);
                let teams = [&m.user_match.home, &m.user_match.away];
                let som = if teams[side].is_user {
                    crate::audio::Sfx::Gol
                } else {
                    crate::audio::Sfx::GolAdversario
                };
                g.som(som);
            }
            "cartaoAmarelo" => g.som(crate::audio::Sfx::Cartao),
            "cartaoVermelho" => g.som(crate::audio::Sfx::CartaoVermelho),
            "substituicaoFeita" => g.som(crate::audio::Sfx::Substituicao),
            "jogadorLesionado" => g.som(crate::audio::Sfx::Lesao),
            _ => {}
        }
        if e.kind == "golMarcado" || e.kind == "golContraMarcado" {
            let side = lado_do_gol(&m, e).unwrap_or(0);
            // G9 "Pausar a partida em": sem a pausa do gol, so a faixa (`ingest`)
            if g.prefs.pause_goal {
                g.live.goal_flash = GOAL_PAUSE;
            }
            g.live.goal_side = side;
            let own = e.kind == "golContraMarcado";
            g.live.goal_by = e.player_name.clone().map(|n| (n, e.minute, own));
            g.live.kickoff = Some((1 - side, 2.6));
        }
    }
}

pub(super) fn event_text(m: &MatchLiveDto, e: &MatchEventDto) -> Option<(String, Color)> {
    let who = e.player_name.clone().unwrap_or_default();
    let club = e.club_name.clone().unwrap_or_default();
    Some(match e.kind.as_str() {
        "golMarcado" => (
            match &e.other_name {
                Some(a) => trf!("GOL! {} ({}), assistência de {}", who, club, a),
                None => trf!("GOL! {} ({})", who, club),
            },
            ui::ACCENT(),
        ),
        "golContraMarcado" => (texto_gol_contra(m, e), ui::ACCENT()),
        "chuteDado" => (trf!("{} finaliza ({})", who, club), ui::TEXT()),
        "defesaDificilFeita" => (trf!("Defesaça de {}!", who), ui::INFO()),
        "cartaoAmarelo" => (trf!("Amarelo para {} ({})", who, club), ui::WARN()),
        "cartaoVermelho" => (trf!("Vermelho! {} ({}) expulso", who, club), ui::DANGER()),
        "escanteioConquistado" => (trf!("Escanteio para o {}", club), ui::MUTED()),
        "impedimentoMarcado" => (trf!("Impedimento de {}", who), ui::MUTED()),
        "atendimentoMedico" => (trf!("{} recebe atendimento", who), ui::WARN()),
        "jogadorLesionado" => (trf!("{} se machuca ({})", who, club), ui::DANGER()),
        "decisaoRevisada" => (trf!("VAR revisa o lance de {}", who), ui::INFO()),
        "substituicaoFeita" => {
            let entra = e
                .other_name
                .as_ref()
                .map(|o| trf!(", entra {}", o))
                .unwrap_or_default();
            (trf!("Troca no {}: sai {}{}", club, who, entra), ui::INFO())
        }
        "penaltiMarcado" => (trf!("Pênalti para o {}!", club), ui::WARN()),
        _ => return None,
    })
}

fn minute_text(m: &MatchLiveDto) -> String {
    use uaifoot_engine::dto::MatchPhaseDto as Ph;
    let u = &m.user_match;
    match u.phase {
        Ph::HalfTime => tr!("Intervalo").into(),
        Ph::Finished => tr!("Fim de jogo").into(),
        _ => format!("{}'", u.minute),
    }
}

pub(super) fn scoreboard(p: P, c: &Career, f: &Fonts, m: &MatchLiveDto, minute: String) {
    let u = &m.user_match;
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(px(28), px(12)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: px(26),
            border: UiRect::bottom(px(1)),
            ..default()
        },
        BackgroundColor(ui::SURFACE()),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        let name = |p: P, s: &LiveSideDto, right: bool| {
            p.spawn(Node {
                width: px(340),
                max_width: Val::Percent(100.0),
                justify_content: if right {
                    JustifyContent::Start
                } else {
                    JustifyContent::End
                },
                ..row(12)
            })
            .with_children(|p| {
                if right {
                    ui::crest_n(
                        p,
                        f,
                        &s.club.name,
                        Some(s.club.id),
                        &c.club_colors(s.club.id),
                        42.0,
                        ui::letters_for(&u.home.club.name, &u.away.club.name),
                    );
                }
                p.spawn(Node {
                    align_items: if right {
                        AlignItems::Start
                    } else {
                        AlignItems::End
                    },
                    ..col(2)
                })
                .with_children(|p| {
                    let color = if s.is_user { ui::ACCENT() } else { ui::TEXT() };
                    txt(p, &f.display, 20.0, color, s.club.name.clone());
                    if s.is_user {
                        txt(p, &f.bold, 11.0, ui::ACCENT(), tr!("VOCÊ"));
                    }
                    if !s.sent_off.is_empty() {
                        let t = trf!("{} expulso(s)", s.sent_off.len());
                        txt(p, &f.bold, 11.0, ui::DANGER(), t);
                    }
                });
                if !right {
                    ui::crest_n(
                        p,
                        f,
                        &s.club.name,
                        Some(s.club.id),
                        &c.club_colors(s.club.id),
                        42.0,
                        ui::letters_for(&u.home.club.name, &u.away.club.name),
                    );
                }
            });
        };
        name(p, &u.home, false);
        p.spawn(Node {
            align_items: AlignItems::Center,
            ..col(0)
        })
        .with_children(|p| {
            txt(
                p,
                &f.mono,
                44.0,
                ui::TEXT(),
                format!("{} x {}", u.home.goals, u.away.goals),
            );
            txt(p, &f.bold, 14.0, ui::ACCENT(), minute);
        });
        name(p, &u.away, true);
    });
}

/// As camisas dos dois times no gramado ao vivo: a camisa da partida (a
/// regra do pre-jogo ja separa uma da outra) e, se ela se perde no gramado,
/// a secundaria ou uma reserva que nao se confunda com a do rival
/// ([`ui::shirt_on_grass`]). O time do usuario escolhe primeiro.
pub(super) fn live_kits(g: &Game, m: &MatchLiveDto) -> [Color; 2] {
    let Some(c) = g.career.as_ref() else {
        return [ui::ACCENT(), ui::MUTED()];
    };
    let kit = [&m.home_kit.shirt, &m.away_kit.shirt];
    let club = [m.user_match.home.club.id, m.user_match.away.club.id];
    let first = usize::from(!m.user_match.home.is_user);
    let opts = |i: usize| c.shirt_options(club[i], Some(kit[i].as_str()).filter(|k| !k.is_empty()));
    let (a, b) = (opts(first), opts(1 - first));
    // tela 25: a camisa trocada no pré-jogo (a do motor) manda; o rival se
    // ajusta
    let meu_kit = [&m.home_kit, &m.away_kit][first];
    let escolhida = (meu_kit.number != 1).then_some(&meu_kit.shirt);
    let mine = escolhida.or_else(|| ui::pick_shirt(&a, Some(kit[1 - first])));
    let theirs = ui::pick_shirt(&b, mine.map(String::as_str));
    let mut out = [mine, theirs].map(|k| k.map_or(ui::MUTED(), |k| ui::hex(k)));
    if first == 1 {
        out.swap(0, 1);
    }
    out
}

pub(super) fn pitch(p: P, f: &Fonts, g: &Game, m: &MatchLiveDto) {
    let colors = |s: &LiveSideDto| {
        g.career
            .as_ref()
            .map(|c| c.club_colors(s.club.id))
            .unwrap_or_default()
    };
    let (hc, ac) = (colors(&m.user_match.home), colors(&m.user_match.away));
    let kits = live_kits(g, m);
    let goal_color = kits[g.live.goal_side.min(1)];
    // celular: em pe, como `64-m-ao-vivo` (336 x 300); o resto deitado
    let vertical = g.phone;
    p.spawn((
        crate::LiveField,
        if vertical {
            Node {
                width: Val::Percent(100.0),
                aspect_ratio: Some(336.0 / 300.0),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px(8)),
                overflow: Overflow::clip(),
                ..default()
            }
        } else {
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                // base 0: o campo ocupa so a sobra e nunca empurra os controles
                flex_basis: px(0),
                min_height: px(140),
                border_radius: BorderRadius::all(px(8)),
                overflow: Overflow::clip(),
                ..default()
            }
        },
        BackgroundColor(ui::PITCH),
    ))
    .with_children(|p| {
        let abs = |l: f32, t: f32, w: f32, h: f32| Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(l),
            top: Val::Percent(t),
            width: Val::Percent(w),
            height: Val::Percent(h),
            ..default()
        };
        lineup::turf(p, vertical);
        // item 10: o escudo de cada time no canto do seu lado do campo (o
        // PNG do pack quando há, senão o gerado pelas cores); antes dos
        // discos, que passam por cima
        for (side, (s, cores)) in [(&m.user_match.home, &hc), (&m.user_match.away, &ac)]
            .into_iter()
            .enumerate()
        {
            let mut n = Node {
                position_type: PositionType::Absolute,
                ..default()
            };
            match (vertical, side) {
                (false, 0) => (n.left, n.top) = (px(8), px(8)),
                (false, _) => (n.right, n.top) = (px(8), px(8)),
                (true, 0) => (n.left, n.bottom) = (px(8), px(8)),
                (true, _) => (n.left, n.top) = (px(8), px(8)),
            }
            p.spawn(n).with_children(|p| {
                ui::crest(p, f, &s.club.name, Some(s.club.id), cores, 30.0);
            });
        }
        // os titulares nas camisas da partida; `animate` move cada um
        if let Some(pt) = &g.live.pitch {
            for (side, fill) in kits.into_iter().enumerate() {
                // contorno claro no uniforme escuro e escuro no claro, como o
                // `disc` do prototipo (branco no azul, preto no amarelo); e
                // branco quando o recheio nao tem 3:1 com o gramado
                let edge = ui::edge_on_grass(fill);
                for (idx, pos) in pt.pos[side].iter().enumerate() {
                    let pos = crate::pitch::on_screen(*pos, vertical);
                    // B5: goleiro cinza-claro (#d1d5db) com contorno duplo na cor
                    // do time; o amarelo confundia com o cartao
                    let keeper = pt.is_keeper((side, idx));
                    let (bg, ink, ring) = if keeper {
                        (ui::KEEPER, ui::INK, fill)
                    } else {
                        (fill, ui::ink_on(fill), edge)
                    };
                    let gone = pt.gone.contains(&(side, idx));
                    let num = pt.label[side].get(idx).cloned().unwrap_or_default();
                    p.spawn((
                        Disc { side, idx },
                        Node {
                            display: if gone { Display::None } else { Display::Flex },
                            position_type: PositionType::Absolute,
                            left: Val::Percent(pos.x),
                            top: Val::Percent(pos.y),
                            // 26 px e numero de 11 px em negrito (`disc`, NFR-5)
                            width: px(26),
                            height: px(26),
                            margin: UiRect::new(px(-13), px(0), px(-13), px(0)),
                            border_radius: BorderRadius::all(px(13)),
                            border: UiRect::all(px(2)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(bg),
                        BorderColor::all(ring),
                    ))
                    .insert_if(Outline::new(px(1.5), px(1.5), ring), || keeper)
                    .with_children(|p| {
                        txt(p, &f.bold, 11.0, ink, num);
                        // amarelo: o cartao no canto do disco (cor e forma)
                        if pt.booked.contains(&(side, idx)) {
                            p.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    right: px(-6),
                                    top: px(-7),
                                    width: px(7),
                                    height: px(10),
                                    border: UiRect::all(px(1)),
                                    border_radius: BorderRadius::all(px(1)),
                                    ..default()
                                },
                                BackgroundColor(ui::CARD_YELLOW),
                                BorderColor::all(ui::INK),
                            ));
                        }
                    });
                }
            }
        }
        let ball = g.live.pitch.as_ref().map_or(Vec2::new(50.0, 50.0), |p| {
            crate::pitch::on_screen(p.ball, vertical)
        });
        p.spawn((
            Ball,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(ball.x),
                top: Val::Percent(ball.y),
                width: px(12),
                height: px(12),
                margin: UiRect::new(px(-6), px(0), px(-6), px(0)),
                border_radius: BorderRadius::all(px(6)),
                border: UiRect::all(px(2)),
                ..default()
            },
            BackgroundColor(ui::BALL),
            BorderColor::all(ui::BALL_EDGE),
            GlobalZIndex(2),
        ));
        p.spawn((
            GoalFlash,
            Node {
                display: if g.live.goal_flash > 0.0 {
                    Display::Flex
                } else {
                    Display::None
                },
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..abs(0.0, 0.0, 100.0, 100.0)
            },
            BackgroundColor(goal_color.with_alpha(0.8)),
            GlobalZIndex(3),
        ))
        .with_children(|p| {
            // menos movimento (NFR-5): sem confete
            let pieces = if g.prefs.reduce_motion { 0 } else { 36 };
            for i in 0..pieces {
                let kit = [&hc.0, &hc.1, &ac.0, &ac.1];
                let color = if i % 5 == 0 {
                    ui::WARN()
                } else {
                    ui::hex(kit[i % 4])
                };
                p.spawn((
                    crate::Confetti(i as u32),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(-10.0),
                        width: px(if i % 2 == 0 { 7 } else { 5 }),
                        height: px(if i % 3 == 0 { 11 } else { 7 }),
                        ..default()
                    },
                    BackgroundColor(color),
                ));
            }
        });
    });
}

pub(super) fn stats(p: P, f: &Fonts, m: &MatchLiveDto) {
    let (h, a) = (&m.stats.home, &m.stats.away);
    let node = Node {
        row_gap: px(5),
        ..card_node()
    };
    sized_card(p, node).with_children(|p| {
        overline(p, f, tr!("Estatísticas"));
        for (k, x, y) in [
            (
                tr!("Posse"),
                format!("{}%", h.possession),
                format!("{}%", a.possession),
            ),
            (
                tr!("Finalizações"),
                h.shots.to_string(),
                a.shots.to_string(),
            ),
            (
                tr!("No alvo"),
                h.on_target.to_string(),
                a.on_target.to_string(),
            ),
            (
                tr!("Escanteios"),
                h.corners.to_string(),
                a.corners.to_string(),
            ),
            (tr!("Faltas"), h.fouls.to_string(), a.fouls.to_string()),
        ] {
            p.spawn(spaced(8)).with_children(|p| {
                txt(p, &f.mono, 14.0, ui::TEXT(), x);
                label(p, f, k);
                txt(p, &f.mono, 14.0, ui::TEXT(), y);
            });
        }
    });
}

fn ticker_live(p: P, f: &Fonts, m: &MatchLiveDto, n: usize) {
    // E5: a coluna da direita encolhia o cartao abaixo do texto e a ultima
    // linha passava por cima da borda e da "Rodada"; agora ele nao encolhe
    // (a coluna rola) e o que sobrar fica cortado dentro dele
    let node = Node {
        min_height: px(190),
        row_gap: px(6),
        flex_shrink: 0.0,
        overflow: Overflow::clip(),
        ..card_node()
    };
    sized_card(p, node).with_children(|p| {
        overline(p, f, tr!("Narração"));
        let lines: Vec<(String, Color, String)> = m
            .events
            .iter()
            .rev()
            .filter_map(|e| {
                let min = e.minute.map(|x| format!("{x}'")).unwrap_or_default();
                event_text(m, e).map(|(t, c)| (t, c, min))
            })
            .take(n)
            .collect();
        if lines.is_empty() {
            label(p, f, tr!("A bola vai rolar."));
        }
        for (i, (t, color, min)) in lines.into_iter().enumerate() {
            let alpha = 1.0 - i as f32 * 0.1;
            p.spawn(row(10)).with_children(|p| {
                p.spawn(cell(36.0))
                    .with_children(|p| txt(p, &f.mono, 13.0, ui::MUTED().with_alpha(alpha), min));
                let font = if i == 0 { &f.bold } else { &f.regular };
                txt(p, font, 15.0, color.with_alpha(alpha), t);
            });
        }
    });
}

/// Placares da rodada: os jogos da mesma competicao primeiro.
pub(super) fn round_scores(p: P, c: &Career, f: &Fonts, m: &MatchLiveDto, n: usize) {
    let comp = c.competition_of(m.match_id);
    let mut games: Vec<_> = m.parallel_matches.iter().collect();
    games.sort_by_key(|o| comp.is_none() || c.competition_of(o.match_id) != comp);
    let node = Node {
        row_gap: px(4),
        ..card_node()
    };
    sized_card(p, node).with_children(|p| {
        overline(p, f, tr!("Rodada"));
        if games.is_empty() {
            label(p, f, tr!("Nenhum outro jogo agora."));
        }
        for o in games.into_iter().take(n) {
            p.spawn(spaced(6)).with_children(|p| {
                p.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    justify_content: JustifyContent::End,
                    ..default()
                })
                .with_children(|p| txt(p, &f.regular, 13.0, ui::TEXT(), o.home.club.name.clone()));
                let score = format!("{} x {}", o.home.goals, o.away.goals);
                txt(p, &f.mono, 13.0, ui::ACCENT(), score);
                p.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    ..default()
                })
                .with_children(|p| txt(p, &f.regular, 13.0, ui::TEXT(), o.away.club.name.clone()));
            });
        }
    });
}

pub(super) fn live(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let Some(m) = c.live().shown().flatten() else {
        centered(p).with_children(|p| label(p, f, tr!("Sem partida aberta.")));
        return;
    };
    let team = m.user_team.as_ref();
    p.spawn(Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        // sem isso o minimo automatico do item flex vira a altura do
        // conteudo da coluna rolavel e a tela passa da janela
        min_height: px(0),
        overflow: Overflow::clip(),
        flex_direction: FlexDirection::Column,
        ..default()
    })
    .with_children(|p| {
        live_topbar(p, g, c, f, &m);
        // compacto e celular (telas 55 e 64): sem as abas de cima; os
        // outros jogos viram uma aba do painel de baixo
        if !g.compact && !g.phone {
            live_tabs(p, g, f, &m);
        }
        // G2: a faixa de avisos fica sob o placar, na propria linha
        ao_vivo::strip(p, g, f, &m);
        if g.compact || g.phone {
            ao_vivo::narrow(p, g, c, f, &m);
            return;
        }
        // a area do jogo: a gaveta "Editar time" abre aqui dentro, sob o placar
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
                padding: UiRect::new(px(22), px(22), px(16), px(16)),
                align_items: AlignItems::Stretch,
                // a coluna rolavel nao pode ditar a altura: o campo fica com a sobra
                overflow: Overflow::clip(),
                ..row(18)
            })
            .with_children(|p| {
                p.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_height: px(0),
                    ..col(12)
                })
                .with_children(|p| {
                    if g.live.all_games {
                        all_games(p, c, f, &m);
                    } else {
                        // celular: o campo em pe dita a altura do cartao (a
                        // proporcao de `64-m-ao-vivo`), e os controles descem
                        let card = if g.phone {
                            Node {
                                flex_shrink: 0.0,
                                ..card_node()
                            }
                        } else {
                            Node {
                                flex_grow: 1.0,
                                flex_basis: px(0),
                                min_height: px(0),
                                ..card_node()
                            }
                        };
                        sized_card(p, card).with_children(|p| {
                            p.spawn(spaced(8)).with_children(|p| {
                                overline(p, f, tr!("Visualizador 2D"));
                                let local = c
                                    .home()
                                    .next_match
                                    .and_then(|n| n.stadium)
                                    .unwrap_or_default();
                                txt(
                                    p,
                                    &f.mono,
                                    12.0,
                                    ui::MUTED(),
                                    format!("{} · {local}", minute_text(&m)),
                                );
                            });
                            pitch(p, f, g, &m);
                        });
                    }
                    live_controls(p, g, f, &m);
                    // janela estreita: as estatisticas descem para a coluna rolavel
                    if !g.compact {
                        stat_boxes(p, f, &m);
                    }
                });
                p.spawn((
                    Scrollable,
                    Node {
                        width: px(if g.compact { 300 } else { 380 }),
                        flex_shrink: 0.0,
                        min_height: px(0),
                        max_height: Val::Percent(100.0),
                        overflow: Overflow::scroll_y(),
                        ..col(14)
                    },
                    ScrollPosition(Vec2::new(0.0, g.scroll)),
                ))
                .with_children(|p| {
                    if g.compact {
                        stats(p, f, &m);
                    }
                    ticker_live(p, f, &m, 6);
                    round_scores(p, c, f, &m, 8);
                    live_table(p, c, f);
                });
            });
            // G3: a gaveta "Editar time" (trocas pedidas, intervalo, "Ver todo o banco")
            if let (Some(t), Some(out)) = (team, g.live.subs) {
                let out = out.or(g.live.injury);
                ao_vivo::drawer(p, g, f, &m, t, out);
            }
        });
    });
    ao_vivo::alert_list(p, g, f);
    if g.compact || g.phone {
        ao_vivo::tabela_modal(p, g, c, f);
    }
    if g.live.halftime {
        halftime(p, g, f, &m);
    }
    // uma camada modal por vez: com a gaveta aberta o gol fica so na faixa
    if g.live.goal_flash > 0.0 && g.live.subs.is_none() {
        goal_modal(p, g, c, f, &m);
    }
    // a disputa de penaltis (74) cobre o campo inteiro ate "Ver pos-jogo"
    if g.live.ext.shootout.is_some() {
        ao_vivo::shootout_modal(p, g, c, f, &m);
        return;
    }
    // as pausas que esperam o tecnico: lesao (34), penalti (35) e expulsao (36)
    if let Some(t) = team
        && g.live.subs.is_none()
    {
        if let Some(player) = g.live.injury {
            ao_vivo::injury_modal(p, g, f, &m, t, player);
        } else if g.live.ext.penalty.is_some() {
            ao_vivo::penalty_modal(p, g, f, &m, t);
        } else if g.live.ext.red.is_some() {
            ao_vivo::red_modal(p, g, f, t);
        }
    }
}

/// O modal do gol (A1, telas 33 e 33b): "GOL!" (ou "GOL do <adversario>"),
/// o placar com os escudos, quem marcou, a contagem de 3 s ate o jogo seguir
/// e Esperar / Substituir ou Ajustar tatica / Continuar. Some sozinho quando a
/// contagem acaba.
fn goal_modal(p: P, g: &Game, c: &Career, f: &Fonts, m: &MatchLiveDto) {
    let u = &m.user_match;
    let (home, away) = (&u.home, &u.away);
    let scorer = if g.live.goal_side == 0 { home } else { away };
    let ours = scorer.is_user;
    let acc = if ours {
        ui::ACCENT()
    } else {
        // a cor do adversario, mas legivel no cartao (texto grande, 3:1)
        ui::club_ink(&c.club_colors(scorer.club.id), ui::SURFACE())
    };
    overlay(p).with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(600),
                max_width: Val::Percent(96.0),
                padding: UiRect::all(px(28)),
                row_gap: px(18),
                border: UiRect::all(px(2)),
                align_items: AlignItems::Stretch,
                ..card_node()
            },
        )
        .insert((BorderColor::all(acc.with_alpha(0.6)), modal_shadow()))
        .with_children(|p| {
            let (title, size) = if ours {
                (tr!("GOL!").to_owned(), 64.0)
            } else {
                (trf!("GOL do {}", scorer.club.name), 40.0)
            };
            p.spawn(Node {
                justify_content: JustifyContent::Center,
                ..row(0)
            })
            .with_children(|p| {
                txt(p, &f.display, size, acc, title);
            });
            p.spawn(Node {
                justify_content: JustifyContent::Center,
                ..row(22)
            })
            .with_children(|p| {
                crest(
                    p,
                    f,
                    &home.club.name,
                    Some(home.club.id),
                    &c.club_colors(home.club.id),
                    40.0,
                );
                txt(p, &f.display, 40.0, ui::TEXT(), home.goals.to_string());
                txt(p, &f.regular, 22.0, ui::MUTED(), "×");
                txt(p, &f.display, 40.0, ui::TEXT(), away.goals.to_string());
                crest(
                    p,
                    f,
                    &away.club.name,
                    Some(away.club.id),
                    &c.club_colors(away.club.id),
                    40.0,
                );
            });
            if let Some((name, minute, own)) = &g.live.goal_by {
                p.spawn((
                    Node {
                        padding: UiRect::all(px(14)),
                        border_radius: BorderRadius::all(px(10)),
                        ..col(4)
                    },
                    BackgroundColor(ui::ELEVATED()),
                ))
                .with_children(|p| {
                    txt(p, &f.bold, 18.0, ui::TEXT(), name.clone());
                    let mut t = minute.map(|m| format!("{m}'")).unwrap_or_default();
                    if *own {
                        t = format!("{t} · {}", tr!("gol contra"));
                    }
                    txt(p, &f.regular, 13.0, ui::MUTED(), t);
                });
            }
            p.spawn(col(8)).with_children(|p| {
                p.spawn(spaced(10)).with_children(|p| {
                    p.spawn(row(8)).with_children(|p| {
                        pill(p, f, tr!("Pausa curta"), ui::INFO());
                        let left = g.live.goal_flash.ceil() as u8;
                        let t = trf!("o jogo continua em {} s", left);
                        txt(p, &f.regular, 13.0, ui::TEXT(), t);
                    });
                    let t = tr!("muda em Configurações › Pausar a partida em");
                    txt(p, &f.regular, 12.0, ui::MUTED(), t);
                });
                let done = 100.0 * (1.0 - g.live.goal_flash / GOAL_PAUSE);
                ui::meter(p, done.clamp(0.0, 100.0) as u8, ui::INFO());
            });
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(8),
                ..row(10)
            })
            .with_children(|p| {
                let esc = Some((KeyCode::Escape, tr!("Esc")));
                button(p, f, Kind::Ghost, tr!("Esperar"), Action::HoldGoal, esc);
                p.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                });
                if ours {
                    let t = Some(crate::atalhos::par("substituir"));
                    button(
                        p,
                        f,
                        Kind::Secondary,
                        tr!("Substituir"),
                        Action::OpenSubs,
                        t,
                    );
                } else {
                    // a tatica do ao vivo fica na propria tela: o jogo espera nela
                    let a = Some((KeyCode::KeyA, "A"));
                    button(
                        p,
                        f,
                        Kind::Secondary,
                        tr!("Ajustar tática"),
                        Action::Ao(crate::ao_vivo::Edit::OpenTactic),
                        a,
                    );
                }
                let sp = Some((KeyCode::Space, tr!("Espaço")));
                button(p, f, Kind::Primary, tr!("Continuar"), Action::SkipGoal, sp);
            });
        });
    });
}

/// O placar do ao vivo (telas 26, 55 e 64): a competicao e o local (no
/// mata-mata, a fase, o jogo e o agregado, 4.3 item 4), os dois times com o
/// placar no meio, o minuto e os controles. Antes do apito o botao principal
/// e "Começar" (4.3, item 6).
fn live_topbar(p: P, g: &Game, c: &Career, f: &Fonts, m: &MatchLiveDto) {
    let u = &m.user_match;
    let letters = ui::letters_for(&u.home.club.name, &u.away.club.name);
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(px(if g.phone { 12 } else { 22 }), px(10)),
            border: UiRect::bottom(px(1)),
            ..spaced(12)
        },
        BackgroundColor(ui::SURFACE()),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        // a competicao e, no mata-mata, a fase e o agregado
        if !g.phone {
            p.spawn(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                ..col(3)
            })
            .with_children(|p| {
                let mut top = m.competition_name.to_uppercase();
                if let Some(k) = &m.knockout {
                    top = format!("{top} · {}", ao_vivo::knockout_title(k).to_uppercase());
                }
                if m.user_match.derby {
                    top = format!("{top} · {}", tr!("CLÁSSICO"));
                }
                txt(p, &f.bold, 12.0, ui::MUTED(), top);
                let sub = match &m.knockout {
                    Some(k) => ao_vivo::knockout_detail(k),
                    None if g.compact => String::new(),
                    None => c
                        .home()
                        .next_match
                        .and_then(|n| n.stadium)
                        .unwrap_or_default(),
                };
                if !sub.is_empty() {
                    let color = if m.knockout.is_some() {
                        ui::WARN()
                    } else {
                        ui::MUTED()
                    };
                    txt(p, &f.regular, 12.0, color, sub);
                }
            });
        }
        p.spawn(Node {
            flex_shrink: 0.0,
            align_items: AlignItems::Center,
            flex_wrap: FlexWrap::NoWrap,
            ..row(if g.phone { 8 } else { 12 })
        })
        .with_children(|p| {
            for (i, s) in [&u.home, &u.away].into_iter().enumerate() {
                if i == 1 {
                    // o placar numa caixa escura, como no prototipo
                    p.spawn((
                        Node {
                            padding: UiRect::axes(px(if g.phone { 4 } else { 14 }), px(2)),
                            border_radius: BorderRadius::all(px(8)),
                            ..row(0)
                        },
                        BackgroundColor(if g.phone { Color::NONE } else { ui::BG() }),
                    ))
                    .with_children(|p| {
                        let size = if g.phone { 22.0 } else { 32.0 };
                        let score = format!("{} × {}", u.home.goals, u.away.goals);
                        txt(p, &f.display, size, ui::TEXT(), score);
                    });
                }
                let name = |p: P| {
                    if g.phone {
                        return;
                    }
                    if s.is_user && i == 0 {
                        pill(p, f, tr!("Você"), ui::ACCENT());
                    }
                    // no compacto, so o ultimo nome do clube (tela 55)
                    let n = if g.compact {
                        s.club
                            .name
                            .split_whitespace()
                            .last()
                            .unwrap_or_default()
                            .to_owned()
                    } else {
                        s.club.name.clone()
                    };
                    txt(
                        p,
                        &f.bold,
                        if g.compact { 15.0 } else { 18.0 },
                        ui::TEXT(),
                        n,
                    );
                    if s.is_user && i == 1 {
                        pill(p, f, tr!("Você"), ui::ACCENT());
                    }
                };
                let crest = |p: P| {
                    let size = if g.phone { 24.0 } else { 30.0 };
                    let colors = c.club_colors(s.club.id);
                    ui::crest_n(p, f, &s.club.name, Some(s.club.id), &colors, size, letters);
                };
                if i == 0 {
                    name(p);
                    crest(p);
                } else {
                    crest(p);
                    name(p);
                }
            }
        });
        p.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            justify_content: JustifyContent::End,
            align_items: AlignItems::Center,
            ..row(6)
        })
        .with_children(|p| {
            let minute = if m.shootout.is_some() {
                tr!("Pênaltis").to_owned()
            } else {
                minute_text(m)
            };
            if g.phone {
                txt(p, &f.display, 16.0, ui::ACCENT(), minute);
            } else {
                pill(p, f, format!("● {minute}"), ui::ACCENT());
            }
            let (pause, kind) = if !m.started {
                (tr!("Começar"), Kind::Primary)
            } else if g.live.paused {
                (tr!("Continuar"), Kind::Primary)
            } else {
                (tr!("Pausar"), Kind::Secondary)
            };
            // janela estreita: os atalhos seguem valendo, sem a dica na tela
            let hint = |h: &'static str| if g.compact { "" } else { h };
            let space = Some((KeyCode::Space, hint(tr!("Espaço"))));
            button(p, f, kind, pause, Action::TogglePause, space);
            // tela 83: as teclas da velocidade vem dos atalhos em vigor
            let vel = crate::atalhos::teclas("velocidade");
            let speeds: Vec<_> = [(1, "1×"), (2, "2×"), (4, "4×")]
                .into_iter()
                .zip(vel)
                .map(|((s, n), k)| (s, n, k, crate::atalhos::nome_estatico(k)))
                .collect();
            if g.compact || g.phone {
                // FU3 (tela 55b): no compacto e no celular as velocidades e o
                // "Pular" ficam no menu "⋯"; as teclas S, 1, 2 e 3 seguem
                for (s, _, key, _) in speeds {
                    p.spawn((ui::Hotkey(key), Action::Speed(s), Node::default()));
                }
                p.spawn((
                    ui::Hotkey(KeyCode::KeyS),
                    Action::SkipMatch,
                    Node::default(),
                ));
                mais(p, g, f);
                return;
            }
            for (s, name, key, h) in speeds {
                let kind = if g.live.speed == s {
                    Kind::ChipOn
                } else {
                    Kind::Chip
                };
                button(p, f, kind, name, Action::Speed(s), Some((key, h)));
            }
            let skip = Some((KeyCode::KeyS, "S"));
            button(p, f, Kind::Chip, tr!("Pular"), Action::SkipMatch, skip);
        });
    });
}

/// FU3 (tela 55b): o botao "⋯" do placar e, aberto, o menu com a velocidade
/// (1×, 2×, 4×) e "Pular para o fim", preso embaixo dele, por cima do campo.
fn mais(p: P, g: &Game, f: &Fonts) {
    let open = g.live.ext.mais;
    p.spawn(Node {
        position_type: PositionType::Relative,
        ..default()
    })
    .with_children(|p| {
        let k = if open { Kind::ChipOn } else { Kind::Chip };
        button(p, f, k, "⋯", Action::Ao(crate::ao_vivo::Edit::Mais), None);
        if !open {
            return;
        }
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(100.0),
                right: px(0),
                margin: UiRect::top(px(6)),
                width: px(214),
                padding: UiRect::all(px(12)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(10)),
                ..col(8)
            },
            BackgroundColor(ui::ELEVATED()),
            BorderColor::all(ui::BORDER()),
            super::modal_shadow(),
            GlobalZIndex(30),
        ))
        .with_children(|p| {
            txt(p, &f.bold, 12.0, ui::MUTED(), tr!("VELOCIDADE"));
            p.spawn(row(6)).with_children(|p| {
                let vel = crate::atalhos::teclas("velocidade");
                for ((s, name), k) in [(1, "1×"), (2, "2×"), (4, "4×")].into_iter().zip(vel) {
                    let h = crate::atalhos::nome_estatico(k);
                    let kind = if g.live.speed == s {
                        Kind::ChipOn
                    } else {
                        Kind::Chip
                    };
                    // a tecla ja esta no placar: aqui so a dica
                    ui::button_hint(p, f, kind, name, Action::Speed(s), h);
                }
            });
            ui::button_hint(
                p,
                f,
                Kind::Chip,
                tr!("Pular para o fim"),
                Action::SkipMatch,
                "S",
            );
        });
    });
}

fn live_tabs(p: P, g: &Game, f: &Fonts, m: &MatchLiveDto) {
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(px(22), px(8)),
            border: UiRect::bottom(px(1)),
            ..row(8)
        },
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        let k = |on| if on { Kind::ChipOn } else { Kind::Chip };
        // o Tab do ao vivo e a fila de avisos (tela 43): "todas as partidas"
        // fica so no clique
        button(
            p,
            f,
            k(!g.live.all_games),
            tr!("Campo 2D (Minha partida)"),
            Action::LiveTab(false),
            None,
        );
        let n = m.parallel_matches.len() + 1;
        let t = trf!("Todas as partidas simultâneas ({} jogos)", n);
        button(
            p,
            f,
            k(g.live.all_games),
            &t,
            Action::LiveTab(!g.live.all_games),
            None,
        );
    });
}

fn live_controls(p: P, g: &Game, f: &Fonts, m: &MatchLiveDto) {
    let Some(team) = m.user_team.as_ref() else {
        return;
    };
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(6)
    })
    .with_children(|p| {
        txt(p, &f.bold, 11.0, ui::MUTED(), tr!("POSTURA:"));
        // tela 83: as teclas da postura vem dos atalhos em vigor
        let keys = crate::atalhos::teclas("postura");
        let hints: Vec<&str> = keys
            .iter()
            .map(|k| crate::atalhos::nome_estatico(*k))
            .collect();
        for (i, (posture, dto, name)) in postures().iter().enumerate() {
            let kind = if team.posture == *dto {
                Kind::ChipOn
            } else {
                Kind::Chip
            };
            button(
                p,
                f,
                kind,
                name,
                Action::Posture(*posture),
                Some((keys[i], hints[i])),
            );
        }
        p.spawn(cell(10.0));
        txt(p, &f.bold, 11.0, ui::MUTED(), tr!("FORMAÇÃO:"));
        // B7: tres formacoes a vista (a atual sempre entre elas) e "Outras ⋯ F"
        // abre as demais na mesma linha
        let current = team
            .formations
            .iter()
            .filter(|fm| **fm == team.formation_id);
        let others = team
            .formations
            .iter()
            .filter(|fm| **fm != team.formation_id);
        let shown: Vec<&String> = if g.live.more_formations {
            team.formations.iter().collect()
        } else {
            current.chain(others).take(3).collect()
        };
        for fm in shown {
            let kind = if *fm == team.formation_id {
                Kind::ChipOn
            } else {
                Kind::Chip
            };
            button(p, f, kind, fm, Action::LiveFormation(fm.clone()), None);
        }
        if team.formations.len() > 3 {
            let (t, k) = if g.live.more_formations {
                (tr!("Menos"), Kind::ChipOn)
            } else {
                (tr!("Outras ···"), Kind::Chip)
            };
            let fk = Some((KeyCode::KeyF, "F"));
            button(p, f, k, t, Action::MoreFormations, fk);
        }
        p.spawn(cell(10.0));
        let s = &team.substitutions;
        let t = trf!("Substituição ({}/{})", s.used, s.max);
        // a gaveta abre sempre que a bola rolou: com as trocas esgotadas ela
        // mostra quem saiu e o motivo; o botao diz o motivo real (bug 2)
        if team.can_queue {
            button(
                p,
                f,
                Kind::Secondary,
                &t,
                Action::OpenSubs,
                Some(crate::atalhos::par("substituir")),
            );
        } else {
            let why = crate::ao_vivo::motivo_sem_troca(team).unwrap_or_default();
            let t_key = crate::atalhos::par("substituir").1;
            ui::button_off(p, f, Kind::Secondary, &t, Some(t_key), &why, "");
        }
    });
}

fn stat_boxes(p: P, f: &Fonts, m: &MatchLiveDto) {
    let (h, a) = (&m.stats.home, &m.stats.away);
    p.spawn(row(10)).with_children(|p| {
        for (k, x, y) in [
            (
                tr!("Posse %"),
                u16::from(h.possession),
                u16::from(a.possession),
            ),
            (tr!("Finalizações"), h.shots, a.shots),
            (tr!("No alvo"), h.on_target, a.on_target),
            (tr!("Escanteios"), h.corners, a.corners),
            (tr!("Faltas"), h.fouls, a.fouls),
        ] {
            sized_card(
                p,
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    padding: UiRect::axes(px(12), px(8)),
                    row_gap: px(2),
                    align_items: AlignItems::Center,
                    ..card_node()
                },
            )
            .with_children(|p| {
                label(p, f, k);
                txt(p, &f.mono, 18.0, ui::TEXT(), format!("{x} - {y}"));
            });
        }
    });
}

fn all_games(p: P, c: &Career, f: &Fonts, m: &MatchLiveDto) {
    sized_card(
        p,
        Node {
            flex_grow: 1.0,
            min_height: px(0),
            overflow: Overflow::scroll_y(),
            ..card_node()
        },
    )
    .with_children(|p| {
        overline(p, f, tr!("Todas as partidas simultâneas"));
        for o in std::iter::once(&m.user_match).chain(&m.parallel_matches) {
            let mine = o.match_id == m.match_id;
            p.spawn((
                Node {
                    padding: UiRect::axes(px(10), px(6)),
                    border_radius: BorderRadius::all(px(8)),
                    ..row(10)
                },
                BackgroundColor(if mine {
                    ui::ACCENT().with_alpha(0.12)
                } else {
                    Color::NONE
                }),
            ))
            .with_children(|p| {
                let font = if mine { &f.bold } else { &f.regular };
                p.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    justify_content: JustifyContent::End,
                    ..row(8)
                })
                .with_children(|p| {
                    txt(p, font, 15.0, ui::TEXT(), o.home.club.name.clone());
                    crest(
                        p,
                        f,
                        &o.home.club.name,
                        Some(o.home.club.id),
                        &c.club_colors(o.home.club.id),
                        22.0,
                    );
                });
                txt(
                    p,
                    &f.mono,
                    16.0,
                    ui::ACCENT(),
                    format!("{} - {}", o.home.goals, o.away.goals),
                );
                p.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    ..row(8)
                })
                .with_children(|p| {
                    crest(
                        p,
                        f,
                        &o.away.club.name,
                        Some(o.away.club.id),
                        &c.club_colors(o.away.club.id),
                        22.0,
                    );
                    txt(p, font, 15.0, ui::TEXT(), o.away.club.name.clone());
                });
                p.spawn(cell(48.0)).with_children(|p| {
                    txt(p, &f.mono, 12.0, ui::MUTED(), format!("{}'", o.minute))
                });
            });
        }
    });
}

pub(super) fn live_table(p: P, c: &Career, f: &Fonts) {
    if c.live_table().shown().flatten().is_none() {
        return;
    }
    sized_card(p, card_node()).with_children(|p| {
        p.spawn(spaced(8)).with_children(|p| {
            overline(p, f, tr!("Classificação ao vivo"));
            txt(p, &f.bold, 11.0, ui::ACCENT(), tr!("EM TEMPO REAL"));
        });
        live_table_rows(p, c, f, None);
    });
}

/// As linhas da classificacao ao vivo, com o titulo das colunas. `janela`:
/// so essa quantidade de linhas em volta do clube do usuario (14B: a aba
/// Classificacao do ao vivo compacto, que nao cabe a tabela inteira).
pub(super) fn live_table_rows(p: P, c: &Career, f: &Fonts, janela: Option<usize>) {
    let Some(t) = c.live_table().shown().flatten() else {
        return;
    };
    let me = c.my_club();
    let head = [
        ("#", 26.0),
        ("Δ", 26.0),
        (tr!("Clube"), 0.0),
        ("P", 30.0),
        (tr!("SG"), 36.0),
    ];
    table_head(p, f, &head);
    let n = janela.unwrap_or(t.agora.len());
    // o usuario com um clube acima (o que ele persegue); no fim da tabela,
    // as ultimas `n`
    let meu = t
        .agora
        .iter()
        .position(|r| Some(r.clube) == me)
        .unwrap_or(0);
    let inicio = meu.saturating_sub(1).min(t.agora.len().saturating_sub(n));
    for r in t.agora.iter().skip(inicio).take(n) {
        let antes = t
            .antes
            .iter()
            .find(|x| x.clube == r.clube)
            .map_or(r.posicao, |x| x.posicao);
        let delta = match antes.cmp(&r.posicao) {
            std::cmp::Ordering::Greater => format!("+{}", antes - r.posicao),
            std::cmp::Ordering::Less => format!("-{}", r.posicao - antes),
            std::cmp::Ordering::Equal => "-".into(),
        };
        let cols = [
            (r.posicao.to_string(), 26.0),
            (delta, 26.0),
            (r.nome.clone(), 0.0),
            (r.pontos.to_string(), 30.0),
            (format!("{:+}", r.saldo), 36.0),
        ];
        standing_row(p, f, Some(r.clube) == me, &cols, None);
    }
}

pub(super) fn overlay<'a>(p: &'a mut ChildSpawnerCommands<'_>) -> EntityCommands<'a> {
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
        GlobalZIndex(5),
        Modal,
    ))
}

pub(super) fn user_goals(m: &MatchLiveDto) -> (u8, u8) {
    let u = &m.user_match;
    if u.home.is_user {
        (u.home.goals, u.away.goals)
    } else {
        (u.away.goals, u.home.goals)
    }
}

fn halftime(p: P, g: &Game, f: &Fonts, m: &MatchLiveDto) {
    let u = &m.user_match;
    let (mine, theirs) = user_goals(m);
    let mood = match mine.cmp(&theirs) {
        std::cmp::Ordering::Greater => tr!("Na frente. Segurar ou matar o jogo?"),
        std::cmp::Ordering::Equal => tr!("Tudo igual. A conversa no vestiário decide."),
        std::cmp::Ordering::Less => tr!("Atrás no placar. O time precisa de uma reação."),
    };
    let reactions = m.user_team.as_ref().and_then(|t| t.half_time.as_ref());
    overlay(p).with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(640),
                max_width: Val::Percent(100.0),
                max_height: Val::Percent(90.0),
                overflow: Overflow::scroll_y(),
                ..card_node()
            },
        )
        .insert(modal_shadow())
        .with_children(|p| {
            overline(p, f, tr!("Intervalo"));
            let score = format!(
                "{} {} x {} {}",
                u.home.club.name, u.home.goals, u.away.goals, u.away.club.name
            );
            heading(p, f, score);
            body(p, f, mood);
            if g.live.talked {
                if let Some(h) = reactions {
                    let up = h.reactions.iter().filter(|r| r.effect_percent > 0).count();
                    let down = h.reactions.iter().filter(|r| r.effect_percent < 0).count();
                    let flat = h.reactions.len() - up - down;
                    let t = trf!(
                        "Reação: {} animados, {} indiferentes, {} abalados.",
                        up,
                        flat,
                        down
                    );
                    strong(p, f, t);
                    for r in h.reactions.iter().filter(|r| r.effect_percent != 0).take(4) {
                        let color = if r.effect_percent > 0 {
                            ui::ACCENT()
                        } else {
                            ui::DANGER()
                        };
                        let t = format!("{} ({:+}%)", r.player_name, r.effect_percent);
                        txt(p, &f.regular, 14.0, color, t);
                    }
                }
                if let Some(team) = m.user_team.as_ref() {
                    let s = &team.substitutions;
                    p.spawn(row(10)).with_children(|p| {
                        label(p, f, trf!("Substituições ({}/{})", s.used, s.max));
                        let t = Some(crate::atalhos::par("substituir"));
                        button(
                            p,
                            f,
                            Kind::Secondary,
                            tr!("Fazer substituições"),
                            Action::OpenSubs,
                            t,
                        );
                    });
                }
            } else {
                label(p, f, tr!("Preleção (uma vez):"));
                p.spawn(row(8)).with_children(|p| {
                    for (t, pr, key, hint) in [
                        // B10: 1 2 3 (A, B e C eram Tatica, Clubes e Calendario)
                        (tr!("Elogiar"), Prelecao::Elogiar, KeyCode::Digit1, "1"),
                        (
                            tr!("Cobrar intensidade"),
                            Prelecao::CobrarIntensidade,
                            KeyCode::Digit2,
                            "2",
                        ),
                        (
                            tr!("Pedir calma"),
                            Prelecao::PedirCalma,
                            KeyCode::Digit3,
                            "3",
                        ),
                    ] {
                        button(
                            p,
                            f,
                            Kind::Secondary,
                            t,
                            Action::Talk(pr),
                            Some((key, hint)),
                        );
                    }
                });
            }
            label(
                p,
                f,
                tr!("A postura do 2º tempo muda nos botões da partida (Q W E R Y)."),
            );
            if g.live.talked {
                let space = Some((KeyCode::Space, tr!("Espaço")));
                button(
                    p,
                    f,
                    Kind::Primary,
                    tr!("Voltar para o 2º tempo"),
                    Action::TogglePause,
                    space,
                );
            } else {
                pill(
                    p,
                    f,
                    tr!("Dê a preleção para seguir ao 2º tempo"),
                    ui::MUTED(),
                );
            }
        });
    });
}
