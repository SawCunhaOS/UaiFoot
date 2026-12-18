//! O campo de escalacao (Tatica e substituicoes ao vivo) e as sugestoes do
//! auxiliar. O auxiliar so indica: cada troca e um clique do tecnico.

use bevy::prelude::*;
use uaifoot_engine::dto::{
    BlockReasonDto, GridCellDto, PositionClassDto, ProblemDto, ProblemReasonDto, SeverityDto,
    SuggestionDto, SuggestionReasonDto, TacticsPlayerDto,
};

use super::{P, card_node, condition_tone, sized_card, spaced};
use crate::Action;
use crate::ui::{self, Fonts, Kind, button, col, label, overline, row, txt};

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

/// Proporcao do campo da Tatica no prototipo (470 x 680); no celular a
/// largura manda.
const RATIO: f32 = 470.0 / 680.0;

/// Tamanho do campo em pe: altura maxima e lado da camisa. O nome, a
/// condicao e a forca aparecem sempre (pedido do usuario de 16/12/2026, que
/// vale mais que o `63-m-tatica`, onde o celular so mostrava o escolhido).
#[derive(Clone, Copy)]
pub struct Look {
    pub height: f32,
    pub shirt: f32,
    /// As posicoes das camisas: as da Tatica ou as do minicampo da gaveta.
    pub spread: crate::pitch::Spread,
    /// Proporcao largura/altura do campo.
    pub ratio: f32,
}

impl Look {
    /// Camisa de 40 px no campo grande (`08-tatica`), 30 px no compacto e na
    /// substituicao (`53-c-tatica`).
    pub fn for_height(height: f32) -> Self {
        Self {
            height,
            shirt: if height >= 600.0 { 40.0 } else { 30.0 },
            spread: crate::pitch::TACTICS,
            ratio: RATIO,
        }
    }

    /// O minicampo da gaveta ao vivo (270 x 400 do prototipo, decisao 10):
    /// camisa de 30, corredores pela coluna da grade.
    pub const fn drawer() -> Self {
        Self {
            height: 400.0,
            shirt: 30.0,
            spread: crate::pitch::DRAWER,
            ratio: 276.0 / 400.0,
        }
    }

    /// Celular: camisa de 28 px e etiquetas mais estreitas.
    pub const fn phone(height: f32) -> Self {
        Self {
            height,
            shirt: 28.0,
            spread: crate::pitch::TACTICS,
            ratio: RATIO,
        }
    }

    /// Campo compacto (camisa abaixo de 40: celular, Tatica a 1000 px, gaveta
    /// ao vivo): ~300 px de largura, vizinhos a ~50 px.
    const fn compact(self) -> bool {
        self.shirt < 40.0
    }

    /// Letras do nome que cabem na etiqueta ([`Self::tag_width`], negrito de
    /// 11 px a ~6 px por letra). ponytail: conta letras, nao mede o texto; um
    /// nome so de "M" e "W" ainda pode perder a ponta.
    const fn name_chars(self) -> usize {
        if self.compact() { 7 } else { 12 }
    }

    /// Largura maxima da etiqueta do nome e da linha de condicao e forca.
    const fn tag_width(self) -> f32 {
        if self.compact() { 46.0 } else { TOKEN_W - 12.0 }
    }

    /// Distancia da camisa ao nome, altura do nome e da linha de condicao e
    /// forca. No campo compacto ficam juntas para a pilha caber entre duas
    /// linhas da grade; conferido em `tatica_corredor_ordem_e_sem_sobreposicao`.
    const fn tag_rows(self) -> (f32, f32, f32) {
        if self.compact() {
            (1.0, 15.0, 13.0)
        } else {
            (4.0, 18.0, 15.0)
        }
    }
}

/// Tinta escura das marcas sobre o gramado: o campo e verde nos dois temas.
const INK: Color = ui::INK;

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
pub fn fit_badge(p: P, f: &Fonts, class: PositionClassDto, loss: u8) {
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

/// O nome da classe de encaixe e a cor dela (tela 48, §3.1 das regras).
pub fn class_label(class: PositionClassDto) -> (&'static str, Color) {
    match class {
        PositionClassDto::Natural => (tr!("Natural"), ui::ACCENT()),
        PositionClassDto::Good => (tr!("Boa"), ui::ACCENT()),
        PositionClassDto::Acceptable => (tr!("Aceitável"), ui::WARN()),
        PositionClassDto::Poor => (tr!("Ruim"), ui::DANGER_TEXT()),
        PositionClassDto::Emergency => (tr!("Emergência"), ui::DANGER_TEXT()),
    }
}

/// O selo do titular impedido (tela 48): "lesionado", "suspenso"...
pub fn block_label(b: &uaifoot_engine::dto::BlockReasonDto) -> &'static str {
    use uaifoot_engine::dto::BlockReasonDto as B;
    match b {
        B::Lesionado { .. } => tr!("lesionado"),
        B::Suspenso { .. } => tr!("suspenso"),
        B::Convocado => tr!("convocado"),
        B::ForaDoClube => tr!("fora do clube"),
    }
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
/// e o clique em cada um. `vagas` sao as celulas vazias da formacao (a do
/// expulso, ao vivo) com o clique de cada uma.
#[expect(
    clippy::too_many_arguments,
    reason = "o campo recebe a escalacao, as marcas, as vagas e os cliques de quem o usa (Tatica, ao vivo)"
)]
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
    vagas: &[(GridCellDto, Action)],
) {
    let dims = (
        u8::try_from(grid.len()).unwrap_or(u8::MAX),
        u8::try_from(grid.first().map_or(5, Vec::len)).unwrap_or(u8::MAX),
    );
    p.spawn((
        Node {
            width: px(look.height * look.ratio),
            max_width: Val::Percent(100.0),
            aspect_ratio: Some(look.ratio),
            flex_shrink: 0.0,
            border_radius: BorderRadius::all(px(8)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(ui::PITCH),
    ))
    .with_children(|p| {
        turf(p, true);
        for (c, a) in vagas {
            let pos = grid
                .get(usize::from(c.row))
                .and_then(|r| r.get(usize::from(c.col)))
                .cloned()
                .unwrap_or_default();
            let v = look.spread.spot(&pos, Some((c.row, c.col)), dims);
            vaga(p, f, (v.x, 100.0 - v.y), look, &pos, a.clone());
        }
        for pl in starters {
            let Some(slot) = &pl.slot else { continue };
            let cell = slot.cell.as_ref().map(|c| (c.row, c.col));
            let v = look.spread.spot(&slot.pos, cell, dims);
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

/// A vaga vazia no campo (achado 6 de 17/12/2026): o contorno da camisa
/// tracejado em vermelho, com a posicao e "vaga", centrado em `at` (% do
/// campo). O clique leva o titular escolhido para ela.
fn vaga(p: P, f: &Fonts, at: (f32, f32), look: Look, pos: &str, act: Action) {
    let s = look.shirt;
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(at.0),
            top: Val::Percent(at.1),
            width: px(s + 8.0),
            height: px(s + 8.0),
            margin: UiRect::new(px(-(s + 8.0) / 2.0), px(0), px(-(s + 8.0) / 2.0), px(0)),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(10)),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(ui::DANGER().with_alpha(0.18)),
        BorderColor::all(ui::DANGER()),
        bevy::picking::hover::Hovered::default(),
        act,
    ))
    .with_children(|p| {
        txt(p, &f.bold, 11.0, ui::ON_PITCH, crate::i18n::td(pos));
        txt(p, &f.regular, 11.0, ui::ON_PITCH, tr!("vaga"));
    });
}

/// O nome na camisa: o primeiro nome do pack (o "apelido" curto), nunca so
/// o numero. Acima de `max` letras termina em "…": a etiqueta corta o que
/// passa da largura, e cortado ao centro "Velgorda" virava "/elgorda" (14D).
pub fn short_name(name: &str, max: usize) -> String {
    let first = name.split_whitespace().next().unwrap_or(name);
    if first.chars().count() <= max {
        return first.to_owned();
    }
    let mut out: String = first.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// A linha sob o nome: a condicao (`"92%"`, na cor da classe) e a forca na
/// vaga (`"· 74"`), a efetiva quando joga fora da posicao, coerente com o selo
/// de encaixe. No campo compacto a linha encolhe sem sumir: `"100 62"` cabe
/// nos 46 px com a fonte minima de 12 px, `"100% · 62"` nao.
pub fn stats(pl: &TacticsPlayerDto, compact: bool) -> (String, String) {
    if compact {
        (pl.condition.to_string(), pl.strength.to_string())
    } else {
        (format!("{}%", pl.condition), format!("· {}", pl.strength))
    }
}

/// Largura da camisa com o nome (`player_token`, `tw`).
const TOKEN_W: f32 = 92.0;

/// Uma camisa do campo da Tatica (`player_token` de `comps.py`), centrada em
/// `at` (% do campo).
#[expect(
    clippy::too_many_arguments,
    reason = "a camisa leva nome, numero, marcas, lugar e clique; um struct so para isso nao paga"
)]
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
            if out { ui::DANGER() } else { ui::ON_PITCH },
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
        // a caixa tem 92 px e, no campo estreito (gaveta ao vivo), cobre a
        // camisa do vizinho: so o que se ve recebe o clique, que sobe ate
        // aqui (bug 5 de 16/12)
        bevy::picking::Pickable::IGNORE,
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
        let (gap, name_h, stats_h) = look.tag_rows();
        let phone = look.compact();
        let y = s + gap;
        {
            let (bg, color) = if injured {
                (ui::DANGER(), INK)
            } else if picked {
                (ui::ACCENT(), INK)
            } else {
                (INK.with_alpha(0.85), ui::ON_PITCH)
            };
            // a etiqueta abraca o nome (ate 80 px, como no prototipo): no
            // campo estreito dois vizinhos nao se cobrem
            p.spawn((
                Node {
                    width: px(TOKEN_W),
                    justify_content: JustifyContent::Center,
                    ..abs(0.0, y)
                },
                bevy::picking::Pickable::IGNORE,
            ))
            .with_children(|p| {
                p.spawn((
                    Node {
                        max_width: px(look.tag_width()),
                        height: px(name_h),
                        padding: UiRect::horizontal(px(if look.compact() { 4.0 } else { 8.0 })),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(px(9)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(bg),
                ))
                .with_children(|p| {
                    txt(
                        p,
                        &f.bold,
                        11.0,
                        color,
                        short_name(&pl.name, look.name_chars()),
                    );
                });
            });
        }
        // condicao (na cor da classe, como no Elenco) e forca na vaga, depois
        // encaixe e nota, centrados abaixo do nome
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(y + name_h),
                width: px(TOKEN_W),
                align_items: AlignItems::Center,
                ..col(2)
            },
            bevy::picking::Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    max_width: px(look.tag_width()),
                    height: px(stats_h),
                    padding: UiRect::horizontal(px(if phone { 1.0 } else { 5.0 })),
                    column_gap: px(if phone { 2.0 } else { 3.0 }),
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(7)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(INK.with_alpha(0.85)),
            ))
            .with_children(|p| {
                let (cond, strength) = stats(pl, phone);
                // lesionado: vermelho, como o `cond_color` do prototipo
                let cor = if injured {
                    ui::DANGER()
                } else {
                    condition_tone(pl.condition)
                };
                txt(p, &f.bold, 11.0, cor, cond);
                txt(p, &f.bold, 11.0, ui::ON_PITCH, strength);
            });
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

/// O cartao ambar do pendurado nas listas e na legenda (8 x 12, como no
/// prototipo).
pub fn card_mark(p: P) {
    p.spawn((
        Node {
            width: px(8),
            height: px(12),
            border_radius: BorderRadius::all(px(2)),
            ..default()
        },
        BackgroundColor(ui::WARN()),
    ));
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
                            "{} ↔ {} · {} ↔ {}",
                            name(s.out),
                            name(m),
                            name(m),
                            name(s.inn)
                        ),
                        None => format!("{} ↔ {}", name(s.out), name(s.inn)),
                    };
                    txt(p, &f.bold, 14.0, ui::TEXT(), swap);
                    txt(p, &f.regular, 13.0, ui::WARN(), reason(s));
                });
                button(p, f, Kind::Chip, tr!("Trocar"), act(s), None);
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::world::CommandQueue;
    use uaifoot_engine::dto::{FamiliarityDto, TacticsSlotDto};

    fn player(
        id: u32,
        name: &str,
        pos: &str,
        cell: (u8, u8),
        cond: u8,
        strength: u8,
    ) -> TacticsPlayerDto {
        TacticsPlayerDto {
            id,
            name: name.to_owned(),
            shirt_number: Some(u8::try_from(id).unwrap_or(0)),
            pos: pos.to_owned(),
            condition: cond,
            block: None,
            slot: Some(TacticsSlotDto {
                cell: Some(GridCellDto {
                    col: cell.1,
                    row: cell.0,
                }),
                pos: pos.to_owned(),
                familiarity: FamiliarityDto::Natural,
                loss_percent: 0,
            }),
            yellow_cards: 0,
            hanging: false,
            strength,
        }
    }

    /// Os textos do campo montado com `look`, na ordem de montagem.
    fn texts(look: Look, starters: &[&TacticsPlayerDto]) -> Vec<String> {
        let mut world = World::new();
        let mut queue = CommandQueue::default();
        let grid = vec![vec!["ZAG".to_owned(); 5]; 6];
        Commands::new(&mut queue, &world)
            .spawn(Node::default())
            .with_children(|p| {
                pitch(
                    p,
                    &Fonts::default(),
                    starters,
                    &grid,
                    ui::ON_PITCH,
                    look,
                    None,
                    &|_| Action::Noop,
                    &|_| Mark::default(),
                    &[],
                );
            });
        queue.apply(&mut world);
        world
            .query::<&Text>()
            .iter(&world)
            .map(|t| t.0.clone())
            .collect()
    }

    /// Cortes da condicao decididos em 16/12/2026 (os do prototipo): 86 ja e
    /// verde, 85 ambar; 66 ainda e ambar, 65 ja e vermelho.
    #[test]
    fn cor_da_condicao_segue_os_cortes_86_e_66() {
        assert_eq!(condition_tone(100), ui::ACCENT());
        assert_eq!(condition_tone(86), ui::ACCENT());
        assert_eq!(condition_tone(85), ui::WARN());
        assert_eq!(condition_tone(66), ui::WARN());
        assert_eq!(condition_tone(65), ui::DANGER());
        assert_eq!(condition_tone(0), ui::DANGER());
    }

    /// 14D: nome comprido termina em "…" em vez de perder as duas pontas.
    #[test]
    fn nome_comprido_na_camisa_termina_em_reticencias() {
        assert_eq!(short_name("Velgorda Nane", 7), "Velgor…");
        assert_eq!(short_name("Dranvel Sara", 7), "Dranvel");
        assert_eq!(short_name("Ãéíõúçàb", 7), "Ãéíõúç…");
    }

    /// Pedido de 16/12/2026: em todo campo de Tatica (Tatica, gaveta ao vivo,
    /// celular) cada camisa mostra o nome, a condicao e a forca, sem depender
    /// de selecao.
    #[test]
    fn toda_camisa_mostra_nome_condicao_e_forca() {
        let a = player(4, "Tivel Rovelra", "ZAG", (1, 1), 92, 74);
        let b = player(8, "Mivel Davadal", "MC", (3, 3), 41, 57);
        for look in [
            Look::for_height(680.0),
            Look::for_height(470.0),
            Look::phone(480.0),
        ] {
            let t = texts(look, &[&a, &b]);
            let phone = look.compact();
            for (name, cond, strength) in [("Tivel", "92", "74"), ("Mivel", "41", "57")] {
                let at = t
                    .iter()
                    .position(|x| x == name)
                    .unwrap_or_else(|| panic!("{name} em {t:?}"));
                // a linha de baixo vem logo depois do nome
                let (c, s) = if phone {
                    (cond.to_owned(), strength.to_owned())
                } else {
                    (format!("{cond}%"), format!("· {strength}"))
                };
                assert_eq!(t.get(at + 1), Some(&c), "{t:?}");
                assert_eq!(t.get(at + 2), Some(&s), "{t:?}");
            }
        }
    }
}
