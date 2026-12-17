//! Frente UP (G7 e G10 da 4.3): o que faltava no pre-jogo (tela 25: a
//! camisa, a forca por setor, a chance pelo motor e o banco), o cartao
//! "Efeitos" do pos-jogo (tela 28) e a demissao como modal sobre o Inicio
//! (tela 30).

use uaifoot_engine::views::partida_extras::{LadoExtrasView, PreJogoExtrasView};

use super::*;
use super::{Modal, P, card_node, grow, modal_shadow, sized_card, spaced};
use crate::career::{Career, Shown};
use crate::ui::{self, Fonts, Kind, body, button, col, label, overline, row, strong, txt};
use crate::up::Up;
use crate::{Action, Game, Screen};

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
/// A escolha vai ao motor e vale para a partida inteira (ao vivo, pós-jogo e
/// replay); o rival se ajusta.
pub fn camisas(p: P, g: &Game, f: &Fonts, clube: u32, kit: &uaifoot_engine::dto::MatchKitDto) {
    let Some(c) = &g.career else { return };
    p.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::End,
        row_gap: px(4),
        ..default()
    })
    .with_children(|p| {
        label(p, f, tr!("Camisa"));
        p.spawn(row(4)).with_children(|p| {
            for n in 1..=kit.available.max(1) {
                let marcada = n == kit.number;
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
                    Action::Up(Up::Camisa(n)),
                ))
                .with_children(|p| camisa(p, f, ui::hex(&c.kit_color(clube, n)), 22.0));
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

/// Tela 25, a coluna do meio: "63 × 72", as barras por setor e a chance do
/// clube do usuario (`clube`, achado 2 de 17/12/2026: o cartao dizia
/// vitoria/empate/derrota sem dizer de quem). `cores` sao as camisas dos
/// dois lados (mandante, visitante).
pub fn centro(p: P, f: &Fonts, x: &PreJogoExtrasView, cores: [Color; 2], clube: &str) {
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
            label(
                p,
                f,
                trf!("A pesquisa mostra as seguintes chances do {}:", clube),
            );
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

/// Tela 25: "Banco (7) nomes..." no pe do cartao de cada time; aberto, a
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
            strong(p, f, trf!("Banco ({})", l.banco.len()));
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
        // o sinal ja diz a direcao; a cor so reforca
        Some(d) if d > 0 => txt(p, &f.bold, 13.0, ui::ACCENT(), format!("+{d}")),
        Some(d) if d < 0 => txt(p, &f.bold, 13.0, ui::DANGER(), format!("−{}", -d)),
        Some(_) => txt(p, &f.bold, 13.0, ui::MUTED(), "0"),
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
                let caixa = |p: P, rotulo: &str, valor: String, cor: Color, sub: Option<String>| {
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
                        if let Some(s) = sub {
                            txt(p, &f.regular, 13.0, ui::MUTED(), s);
                        }
                    });
                };
                // tela 30: os jogos do contrato, com V/E/D
                caixa(
                    p,
                    tr!("Jogos"),
                    v.games.to_string(),
                    ui::TEXT(),
                    Some(trf!("{}V {}E {}D", v.wins, v.draws, v.losses)),
                );
                caixa(
                    p,
                    tr!("Multa recebida"),
                    ui::money(v.severance_cents.0),
                    ui::TEXT(),
                    None,
                );
                let rep = |r: u8| ui::decimal(u16::from(r) / 2, 1, 1);
                let seta = format!("{} › {}", rep(v.reputation_before), rep(v.reputation_after));
                let cor = if v.reputation_delta < 0 {
                    ui::DANGER()
                } else {
                    ui::TEXT()
                };
                caixa(p, tr!("Reputação"), seta, cor, None);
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
    clube: &str,
    cartao: impl Fn(P, usize),
    extra_centro: impl FnOnce(P),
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
            .with_children(|p| {
                centro(p, f, x, cores, clube);
                extra_centro(p);
            });
        }
        p.spawn(grow()).with_children(|p| cartao(p, 1));
    });
}

/// Tela 48: a faixa vermelha "Não dá para começar com esta escalação", com
/// o motivo, a troca do auxiliar e "Corrigir na Tática".
fn faixa_invalida(
    p: P,
    f: &Fonts,
    motivo: &str,
    sugestao: Option<(uaifoot_engine::dto::SuggestionDto, String, String)>,
) {
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(px(16), px(12)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(10),
            ..row(12)
        },
        BackgroundColor(ui::DANGER().with_alpha(0.12)),
        BorderColor::all(ui::DANGER().with_alpha(0.6)),
    ))
    .with_children(|p| {
        p.spawn(Node {
            align_items: AlignItems::Start,
            flex_shrink: 1.0,
            ..row(10)
        })
        .with_children(|p| {
            txt(p, &f.bold, 16.0, ui::DANGER_TEXT(), "!");
            p.spawn(col(2)).with_children(|p| {
                txt(
                    p,
                    &f.bold,
                    14.0,
                    ui::TEXT(),
                    tr!("Não dá para começar com esta escalação"),
                );
                txt(
                    p,
                    &f.regular,
                    13.0,
                    ui::MUTED(),
                    trf!(
                        "{}. Apito inicial e Simular direto ficam travados até corrigir.",
                        motivo
                    ),
                );
            });
        });
        p.spawn(row(8)).with_children(|p| {
            if let Some((s, nome, pos)) = sugestao {
                let t = trf!("Trocar por {} ({})", nome, crate::i18n::td(&pos));
                let a = Action::SwapLineup(s.out, s.inn, s.moved);
                button(p, f, Kind::Secondary, &t, a, None);
            }
            let a = Some((KeyCode::KeyA, "A"));
            let go = Action::Go(Screen::Tactics);
            button(p, f, Kind::Ghost, tr!("Corrigir na Tática"), go, a);
        });
    });
}

/// Tela 48: o cartão "Perda de encaixe" no meio, um titular por linha com a
/// classe e a perda; some sem perda.
pub fn perda_de_encaixe(
    p: P,
    f: &Fonts,
    lado: &uaifoot_engine::dto::PreMatchClubDto,
    problemas: &[uaifoot_engine::dto::ProblemDto],
) {
    let fits: Vec<_> = lado
        .lineup
        .iter()
        .filter_map(|pl| Some((pl, lineup::fit_of(&pl.player, problemas)?)))
        .collect();
    if fits.is_empty() {
        return;
    }
    sized_card(p, card_node()).with_children(|p| {
        label(p, f, tr!("Perda de encaixe"));
        for (pl, (class, loss)) in fits {
            p.spawn(spaced(8)).with_children(|p| {
                let nome = pl.player.name.split(' ').next().unwrap_or_default();
                txt(p, &f.bold, 13.0, ui::TEXT(), nome.to_owned());
                let (t, cor) = lineup::class_label(class);
                pill(p, f, trf!("{} · −{}%", t, loss), cor);
            });
        }
    });
}

/// Por que o apito esta travado: o primeiro titular impedido ou a primeira
/// trava de posicao; `None` com o apito liberado.
pub(super) fn block_reason(m: &uaifoot_engine::dto::PreMatchDto) -> Option<String> {
    if m.can_start || m.started {
        return None;
    }
    let name = |id: u32| {
        let user = if m.home.is_user { &m.home } else { &m.away };
        user.lineup
            .iter()
            .find(|p| p.player.id == id)
            .map_or_else(String::new, |p| p.player.name.clone())
    };
    let issue = m.lineup_issues.first().map(|i| i.message.clone());
    let trava = m
        .lineup_problems
        .iter()
        .find(|p| p.severity == uaifoot_engine::dto::SeverityDto::Block)
        .map(|p| lineup::problem_text(p, &name));
    issue.or(trava)
}

pub(super) fn pre_match(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let Some(m) = c.pre_match().shown().flatten() else {
        button(
            p,
            f,
            Kind::Primary,
            tr!("Ir para a partida"),
            Action::StartMatch,
            None,
        );
        return;
    };
    p.spawn(spaced(10)).with_children(|p| {
        p.spawn(col(2)).with_children(|p| {
            title_mono(p, f, tr!("Dia de jogo"));
            label(
                p,
                f,
                trf!(
                    "{} · {} · público estimado {}",
                    m.competition_name,
                    fmt_date(&m.date),
                    m.attendance
                ),
            );
            if m.derby {
                pill(p, f, tr!("CLÁSSICO"), ui::ACCENT());
                // item 19: o que o classico muda, em uma linha
                if let Some((publico, moral)) = c.derby_effect(m.match_id) {
                    label(
                        p,
                        f,
                        trf!(
                            "Clássico: público {}% maior e o resultado mexe {}% na moral.",
                            publico,
                            moral
                        ),
                    );
                }
            }
        });
        p.spawn(row(8)).with_children(|p| {
            let s = Some((KeyCode::KeyS, "S"));
            match dia_de_jogo::block_reason(&m) {
                // tela 48: a mesma trava do apito
                Some(why) => ui::button_off(
                    p,
                    f,
                    Kind::Ghost,
                    tr!("Simular direto"),
                    Some("S"),
                    tr!("Escalação inválida"),
                    &why,
                ),
                None => button(
                    p,
                    f,
                    Kind::Ghost,
                    tr!("Simular direto"),
                    Action::SkipMatch,
                    s,
                ),
            }
            let go = Action::Go(Screen::Tactics);
            button(p, f, Kind::Secondary, tr!("Ajustar tática"), go, None);
        });
    });
    // tela 48: a escalação que trava o apito vira a faixa vermelha no alto,
    // com a troca sugerida pelo auxiliar num clique e o atalho para a Tática
    let travado = dia_de_jogo::block_reason(&m);
    if let Some(motivo) = &travado {
        let sugestao = c.tactics().shown().and_then(|t| {
            let s = *t.suggestions.first()?;
            let inn = t.players.iter().find(|p| p.id == s.inn)?;
            Some((s, inn.name.clone(), inn.pos.clone()))
        });
        faixa_invalida(p, f, motivo, sugestao);
    }
    // tela 25 (G7): o meio com a forca por setor e a chance, o banco e a
    // camisa de cada lado
    let extras = c.pre_match_extras();
    // as camisas da partida, as do motor; a 1 do usuário, se não foi trocada,
    // foge do gramado como no campo da Tática
    let kits = [&m.home.kit, &m.away.kit];
    let cores = [0, 1].map(|i| {
        let club = [m.home.club.id, m.away.club.id][i];
        let mine = [m.home.is_user, m.away.is_user][i];
        match kits[i] {
            k if mine && k.number == 1 => c.shirt_on_grass(club),
            k if k.shirt.is_empty() => c.shirt_on_grass(club),
            k => ui::hex(&k.shirt),
        }
    });
    dia_de_jogo::tres_colunas(
        p,
        extras.as_ref(),
        f,
        cores,
        if m.home.is_user {
            &m.home.club.name
        } else {
            &m.away.club.name
        },
        |p, i| {
            let side = [&m.home, &m.away][i];
            {
                sized_card(
                    p,
                    Node {
                        width: Val::Percent(100.0),
                        ..card_node()
                    },
                )
                .with_children(|p| {
                    p.spawn(Node {
                        justify_content: JustifyContent::SpaceBetween,
                        width: Val::Percent(100.0),
                        ..row(12)
                    })
                    .with_children(|p| {
                        p.spawn(row(12)).with_children(|p| {
                            ui::crest_n(
                                p,
                                f,
                                &side.club.name,
                                Some(side.club.id),
                                &c.club_colors(side.club.id),
                                46.0,
                                ui::letters_for(&m.home.club.name, &m.away.club.name),
                            );
                            p.spawn(col(2)).with_children(|p| {
                                p.spawn(row(8)).with_children(|p| {
                                    strong(p, f, side.club.name.clone());
                                    if side.is_user {
                                        pill(p, f, tr!("Você"), ui::ACCENT());
                                    }
                                });
                                let info = trf!(
                                    "{} · força média {}",
                                    side.formation_id,
                                    side.average_strength
                                );
                                label(p, f, info);
                            });
                        });
                        if side.is_user {
                            dia_de_jogo::camisas(p, g, f, side.club.id, kits[i]);
                        }
                    });
                    p.spawn(row(6)).with_children(|p| {
                        label(p, f, tr!("Forma:"));
                        if side.form.results.is_empty() {
                            label(p, f, "—");
                        }
                        for r in side.form.results.iter().rev().take(5) {
                            use uaifoot_engine::dto::FormOutcomeDto as O;
                            let (s, color) = match r.outcome {
                                O::Win => ("V", ui::ACCENT()),
                                O::Draw => ("E", ui::MUTED()),
                                O::Loss => ("D", ui::DANGER()),
                            };
                            pill(p, f, s, color);
                        }
                    });
                    let mut perdas = false;
                    for pl in &side.lineup {
                        // tela 48: o selo da perda de encaixe e o "lesionado"
                        let fit = side
                            .is_user
                            .then(|| lineup::fit_of(&pl.player, &m.lineup_problems))
                            .flatten();
                        perdas |= fit.is_some();
                        p.spawn(spaced(8)).with_children(|p| {
                            p.spawn(row(8)).with_children(|p| {
                                p.spawn(cell(44.0)).with_children(|p| {
                                    pill(p, f, crate::i18n::td(&pl.player.pos), ui::MUTED())
                                });
                                player_link(p, f, pl.player.id, &pl.player.name);
                                if let Some((class, loss)) = fit {
                                    lineup::fit_badge(p, f, class, loss);
                                }
                                if let Some(b) = &pl.player.block {
                                    pill(p, f, lineup::block_label(b), ui::DANGER_TEXT());
                                }
                            });
                            // condicao na cor da classe e a forca na vaga
                            p.spawn(row(8)).with_children(|p| {
                                let c = pl.player.condition;
                                txt(p, &f.mono, 12.0, condition_tone(c), format!("{c}%"));
                                badge(p, f, pl.overall);
                                if let Some((_, loss)) = fit
                                    && loss < 100
                                {
                                    // a força na posição natural, de volta da perda
                                    let natural = (u32::from(pl.overall) * 100
                                        + u32::from(100 - loss) / 2)
                                        / u32::from(100 - loss);
                                    label(p, f, trf!("de {}", natural));
                                }
                            });
                        });
                    }
                    if perdas {
                        label(
                            p,
                            f,
                            tr!("−N% = fora da posição natural · passe o mouse para ver a classe"),
                        );
                    }
                    if let Some(x) = &extras {
                        dia_de_jogo::banco(p, g, f, &x.lados[i], i);
                    }
                });
            }
        },
        |p| {
            let user = if m.home.is_user { &m.home } else { &m.away };
            dia_de_jogo::perda_de_encaixe(p, f, user, &m.lineup_problems);
        },
    );
    head_to_head(p, f, &m);
}

/// FR-54: o retrospecto do confronto, do ponto de vista do mandante.
fn head_to_head(p: P, f: &Fonts, m: &uaifoot_engine::dto::PreMatchDto) {
    use uaifoot_engine::dto::FormOutcomeDto as O;
    let h = &m.head_to_head;
    let count = |o: O| h.iter().filter(|r| r.outcome == o).count();
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("Histórico do confronto"));
        if h.is_empty() {
            label(
                p,
                f,
                tr!("Primeiro encontro entre os dois nas temporadas guardadas."),
            );
            return;
        }
        let home = &m.home.club.name;
        label(
            p,
            f,
            trf!(
                "{} jogos · {} {} vitórias · {} empates · {} derrotas",
                h.len(),
                home,
                count(O::Win),
                count(O::Draw),
                count(O::Loss)
            ),
        );
        for r in h.iter().take(5) {
            let (a, b) = if r.home {
                (home.as_str(), r.opponent.as_str())
            } else {
                (r.opponent.as_str(), home.as_str())
            };
            let (x, y) = if r.home {
                (r.goals_for, r.goals_against)
            } else {
                (r.goals_against, r.goals_for)
            };
            label(p, f, format!("{} · {a} {x} × {y} {b}", fmt_date(&r.date)));
        }
    });
}

/// Nota de 0 a 10 em meios pontos.
pub(super) fn stars(half: u8) -> String {
    ui::decimal(u16::from(half) * 5, 1, 1)
}

pub(super) fn post_match(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let space = Some((KeyCode::Space, tr!("Espaço")));
    let Some(m) = c.live().shown().flatten() else {
        centered(p).with_children(|p| {
            button(
                p,
                f,
                Kind::Primary,
                tr!("Continuar"),
                Action::AfterMatch,
                space,
            );
        });
        return;
    };
    let u = &m.user_match;
    let (mine, theirs) = user_goals(&m);
    let (verdict, color) = match mine.cmp(&theirs) {
        std::cmp::Ordering::Greater => (tr!("Vitória"), ui::ACCENT()),
        std::cmp::Ordering::Less => (tr!("Derrota"), ui::DANGER()),
        std::cmp::Ordering::Equal => (tr!("Empate"), ui::MUTED()),
    };
    let mine_ids: Vec<u32> = c
        .squad()
        .shown()
        .map(|s| s.professionals.iter().map(|p| p.id).collect())
        .unwrap_or_default();
    let ratings = g.last_match.and_then(|id| c.ratings(id).shown());
    scoreboard(p, c, f, &m, tr!("Fim de jogo").into());
    p.spawn((
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            padding: UiRect::axes(px(26), px(18)),
            overflow: Overflow::scroll_y(),
            ..col(16)
        },
        Scrollable,
        ScrollPosition(Vec2::new(0.0, g.scroll)),
    ))
    .with_children(|p| {
        txt(p, &f.mono, 32.0, color, verdict);
        p.spawn(Node {
            align_items: AlignItems::Start,
            ..row(18)
        })
        .with_children(|p| {
            sized_card(
                p,
                Node {
                    width: px(430),
                    max_width: Val::Percent(100.0),
                    ..card_node()
                },
            )
            .with_children(|p| {
                overline(p, f, tr!("Notas do seu time"));
                let Some(r) = &ratings else {
                    label(p, f, tr!("Notas indisponíveis."));
                    return;
                };
                let mut notas: Vec<_> = r
                    .notas
                    .iter()
                    .filter(|n| mine_ids.contains(&n.player_id.0))
                    .collect();
                notas.sort_by_key(|n| std::cmp::Reverse(n.half_stars.unwrap_or(0)));
                label(p, f, tr!("Clique na nota para ver o cálculo."));
                for n in notas.iter().take(16) {
                    rating_row(p, f, n, g.expanded == Some(n.player_id.0));
                }
            });
            p.spawn(Node {
                flex_grow: 1.0,
                ..col(16)
            })
            .with_children(|p| {
                sized_card(p, card_node()).with_children(|p| {
                    overline(p, f, tr!("Gols"));
                    if u.home.scorers.is_empty() && u.away.scorers.is_empty() {
                        label(p, f, tr!("Ninguém balançou a rede."));
                        return;
                    }
                    // item 17: os gols do mandante à esquerda e os do
                    // visitante à direita, como no placar
                    p.spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Start,
                        flex_wrap: FlexWrap::NoWrap,
                        ..row(16)
                    })
                    .with_children(|p| {
                        for (side, right) in [(&u.home, false), (&u.away, true)] {
                            let mut gols: Vec<_> = side.scorers.iter().collect();
                            gols.sort_by_key(|g| g.minute);
                            p.spawn(Node {
                                flex_grow: 1.0,
                                flex_basis: px(0),
                                min_width: px(0),
                                align_items: if right {
                                    AlignItems::End
                                } else {
                                    AlignItems::Start
                                },
                                ..col(6)
                            })
                            .with_children(|p| {
                                txt(p, &f.bold, 12.0, ui::MUTED(), side.club.name.clone());
                                for gl in gols {
                                    let og = if gl.own_goal { tr!(" (contra)") } else { "" };
                                    p.spawn(Node {
                                        flex_direction: if right {
                                            FlexDirection::RowReverse
                                        } else {
                                            FlexDirection::Row
                                        },
                                        flex_wrap: FlexWrap::NoWrap,
                                        ..row(6)
                                    })
                                    .with_children(|p| {
                                        let min = format!("{}'", gl.minute);
                                        txt(p, &f.mono, 14.0, ui::ACCENT(), min);
                                        player_link(p, f, gl.player_id, &gl.player_name);
                                        if !og.is_empty() {
                                            label(p, f, og.trim());
                                        }
                                    });
                                }
                            });
                        }
                    });
                });
                stats(p, f, &m);
                dia_de_jogo::efeitos(p, g, f);
                post_table(p, g, c, f);
                round_scores(p, c, f, &m, 8);
            });
        });
    });
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(px(26), px(12)),
            justify_content: JustifyContent::End,
            border: UiRect::top(px(1)),
            ..default()
        },
        BackgroundColor(ui::SURFACE()),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        button(
            p,
            f,
            Kind::Primary,
            tr!("Continuar"),
            Action::AfterMatch,
            space,
        )
    });
}

/// Item do extrato da nota (FR-14): o nome do que somou ou tirou.
fn rating_item_name(k: uaifoot_engine::RatingItemKind) -> &'static str {
    use uaifoot_engine::RatingItemKind as R;
    match k {
        R::Base => tr!("Base pela força do time"),
        R::Gol => tr!("Gols"),
        R::Assistencia => tr!("Assistências"),
        R::PenaltiSofrido => tr!("Pênalti sofrido"),
        R::FinalizacaoNoAlvo => tr!("Finalizações no alvo"),
        R::Desarme => tr!("Desarmes"),
        R::Corte => tr!("Cortes"),
        R::PasseChave => tr!("Passes decisivos"),
        R::Cruzamento => tr!("Cruzamentos"),
        R::FaltaSofrida => tr!("Faltas sofridas"),
        R::DefesaGoleiro => tr!("Defesas"),
        R::GolSofridoGoleiro | R::GolSofridoDefensor => tr!("Gols sofridos"),
        R::PenaltiPerdido => tr!("Pênalti perdido"),
        R::FaltaCometida => tr!("Faltas cometidas"),
        R::CartaoAmarelo => tr!("Cartão amarelo"),
        R::Expulsao => tr!("Expulsão"),
        R::GolContra => tr!("Gol contra"),
        R::Vitoria => tr!("Vitória"),
        R::Derrota => tr!("Derrota"),
        R::CondicaoBaixa => tr!("Condição física baixa"),
    }
}

/// Centesimos com sinal: `+1,50`.
fn signed_cents(c: i16) -> String {
    let sign = if c < 0 { '-' } else { '+' };
    let a = c.unsigned_abs();
    format!("{sign}{}", ui::decimal(a, 2, 2))
}

/// Uma linha de nota: nome (abre a ficha), selos e a nota, que abre o extrato.
fn rating_row(p: P, f: &Fonts, n: &uaifoot_engine::PlayerRatingView, open: bool) {
    let id = n.player_id.0;
    p.spawn(spaced(8)).with_children(|p| {
        p.spawn(row(6)).with_children(|p| {
            player_link(p, f, id, &n.nome);
            if n.is_man_of_the_match {
                pill(p, f, tr!("Craque do jogo"), ui::WARN());
            } else if n.half_stars.is_some_and(|h| h >= 16) {
                pill(p, f, tr!("Seleção da rodada"), ui::INFO());
            }
        });
        let s = n.half_stars.map_or("s/n".into(), stars);
        let kind = if open { Kind::ChipOn } else { Kind::Chip };
        button(p, f, kind, &s, Action::Expand(id), None);
    });
    if !open {
        return;
    }
    p.spawn((
        Node {
            padding: UiRect::new(px(16), px(8), px(4), px(8)),
            border: UiRect::left(px(2)),
            ..col(2)
        },
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        if n.half_stars.is_none() {
            label(
                p,
                f,
                tr!("Sem nota: jogou menos de 15 minutos e não participou de lance decisivo."),
            );
            return;
        }
        let mut total = 0i32;
        for it in &n.items {
            total += i32::from(it.points_centesimos);
            p.spawn(spaced(8)).with_children(|p| {
                let name = rating_item_name(it.kind);
                let t = if it.count > 1 {
                    format!("{name} ×{}", it.count)
                } else {
                    name.to_owned()
                };
                label(p, f, t);
                let color = if it.points_centesimos < 0 {
                    ui::DANGER()
                } else {
                    ui::ACCENT()
                };
                txt(p, &f.mono, 13.0, color, signed_cents(it.points_centesimos));
            });
        }
        let total = i16::try_from(total).unwrap_or(i16::MAX);
        label(
            p,
            f,
            trf!(
                "Soma {}: a nota é arredondada para a meia estrela mais próxima (0,5 a 10).",
                signed_cents(total).trim_start_matches('+')
            ),
        );
    });
}

/// A tabela da competicao do jogo, ja com o resultado.
fn post_table(p: P, g: &Game, c: &Career, f: &Fonts) {
    let w = &c.session.sim_state().world;
    let Some(comp) = g
        .last_match
        .and_then(|m| c.competition_of(m))
        .and_then(|id| w.competicoes.get(uaifoot_engine::CompetitionId(id)).ok())
    else {
        return;
    };
    let me = c.my_club();
    let Some((name, rows, ..)) = c.my_tables().into_iter().find(|t| t.0 == comp.def.nome) else {
        return;
    };
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, trf!("Classificação — {}", name));
        let pos = rows.iter().position(|r| Some(r.clube) == me).unwrap_or(0);
        let from = pos.saturating_sub(3).min(rows.len().saturating_sub(7));
        for r in rows.iter().skip(from).take(7) {
            let cols = [
                (r.posicao.to_string(), 28.0),
                (r.nome.clone(), 0.0),
                (r.jogos.to_string(), 30.0),
                (r.saldo.to_string(), 36.0),
                (r.pontos.to_string(), 36.0),
            ];
            standing_row(p, f, Some(r.clube) == me, &cols, None);
        }
    });
}
