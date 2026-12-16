//! Tema (os tokens escuros do prototipo em `app/ui`) e os widgets de tela.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use crate::Action;

/// Os tokens de cor do tema escuro (o do prototipo) e do claro (NFR-5).
struct Palette {
    bg: Color,
    surface: Color,
    elevated: Color,
    subtle: Color,
    border: Color,
    text: Color,
    muted: Color,
    accent: Color,
    on_accent: Color,
    warn: Color,
    danger: Color,
    info: Color,
}

const DARK: Palette = Palette {
    bg: Color::srgb(0.059, 0.082, 0.071),        // #0F1512
    surface: Color::srgb(0.090, 0.125, 0.106),   // #17201B
    elevated: Color::srgb(0.118, 0.165, 0.137),  // #1E2A23
    subtle: Color::srgb(0.145, 0.204, 0.169),    // #25342B
    border: Color::srgb(0.165, 0.220, 0.188),    // #2A3830
    text: Color::srgb(0.910, 0.937, 0.918),      // #E8EFEA
    muted: Color::srgb(0.624, 0.690, 0.647),     // #9FB0A5
    accent: Color::srgb(0.290, 0.871, 0.502),    // #4ADE80
    on_accent: Color::srgb(0.024, 0.129, 0.059), // #06210F
    warn: Color::srgb(0.961, 0.722, 0.255),      // #F5B841
    danger: Color::srgb(0.973, 0.443, 0.443),    // #F87171
    info: Color::srgb(0.576, 0.773, 0.992),      // #93C5FD
};

/// Tema claro: texto e destaques escurecidos para contraste AA sobre fundo claro.
const LIGHT: Palette = Palette {
    bg: Color::srgb(0.949, 0.961, 0.953),       // #F2F5F3
    surface: Color::srgb(1.0, 1.0, 1.0),        // #FFFFFF
    elevated: Color::srgb(0.910, 0.933, 0.918), // #E8EEEA
    subtle: Color::srgb(0.851, 0.886, 0.863),   // #D9E2DC
    border: Color::srgb(0.792, 0.831, 0.808),   // #CAD4CE
    text: Color::srgb(0.071, 0.102, 0.082),     // #121A15
    muted: Color::srgb(0.306, 0.361, 0.329),    // #4E5C54
    accent: Color::srgb(0.082, 0.502, 0.239),   // #15803D
    on_accent: Color::srgb(1.0, 1.0, 1.0),
    warn: Color::srgb(0.706, 0.325, 0.035),   // #B45309
    danger: Color::srgb(0.725, 0.110, 0.110), // #B91C1C
    info: Color::srgb(0.114, 0.306, 0.847),   // #1D4ED8
};

static LIGHT_THEME: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Tamanho da fonte em % (Configuracoes).
static FONT_PCT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(100);

pub fn set_light(on: bool) {
    LIGHT_THEME.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn is_light() -> bool {
    LIGHT_THEME.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_font_pct(pct: u32) {
    FONT_PCT.store(pct.clamp(80, 140), std::sync::atomic::Ordering::Relaxed);
}

pub fn font_pct() -> u32 {
    FONT_PCT.load(std::sync::atomic::Ordering::Relaxed)
}

fn pal() -> &'static Palette {
    if is_light() { &LIGHT } else { &DARK }
}

macro_rules! token {
    ($($name:ident => $field:ident),* $(,)?) => {
        $(
            #[allow(non_snake_case)]
            pub fn $name() -> Color {
                pal().$field
            }
        )*
    };
}

token!(
    BG => bg,
    SURFACE => surface,
    ELEVATED => elevated,
    SUBTLE => subtle,
    BORDER => border,
    TEXT => text,
    MUTED => muted,
    ACCENT => accent,
    ON_ACCENT => on_accent,
    WARN => warn,
    DANGER => danger,
    INFO => info,
);
pub const PITCH: Color = Color::srgb(0.106, 0.369, 0.200);
pub const PITCH_DARK: Color = Color::srgb(0.090, 0.330, 0.178);
pub const LINE: Color = Color::srgba(1.0, 1.0, 1.0, 0.55);

#[derive(Resource, Clone, Default)]
pub struct Fonts {
    pub regular: Handle<Font>,
    pub bold: Handle<Font>,
    pub display: Handle<Font>,
    /// Titulos e numeros, como no prototipo.
    pub mono: Handle<Font>,
    /// Glifos da barra lateral (Noto Sans Symbols 2).
    pub icons: Handle<Font>,
    /// Story 17.1: escudos e camisas em PNG do pack do save aberto, pelo
    /// nome do clube (sem PNG, o escudo e desenhado com as cores).
    // ponytail: dois clubes de mesmo nome dividem o PNG; chavear por id se
    // um pack real tiver homonimos
    pub escudos: std::collections::BTreeMap<String, Handle<Image>>,
    pub camisas: std::collections::BTreeMap<String, Vec<Handle<Image>>>,
    /// O `pack_id` de onde vieram `escudos` e `camisas`.
    pub pngs_of: Option<String>,
}

/// Estilo do botao: as cores de repouso e de hover.
#[derive(Component, Clone, Copy)]
pub struct BtnStyle {
    pub idle: Color,
    pub hover: Color,
}

/// Atalho de teclado que dispara a `Action` do mesmo botao.
#[derive(Component, Clone, Copy)]
pub struct Hotkey(pub KeyCode);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Secondary,
    Ghost,
    /// Botao pequeno de alternativa; `ChipOn` e o escolhido.
    Chip,
    ChipOn,
    /// Ambar: decisoes pendentes.
    Warn,
}

pub fn hex(s: &str) -> Color {
    Srgba::hex(s.trim_start_matches('#')).map_or(MUTED(), Color::from)
}

/// Luminancia aproximada: escolhe texto claro ou escuro sobre `c`.
pub fn ink_on(c: Color) -> Color {
    let s = c.to_srgba();
    if 0.299 * s.red + 0.587 * s.green + 0.114 * s.blue > 0.6 {
        Color::srgb(0.05, 0.07, 0.06)
    } else {
        Color::WHITE
    }
}

pub fn txt(
    p: &mut ChildSpawnerCommands,
    f: &Handle<Font>,
    size: f32,
    color: Color,
    s: impl Into<String>,
) {
    p.spawn((
        Text::new(s),
        // piso de 12 px: com a escala minima (0,92) nada fica abaixo de 11 px
        TextFont::from(f.clone())
            .with_font_size(FontSize::Px(size.max(MIN_FONT) * font_pct() as f32 / 100.0)),
        TextColor(color),
    ));
}

/// Menor fonte do layout, em px logicos.
pub const MIN_FONT: f32 = 12.0;

pub fn label(p: &mut ChildSpawnerCommands, fonts: &Fonts, s: impl Into<String>) {
    txt(p, &fonts.regular, 15.0, MUTED(), s);
}

pub fn body(p: &mut ChildSpawnerCommands, fonts: &Fonts, s: impl Into<String>) {
    txt(p, &fonts.regular, 17.0, TEXT(), s);
}

pub fn strong(p: &mut ChildSpawnerCommands, fonts: &Fonts, s: impl Into<String>) {
    txt(p, &fonts.bold, 17.0, TEXT(), s);
}

pub fn heading(p: &mut ChildSpawnerCommands, fonts: &Fonts, s: impl Into<String>) {
    txt(p, &fonts.display, 26.0, TEXT(), s);
}

pub fn overline(p: &mut ChildSpawnerCommands, fonts: &Fonts, s: impl Into<String>) {
    txt(p, &fonts.bold, 13.0, ACCENT(), s.into().to_uppercase());
}

/// Botao com acao e, opcional, atalho (mostrado como dica).
pub fn button(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    kind: Kind,
    text: &str,
    action: Action,
    key: Option<(KeyCode, &str)>,
) {
    let (idle, hover, ink, border) = match kind {
        Kind::Primary => (
            ACCENT(),
            Color::srgb(0.45, 0.93, 0.62),
            ON_ACCENT(),
            ACCENT(),
        ),
        Kind::Secondary => (ELEVATED(), SUBTLE(), TEXT(), BORDER()),
        Kind::Ghost => (Color::NONE, ELEVATED(), MUTED(), Color::NONE),
        Kind::Chip => (ELEVATED(), SUBTLE(), TEXT(), BORDER()),
        Kind::ChipOn => (
            ACCENT(),
            Color::srgb(0.45, 0.93, 0.62),
            ON_ACCENT(),
            ACCENT(),
        ),
        Kind::Warn => (
            WARN().with_alpha(0.14),
            WARN().with_alpha(0.26),
            WARN(),
            WARN().with_alpha(0.6),
        ),
    };
    let mut e = p.spawn((
        Node {
            padding: if matches!(kind, Kind::Chip | Kind::ChipOn) {
                UiRect::axes(px(10), px(7))
            } else {
                UiRect::axes(px(18), px(11))
            },
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: px(10),
            ..default()
        },
        BackgroundColor(idle),
        BorderColor::all(border),
        BtnStyle { idle, hover },
        Hovered::default(),
        action,
    ));
    if let Some((code, _)) = key {
        e.insert(Hotkey(code));
    }
    e.with_children(|b| {
        let size = match kind {
            Kind::Primary => 18.0,
            Kind::Chip | Kind::ChipOn => 14.0,
            _ => 16.0,
        };
        // setas como ↑ e ↓ so existem na fonte mono
        let glyph = text.chars().count() == 1 && !text.chars().all(char::is_alphanumeric);
        let font = if glyph { &fonts.mono } else { &fonts.bold };
        txt(b, font, size, ink, text);
        if let Some((_, hint)) = key.filter(|(_, h)| !h.is_empty()) {
            b.spawn((
                Node {
                    padding: UiRect::axes(px(6), px(1)),
                    border_radius: BorderRadius::all(px(5)),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BorderColor::all(ink.with_alpha(0.35)),
            ))
            .with_children(|k| txt(k, &fonts.regular, 12.0, ink.with_alpha(0.8), hint));
        }
    });
}

pub fn card() -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(18)),
            row_gap: px(10),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(14)),
            ..default()
        },
        BackgroundColor(SURFACE()),
        BorderColor::all(BORDER()),
    )
}

/// Linha; no celular quebra em mais linhas em vez de vazar pela direita.
pub fn row(gap: u16) -> Node {
    let phone = crate::screens::PHONE.load(std::sync::atomic::Ordering::Relaxed);
    Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(f32::from(gap)),
        flex_wrap: if phone {
            FlexWrap::Wrap
        } else {
            FlexWrap::NoWrap
        },
        row_gap: px(if phone { f32::from(gap) } else { 0.0 }),
        ..default()
    }
}

pub fn col(gap: u16) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(f32::from(gap)),
        ..default()
    }
}

/// Iniciais do escudo: duas letras; com `n = 3`, mais uma para diferenciar
/// dois clubes de iniciais iguais no mesmo jogo.
pub fn initials(name: &str, n: usize) -> String {
    let words: Vec<&str> = name
        .split_whitespace()
        .filter(|w| w.chars().count() > 2 && w.chars().next().is_some_and(char::is_uppercase))
        .filter(|w| {
            !matches!(
                *w,
                "Esporte" | "Clube" | "Sociedade" | "Associacao" | "Futebol"
            )
        })
        .collect();
    let out: String = match words.as_slice() {
        [] => name
            .chars()
            .filter(|c| !c.is_whitespace())
            .take(n)
            .collect(),
        [w] => w.chars().take(n).collect(),
        [a, b, ..] => {
            let mut s: String = [a, b].iter().filter_map(|w| w.chars().next()).collect();
            if n > 2 {
                s.extend(b.chars().nth(1));
            }
            s
        }
    };
    out.to_uppercase()
}

/// Quantas letras usar nos escudos de `a` e `b` lado a lado.
pub fn letters_for(a: &str, b: &str) -> usize {
    if initials(a, 2) == initials(b, 2) {
        3
    } else {
        2
    }
}

/// Escudo gerado: as duas cores do clube em diagonal, com as iniciais.
pub fn crest(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    name: &str,
    colors: &(String, String),
    size: f32,
) {
    crest_n(p, fonts, name, colors, size, 2);
}

/// [`crest`] com `letters` letras (veja [`letters_for`]).
pub fn crest_n(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    name: &str,
    colors: &(String, String),
    size: f32,
    letters: usize,
) {
    if let Some(img) = fonts.escudos.get(name) {
        p.spawn((
            Node {
                width: px(size),
                height: px(size * 1.12),
                ..default()
            },
            ImageNode::new(img.clone()),
        ));
        return;
    }
    let (a, b) = (hex(&colors.0), hex(&colors.1));
    let initials = initials(name, letters);
    p.spawn((
        Node {
            width: px(size),
            height: px(size * 1.12),
            border_radius: BorderRadius::new(
                px(size * 0.18),
                px(size * 0.18),
                px(size * 0.5),
                px(size * 0.5),
            ),
            border: UiRect::all(px(2)),
            overflow: Overflow::clip(),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(a),
        BorderColor::all(b),
    ))
    .with_children(|c| {
        c.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                bottom: px(0),
                width: Val::Percent(100.0),
                height: Val::Percent(34.0),
                ..default()
            },
            BackgroundColor(b),
        ));
        c.spawn((
            Text::new(initials),
            TextFont::from(fonts.display.clone())
                .with_font_size(FontSize::Px(size * if letters > 2 { 0.3 } else { 0.36 })),
            TextColor(ink_on(a)),
        ));
    });
}

/// Barra horizontal `0..=100`.
pub fn meter(p: &mut ChildSpawnerCommands, value: u8, color: Color) {
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            height: px(8),
            border_radius: BorderRadius::all(px(4)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(SUBTLE()),
    ))
    .with_children(|b| {
        b.spawn((
            Node {
                width: Val::Percent(f32::from(value.min(100))),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(color),
        ));
    });
}

pub fn hover_buttons(mut q: Query<(&Hovered, &BtnStyle, &mut BackgroundColor), Changed<Hovered>>) {
    for (h, s, mut bg) in &mut q {
        bg.0 = if h.get() { s.hover } else { s.idle };
    }
}

/// `MoneyCents` em reais, curto: "R$ 270,9 mil".
pub fn money(cents: i64) -> String {
    money_short(cents, false)
}

/// O dinheiro do feed do mercado, como o motor o escrevia: "R$ 270 mil", sem a
/// casa decimal no "mil" e sem traducao. Igualar ao [`money`] muda o texto
/// visivel, e isso fica para a secao 5 (UI).
pub fn money_feed(cents: i64) -> String {
    money_short(cents, true)
}

/// O formatador de dinheiro unico (o `reais` do motor foi apagado): mesmas
/// faixas e mesmo arredondamento (trunca) nas duas formas.
fn money_short(cents: i64, feed: bool) -> String {
    // o feed nunca tratou o sinal (valores de transferencia sao >= 0)
    if cents < 0 && !feed {
        return format!("-{}", money(cents.saturating_neg()));
    }
    let r = cents / 100;
    if r >= 1_000_000 {
        let (int, dec) = (r / 1_000_000, (r % 1_000_000) / 100_000);
        if feed {
            format!("R$ {int},{dec} mi")
        } else {
            trf!("R$ {},{} mi", int, dec)
        }
    } else if r >= 1_000 {
        let (int, dec) = (r / 1_000, (r % 1_000) / 100);
        if feed {
            format!("R$ {int} mil")
        } else {
            trf!("R$ {},{} mil", int, dec)
        }
    } else {
        format!("R$ {r}")
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn iniciais_repetidas_ganham_terceira_letra() {
        use super::{initials, letters_for};
        assert_eq!(initials("Grêmio Livel", 2), "GL");
        assert_eq!(initials("Clube Para", 2), "PA");
        let n = letters_for("Grêmio Livel", "Galo Lunar");
        assert_eq!(n, 3);
        assert_ne!(initials("Grêmio Livel", n), initials("Galo Lunar", n));
        assert_eq!(letters_for("Grêmio Livel", "União Pera"), 2);
    }

    use super::*;

    #[test]
    fn money_is_short_and_brazilian() {
        assert_eq!(money(27_090_000), "R$ 270,9 mil");
        assert_eq!(money(600_000_000), "R$ 6,0 mi");
        assert_eq!(money(50_000), "R$ 500");
    }

    /// Os casos dos dois formatadores de antes (`ui::money` e o `reais` do
    /// motor), com a saida de cada um.
    #[test]
    fn um_formatador_com_a_saida_dos_dois() {
        for (c, tela, feed) in [
            (0, "R$ 0", "R$ 0"),
            (99_900, "R$ 999", "R$ 999"),
            (100_000, "R$ 1,0 mil", "R$ 1 mil"),
            (27_090_000, "R$ 270,9 mil", "R$ 270 mil"),
            (99_999_999, "R$ 999,9 mil", "R$ 999 mil"),
            (100_000_000, "R$ 1,0 mi", "R$ 1,0 mi"),
            (250_000_000, "R$ 2,5 mi", "R$ 2,5 mi"),
            (600_000_000, "R$ 6,0 mi", "R$ 6,0 mi"),
            (-27_090_000, "-R$ 270,9 mil", "R$ -270900"),
        ] {
            assert_eq!(money(c), tela, "{c}");
            assert_eq!(money_feed(c), feed, "{c}");
        }
    }
}
