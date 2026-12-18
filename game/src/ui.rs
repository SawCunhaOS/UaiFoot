//! Tema (os tokens escuros do prototipo em `Docs/prototipo-telas`) e os widgets de tela.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use crate::Action;

/// Os tokens de cor de um tema. Os nomes seguem os do prototipo
/// (`gerador/ui.py`): `bg` = BG, `surface` = SURF, `elevated` = SURF2,
/// `subtle` = SURF3, `border` = BORDER, `accent` = ACC, `warn` = AMBER,
/// `danger` = RED, `danger_text` = RED_T, `info` = BLUE.
pub struct Palette {
    pub bg: Color,
    pub surface: Color,
    pub elevated: Color,
    pub subtle: Color,
    pub border: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    /// O verde do hover do botao principal (um nivel acima do `accent`).
    pub accent_hover: Color,
    pub on_accent: Color,
    pub warn: Color,
    pub danger: Color,
    /// Vermelho para texto e chips: o `danger` puro da 4,3:1 sobre o fundo
    /// elevado no escuro (P7).
    pub danger_text: Color,
    pub info: Color,
    /// O fundo que escurece a tela atras de um modal.
    pub scrim: Color,
    /// A cor das sombras de elevacao (prototipo: preto a 35% no escuro e a
    /// 10% no claro, "sombras mais leves").
    pub shadow: Color,
}

/// Tema escuro, o padrao (decisao 5 da secao 5.0): os tokens de `gerador/ui.py`.
pub const DARK: Palette = Palette {
    bg: Color::srgb(0.059, 0.082, 0.071),          // #0F1512
    surface: Color::srgb(0.090, 0.125, 0.106),     // #17201B
    elevated: Color::srgb(0.118, 0.165, 0.137),    // #1E2A23
    subtle: Color::srgb(0.145, 0.204, 0.169),      // #25342B
    border: Color::srgb(0.165, 0.220, 0.188),      // #2A3830
    text: Color::srgb(0.910, 0.937, 0.918),        // #E8EFEA
    muted: Color::srgb(0.624, 0.690, 0.647),       // #9FB0A5
    accent: Color::srgb(0.290, 0.871, 0.502),      // #4ADE80
    accent_hover: Color::srgb(0.45, 0.93, 0.62),   // #73ED9E
    on_accent: Color::srgb(0.059, 0.082, 0.071),   // BG sobre o verde, como no prototipo
    warn: Color::srgb(0.961, 0.722, 0.255),        // #F5B841
    danger: Color::srgb(0.973, 0.443, 0.443),      // #F87171
    danger_text: Color::srgb(0.988, 0.647, 0.647), // #FCA5A5 (RED_T do prototipo)
    info: Color::srgb(0.576, 0.773, 0.992),        // #93C5FD
    scrim: Color::srgba(0.0, 0.0, 0.0, 0.6),
    shadow: Color::srgba(0.0, 0.0, 0.0, 0.35),
};

/// Tema claro: o `LIGHT` de `gerador/comps.py` (telas 86 a 89e). Verde, ambar
/// e vermelho escurecem para passar 4,5:1 sobre branco.
pub const LIGHT: Palette = Palette {
    bg: Color::srgb(0.953, 0.965, 0.957),           // #F3F6F4
    surface: Color::srgb(1.0, 1.0, 1.0),            // #FFFFFF
    elevated: Color::srgb(0.933, 0.953, 0.937),     // #EEF3EF
    subtle: Color::srgb(0.886, 0.914, 0.894),       // #E2E9E4
    border: Color::srgb(0.812, 0.851, 0.824),       // #CFD9D2
    text: Color::srgb(0.078, 0.125, 0.102),         // #14201A
    muted: Color::srgb(0.337, 0.400, 0.361),        // #56665C
    accent: Color::srgb(0.082, 0.502, 0.239),       // #15803D
    accent_hover: Color::srgb(0.086, 0.396, 0.204), // #166534
    on_accent: Color::srgb(0.953, 0.965, 0.957),    // BG claro sobre o verde
    warn: Color::srgb(0.706, 0.325, 0.035),         // #B45309
    danger: Color::srgb(0.863, 0.149, 0.149),       // #DC2626
    danger_text: Color::srgb(0.725, 0.110, 0.110),  // #B91C1C
    info: Color::srgb(0.114, 0.306, 0.847),         // #1D4ED8
    scrim: Color::srgba(0.059, 0.082, 0.071, 0.45),
    shadow: Color::srgba(0.0, 0.0, 0.0, 0.10),
};

#[cfg(not(test))]
static LIGHT_THEME: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cfg(test)]
thread_local! {
    /// Nos testes o tema e por thread: cada teste roda na sua, e um teste que
    /// troca o tema nao muda as cores de outro que roda ao mesmo tempo.
    static LIGHT_THEME: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Tamanho da fonte em % (Configuracoes).
static FONT_PCT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(100);

/// Troca o tema em tempo de execucao: os tokens passam a devolver as cores do
/// claro (`true`) ou do escuro. Quem chama marca o `Game` sujo para a tela ser
/// montada de novo com as cores novas.
pub fn set_light(on: bool) {
    #[cfg(not(test))]
    LIGHT_THEME.store(on, std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    LIGHT_THEME.set(on);
}

/// O tema claro esta em uso.
pub fn is_light() -> bool {
    #[cfg(not(test))]
    return LIGHT_THEME.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    return LIGHT_THEME.get();
}

pub fn set_font_pct(pct: u32) {
    FONT_PCT.store(pct.clamp(80, 140), std::sync::atomic::Ordering::Relaxed);
}

pub fn font_pct() -> u32 {
    FONT_PCT.load(std::sync::atomic::Ordering::Relaxed)
}

/// A paleta do tema em uso.
pub fn pal() -> &'static Palette {
    if is_light() { &LIGHT } else { &DARK }
}

macro_rules! token {
    ($($name:ident => $field:ident),* $(,)?) => {
        $(
            #[expect(non_snake_case, reason = "o token tem o nome da constante que substituiu (ACCENT, MUTED)")]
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
    ACCENT_HOVER => accent_hover,
    ON_ACCENT => on_accent,
    WARN => warn,
    DANGER => danger,
    DANGER_TEXT => danger_text,
    INFO => info,
    SCRIM => scrim,
);

/// Os tres niveis de elevacao (fase 4 da secao 5.2), com a sombra do tema:
/// 1 = cartao em destaque (proximo jogo, item ativo), 2 = flutuante sobre a
/// tela (dica, popover, toast, folha), 3 = modal. Nivel 0 nao tem sombra.
pub fn elevation(level: u8) -> BoxShadow {
    let (y, blur) = match level {
        0 => return BoxShadow::default(),
        1 => (2.0, 6.0),
        2 => (6.0, 14.0),
        _ => (10.0, 30.0),
    };
    BoxShadow::new(pal().shadow, px(0), px(y), px(0), px(blur))
}

/// A versão do jogo no título e na barra lateral: a do `game/Cargo.toml`,
/// que o release-please atualiza. Texto puro, sem formatação decimal
/// (um "1.0" fixo aparecia como "1,0" e não acompanhava a release).
pub const VERSAO: &str = env!("CARGO_PKG_VERSION");

/// Gramado, faixa clara e linhas do campo (`PITCH`, `STRIPE` e `LINE` de
/// `gerador/comps.py`): iguais nos dois temas.
pub const PITCH: Color = Color::srgb(0.165, 0.388, 0.220);
pub const PITCH_STRIPE: Color = Color::srgb(0.176, 0.420, 0.235);
pub const LINE: Color = Color::srgba(1.0, 1.0, 1.0, 0.35);
/// Goleiro no campo: cinza-claro (`#d1d5db`, `GK` de `comps.py`) com contorno
/// duplo na cor do time (P3); o amarelo confundia com o cartao.
pub const KEEPER: Color = Color::srgb(0.820, 0.835, 0.859);
/// Tinta escura sobre o gramado, as camisas e o goleiro (`BG` escuro do
/// prototipo): o campo e verde nos dois temas, entao ela nao muda.
pub const INK: Color = Color::srgb(0.059, 0.082, 0.071);
/// Tinta clara sobre o gramado e as camisas escuras.
pub const ON_PITCH: Color = Color::WHITE;
/// O cartao amarelo no canto do disco ao vivo.
pub const CARD_YELLOW: Color = Color::srgb(1.0, 0.85, 0.1);
/// A bola do campo ao vivo e o contorno dela.
pub const BALL: Color = Color::WHITE;
pub const BALL_EDGE: Color = Color::srgb(0.1, 0.1, 0.1);
/// As cores do escudo de um clube sem cores conhecidas (`#rrggbb`).
pub const CLUB_FALLBACK: (&str, &str) = ("#556b5e", "#e8efea");
/// A paleta das cores de clube no editor de packs (dado, nao tema).
pub const CLUB_PALETTE: [&str; 12] = [
    "#ffffff", "#111111", "#dc2626", "#ea580c", "#eab308", "#16a34a", "#0d9488", "#2563eb",
    "#1e3a8a", "#6d28d9", "#db2777", "#78350f",
];
/// As cores do selo das marcas de patrocinio (prancha 04b), uma por marca.
pub const BRAND_COLORS: [&str; 6] = [
    "#7c3aed", "#0891b2", "#ea580c", "#16a34a", "#db2777", "#2563eb",
];

#[derive(Resource, Default)]
pub struct Fonts {
    pub regular: Handle<Font>,
    pub bold: Handle<Font>,
    pub display: Handle<Font>,
    /// Titulos e numeros, como no prototipo.
    pub mono: Handle<Font>,
    /// G4 (C1): os icones da interface, de `assets/icons` (rasterizados dos
    /// `ICONS` do prototipo), pelo nome do arquivo sem `.png`.
    pub nav_icons: std::collections::BTreeMap<&'static str, Handle<Image>>,
    /// Story 17.1: escudos e camisas em PNG do pack do save aberto, pelo
    /// nome do clube, lidos sob demanda (fase 0d; sem PNG, o escudo e
    /// desenhado com as cores).
    pub imagens: crate::imagens::Imagens,
    /// Camisa do campo da Tatica, branca para tingir com a cor do time, e o
    /// contorno dela (`game/assets/campo/`).
    pub shirt: Handle<Image>,
    pub shirt_line: Handle<Image>,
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
    /// Vermelho: a acao que perde algo nas confirmacoes (telas 70 a 73b).
    Danger,
}

pub fn hex(s: &str) -> Color {
    Srgba::hex(s.trim_start_matches('#')).map_or(MUTED(), Color::from)
}

/// Contraste minimo de um elemento grafico contra o fundo (WCAG 2.x, 1.4.11):
/// a camisa e o disco contra o gramado.
pub const MIN_GRAPHIC_CONTRAST: f32 = 3.0;

/// Razao de contraste WCAG 2.x entre duas cores opacas, de 1 a 21.
pub fn contrast(a: Color, b: Color) -> f32 {
    let lum = |c: Color| {
        let l = c.to_linear();
        0.2126 * l.red + 0.7152 * l.green + 0.0722 * l.blue
    };
    let (la, lb) = (lum(a), lum(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Contraste minimo de texto grande (24 px ou mais) contra o fundo (WCAG 2.x,
/// 1.4.3): o titulo do alerta de gol na cor do clube.
pub const MIN_LARGE_TEXT_CONTRAST: f32 = 3.0;

/// A cor do clube (`cores`: primaria e secundaria em `#rrggbb`) legivel como
/// texto grande sobre `fundo`: a primaria, senao a secundaria, senao o
/// [`TEXT`]. Um clube de azul-marinho deixava o "GOL do ..." quase invisivel
/// no cartao escuro (14D).
pub fn club_ink(cores: &(String, String), fundo: Color) -> Color {
    [&cores.0, &cores.1]
        .into_iter()
        .map(|c| hex(c))
        .find(|&c| contrast(c, fundo) >= MIN_LARGE_TEXT_CONTRAST)
        .unwrap_or_else(TEXT)
}

/// O [`PITCH`] em `#rrggbb`, para a regra de cores do motor.
pub const PITCH_HEX: &str = "#2a6338";

/// A camisa se perde no gramado: contraste abaixo de
/// [`MIN_GRAPHIC_CONTRAST`] e a mesma cor para a regra do pre-jogo
/// ([`uaifoot_core::match_sim::live::distancia_camisas`]). Azul ou vermelho
/// tem pouco contraste de luminancia com o verde, mas o matiz os separa; o
/// contorno de [`edge_on_grass`] da o 3:1.
pub fn lost_on_grass(shirt: &str) -> bool {
    use uaifoot_core::match_sim::live::{DISTANCIA_CAMISAS, distancia_camisas};
    contrast(hex(shirt), PITCH) < MIN_GRAPHIC_CONTRAST
        && distancia_camisas(shirt, PITCH_HEX) < DISTANCIA_CAMISAS
}

/// A camisa que o time veste no gramado: a primeira de `options` (`#rrggbb`;
/// a camisa da vez, depois a cor secundaria e as camisas reserva do pack)
/// que nao se perde no gramado ([`lost_on_grass`]) nem se confunde com
/// `avoid`, a camisa do adversario (a regra do pre-jogo,
/// [`uaifoot_core::match_sim::live::camisa_distinta`]). Sem nenhuma assim,
/// fica a primeira, e o contorno claro a separa do gramado.
pub fn shirt_on_grass(options: &[String], avoid: Option<&str>) -> Color {
    pick_shirt(options, avoid).map_or(MUTED(), |o| hex(o))
}

/// Como [`shirt_on_grass`], devolvendo a cor escolhida em `#rrggbb` (para o
/// outro time evitar); `None` so sem opcoes.
pub fn pick_shirt<'a>(options: &'a [String], avoid: Option<&str>) -> Option<&'a String> {
    use uaifoot_core::match_sim::live::{DISTANCIA_CAMISAS, distancia_camisas};
    options
        .iter()
        .find(|o| {
            !lost_on_grass(o) && avoid.is_none_or(|a| distancia_camisas(o, a) >= DISTANCIA_CAMISAS)
        })
        .or(options.first())
}

/// O contorno da camisa ou do disco: o do prototipo (claro no escuro, escuro
/// no claro) quando o recheio ja tem 3:1 com o gramado; senao branco, que
/// tem 7:1 e da sozinho o contraste do elemento (WCAG 1.4.11).
pub fn edge_on_grass(fill: Color) -> Color {
    if contrast(fill, PITCH) >= MIN_GRAPHIC_CONTRAST {
        ink_on(fill)
    } else {
        ON_PITCH
    }
}

/// Luminancia aproximada: escolhe texto claro ou escuro sobre `c`.
pub fn ink_on(c: Color) -> Color {
    let s = c.to_srgba();
    if 0.299 * s.red + 0.587 * s.green + 0.114 * s.blue > 0.6 {
        INK
    } else {
        ON_PITCH
    }
}

pub fn txt(
    p: &mut ChildSpawnerCommands,
    f: &Handle<Font>,
    size: f32,
    color: Color,
    s: impl Into<String>,
) {
    // D1: texto nunca tem alfa, e o vermelho de texto e o `DANGER_TEXT`
    // (aqui, e nao em cada tela, para valer em todas)
    let color = if color == DANGER() {
        DANGER_TEXT()
    } else {
        color.with_alpha(1.0)
    };
    p.spawn((
        Text::new(s),
        // piso de 12 px: com a escala minima (0,92) nada fica abaixo de 11 px
        TextFont::from(f.clone())
            .with_font_size(FontSize::Px(size.max(MIN_FONT) * font_pct() as f32 / 100.0)),
        TextColor(color),
    ));
}

/// O texto de um link (fase 5: "links com cara de link"): o [`txt`] com o
/// sublinhado em `MUTED`, para o nome clicavel nao parecer texto comum.
pub fn link_label(p: &mut ChildSpawnerCommands, f: &Handle<Font>, size: f32, s: impl Into<String>) {
    p.spawn((
        Text::new(s),
        TextFont::from(f.clone())
            .with_font_size(FontSize::Px(size.max(MIN_FONT) * font_pct() as f32 / 100.0)),
        TextColor(TEXT()),
        bevy::text::Underline,
        bevy::text::UnderlineColor(MUTED()),
    ));
}

/// Menor fonte do layout, em px logicos.
pub const MIN_FONT: f32 = 12.0;

// Tokens de densidade (E2 de `Docs/revisao-ui-ux-2026-12-16.md`, os tamanhos
// do prototipo): rotulo 13, corpo 14, titulo 22, sobrelinha 11. O
// `font_pct` das Configuracoes continua multiplicando todos.

pub fn label(p: &mut ChildSpawnerCommands, fonts: &Fonts, s: impl Into<String>) {
    txt(p, &fonts.regular, 13.0, MUTED(), s);
}

pub fn body(p: &mut ChildSpawnerCommands, fonts: &Fonts, s: impl Into<String>) {
    txt(p, &fonts.regular, 14.0, TEXT(), s);
}

pub fn strong(p: &mut ChildSpawnerCommands, fonts: &Fonts, s: impl Into<String>) {
    txt(p, &fonts.bold, 14.0, TEXT(), s);
}

pub fn heading(p: &mut ChildSpawnerCommands, fonts: &Fonts, s: impl Into<String>) {
    txt(p, &fonts.display, 22.0, TEXT(), s);
}

pub fn overline(p: &mut ChildSpawnerCommands, fonts: &Fonts, s: impl Into<String>) {
    txt(p, &fonts.bold, 11.0, ACCENT(), s.into().to_uppercase());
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
    let (idle, hover, ink, border) = kind_colors(kind);
    let mut e = p.spawn((
        button_node(kind),
        BackgroundColor(idle),
        BorderColor::all(border),
        BtnStyle { idle, hover },
        Hovered::default(),
        action,
    ));
    if let Some((code, _)) = key {
        e.insert(Hotkey(code));
    }
    e.with_children(|b| button_label(b, fonts, kind, ink, text, key.map(|k| k.1)));
}

/// Botao que so mostra a dica da tecla, sem registrar o atalho: para quando
/// a mesma tecla ja vale em outro no da tela (FU3, menu "⋯" do placar).
pub fn button_hint(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    kind: Kind,
    text: &str,
    action: Action,
    hint: &str,
) {
    let (idle, hover, ink, border) = kind_colors(kind);
    p.spawn((
        button_node(kind),
        BackgroundColor(idle),
        BorderColor::all(border),
        BtnStyle { idle, hover },
        Hovered::default(),
        action,
    ))
    .with_children(|b| button_label(b, fonts, kind, ink, text, Some(hint)));
}

/// O estado "desabilitado com motivo" (D3, prancha 40): o botao aparece a 40%,
/// nao responde a clique nem a atalho, e mostra `why` numa dica ao passar o
/// mouse ou ao receber o foco do teclado. `why` e o titulo da dica e
/// `detail`, opcional, a linha de baixo.
///
/// Uso: no lugar de esconder um botao que nao vale agora, por exemplo
/// `button_off(p, f, Kind::Primary, "Apito inicial", Some("Espaço"),
/// "Escalação inválida", "Velres está lesionado entre os titulares")`.
pub fn button_off(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    kind: Kind,
    text: &str,
    hint: Option<&str>,
    why: &str,
    detail: &str,
) {
    let (idle, _, ink, border) = kind_colors(kind);
    let off = |c: Color| c.with_alpha(c.alpha() * DISABLED_ALPHA);
    let mut e = p.spawn((
        button_node(kind),
        BackgroundColor(off(idle)),
        BorderColor::all(off(border)),
        Hovered::default(),
        Disabled,
        // `Noop`: o foco do teclado chega nele (para ler a dica), mas Enter nao faz nada
        Action::Noop,
    ));
    e.with_children(|b| {
        button_label(b, fonts, kind, off(ink), text, hint);
        tip_node(b, fonts, why, detail);
    });
}

/// Opacidade do botao desabilitado (prancha 40: 40%).
const DISABLED_ALPHA: f32 = 0.4;

/// Marca um botao desabilitado: sem hover, sem cursor de mao, sem atalho.
#[derive(Component)]
pub struct Disabled;

/// A dica (tooltip) de um no: escondida ate o pai receber hover ou foco.
#[derive(Component)]
pub struct Tip;

/// Poe uma dica com `why` (e `detail`, se nao vazio) num no qualquer, que
/// precisa ter `Hovered` para ela aparecer. Fica abaixo do no, por cima do
/// resto da tela.
pub fn tip_node(p: &mut ChildSpawnerCommands, fonts: &Fonts, why: &str, detail: &str) {
    p.spawn((
        Tip,
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            top: Val::Percent(100.0),
            left: px(0),
            margin: UiRect::top(px(6)),
            min_width: px(220),
            padding: UiRect::axes(px(10), px(7)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(7)),
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            ..default()
        },
        BackgroundColor(SUBTLE()),
        BorderColor::all(BORDER()),
        elevation(2),
        GlobalZIndex(30),
        // a dica nao rouba o hover do botao
        Pickable::IGNORE,
    ))
    .with_children(|t| {
        txt(t, &fonts.bold, 13.0, TEXT(), why);
        if !detail.is_empty() {
            txt(t, &fonts.regular, 12.0, MUTED(), detail);
        }
    });
}

/// `(repouso, hover, tinta, borda)` de cada tipo de botao.
fn kind_colors(kind: Kind) -> (Color, Color, Color, Color) {
    match kind {
        Kind::Primary | Kind::ChipOn => (ACCENT(), ACCENT_HOVER(), ON_ACCENT(), ACCENT()),
        Kind::Secondary | Kind::Chip => (ELEVATED(), SUBTLE(), TEXT(), BORDER()),
        // prototipo: o fantasma tem a borda `BORDER`
        Kind::Ghost => (Color::NONE, ELEVATED(), MUTED(), BORDER()),
        Kind::Warn => (
            WARN().with_alpha(0.14),
            WARN().with_alpha(0.26),
            WARN(),
            WARN().with_alpha(0.6),
        ),
        Kind::Danger => (
            DANGER().with_alpha(0.16),
            DANGER().with_alpha(0.3),
            DANGER_TEXT(),
            DANGER().with_alpha(0.7),
        ),
    }
}

fn button_node(kind: Kind) -> Node {
    Node {
        // prototipo: botao de 34 px de altura e 14 de lado; chip 8x5
        padding: if matches!(kind, Kind::Chip | Kind::ChipOn) {
            UiRect::axes(px(8), px(5))
        } else {
            UiRect::axes(px(14), px(8))
        },
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(7)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        column_gap: px(10),
        ..default()
    }
}

/// O texto do botao e a tecla do atalho numa caixinha.
fn button_label(
    b: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    kind: Kind,
    ink: Color,
    text: &str,
    hint: Option<&str>,
) {
    let size = match kind {
        Kind::Primary => 14.0,
        Kind::Chip | Kind::ChipOn => 12.0,
        _ => 13.0,
    };
    // o "⋯" nao existe nas fontes do jogo: tres pontos medios desenham o mesmo
    let text = if text == "⋯" { "···" } else { text };
    // setas como ↑ e ↓ so existem na fonte mono
    let glyph = text.chars().count() == 1 && !text.chars().all(char::is_alphanumeric);
    let font = if glyph { &fonts.mono } else { &fonts.bold };
    txt(b, font, size, ink, text);
    if let Some(hint) = hint.filter(|h| !h.is_empty()) {
        b.spawn((
            Node {
                padding: UiRect::axes(px(6), px(1)),
                border_radius: BorderRadius::all(px(5)),
                border: UiRect::all(px(1)),
                ..default()
            },
            BorderColor::all(ink.with_alpha(0.35 * ink.alpha())),
        ))
        .with_children(|k| txt(k, &fonts.regular, 12.0, ink, hint));
    }
}

/// Os icones de `assets/icons` que o jogo carrega no inicio.
pub const ICONS: [&str; 22] = [
    "check",
    "inicio",
    "caixa",
    "calendario",
    "elenco",
    "tatica",
    "partidas",
    "treinos",
    "financas",
    "meu-clube",
    "contratacoes",
    "clubes",
    "feed",
    "competicoes",
    "tecnicos",
    "selecao",
    "carreira",
    "saves",
    "configuracoes",
    "sair",
    "mais",
    "buscar",
];

/// O estado vazio padrao (E27, tela 44): circulo com o icone, titulo, texto e,
/// se houver, a chamada para a acao. Centrado, ocupa a sobra do pai.
/// `cta`: rotulo, acao e atalho do botao principal.
pub fn empty_state(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    icon_name: &str,
    title: &str,
    text: &str,
    cta: Option<(&str, Action, Option<(KeyCode, &str)>)>,
) {
    p.spawn(Node {
        width: Val::Percent(100.0),
        flex_grow: 1.0,
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        padding: UiRect::axes(px(24), px(48)),
        row_gap: px(12),
        ..default()
    })
    .with_children(|p| {
        p.spawn((
            Node {
                width: px(72),
                height: px(72),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(36)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                margin: UiRect::bottom(px(4)),
                ..default()
            },
            BackgroundColor(ACCENT().with_alpha(0.12)),
            BorderColor::all(ACCENT().with_alpha(0.4)),
        ))
        .with_children(|p| icon(p, fonts, icon_name, ACCENT(), 28.0));
        txt(p, &fonts.bold, 18.0, TEXT(), title.to_owned());
        txt(p, &fonts.regular, 14.0, MUTED(), text.to_owned());
        if let Some((label, action, key)) = cta {
            p.spawn(Node {
                margin: UiRect::top(px(6)),
                ..default()
            })
            .with_children(|p| button(p, fonts, Kind::Primary, label, action, key));
        }
    });
}

/// Um icone da interface (branco no PNG) pintado com `color`, `size` px de lado.
pub fn icon(p: &mut ChildSpawnerCommands, fonts: &Fonts, name: &str, color: Color, size: f32) {
    let Some(h) = fonts.nav_icons.get(name) else {
        return;
    };
    p.spawn((
        Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.0,
            ..default()
        },
        ImageNode::new(h.clone()).with_color(color),
    ));
}

/// A tecla de um atalho numa caixinha de borda (prototipo: `kbd`).
pub fn kbd(p: &mut ChildSpawnerCommands, fonts: &Fonts, key: &str) {
    p.spawn((
        Node {
            padding: UiRect::axes(px(5), px(1)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(4)),
            ..default()
        },
        BorderColor::all(BORDER()),
    ))
    .with_children(|k| txt(k, &fonts.bold, 11.0, MUTED(), key));
}

pub fn card() -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(14)),
            row_gap: px(10),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
        BackgroundColor(SURFACE()),
        BorderColor::all(BORDER()),
    )
}

/// Linha; no celular quebra em mais linhas em vez de vazar pela direita
/// (item 22: nada cortado). A linha de tabela ou de jogador, que nao pode
/// partir a etiqueta do nome (E7), usa [`line`].
pub fn row(gap: u16) -> Node {
    let phone = crate::screens::phone();
    Node {
        flex_wrap: if phone {
            FlexWrap::Wrap
        } else {
            FlexWrap::NoWrap
        },
        row_gap: px(if phone { f32::from(gap) } else { 0.0 }),
        ..line(gap)
    }
}

/// Linha que nunca quebra, em nenhum tamanho (E7): linhas de tabela e de
/// jogador. O que nao couber precisa encolher (texto) ou rolar.
pub fn line(gap: u16) -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(f32::from(gap)),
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

/// Escudo do clube: o PNG do pack do clube `club` (pelo id, não pelo nome:
/// homônimos têm escudos próprios), se já foi lido; senão o gerado, as duas
/// cores do clube em diagonal, com as iniciais.
pub fn crest(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    name: &str,
    club: Option<u32>,
    colors: &(String, String),
    size: f32,
) {
    crest_n(p, fonts, name, club, colors, size, 2);
}

/// [`crest`] com `letters` letras (veja [`letters_for`]).
pub fn crest_n(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    name: &str,
    club: Option<u32>,
    colors: &(String, String),
    size: f32,
    letters: usize,
) {
    if let Some(img) = club.and_then(|id| fonts.imagens.escudo(id)) {
        p.spawn((
            Node {
                width: px(size),
                height: px(size * 1.12),
                ..default()
            },
            ImageNode::new(img),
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

/// Frente BF: o tipo de taca do trofeu padrao, desenhado quando o pack nao
/// traz a taca da competicao.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taca {
    Liga,
    Copa,
    Continental,
    Estadual,
}

impl Taca {
    /// Liga dourada, copa prateada, continental azul, estadual verde.
    fn cor(self) -> Color {
        match self {
            Taca::Liga => WARN(),
            Taca::Copa => MUTED(),
            Taca::Continental => INFO(),
            Taca::Estadual => ACCENT(),
        }
    }
}

/// Frente BF: a taca da competicao `comp`, o PNG do pack se ja foi lido
/// (sob demanda, como os escudos); senao o trofeu padrao: o icone de
/// competicoes num circulo na cor do tipo (prototipo, tela 45).
pub fn trophy(p: &mut ChildSpawnerCommands, fonts: &Fonts, comp: u32, kind: Taca, size: f32) {
    if let Some(img) = fonts.imagens.trofeu(comp) {
        p.spawn((
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.0,
                ..default()
            },
            ImageNode::new(img),
        ));
        return;
    }
    let cor = kind.cor();
    p.spawn((
        Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.0,
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(size / 2.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(cor.with_alpha(0.16)),
        BorderColor::all(cor.with_alpha(0.6)),
    ))
    .with_children(|c| icon(c, fonts, "competicoes", cor, size * 0.5));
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

/// Os estados de hover e pressionado dos botoes (D3, prancha 40): o hover sobe
/// o fundo um nivel; com o botao do mouse apertado em cima, o fundo desce um
/// nivel e o botao desce 1 px.
pub fn button_states(
    mouse: Res<ButtonInput<MouseButton>>,
    mut q: Query<(Ref<Hovered>, &BtnStyle, &mut BackgroundColor, &mut Node)>,
) {
    let mouse_changed =
        mouse.just_pressed(MouseButton::Left) || mouse.just_released(MouseButton::Left);
    let down = mouse.pressed(MouseButton::Left);
    for (h, s, mut bg, mut node) in &mut q {
        if !mouse_changed && !h.is_changed() {
            continue;
        }
        let pressed = h.get() && down;
        bg.0 = match (h.get(), pressed) {
            (_, true) => pressed_color(s.idle),
            (true, false) => s.hover,
            _ => s.idle,
        };
        let top = if pressed { px(1) } else { Val::Auto };
        if node.top != top {
            node.top = top;
        }
    }
}

/// O fundo do pressionado: um nivel abaixo do repouso. O botao sem fundo
/// (fantasma) ganha o fundo da superficie.
fn pressed_color(idle: Color) -> Color {
    use bevy::color::Luminance;
    if idle.alpha() == 0.0 {
        SURFACE()
    } else {
        idle.darker(0.06)
    }
}

/// O fundo das linhas pares de uma tabela (prototipo: `zebra`, branco a 2,5%
/// sobre o cartao; no claro, o texto escuro na mesma medida). A mistura e
/// feita aqui, em sRGB, e sai opaca: o Bevy mistura o alfa em espaco linear,
/// e 3% de branco ali clareava a linha como se fossem ~15%.
pub fn zebra() -> Color {
    let (a, b) = (SURFACE().to_srgba(), TEXT().to_srgba());
    let mix = |x: f32, y: f32| x + (y - x) * 0.035;
    Color::from(Srgba::rgb(
        mix(a.red, b.red),
        mix(a.green, b.green),
        mix(a.blue, b.blue),
    ))
}

/// Linha de tabela com hover (fase 4 da secao 5.2): o fundo sobe para o
/// `ELEVATED` com o ponteiro em cima e volta ao de repouso, sem cursor de
/// mao (a linha em si nao e um botao).
#[derive(Component, Clone, Copy)]
pub struct RowHover(pub Color);

/// Aplica o hover das [`RowHover`].
pub fn row_hover(mut q: Query<(Ref<Hovered>, &RowHover, &mut BackgroundColor)>) {
    for (h, r, mut bg) in &mut q {
        if h.is_changed() {
            bg.0 = if h.get() { ELEVATED() } else { r.0 };
        }
    }
}

/// Cursor de mao sobre o que e clicavel (D3); seta no resto e nos
/// desabilitados; espera enquanto o jogo trabalha numa thread ou avanca
/// (frente J).
pub fn hand_cursor(
    mut commands: Commands,
    game: Res<crate::Game>,
    hovered: Query<&Hovered, (With<BtnStyle>, Without<Disabled>)>,
    windows: Query<(Entity, Option<&bevy::window::CursorIcon>), With<bevy::window::PrimaryWindow>>,
) {
    use bevy::window::{CursorIcon, SystemCursorIcon};
    let Ok((win, now)) = windows.single() else {
        return;
    };
    let want: CursorIcon = if game.ocupado() || game.auto {
        SystemCursorIcon::Progress.into()
    } else if hovered.iter().any(Hovered::get) {
        SystemCursorIcon::Pointer.into()
    } else {
        SystemCursorIcon::Default.into()
    };
    if now != Some(&want) {
        commands.entity(win).insert(want);
    }
}

/// Mostra a dica do no com hover ou com o foco do teclado (o foco e o
/// `Outline` que `focus_nav` poe).
pub fn show_tips(
    owners: Query<(&Hovered, Has<Outline>, &Children)>,
    mut tips: Query<&mut Node, With<Tip>>,
) {
    for (h, focus, kids) in &owners {
        let display = if h.get() || focus {
            Display::Flex
        } else {
            Display::None
        };
        for k in kids.iter() {
            if let Ok(mut n) = tips.get_mut(k)
                && n.display != display
            {
                n.display = display;
            }
        }
    }
}

/// A barra de rolagem visivel de uma area rolavel (D2): trilho de 6 px a
/// direita, com o polegar do tamanho da parte a vista.
#[derive(Component)]
pub struct ScrollBar;

/// O polegar da [`ScrollBar`].
#[derive(Component)]
pub struct ScrollThumb;

/// O degrade de 24 px na borda de baixo, enquanto ha mais conteudo abaixo (D2).
#[derive(Component)]
pub struct ScrollFade;

/// Largura do trilho da rolagem (prototipo: `scroll_wrap`, 6 px).
const SCROLL_W: f32 = 6.0;
/// Altura do degrade da borda (prototipo: 24 px).
const FADE_H: f32 = 24.0;

/// Toda area com `Scrollable` ganha a barra e o degrade sem mexer nas telas:
/// eles nascem como filhos absolutos e acompanham a rolagem (o Bevy desloca
/// os filhos pela `ScrollPosition`, entao o topo deles soma a rolagem).
pub fn scrollbars(
    mut commands: Commands,
    added: Query<Entity, Added<crate::screens::Scrollable>>,
    areas: Query<(&ComputedNode, &ScrollPosition, &Children), With<crate::screens::Scrollable>>,
    mut bars: Query<(&mut Node, &Children), (With<ScrollBar>, Without<ScrollFade>)>,
    mut thumbs: Query<&mut Node, (With<ScrollThumb>, Without<ScrollBar>, Without<ScrollFade>)>,
    mut fades: Query<&mut Node, (With<ScrollFade>, Without<ScrollBar>)>,
) {
    for e in &added {
        commands.entity(e).with_children(|p| {
            p.spawn((
                ScrollBar,
                Node {
                    display: Display::None,
                    position_type: PositionType::Absolute,
                    width: px(SCROLL_W),
                    border_radius: BorderRadius::all(px(SCROLL_W / 2.0)),
                    ..default()
                },
                BackgroundColor(SUBTLE()),
                GlobalZIndex(5),
                Pickable::IGNORE,
            ))
            .with_children(|t| {
                t.spawn((
                    ScrollThumb,
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.0),
                        border_radius: BorderRadius::all(px(SCROLL_W / 2.0)),
                        ..default()
                    },
                    BackgroundColor(MUTED()),
                ));
            });
            p.spawn((
                ScrollFade,
                Node {
                    display: Display::None,
                    position_type: PositionType::Absolute,
                    left: px(0),
                    height: px(FADE_H),
                    ..default()
                },
                bevy::ui::BackgroundGradient::from(bevy::ui::LinearGradient::to_bottom(vec![
                    bevy::ui::ColorStop::new(BG().with_alpha(0.0), Val::Percent(0.0)),
                    bevy::ui::ColorStop::new(BG(), Val::Percent(100.0)),
                ])),
                GlobalZIndex(4),
                Pickable::IGNORE,
            ));
        });
    }
    for (node, scroll, kids) in &areas {
        let k = node.inverse_scale_factor();
        let view = node.size().y * k;
        // `right` num filho absoluto de area rolavel conta da largura do
        // conteudo, nao da vista: a posicao sai da largura visivel
        let width = node.size().x * k;
        let content = node.content_size().y * k;
        let over = content - view;
        let show = over > 1.0;
        for kid in kids.iter() {
            if let Ok((mut bar, thumb_kids)) = bars.get_mut(kid) {
                bar.display = if show { Display::Flex } else { Display::None };
                if !show {
                    continue;
                }
                // o trilho ocupa a altura visivel, com 4 px de folga em cima e embaixo
                bar.top = px(scroll.y + 4.0);
                bar.left = px(scroll.x + width - SCROLL_W - 2.0);
                bar.height = px((view - 8.0).max(0.0));
                let frac = (view / content).clamp(0.12, 1.0);
                let pos = (scroll.y / over).clamp(0.0, 1.0) * (1.0 - frac);
                for t in thumb_kids.iter() {
                    if let Ok(mut n) = thumbs.get_mut(t) {
                        n.height = Val::Percent(frac * 100.0);
                        n.top = Val::Percent(pos * 100.0);
                    }
                }
            } else if let Ok(mut fade) = fades.get_mut(kid) {
                let more = show && scroll.y < over - 1.0;
                fade.display = if more { Display::Flex } else { Display::None };
                fade.top = px(scroll.y + view - FADE_H);
                fade.left = px(scroll.x);
                fade.width = px((width - SCROLL_W - 4.0).max(0.0));
            }
        }
    }
}

/// N7 da 14D: o degrade da borda direita de uma faixa que rola de lado
/// ([`crate::screens::ScrollX`]), enquanto ha mais a direita; o mesmo aviso
/// do [`ScrollFade`] vertical.
#[derive(Component)]
pub struct ScrollXFade;

/// Largura do degrade da faixa que rola de lado (como o [`FADE_H`]).
const FADE_W: f32 = 24.0;

/// Toda faixa [`crate::screens::ScrollX`] ganha o [`ScrollXFade`] como filho
/// absoluto. O degrade vai para a cor do fundo de quem esta atras (o cartao
/// da tabela, a barra do ao vivo), achada subindo pelos pais.
pub fn scroll_x_fades(
    mut commands: Commands,
    added: Query<Entity, Added<crate::screens::ScrollX>>,
    parents: Query<&ChildOf>,
    colors: Query<&BackgroundColor>,
    strips: Query<(&ComputedNode, &ScrollPosition, &Children), With<crate::screens::ScrollX>>,
    mut fades: Query<&mut Node, With<ScrollXFade>>,
) {
    for e in &added {
        let mut back = BG();
        let mut cur = Some(e);
        while let Some(x) = cur {
            if let Ok(c) = colors.get(x)
                && c.0.alpha() > 0.99
            {
                back = c.0;
                break;
            }
            cur = parents.get(x).ok().map(ChildOf::parent);
        }
        commands.entity(e).with_children(|p| {
            p.spawn((
                ScrollXFade,
                Node {
                    display: Display::None,
                    position_type: PositionType::Absolute,
                    top: px(0),
                    bottom: px(0),
                    width: px(FADE_W),
                    ..default()
                },
                bevy::ui::BackgroundGradient::from(bevy::ui::LinearGradient::to_right(vec![
                    bevy::ui::ColorStop::new(back.with_alpha(0.0), Val::Percent(0.0)),
                    bevy::ui::ColorStop::new(back, Val::Percent(100.0)),
                ])),
                GlobalZIndex(4),
                Pickable::IGNORE,
            ));
        });
    }
    for (node, scroll, kids) in &strips {
        let k = node.inverse_scale_factor();
        let view = node.size().x * k;
        let over = node.content_size().x * k - view;
        // como no vertical: o filho absoluto anda com a rolagem
        let more = over > 1.0 && scroll.x < over - 1.0;
        for kid in kids.iter() {
            if let Ok(mut fade) = fades.get_mut(kid) {
                fade.display = if more { Display::Flex } else { Display::None };
                fade.left = px(scroll.x + view - FADE_W);
            }
        }
    }
}

/// Celular (decisao 7 da secao 5.0, telas 2xx): todo dialogo centrado vira a
/// folha que sobe de baixo, com a alca no topo, cantos de baixo retos e as
/// acoes do pe em largura total, a principal em cima. Vale para toda camada
/// [`crate::screens::Modal`] centrada, sem mexer nas telas; no compacto e no
/// desktop o dialogo continua modal no centro.
pub fn phone_sheets(
    mut commands: Commands,
    added: Query<(Entity, &Children), Added<crate::screens::Modal>>,
    mut nodes: Query<&mut Node>,
    kids: Query<&Children>,
    buttons: Query<(), With<BtnStyle>>,
) {
    if !crate::screens::phone() {
        return;
    }
    for (root, cards) in &added {
        let Ok(mut n) = nodes.get_mut(root) else {
            continue;
        };
        let centered =
            n.justify_content == JustifyContent::Center && n.align_items == AlignItems::Center;
        if !centered {
            continue;
        }
        // o eixo vertical e o cruzado na linha e o principal na coluna
        if matches!(n.flex_direction, FlexDirection::Column) {
            n.justify_content = JustifyContent::End;
        } else {
            n.align_items = AlignItems::End;
        }
        n.padding = UiRect::ZERO;
        for card in cards.iter() {
            let Ok(mut c) = nodes.get_mut(card) else {
                continue;
            };
            c.width = Val::Percent(100.0);
            c.max_width = Val::Percent(100.0);
            c.margin = UiRect::ZERO;
            c.border_radius = BorderRadius::top(px(16));
            let handle = sheet_handle(&mut commands);
            commands.entity(card).insert_children(0, &[handle]);
            // o pe com os botoes: em coluna, a acao principal (a ultima) em cima
            let Some(foot) = kids.get(card).ok().and_then(|k| k.last().copied()) else {
                continue;
            };
            let has_buttons = kids
                .get(foot)
                .is_ok_and(|k| k.iter().any(|b| buttons.contains(b)));
            if let Ok(mut f) = nodes.get_mut(foot)
                && has_buttons
                && matches!(f.flex_direction, FlexDirection::Row)
            {
                f.flex_direction = FlexDirection::ColumnReverse;
                f.align_items = AlignItems::Stretch;
                f.width = Val::Percent(100.0);
                f.row_gap = px(8);
            }
        }
    }
}

/// A alca da folha do celular (prototipo: barra de 40x4 no topo).
fn sheet_handle(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            Node {
                width: px(40),
                height: px(4),
                align_self: AlignSelf::Center,
                margin: UiRect::bottom(px(4)),
                border_radius: BorderRadius::all(px(2)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(MUTED()),
        ))
        .id()
}

/// O rodape de uma lista cortada (D2, E16): "mostrando N de M" a esquerda e,
/// enquanto falta mostrar, "role para ver mais ↓" a direita.
pub fn showing(p: &mut ChildSpawnerCommands, fonts: &Fonts, shown: usize, total: usize) {
    p.spawn(Node {
        width: Val::Percent(100.0),
        justify_content: JustifyContent::SpaceBetween,
        padding: UiRect::axes(px(10), px(6)),
        ..default()
    })
    .with_children(|p| {
        txt(
            p,
            &fonts.regular,
            12.0,
            MUTED(),
            trf!("mostrando {} de {}", shown, total),
        );
        if shown < total {
            p.spawn(row(4)).with_children(|p| {
                txt(p, &fonts.regular, 12.0, MUTED(), tr!("role para ver mais"));
                // a seta so existe na fonte mono
                txt(p, &fonts.mono, 12.0, MUTED(), "↓");
            });
        }
    });
}

/// Abas sublinhadas (D5): trocam a vista da tela. A ativa fica em negrito com
/// o sublinhado `ACCENT` de 2 px; a linha de baixo cobre a largura toda. Para
/// filtrar uma lista use [`segmented`].
pub fn tabs(p: &mut ChildSpawnerCommands, fonts: &Fonts, items: &[(&str, Action, bool)]) {
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            column_gap: px(22),
            align_items: AlignItems::End,
            border: UiRect::bottom(px(1)),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        },
        BorderColor::all(BORDER()),
    ))
    .with_children(|p| {
        for (label, action, on) in items {
            p.spawn((
                Node {
                    padding: UiRect::axes(px(4), px(10)),
                    border: UiRect::bottom(px(2)),
                    margin: UiRect::bottom(px(-1)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor::all(if *on { ACCENT() } else { Color::NONE }),
                BtnStyle {
                    idle: Color::NONE,
                    hover: ELEVATED(),
                },
                Hovered::default(),
                action.clone(),
            ))
            .with_children(|t| {
                let (font, color) = if *on {
                    (&fonts.bold, TEXT())
                } else {
                    (&fonts.regular, MUTED())
                };
                txt(t, font, 14.0, color, *label);
            });
        }
    });
}

/// Controle segmentado (D5): filtra a lista ou escolhe uma opcao entre
/// poucas. A opcao ativa tem o fundo `ACCENT` e o texto escuro.
pub fn segmented(p: &mut ChildSpawnerCommands, fonts: &Fonts, items: &[(&str, Action, bool)]) {
    p.spawn((
        Node {
            padding: UiRect::all(px(3)),
            column_gap: px(2),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            align_items: AlignItems::Center,
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(SURFACE()),
        BorderColor::all(BORDER()),
    ))
    .with_children(|p| {
        for (label, action, on) in items {
            let idle = if *on { ACCENT() } else { Color::NONE };
            let hover = if *on { ACCENT_HOVER() } else { ELEVATED() };
            p.spawn((
                Node {
                    padding: UiRect::axes(px(12), px(6)),
                    border_radius: BorderRadius::all(px(6)),
                    ..default()
                },
                BackgroundColor(idle),
                BtnStyle { idle, hover },
                Hovered::default(),
                action.clone(),
            ))
            .with_children(|t| {
                let (font, color) = if *on {
                    (&fonts.bold, ON_ACCENT())
                } else {
                    (&fonts.regular, MUTED())
                };
                txt(t, font, 13.0, color, *label);
            });
        }
    });
}

/// Chip liga/desliga (D9): ligado tem ✓ e fundo `ACCENT` 15%; desligado, so a
/// borda (o Bevy nao desenha borda tracejada; fica a borda cheia em `MUTED`).
pub fn toggle_chip(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    label: &str,
    on: bool,
    action: Action,
) {
    let idle = if on {
        ACCENT().with_alpha(0.15)
    } else {
        Color::NONE
    };
    p.spawn((
        Node {
            padding: UiRect::axes(px(9), px(4)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(idle),
        BorderColor::all(if on {
            ACCENT().with_alpha(0.5)
        } else {
            MUTED()
        }),
        BtnStyle {
            idle,
            hover: ELEVATED(),
        },
        Hovered::default(),
        action,
    ))
    .with_children(|t| {
        if on {
            icon(t, fonts, "check", ACCENT(), 13.0);
            txt(t, &fonts.bold, 13.0, ACCENT(), label);
        } else {
            txt(t, &fonts.regular, 13.0, MUTED(), label);
        }
    });
}

/// O formatador decimal unico (D7): `v / 10^scale` com `places` casas,
/// virgula decimal (ponto em ingles) e truncado, como o motor arredonda. `decimal(7850, 3, 1)`
/// e "7,8"; `decimal(-500, 3, 3)` e "-0,500".
pub fn decimal(v: impl Into<i64>, scale: u32, places: u32) -> String {
    let v: i64 = v.into();
    let sign = if v < 0 { "-" } else { "" };
    let a = v.unsigned_abs();
    let unit = 10u64.pow(scale);
    let (int, frac) = (a / unit, a % unit);
    if places == 0 {
        return format!("{sign}{int}");
    }
    // as casas pedidas, cortando (ou completando) a fracao de `scale` digitos
    let frac = if places <= scale {
        frac / 10u64.pow(scale - places)
    } else {
        frac * 10u64.pow(places - scale)
    };
    let sep = if crate::i18n::lang() == crate::i18n::Lang::En {
        '.'
    } else {
        ','
    };
    format!("{sign}{int}{sep}{frac:0w$}", w = places as usize)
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

/// O nome curto da licença do técnico: C, B, A ou Pro.
pub fn licenca_nome(l: uaifoot_engine::Licenca) -> &'static str {
    use uaifoot_engine::Licenca as L;
    match l {
        L::C => "C",
        L::B => "B",
        L::A => "A",
        L::Pro => tr!("Pro"),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn decimal_usa_virgula_e_trunca() {
        assert_eq!(super::decimal(7850, 3, 1), "7,8");
        assert_eq!(super::decimal(-500, 3, 3), "-0,500");
        assert_eq!(super::decimal(73, 1, 1), "7,3");
        assert_eq!(super::decimal(150, 2, 2), "1,50");
        assert_eq!(super::decimal(7, 0, 1), "7,0");
    }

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
    fn contrast_follows_wcag() {
        // preto e branco: 21:1; a mesma cor: 1:1
        assert!((contrast(Color::BLACK, Color::WHITE) - 21.0).abs() < 0.01);
        assert!((contrast(PITCH, PITCH) - 1.0).abs() < 0.001);
        // a ordem nao importa
        assert_eq!(contrast(PITCH, Color::WHITE), contrast(Color::WHITE, PITCH));
        // o branco le no gramado; um verde de camisa, nao
        assert!(contrast(Color::WHITE, PITCH) >= MIN_GRAPHIC_CONTRAST);
        assert!(contrast(hex("#1f7a3a"), PITCH) < MIN_GRAPHIC_CONTRAST);
    }

    #[test]
    fn pitch_hex_is_the_pitch() {
        assert_eq!(
            hex(PITCH_HEX).to_srgba().to_hex(),
            PITCH.to_srgba().to_hex()
        );
    }

    #[test]
    fn club_ink_skips_a_color_lost_on_the_card() {
        let fundo = SURFACE();
        let navy = ("#0b1f3a".to_owned(), "#ffffff".to_owned());
        assert_eq!(club_ink(&navy, fundo), hex("#ffffff"));
        let escuro = ("#0b1f3a".to_owned(), "#111111".to_owned());
        assert_eq!(club_ink(&escuro, fundo), TEXT());
        let vivo = ("#ffcc00".to_owned(), "#0b1f3a".to_owned());
        assert_eq!(club_ink(&vivo, fundo), hex("#ffcc00"));
    }

    #[test]
    fn shirt_on_grass_swaps_a_green_shirt() {
        let s = |v: &[&str]| v.iter().map(|c| (*c).to_owned()).collect::<Vec<_>>();
        // azul: pouco contraste de luminancia, mas outra cor; fica
        assert_eq!(
            shirt_on_grass(&s(&["#2563eb", "#ffffff"]), None),
            hex("#2563eb")
        );
        // verde no verde: a secundaria branca
        let verde = s(&["#1f7a3a", "#ffffff", "#facc15"]);
        assert!(lost_on_grass("#1f7a3a"));
        assert_eq!(shirt_on_grass(&verde, None), hex("#ffffff"));
        // o adversario ja de branco: a reserva amarela
        assert_eq!(shirt_on_grass(&verde, Some("#f8f8f8")), hex("#facc15"));
        // nenhuma serve: a primeira, com o contorno branco
        assert_eq!(shirt_on_grass(&s(&["#1f7a3a"]), None), hex("#1f7a3a"));
        assert_eq!(edge_on_grass(hex("#2563eb")), Color::WHITE);
        // o elemento sempre fecha 3:1 com o gramado, pelo recheio ou pelo contorno
        for c in [
            "#2563eb", "#ffffff", "#facc15", "#1f7a3a", "#dc2626", "#111111",
        ] {
            let fill = hex(c);
            let best = contrast(fill, PITCH).max(contrast(edge_on_grass(fill), PITCH));
            assert!(best >= MIN_GRAPHIC_CONTRAST, "{c}: {best}");
        }
    }

    /// Os pares texto/fundo da prancha 86 (e os que a casca usa) passam
    /// 4,5:1 (NFR-5, WCAG 1.4.3) nos dois temas.
    #[test]
    fn contraste_dos_pares_nos_dois_temas() {
        for (tema, t) in [("escuro", &DARK), ("claro", &LIGHT)] {
            let pares = [
                ("texto no fundo", t.text, t.bg),
                ("texto no cartao", t.text, t.surface),
                ("texto no elevado", t.text, t.elevated),
                ("texto no botao secundario", t.text, t.subtle),
                ("secundario no fundo", t.muted, t.bg),
                ("secundario no cartao", t.muted, t.surface),
                ("secundario no elevado", t.muted, t.elevated),
                ("secundario no trilho", t.muted, t.subtle),
                ("verde em texto", t.accent, t.surface),
                ("texto no botao verde", t.on_accent, t.accent),
                ("ambar em texto", t.warn, t.surface),
                ("erro em texto", t.danger_text, t.elevated),
                ("informacao em texto", t.info, t.surface),
                ("selo ambar", t.bg, t.warn),
            ];
            for (par, a, b) in pares {
                let r = contrast(a, b);
                assert!(r >= 4.5, "{tema}, {par}: {r:.2}:1");
            }
        }
    }

    /// Nenhuma cor literal fora deste arquivo: toda cor da tela vem de um
    /// token (que troca com o tema) ou de uma constante nomeada aqui.
    #[test]
    fn nenhuma_cor_literal_fora_do_ui() {
        const PROIBIDOS: [&str; 10] = [
            "Color::srgb",
            "Color::rgb",
            "Color::linear_rgb",
            "Color::hsl",
            "Color::oklch",
            "Color::WHITE",
            "Color::BLACK",
            "Srgba::new",
            "Srgba::rgb",
            "LinearRgba::",
        ];
        fn arquivos(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).expect("pasta src").flatten() {
                let p = e.path();
                if p.is_dir() {
                    arquivos(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push(p);
                }
            }
        }
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut todos = Vec::new();
        arquivos(&src, &mut todos);
        let mut achados = Vec::new();
        for p in todos.iter().filter(|p| !p.ends_with("ui.rs")) {
            let texto = std::fs::read_to_string(p).expect("arquivo legivel");
            for (n, linha) in texto.lines().enumerate() {
                let hex = linha.match_indices("\"#").any(|(i, _)| {
                    let h = &linha.as_bytes()[i + 2..];
                    h.len() >= 7 && h[..6].iter().all(u8::is_ascii_hexdigit) && h[6] == b'"'
                });
                if hex || PROIBIDOS.iter().any(|c| linha.contains(c)) {
                    achados.push(format!("{}:{}: {}", p.display(), n + 1, linha.trim()));
                }
            }
        }
        assert!(
            achados.is_empty(),
            "cores literais:\n{}",
            achados.join("\n")
        );
    }

    /// Trocar o tema em tempo de execucao troca o que os tokens devolvem.
    #[test]
    fn tokens_seguem_o_tema() {
        set_light(true);
        assert_eq!(
            (BG(), TEXT(), ACCENT()),
            (LIGHT.bg, LIGHT.text, LIGHT.accent)
        );
        set_light(false);
        assert_eq!((BG(), TEXT(), ACCENT()), (DARK.bg, DARK.text, DARK.accent));
    }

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
