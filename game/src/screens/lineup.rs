//! O campo de escalacao (Tatica e substituicoes ao vivo) e as sugestoes do
//! auxiliar. O auxiliar so indica: cada troca e um clique do tecnico.

use bevy::prelude::*;
use uaifoot_engine::dto::{
    BlockReasonDto, LiveTeamDto, PositionClassDto, ProblemDto, ProblemReasonDto, SeverityDto,
    SuggestionDto, SuggestionReasonDto, TacticsPlayerDto,
};

use super::{P, card_node, cell, overlay, pill, sized_card, spaced, tone};
use crate::ui::{self, Fonts, Kind, body, button, col, heading, label, overline, row, txt};
use crate::{Action, Game};

/// O que a camisa mostra alem do numero e do nome: funcoes, cartao, lesao,
/// encaixe e uma linha de nota.
#[derive(Default)]
pub struct Mark {
    pub yellow: bool,
    pub note: Option<(String, Color)>,
    /// Letras das funcoes-chave (`C` capitao, `F` faltas, `P` penaltis,
    /// `E` escanteios), na ordem do prototipo.
    pub roles: Vec<&'static str>,
    /// Classe e perda de quem joga fora da posicao natural (`fit_badge`).
    pub fit: Option<(PositionClassDto, u8)>,
}

/// Tamanho do campo em pe: altura maxima, lado da camisa e se os nomes
/// aparecem (no celular so o do escolhido, como em `63-m-tatica`).
#[derive(Clone, Copy)]
pub struct Look {
    pub height: f32,
    pub shirt: f32,
    pub names: bool,
}

impl Look {
    /// Camisa de 40 px no campo grande (`08-tatica`), 30 px no compacto e na
    /// substituicao (`53-c-tatica`).
    pub fn for_height(height: f32) -> Self {
        Self {
            height,
            shirt: if height >= 600.0 { 40.0 } else { 30.0 },
            names: true,
        }
    }

    /// Celular: camisa de 28 px e so o nome do escolhido.
    pub const fn phone(height: f32) -> Self {
        Self {
            height,
            shirt: 28.0,
            names: false,
        }
    }
}

/// Tinta escura das marcas sobre o gramado (`BG` do prototipo): o campo e
/// verde nos dois temas.
const INK: Color = Color::srgb(0.059, 0.082, 0.071);

/// A classe de encaixe do titular na vaga: a do aviso do motor, quando ha;
/// sem aviso, perda ate 10% e `Boa` (o motor so avisa de `Aceitavel` para
/// baixo); `None` na posicao natural.
pub fn fit_of(pl: &TacticsPlayerDto, problems: &[ProblemDto]) -> Option<(PositionClassDto, u8)> {
    let slot = pl.slot.as_ref()?;
    if slot.loss_percent == 0 {
        return None;
    }
    let class = problems
        .iter()
        .filter(|pr| pr.player_id == Some(pl.id))
        .find_map(|pr| match pr.reason {
            ProblemReasonDto::OutOfPosition { class } => Some(class),
            ProblemReasonDto::KeeperOnTheLine | ProblemReasonDto::OutfieldInGoal => {
                Some(PositionClassDto::Emergency)
            }
            _ => None,
        })
        .unwrap_or_else(|| class_by_loss(slot.loss_percent));
    Some((class, slot.loss_percent))
}

/// A classe pela perda, na legenda da Tatica ("Boa ate −10% · Aceitavel ate
/// −25% · Ruim ate −59% · Emergencia −60%"); so quando a view nao traz aviso.
fn class_by_loss(loss: u8) -> PositionClassDto {
    match loss {
        0 => PositionClassDto::Natural,
        1..=10 => PositionClassDto::Good,
        11..=25 => PositionClassDto::Acceptable,
        26..=59 => PositionClassDto::Poor,
        _ => PositionClassDto::Emergency,
    }
}

/// O selo da perda sob o nome (`fit_badge`): contorno na cor da classe,
/// cheio em `Ruim` e `Emergencia`.
fn fit_badge(p: P, f: &Fonts, class: PositionClassDto, loss: u8) {
    let c = match class {
        PositionClassDto::Natural | PositionClassDto::Good => ui::ACCENT(),
        PositionClassDto::Acceptable => ui::WARN(),
        PositionClassDto::Poor | PositionClassDto::Emergency => ui::DANGER(),
    };
    let solid = matches!(class, PositionClassDto::Poor | PositionClassDto::Emergency);
    p.spawn((
        Node {
            padding: UiRect::axes(px(6), px(1)),
            border: UiRect::all(px(1.5)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(if solid { c } else { INK.with_alpha(0.9) }),
        BorderColor::all(c),
    ))
    .with_children(|p| {
        txt(
            p,
            &f.bold,
            11.0,
            if solid { INK } else { c },
            format!("-{loss}%"),
        )
    });
}

/// As marcacoes do gramado, como `pitch_v` (em pe) e `pitch_h` (deitado) de
/// `gerador/comps.py`: faixas, linhas a 10 px da borda, circulo central
/// redondo, grandes areas e pequenas areas. O pai e o retangulo do campo.
pub fn turf(p: P, vertical: bool) {
    let abs = |l: Val, t: Val, w: Val, h: Val| Node {
        position_type: PositionType::Absolute,
        left: l,
        top: t,
        width: w,
        height: h,
        ..default()
    };
    let pc = Val::Percent;
    let line = BorderColor::all(ui::LINE);
    let framed = |n: Node| Node {
        border: UiRect::all(px(2)),
        ..n
    };
    let stripes = if vertical { 7 } else { 8 };
    for i in (0..stripes).step_by(2) {
        let (a, b) = (i as f32 * 100.0 / stripes as f32, 100.0 / stripes as f32);
        let n = if vertical {
            abs(pc(0.0), pc(a), pc(100.0), pc(b))
        } else {
            abs(pc(a), pc(0.0), pc(b), pc(100.0))
        };
        p.spawn((n, BackgroundColor(ui::PITCH_STRIPE)));
    }
    // a moldura a 10 px da borda
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(10),
            right: px(10),
            top: px(10),
            bottom: px(10),
            border: UiRect::all(px(2)),
            ..default()
        },
        line,
    ));
    // meio de campo
    let half = if vertical {
        Node {
            left: px(10),
            right: px(10),
            top: pc(50.0),
            height: px(2),
            margin: UiRect::top(px(-1)),
            ..abs(Val::Auto, Val::Auto, Val::Auto, Val::Auto)
        }
    } else {
        Node {
            top: px(10),
            bottom: px(10),
            left: pc(50.0),
            width: px(2),
            margin: UiRect::left(px(-1)),
            ..abs(Val::Auto, Val::Auto, Val::Auto, Val::Auto)
        }
    };
    p.spawn((half, BackgroundColor(ui::LINE)));
    // circulo central: diametro de 17% (em pe) ou 22% (deitado) da altura
    p.spawn(Node {
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..abs(pc(0.0), pc(0.0), pc(100.0), pc(100.0))
    })
    .with_children(|p| {
        p.spawn((
            framed(Node {
                height: pc(if vertical { 17.0 } else { 22.0 }),
                aspect_ratio: Some(1.0),
                border_radius: BorderRadius::all(pc(50.0)),
                ..default()
            }),
            line,
        ));
    });
    // grandes e pequenas areas, encostadas na moldura
    for (big, far) in [(true, false), (true, true), (false, false), (false, true)] {
        let (across, deep) = match (vertical, big) {
            (true, true) => (58.0, 14.0),
            (true, false) => (26.0, 5.5),
            (false, true) => (50.0, 13.0),
            (false, false) => (25.0, 5.0),
        };
        let side = (100.0 - across) / 2.0;
        let mut n = if vertical {
            abs(pc(side), Val::Auto, pc(across), pc(deep))
        } else {
            abs(Val::Auto, pc(side), pc(deep), pc(across))
        };
        match (vertical, far) {
            (true, false) => n.top = px(10),
            (true, true) => n.bottom = px(10),
            (false, false) => n.left = px(10),
            (false, true) => n.right = px(10),
        }
        p.spawn((framed(n), line));
    }
}

/// A frase do motivo de uma sugestao do auxiliar (o motor decide a troca).
pub fn reason(s: &SuggestionDto) -> String {
    match s.reason {
        SuggestionReasonDto::Unavailable => tr!("indisponível").into(),
        SuggestionReasonDto::Tired { condition } => trf!("cansado ({}%)", condition),
        SuggestionReasonDto::OutOfPosition { loss_percent } => {
            trf!("fora de posição (−{}%)", loss_percent)
        }
        SuggestionReasonDto::Booked => tr!("pendurado com amarelo").into(),
    }
}

/// A frase de uma trava ou de um aviso de posicao.
pub fn problem_text(pr: &ProblemDto, name: &dyn Fn(u32) -> String) -> String {
    let who = pr.player_id.map(name).unwrap_or_default();
    let pos = pr.pos.as_deref().map(crate::i18n::td).unwrap_or_default();
    match pr.reason {
        ProblemReasonDto::Unavailable => trf!("{} está impedido de jogar", who),
        ProblemReasonDto::KeeperOnTheLine => trf!("{}, goleiro, escalado na linha ({})", who, pos),
        ProblemReasonDto::OutfieldInGoal if pr.severity == SeverityDto::Block => {
            trf!("{} no gol com goleiro disponível", who)
        }
        ProblemReasonDto::OutfieldInGoal => {
            trf!(
                "{} improvisado no gol: não há goleiro (−{}%)",
                who,
                pr.loss_percent
            )
        }
        ProblemReasonDto::OutOfPosition { .. } => {
            trf!("{} fora de posição em {} (−{}%)", who, pos, pr.loss_percent)
        }
        ProblemReasonDto::FormationMisfit => {
            tr!("A formação não tem quem encaixe em todas as posições").into()
        }
        ProblemReasonDto::NoSubstitution => tr!("Sem troca ou sem janela agora").into(),
    }
}

/// O card "Avisos do time" (`screens.py`, painel inicial): travas em vermelho,
/// avisos em ambar, uma linha cada.
pub fn problems_card(p: P, f: &Fonts, problems: &[ProblemDto], name: &dyn Fn(u32) -> String) {
    if problems.is_empty() {
        return;
    }
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("Avisos do time"));
        for pr in problems {
            let color = match pr.severity {
                SeverityDto::Block => ui::DANGER(),
                SeverityDto::Warning => ui::WARN(),
            };
            p.spawn(row(10)).with_children(|p| {
                p.spawn((
                    Node {
                        width: px(9),
                        height: px(13),
                        flex_shrink: 0.0,
                        border_radius: BorderRadius::all(px(2)),
                        ..default()
                    },
                    BackgroundColor(color),
                ));
                txt(p, &f.bold, 13.0, ui::TEXT(), problem_text(pr, name));
            });
        }
    });
}

/// O campo em pe com os titulares na formacao (Tatica e substituicao, como
/// `08-tatica` e `47-tatica-encaixe`): cada um e uma camisa com o numero, o
/// nome numa etiqueta e as marcas; o lugar vem de [`pitch::TACTICS`]. `act`
/// e o clique em cada um.
#[allow(clippy::too_many_arguments)]
pub fn pitch(
    p: P,
    f: &Fonts,
    starters: &[&TacticsPlayerDto],
    grid: &[Vec<String>],
    kit: Color,
    look: Look,
    picked: Option<u32>,
    act: &dyn Fn(u32) -> Action,
    mark: &dyn Fn(&TacticsPlayerDto) -> Mark,
) {
    let dims = (
        u8::try_from(grid.len()).unwrap_or(u8::MAX),
        u8::try_from(grid.first().map_or(5, Vec::len)).unwrap_or(u8::MAX),
    );
    // proporcao do prototipo (470 x 680); no celular a largura manda
    const RATIO: f32 = 470.0 / 680.0;
    p.spawn((
        Node {
            width: px(look.height * RATIO),
            max_width: Val::Percent(100.0),
            aspect_ratio: Some(RATIO),
            flex_shrink: 0.0,
            border_radius: BorderRadius::all(px(8)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(ui::PITCH),
    ))
    .with_children(|p| {
        turf(p, true);
        for pl in starters {
            let Some(slot) = &pl.slot else { continue };
            let cell = slot.cell.as_ref().map(|c| (c.row, c.col));
            let v = crate::pitch::TACTICS.spot(&slot.pos, cell, dims);
            token(
                p,
                f,
                pl,
                (v.x, 100.0 - v.y),
                kit,
                look,
                picked == Some(pl.id),
                cell.is_none(),
                &mark(pl),
                act(pl.id),
            );
        }
    });
}

/// Largura da camisa com o nome (`player_token`, `tw`).
const TOKEN_W: f32 = 92.0;

/// Uma camisa do campo da Tatica (`player_token` de `comps.py`), centrada em
/// `at` (% do campo).
#[allow(clippy::too_many_arguments)]
fn token(
    p: P,
    f: &Fonts,
    pl: &TacticsPlayerDto,
    at: (f32, f32),
    kit: Color,
    look: Look,
    picked: bool,
    keeper: bool,
    m: &Mark,
    act: Action,
) {
    let s = look.shirt;
    // a camisa tem 48 x 44 unidades; a imagem traz 1 unidade de folga em volta
    let (sw, u) = (s * 48.0 / 44.0, s / 44.0);
    let x0 = (TOKEN_W - sw) / 2.0;
    let injured = matches!(pl.block, Some(BlockReasonDto::Lesionado { .. }));
    let out = pl.block.is_some();
    let (fill, edge, ink) = if keeper {
        (ui::KEEPER, INK, INK)
    } else {
        (
            kit,
            if out { ui::DANGER() } else { Color::WHITE },
            ui::ink_on(kit),
        )
    };
    let abs = |l: f32, t: f32| Node {
        position_type: PositionType::Absolute,
        left: px(l),
        top: px(t),
        ..default()
    };
    let h = s + 24.0;
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(at.0),
            top: Val::Percent(at.1),
            width: px(TOKEN_W),
            height: px(h),
            margin: UiRect::new(px(-TOKEN_W / 2.0), px(0), px(-h / 2.0), px(0)),
            ..default()
        },
        act,
    ))
    .with_children(|p| {
        if picked {
            p.spawn((
                Node {
                    width: px(sw + 12.0),
                    height: px(s + 12.0),
                    border: UiRect::all(px(3)),
                    border_radius: BorderRadius::all(px(10)),
                    ..abs(x0 - 6.0, -6.0)
                },
                BorderColor::all(ui::ACCENT()),
            ));
        }
        // goleiro: o segundo contorno, na cor do time, por fora (como o
        // disco ao vivo)
        if keeper {
            p.spawn((
                Node {
                    width: px(sw + 8.0 * u),
                    height: px(s + 8.0 * u),
                    ..abs(x0 - 4.0 * u, -4.0 * u)
                },
                ImageNode::new(f.shirt_line.clone()).with_color(kit),
            ));
        }
        for (img, color) in [(&f.shirt, fill), (&f.shirt_line, edge)] {
            p.spawn((
                Node {
                    width: px(sw + 2.0 * u),
                    height: px(s + 2.0 * u),
                    ..abs(x0 - u, -u)
                },
                ImageNode::new(img.clone()).with_color(color),
            ));
        }
        // numero: 36% da camisa, nunca abaixo de 11 px em negrito (NFR-5)
        p.spawn(Node {
            width: px(sw),
            height: px(s * 0.6),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..abs(x0, s * 0.25)
        })
        .with_children(|p| {
            let n = pl.shirt_number.map(|n| n.to_string()).unwrap_or_default();
            txt(p, &f.bold, (s * 0.36).max(11.0), ink, n);
        });
        let mut y = s + 4.0;
        if look.names || picked {
            let (bg, color) = if injured {
                (ui::DANGER(), INK)
            } else if picked {
                (ui::ACCENT(), INK)
            } else {
                (INK.with_alpha(0.85), Color::WHITE)
            };
            // a etiqueta abraca o nome (ate 80 px, como no prototipo): no
            // campo estreito dois vizinhos nao se cobrem
            p.spawn(Node {
                width: px(TOKEN_W),
                justify_content: JustifyContent::Center,
                ..abs(0.0, y)
            })
            .with_children(|p| {
                p.spawn((
                    Node {
                        max_width: px(TOKEN_W - 12.0),
                        height: px(18),
                        padding: UiRect::horizontal(px(8)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(px(9)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(bg),
                ))
                .with_children(|p| {
                    let short = pl.name.split_whitespace().next().unwrap_or_default();
                    txt(p, &f.bold, 11.0, color, short.to_owned());
                });
            });
            y += 20.0;
        }
        // encaixe e nota, centrados abaixo do nome
        p.spawn(Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(y),
            width: px(TOKEN_W),
            align_items: AlignItems::Center,
            ..col(2)
        })
        .with_children(|p| {
            if let Some((class, loss)) = m.fit {
                fit_badge(p, f, class, loss);
            }
            if let Some((t, c)) = &m.note {
                txt(p, &f.bold, 11.0, *c, t.clone());
            }
        });
        // funcoes-chave a esquerda da gola, de dentro para fora
        let mut bx = x0 - 8.0;
        for r in &m.roles {
            let c = if *r == "C" { ui::WARN() } else { ui::INFO() };
            p.spawn((
                Node {
                    width: px(16),
                    height: px(16),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1.5)),
                    border_radius: BorderRadius::all(px(8)),
                    ..abs(bx, -5.0)
                },
                BackgroundColor(c),
                BorderColor::all(INK),
            ))
            .with_children(|p| txt(p, &f.bold, 11.0, INK, *r));
            bx -= 17.0;
        }
        if m.yellow {
            p.spawn((
                Node {
                    width: px(10),
                    height: px(14),
                    border: UiRect::all(px(1.5)),
                    border_radius: BorderRadius::all(px(2)),
                    ..abs(x0 + sw + 1.0, -4.0)
                },
                BackgroundColor(ui::WARN()),
                BorderColor::all(INK),
            ));
        }
        if injured {
            p.spawn((
                Node {
                    width: px(16),
                    height: px(16),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(8)),
                    ..abs(x0 + sw - 2.0, -6.0)
                },
                BackgroundColor(ui::DANGER()),
            ))
            .with_children(|p| txt(p, &f.bold, 11.0, INK, "+"));
        }
    });
}

/// Uma linha de reserva: posicao, nome, condicao e, se houver, a dica do
/// auxiliar ("Auxiliar:").
pub fn bench_row(
    p: P,
    f: &Fonts,
    pl: &TacticsPlayerDto,
    picked: bool,
    right: String,
    star: Option<String>,
    act: Action,
) {
    let bg = if picked {
        ui::WARN().with_alpha(0.18)
    } else if star.is_some() {
        ui::ACCENT().with_alpha(0.10)
    } else {
        Color::NONE
    };
    p.spawn((
        Node {
            padding: UiRect::axes(px(6), px(3)),
            border_radius: BorderRadius::all(px(8)),
            ..col(1)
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
                p.spawn(cell(40.0))
                    .with_children(|p| pill(p, f, crate::i18n::td(&pl.pos), ui::MUTED()));
                txt(p, &f.regular, 15.0, ui::TEXT(), pl.name.clone());
                if pl.block.is_some() {
                    txt(p, &f.bold, 11.0, ui::DANGER(), tr!("indisponível"));
                }
            });
            txt(p, &f.mono, 12.0, tone(pl.condition), right);
        });
        if let Some(s) = star {
            txt(p, &f.bold, 12.0, ui::ACCENT(), trf!("Auxiliar: {}", s));
        }
    });
}

/// O card "Auxiliar sugere": uma troca por linha, cada uma um clique.
pub fn suggestion_card(
    p: P,
    f: &Fonts,
    sugs: &[SuggestionDto],
    name: &dyn Fn(u32) -> String,
    act: &dyn Fn(&SuggestionDto) -> Action,
) {
    if sugs.is_empty() {
        return;
    }
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("Auxiliar sugere"));
        label(p, f, tr!("Só indica: a troca acontece quando você clica."));
        for s in sugs {
            p.spawn(spaced(8)).with_children(|p| {
                p.spawn(col(0)).with_children(|p| {
                    let swap = match s.moved {
                        // remanejamento: um titular desce para a vaga e o
                        // reserva fica com o lugar dele
                        Some(m) => format!(
                            "{} ⇄ {} · {} ⇄ {}",
                            name(s.out),
                            name(m),
                            name(m),
                            name(s.inn)
                        ),
                        None => format!("{} ⇄ {}", name(s.out), name(s.inn)),
                    };
                    txt(p, &f.bold, 14.0, ui::TEXT(), swap);
                    txt(p, &f.regular, 13.0, ui::WARN(), reason(s));
                });
                button(p, f, Kind::Chip, tr!("Trocar"), act(s), None);
            });
        }
    });
}

/// A tela de substituicao ao vivo, no intervalo, na lesao e na expulsao:
/// o campo com os titulares, os reservas ao lado e as dicas do auxiliar.
pub fn live_board(p: P, g: &Game, f: &Fonts, team: &LiveTeamDto, out: Option<u32>) {
    let kit = g
        .career
        .as_ref()
        .and_then(|c| c.my_club().map(|id| ui::hex(&c.club_colors(id.0).0)))
        .unwrap_or(ui::ACCENT());
    let on: Vec<_> = team
        .players
        .iter()
        .filter(|x| x.player.slot.is_some())
        .collect();
    let bench: Vec<_> = team
        .players
        .iter()
        .filter(|x| x.player.slot.is_none())
        .collect();
    let starters: Vec<_> = on.iter().map(|x| &x.player).collect();
    let yellow = |id: u32| {
        team.players
            .iter()
            .any(|x| x.player.id == id && x.yellow_cards > 0)
    };
    let name = |id: u32| {
        team.players
            .iter()
            .find(|x| x.player.id == id)
            .map_or_else(String::new, |x| x.player.name.clone())
    };
    let s = &team.substitutions;
    let can = team.can_intervene && s.can_substitute && s.used < s.max;
    let injured = g.live.injury;
    // o motor ja calcula as trocas e o melhor reserva de cada vaga
    let sugs: &[SuggestionDto] = if can { &team.suggestions } else { &[] };
    let best = out.and_then(|o| on.iter().find(|x| x.player.id == o)?.best_reserve);
    let blocked = |inn: u32| {
        out.and_then(|o| {
            team.blocked_swaps
                .iter()
                .find(|b| b.out == o && b.inn == inn)
        })
    };
    overlay(p).insert(GlobalZIndex(8)).with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(980),
                max_width: Val::Percent(96.0),
                max_height: Val::Percent(94.0),
                overflow: Overflow::scroll_y(),
                ..card_node()
            },
        )
        .insert(Action::Noop)
        .with_children(|p| {
            p.spawn(spaced(10)).with_children(|p| {
                p.spawn(col(2)).with_children(|p| {
                    let title = if injured.is_some() {
                        trf!("Lesão: {} sentiu", name(injured.unwrap_or_default()))
                    } else if let Some(r) = &g.live.red {
                        trf!("{} expulso: reorganize o time", r)
                    } else {
                        tr!("Substituições").into()
                    };
                    heading(p, f, title);
                    let hint = match out {
                        Some(o) => trf!("Sai {}. Clique no reserva que entra.", name(o)),
                        None => tr!("Clique em quem sai no campo e depois no reserva.").into(),
                    };
                    label(p, f, hint);
                });
                pill(
                    p,
                    f,
                    trf!("Trocas {}/{}", s.used, s.max),
                    if can { ui::ACCENT() } else { ui::DANGER() },
                );
            });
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
            p.spawn(Node {
                align_items: AlignItems::Start,
                ..row(16)
            })
            .with_children(|p| {
                pitch(
                    p,
                    f,
                    &starters,
                    &team.grid,
                    kit,
                    // o campo pequeno da troca: nomes so no escolhido
                    // (`37-ao-vivo-substituicao`)
                    Look {
                        names: false,
                        ..Look::for_height(400.0)
                    },
                    out,
                    &|id| Action::PickOut(id),
                    &|pl| {
                        let cond = pl.condition;
                        let note = if sugs.iter().any(|s| s.out == pl.id) {
                            (trf!("{}% · trocar?", cond), ui::WARN())
                        } else {
                            (format!("{cond}%"), tone(cond))
                        };
                        Mark {
                            yellow: yellow(pl.id),
                            note: Some(note),
                            fit: fit_of(pl, &[]),
                            ..default()
                        }
                    },
                );
                p.spawn(Node {
                    width: px(340),
                    flex_shrink: 0.0,
                    ..col(4)
                })
                .with_children(|p| {
                    overline(p, f, tr!("Reservas"));
                    for pl in &bench {
                        let id = pl.player.id;
                        let trava = blocked(id);
                        let star = if let Some(b) = trava {
                            Some(problem_text(&b.problem, &name))
                        } else if best == Some(id) {
                            Some(tr!("melhor opção para a vaga").to_owned())
                        } else {
                            sugs.iter()
                                .find(|s| s.inn == id)
                                .map(|s| trf!("no lugar de {}: {}", name(s.out), reason(s)))
                        };
                        // troca travada (goleiro na linha, linha no gol): sem clique
                        let act = match out {
                            Some(o) if can && pl.player.block.is_none() && trava.is_none() => {
                                Action::Sub(o, id)
                            }
                            _ => Action::Noop,
                        };
                        let right = format!("{}% · {}", pl.player.condition, pl.strength);
                        bench_row(p, f, &pl.player, false, right, star, act);
                    }
                });
            });
            if can {
                suggestion_card(p, f, sugs, &name, &|s| Action::Sub(s.out, s.inn));
            } else {
                label(p, f, tr!("Sem trocas disponíveis agora."));
            }
            p.spawn(Node {
                justify_content: JustifyContent::End,
                ..row(10)
            })
            .with_children(|p| match injured {
                Some(pl) => {
                    let x = Some((KeyCode::KeyX, "X"));
                    let t = tr!("Seguir no sacrifício");
                    button(p, f, Kind::Secondary, t, Action::PlayHurt(pl), x);
                }
                None => {
                    let esc = Some((KeyCode::Escape, tr!("Esc")));
                    button(p, f, Kind::Primary, tr!("Fechar"), Action::OpenSubs, esc);
                }
            });
        });
    });
}
