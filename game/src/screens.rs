//! Cada tela e reconstruida do zero a partir das Views do motor quando o
//! `Game` fica sujo: nenhuma regra mora aqui. O layout segue o prototipo
//! `Docs/prototipo-final-uaifoot.html`: barra lateral, topo com o Avancar,
//! conteudo rolavel e ticker no rodape.

use crate::career::Shown;
use bevy::prelude::*;
use uaifoot_engine::dto::{
    LiveSideDto, MatchEventDto, MatchLiveDto, PlayStyleDto, PostureDto, RoleDto, SquadStatusDto,
    StanceDto, TacticChangeDto, TacticsStarterDto,
};
use uaifoot_engine::views::career::PlayerSectorDto;
use uaifoot_engine::views::inbox::{InboxItemDto, InboxKindDto, InboxStatusDto};
use uaifoot_engine::{
    EventKind, EventPriority, Licenca, NivelPassado, PlayStyle, Position, Posture, Prelecao,
};

use crate::career::Career;
use crate::ui::{
    self, Fonts, Kind, body, button, card, col, crest, heading, label, overline, row, strong, txt,
};
use crate::{Action, Ball, Disc, Field, Game, GoalFlash, Screen, Toast};

mod ao_vivo;
mod browse;
mod editor;
mod gestao;
mod lineup;
mod mercado;
mod trofeu;

pub(crate) use lineup::reason;

/// Arranjo de celular, para os blocos sem `&Game` (linhas de tabela). Espelha
/// `Game::phone`; quem muda e `fit_ui`.
pub static PHONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn phone() -> bool {
    PHONE.load(std::sync::atomic::Ordering::Relaxed)
}

/// Arranjo largo (largura logica >= `WIDE_FROM`): as telas podem abrir uma
/// coluna a mais (Inicio em 3 colunas, Elenco com a ficha ao lado). Quem
/// muda e `fit_ui`.
pub static WIDE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Ver [`WIDE`].
#[allow(dead_code)]
pub fn wide() -> bool {
    WIDE.load(std::sync::atomic::Ordering::Relaxed)
}

/// Largura maxima do conteudo a direita da barra lateral (fase 3 da secao
/// 5.2): na janela larga o conteudo para de esticar e fica centrado.
const CONTENT_MAX_W: f32 = 1440.0;

thread_local! {
    /// Celular: os titulos da ultima tabela, que viram rotulos nos cartoes.
    static HEAD: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Linhas desde o ultimo titulo de tabela: as pares ganham a zebra.
    static ROW_N: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Titulos de uma tabela: uma linha no desktop; no celular nao aparecem e
/// rotulam cada valor dos cartoes que vem abaixo.
fn table_head(p: P, f: &Fonts, cols: &[(&str, f32)]) {
    ROW_N.set(0);
    if phone() {
        HEAD.with(|h| *h.borrow_mut() = cols.iter().map(|c| c.0.to_owned()).collect());
        return;
    }
    let cols: Vec<(String, f32)> = cols.iter().map(|&(a, b)| (a.to_owned(), b)).collect();
    standing_row(p, f, false, &cols, None);
    // o titulo nao conta: a primeira linha de dados e a 0
    ROW_N.set(0);
}

type P<'a, 'b> = &'a mut ChildSpawnerCommands<'b>;

fn col_node(gap: u16) -> Node {
    col(gap)
}

/// Raiz de uma camada modal (dialogo, gaveta, busca, avanco, gol): com uma
/// aberta, so os atalhos e o foco dentro dela valem (C12, NFR-5).
#[derive(Component)]
pub struct Modal;

/// O conteudo que a roda do mouse rola.
#[derive(Component)]
pub struct Scrollable;

/// Uma area [`Scrollable`] que nao guarda a posicao em `Game::scroll` (a
/// lista da barra lateral): so a area da tela volta onde estava.
#[derive(Component)]
pub struct SideScroll;

pub fn build(p: P, g: &Game, f: &Fonts) {
    match g.screen {
        Screen::Title => title(p, g, f),
        Screen::NewGame => new_game(p, g, f),
        Screen::Offers => shell(p, g, f, offers),
        Screen::Hub => shell(p, g, f, hub),
        Screen::Inbox => shell(p, g, f, inbox),
        Screen::Calendar => shell(p, g, f, calendar),
        Screen::Squad => shell(p, g, f, squad),
        Screen::Tactics => shell(p, g, f, tactics),
        Screen::Table => shell(p, g, f, table),
        Screen::Career => shell(p, g, f, career),
        Screen::Matches => shell(p, g, f, matches),
        Screen::Coaches => shell(p, g, f, coaches),
        Screen::National => shell(p, g, f, national),
        Screen::Settings => shell(p, g, f, settings),
        Screen::PreMatch => shell(p, g, f, pre_match),
        Screen::SeasonEnd => shell(p, g, f, season_end),
        Screen::Live => live(p, g, f),
        Screen::PostMatch => post_match(p, g, f),
        Screen::Dismissal => dismissal(p, g, f),
        Screen::Saves if g.career.is_some() => shell(p, g, f, browse::saves),
        Screen::Saves => browse::saves_standalone(p, g, f),
        Screen::Clubs => shell(p, g, f, browse::clubs),
        Screen::Club => shell(p, g, f, browse::club_sheet),
        Screen::Coach => shell(p, g, f, browse::coach_sheet),
        Screen::Competition => shell(p, g, f, browse::competition_sheet),
        Screen::Training => shell(p, g, f, gestao::training),
        Screen::Finance => shell(p, g, f, gestao::finance),
        Screen::MeuClube => shell(p, g, f, gestao::my_club),
        Screen::Contratacoes => shell(p, g, f, mercado::contratacoes),
        Screen::PackEditor => editor::editor(p, g, f),
        Screen::Feed => shell(p, g, f, feed),
    }
    if let Some(q) = &g.search {
        browse::search_overlay(p, g, f, q);
    }
    if let Some(slot) = &g.confirm_delete {
        browse::delete_dialog(p, f, slot);
    }
    if g.confirm_resign {
        resign_dialog(p, g, f);
    }
    if let (Screen::Offers, Some(id)) = (g.screen, g.confirm) {
        accept_dialog(p, g, f, id);
    }
    if let Some(id) = g.drawer {
        player_drawer(p, g, f, id);
    }
    if let [a, b] = g.compare[..] {
        compare_overlay(p, g, f, a, b);
    }
    if g.help {
        help_overlay(p, f);
    }
    if let Some(a) = &g.advancing {
        advancing_overlay(p, g, f, a);
    }
    // C1: o cartao da competicao encerrada espera o fim do fluxo da partida
    if let Some(v) = g.trophies.first()
        && !matches!(
            g.screen,
            Screen::PreMatch | Screen::Live | Screen::PostMatch
        )
    {
        trofeu::competition_end_overlay(p, g, f, v);
    }
    if let Some((msg, left)) = &g.toast {
        toast(p, g, f, msg, left.is_infinite());
    }
}

/// O retorno de uma acao (D4, prancha 40): canto inferior direito, acima de
/// qualquer modal, com o icone (✓ sucesso, ! erro) e, quando ha, a acao
/// "Desfazer" ou "Tentar de novo". Clicar no corpo fecha.
fn toast(p: P, g: &Game, f: &Fonts, msg: &str, error: bool) {
    let c = if error { ui::DANGER() } else { ui::ACCENT() };
    p.spawn((
        Toast,
        Node {
            position_type: PositionType::Absolute,
            bottom: px(if g.phone { 66 } else { 24 }),
            right: px(if g.phone { 8 } else { 24 }),
            left: if g.phone { px(8) } else { Val::Auto },
            width: if g.phone { Val::Auto } else { px(420) },
            padding: UiRect::axes(px(14), px(12)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            align_items: AlignItems::Center,
            column_gap: px(10),
            ..default()
        },
        BackgroundColor(ui::SUBTLE()),
        BorderColor::all(c.with_alpha(0.5)),
        ui::elevation(2),
        GlobalZIndex(40),
        bevy::picking::hover::Hovered::default(),
        Action::CloseToast,
    ))
    .with_children(|t| {
        t.spawn((
            Node {
                width: px(22),
                height: px(22),
                flex_shrink: 0.0,
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::all(px(11)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(c.with_alpha(0.2)),
            BorderColor::all(c),
        ))
        .with_children(|i| {
            if error {
                txt(i, &f.mono, 12.0, c, "!");
            } else {
                ui::icon(i, f, "check", c, 13.0);
            }
        });
        t.spawn(Node {
            flex_grow: 1.0,
            ..col(2)
        })
        .with_children(|t| {
            txt(t, &f.bold, 14.0, ui::TEXT(), msg);
            if error && g.toast_action.is_none() {
                txt(t, &f.regular, 12.0, ui::MUTED(), tr!("Clique para fechar"));
            }
        });
        if let Some((label, action)) = &g.toast_action {
            t.spawn((
                Node {
                    padding: UiRect::axes(px(6), px(4)),
                    border_radius: BorderRadius::all(px(6)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                ui::BtnStyle {
                    idle: Color::NONE,
                    hover: ui::ELEVATED(),
                },
                bevy::picking::hover::Hovered::default(),
                action.clone(),
            ))
            .with_children(|b| txt(b, &f.bold, 13.0, ui::ACCENT(), *label));
        }
    });
}

fn centered<'a>(p: &'a mut ChildSpawnerCommands<'_>) -> EntityCommands<'a> {
    p.spawn(Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        row_gap: px(18),
        ..default()
    })
}

/// O titulo da tela (`page_head` do prototipo): o token de titulo, 22 px.
fn title_mono(p: P, f: &Fonts, s: impl Into<String>) {
    heading(p, f, s);
}

fn spaced(gap: u16) -> Node {
    Node {
        justify_content: JustifyContent::SpaceBetween,
        ..row(gap)
    }
}

fn card_node() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(px(14)),
        row_gap: px(10),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(10)),
        ..default()
    }
}

fn sized_card<'a>(p: &'a mut ChildSpawnerCommands<'_>, node: Node) -> EntityCommands<'a> {
    let mut e = p.spawn(card());
    e.insert(node);
    e
}

/// Cartao que divide a linha com os vizinhos; no celular, um por linha.
fn grow() -> Node {
    Node {
        flex_grow: 1.0,
        flex_basis: if phone() { Val::Percent(100.0) } else { px(0) },
        ..card_node()
    }
}

fn pill(p: P, f: &Fonts, s: impl Into<String>, color: Color) {
    p.spawn((
        Node {
            padding: UiRect::axes(px(8), px(2)),
            border_radius: BorderRadius::all(px(20)),
            border: UiRect::all(px(1)),
            ..default()
        },
        BackgroundColor(color.with_alpha(0.12)),
        BorderColor::all(color.with_alpha(0.4)),
    ))
    .with_children(|p| txt(p, &f.bold, 12.0, color, s));
}

fn badge(p: P, f: &Fonts, value: u8) {
    let color = ovr_color(value);
    p.spawn((
        Node {
            width: px(34),
            padding: UiRect::vertical(px(2)),
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(6)),
            border: UiRect::all(px(1)),
            ..default()
        },
        BackgroundColor(ui::SUBTLE()),
        BorderColor::all(color.with_alpha(0.5)),
    ))
    .with_children(|p| txt(p, &f.mono, 13.0, color, value.to_string()));
}

fn ovr_color(v: u8) -> Color {
    match v {
        75.. => ui::ACCENT(),
        62..=74 => ui::INFO(),
        _ => ui::MUTED(),
    }
}

/// A faixa de [`tone`] em palavra, para nao depender so da cor (NFR-5).
fn tone_word(v: u8) -> &'static str {
    match v {
        0..=34 => tr!("crítica"),
        35..=54 => tr!("atenção"),
        _ => "boa",
    }
}

/// Cor da condicao fisica, a mesma nas camisas, listas, Elenco e ficha
/// (decisao do usuario de 16/12/2026, `cond_color` do prototipo): verde de 86%
/// para cima, ambar de 66 a 85%, vermelho de 65% para baixo. Lesionado e
/// vermelho em quem chama.
pub fn condition_tone(v: u8) -> Color {
    match v {
        0..=65 => ui::DANGER(),
        66..=85 => ui::WARN(),
        _ => ui::ACCENT(),
    }
}

fn tone(v: u8) -> Color {
    match v {
        0..=34 => ui::DANGER(),
        35..=54 => ui::WARN(),
        _ => ui::ACCENT(),
    }
}

/// Nome de tela de uma caracteristica do pack (`PegadorDePenalti`).
pub fn trait_name(id: &str) -> String {
    match id {
        "PegadorDePenalti" => tr!("Pegador de pênalti").into(),
        "CobradorDeFalta" => tr!("Cobrador de falta").into(),
        "Lider" => tr!("Líder").into(),
        _ => {
            // CamelCase -> "Camel case"
            let mut out = String::new();
            for (i, c) in id.chars().enumerate() {
                if i > 0 && c.is_uppercase() {
                    out.push(' ');
                    out.extend(c.to_lowercase());
                } else {
                    out.push(c);
                }
            }
            out
        }
    }
}

fn fmt_date(iso: &str) -> String {
    match iso.split('-').collect::<Vec<_>>().as_slice() {
        [y, m, d] => format!("{d}/{m}/{y}"),
        _ => iso.to_owned(),
    }
}

fn short_date(iso: &str) -> String {
    match iso.split('-').collect::<Vec<_>>().as_slice() {
        [_, m, d] => format!("{d}/{m}"),
        _ => iso.to_owned(),
    }
}

/// Celula de largura fixa (0 = estica).
fn cell(w: f32) -> Node {
    if w <= 0.0 && phone() {
        // cartao: a coluna que estica (o nome) ocupa a primeira linha inteira
        Node {
            width: Val::Percent(100.0),
            ..default()
        }
    } else if w > 0.0 {
        Node {
            width: px(w),
            ..default()
        }
    } else {
        Node {
            flex_grow: 1.0,
            ..default()
        }
    }
}

// ================================================================ tabelas

/// Chave de ordenacao de uma celula: numero ou texto sem acento nem caixa.
type SortKey = (i64, String);

fn num(n: impl Into<i64>) -> SortKey {
    (n.into(), String::new())
}

fn text(s: &str) -> SortKey {
    (0, uaifoot_engine::views::clubs::fold(s))
}

/// Ordena `rows` pela coluna de `g.sort`; sem escolha, fica a ordem do motor.
fn sort_rows<T>(g: &Game, rows: &mut [T], key: impl Fn(&T, u8) -> SortKey) {
    if let Some((col, desc)) = g.sort {
        rows.sort_by_cached_key(|r| key(r, col));
        if desc {
            rows.reverse();
        }
    }
}

/// A linha passa no filtro por nome se algum dos textos contem o filtro.
fn passes(g: &Game, texts: &[&str]) -> bool {
    use uaifoot_engine::views::clubs::fold;
    let q = fold(g.filter.trim());
    q.is_empty() || texts.iter().any(|t| fold(t).contains(&q))
}

/// Campo do filtro por nome; clique para digitar.
fn filter_box(p: P, g: &Game, f: &Fonts, hint: &str) {
    let focused = g.wizard.focus == Some(Field::Filter);
    let value = if g.filter.is_empty() && !focused {
        hint
    } else {
        g.filter.as_str()
    };
    p.spawn(Node {
        width: px(300),
        max_width: Val::Percent(100.0),
        ..default()
    })
    .with_children(|p| input_box(p, f, value, focused, Field::Filter));
}

/// Cabecalho que ordena: clicar na coluna ordena por ela, de novo inverte.
/// Colunas com `false` nao ordenam.
// ponytail: no celular o titulo some e a tabela nao ordena por clique; um
// seletor de ordem resolve se fizer falta
fn sort_head(p: P, g: &Game, f: &Fonts, node: Node, cols: &[(&str, f32, bool)]) {
    if g.phone {
        let cols: Vec<_> = cols.iter().map(|c| (c.0, c.1)).collect();
        return table_head(p, f, &cols);
    }
    p.spawn(node).with_children(|p| {
        for (i, (t, w, sortable)) in cols.iter().enumerate() {
            let i = i as u8;
            let mut e = p.spawn(Node {
                column_gap: px(3),
                ..cell(*w)
            });
            if *sortable {
                e.insert((
                    BackgroundColor(Color::NONE),
                    ui::BtnStyle {
                        idle: Color::NONE,
                        hover: ui::ELEVATED(),
                    },
                    bevy::picking::hover::Hovered::default(),
                    Action::Sort(i),
                ));
            }
            e.with_children(|p| {
                let on = g.sort.filter(|s| s.0 == i);
                let color = if on.is_some() {
                    ui::ACCENT()
                } else {
                    ui::MUTED()
                };
                txt(p, &f.bold, 12.0, color, *t);
                if let Some((_, desc)) = on {
                    txt(p, &f.mono, 12.0, color, if desc { "▼" } else { "▲" });
                }
            });
        }
    });
}

// ================================================================ casca

fn shell(p: P, g: &Game, f: &Fonts, body_fn: fn(P, &Game, &Fonts)) {
    if g.phone {
        return phone_shell(p, g, f, body_fn);
    }
    p.spawn(Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        ..default()
    })
    .with_children(|p| {
        sidebar(p, g, f);
        p.spawn(Node {
            flex_grow: 1.0,
            // sem isto a coluna cresce ate a largura minima do conteudo (uma
            // tabela larga) e empurra o topo para fora da janela
            min_width: px(0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .with_children(|p| {
            topbar(p, g, f);
            p.spawn((
                Scrollable,
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::new(px(26), px(26), px(22), px(26)),
                    row_gap: px(18),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ScrollPosition(Vec2::new(0.0, g.scroll)),
            ))
            .with_children(|p| {
                // a coluna do conteudo: ate `CONTENT_MAX_W`, centrada na
                // janela larga (o resto da largura nao estica as linhas)
                p.spawn(Node {
                    width: Val::Percent(100.0),
                    min_width: px(0),
                    max_width: px(CONTENT_MAX_W),
                    align_self: AlignSelf::Center,
                    flex_grow: 1.0,
                    flex_shrink: 0.0,
                    ..col(18)
                })
                .with_children(|p| body_fn(p, g, f));
            });
            // "Mais" do trilho (tela 57): o menu como popover sobre o conteudo
            if g.menu {
                more_popover(p, g, f);
            }
        });
    });
}

/// Celular: barra de cima, conteudo e barra de navegacao embaixo. O menu
/// lateral inteiro continua montado (escondido) para os atalhos de teclado e
/// aparece no lugar do conteudo pelo botao Menu.
fn phone_shell(p: P, g: &Game, f: &Fonts, body_fn: fn(P, &Game, &Fonts)) {
    p.spawn(Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        ..default()
    })
    .with_children(|p| {
        topbar(p, g, f);
        p.spawn((
            Scrollable,
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(12)),
                row_gap: px(14),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition(Vec2::new(0.0, g.scroll)),
        ))
        .with_children(|p| body_fn(p, g, f));
        phone_cta(p, g, f);
        bottom_bar(p, g, f);
        // escondido: so pelos atalhos de teclado
        p.spawn(Node {
            display: Display::None,
            ..default()
        })
        .with_children(|p| full_sidebar(p, g, f));
        if g.menu {
            more_sheet(p, g, f);
        }
    });
}

/// Um item do menu (G4, C1): o icone de `assets/icons`, o nome, a tela, a
/// tecla e a contagem de pendencias (selo ambar).
struct NavItem {
    icon: &'static str,
    name: &'static str,
    screen: Screen,
    key: KeyCode,
    hint: &'static str,
    count: usize,
}

/// Os grupos do menu na ordem do prototipo (`NAV` em `gerador/comps.py`).
/// Sem clube ficam so Propostas, Caixa, Tecnicos, Selecao, Carreira e o
/// sistema.
fn nav_groups(c: &Career) -> Vec<(&'static str, Vec<NavItem>)> {
    let has_club = c.my_club().is_some();
    let pending = c
        .inbox()
        .iter()
        .filter(|i| i.status == InboxStatusDto::Pending)
        .count();
    let it = |icon, name, screen, key, hint, count| NavItem {
        icon,
        name,
        screen,
        key,
        hint,
        count,
    };
    use KeyCode as K;
    let mut main = vec![if has_club {
        it("inicio", tr!("Início"), Screen::Hub, K::KeyH, "H", 0)
    } else {
        it("inicio", tr!("Propostas"), Screen::Offers, K::KeyH, "H", 0)
    }];
    main.push(it(
        "caixa",
        tr!("Caixa de entrada"),
        Screen::Inbox,
        K::KeyI,
        "I",
        pending,
    ));
    let mut out = Vec::new();
    if has_club {
        main.push(it(
            "calendario",
            tr!("Calendário"),
            Screen::Calendar,
            K::KeyC,
            "C",
            0,
        ));
        out.push((tr!("PRINCIPAL"), main));
        out.push((
            tr!("TIME"),
            vec![
                it("elenco", tr!("Elenco"), Screen::Squad, K::KeyE, "E", 0),
                it("tatica", tr!("Tática"), Screen::Tactics, K::KeyA, "A", 0),
                it(
                    "partidas",
                    tr!("Partidas"),
                    Screen::Matches,
                    K::KeyP,
                    "P",
                    0,
                ),
                it(
                    "treinos",
                    tr!("Treinos & Base"),
                    Screen::Training,
                    K::KeyR,
                    "R",
                    0,
                ),
                it(
                    "financas",
                    tr!("Finanças"),
                    Screen::Finance,
                    K::KeyF,
                    "F",
                    0,
                ),
                it(
                    "meu-clube",
                    tr!("Meu clube"),
                    Screen::MeuClube,
                    K::KeyM,
                    "M",
                    0,
                ),
                it(
                    "contratacoes",
                    tr!("Contratações"),
                    Screen::Contratacoes,
                    K::KeyJ,
                    "J",
                    mercado::decisoes(c),
                ),
            ],
        ));
        out.push((
            tr!("MUNDO"),
            vec![
                it("clubes", tr!("Clubes"), Screen::Clubs, K::KeyB, "B", 0),
                it("feed", tr!("Feed"), Screen::Feed, K::KeyN, "N", 0),
                it(
                    "competicoes",
                    tr!("Competições"),
                    Screen::Table,
                    K::KeyT,
                    "T",
                    0,
                ),
                it(
                    "tecnicos",
                    tr!("Técnicos"),
                    Screen::Coaches,
                    K::KeyO,
                    "O",
                    0,
                ),
            ],
        ));
    } else {
        out.push((tr!("PRINCIPAL"), main));
        out.push((
            tr!("MUNDO"),
            vec![it(
                "tecnicos",
                tr!("Técnicos"),
                Screen::Coaches,
                K::KeyO,
                "O",
                0,
            )],
        ));
    }
    out.push((
        tr!("GESTÃO"),
        vec![
            it("selecao", tr!("Seleção"), Screen::National, K::KeyL, "L", 0),
            it("carreira", tr!("Carreira"), Screen::Career, K::KeyK, "K", 0),
        ],
    ));
    out.push((
        tr!("SISTEMA"),
        vec![
            it("saves", tr!("Saves"), Screen::Saves, K::KeyV, "V", 0),
            it(
                "configuracoes",
                tr!("Configurações"),
                Screen::Settings,
                K::KeyG,
                "G",
                0,
            ),
        ],
    ));
    out
}

/// O selo ambar de pendencias (prototipo: `chip(.., AMBER, solid)`).
fn amber_badge(p: P, f: &Fonts, n: usize) {
    p.spawn((
        Node {
            padding: UiRect::axes(px(6), px(1)),
            border_radius: BorderRadius::all(px(5)),
            ..default()
        },
        BackgroundColor(ui::WARN()),
    ))
    .with_children(|p| txt(p, &f.bold, 11.0, ui::BG(), n.to_string()));
}

/// Celular (C4): barra de baixo com 5 itens (Inicio, Caixa, Elenco, Tatica e
/// Mais), icone em cima e nome embaixo.
fn bottom_bar(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let has_club = c.my_club().is_some();
    let pending = c
        .inbox()
        .iter()
        .filter(|i| i.status == InboxStatusDto::Pending)
        .count();
    let on = |s: Screen| g.screen == s && !g.menu;
    let mut items: Vec<(&str, &str, Action, bool)> = vec![if has_club {
        (
            "inicio",
            tr!("Início"),
            Action::Go(Screen::Hub),
            on(Screen::Hub),
        )
    } else {
        let a = Action::Go(Screen::Offers);
        ("inicio", tr!("Propostas"), a, on(Screen::Offers))
    }];
    items.push((
        "caixa",
        tr!("Caixa"),
        Action::Go(Screen::Inbox),
        on(Screen::Inbox),
    ));
    if has_club {
        items.push((
            "elenco",
            tr!("Elenco"),
            Action::Go(Screen::Squad),
            on(Screen::Squad),
        ));
        let a = Action::Go(Screen::Tactics);
        items.push(("tatica", tr!("Tática"), a, on(Screen::Tactics)));
    }
    items.push(("mais", tr!("Mais"), Action::Menu, g.menu));
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            height: px(58),
            border: UiRect::top(px(1)),
            ..default()
        },
        BackgroundColor(ui::SURFACE()),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        for (icon, name, action, on) in items {
            let color = if on { ui::ACCENT() } else { ui::MUTED() };
            let badge = matches!(action, Action::Go(Screen::Inbox)) && pending > 0;
            p.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: px(3),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                ui::BtnStyle {
                    idle: Color::NONE,
                    hover: ui::ELEVATED(),
                },
                bevy::picking::hover::Hovered::default(),
                action,
            ))
            .with_children(|p| {
                p.spawn(Node::default()).with_children(|p| {
                    ui::icon(p, f, icon, color, 20.0);
                    if badge {
                        p.spawn(Node {
                            position_type: PositionType::Absolute,
                            left: px(14),
                            top: px(-8),
                            ..default()
                        })
                        .with_children(|p| amber_badge(p, f, pending));
                    }
                });
                txt(p, &f.bold, 11.0, color, name);
            });
        }
    });
}

/// Menu lateral como trilho de icones (janela estreita, mas nao celular: no
/// celular o menu abre inteiro por cima).
fn rail(g: &Game) -> bool {
    g.compact && !g.phone
}

/// Largura da barra lateral (C5: 210 px) e do trilho (C3: 60 px).
const SIDEBAR_W: f32 = 210.0;
const RAIL_W: f32 = 60.0;

/// Um item da barra lateral (C5, prancha 40): icone, nome, selo e tecla; o
/// ativo tem o fundo `ACCENT` 13% e a barra `ACCENT` de 3 px a esquerda.
fn nav(p: P, g: &Game, f: &Fonts, it: &NavItem) {
    let on = g.screen == it.screen && !g.menu;
    let idle = if on {
        ui::ACCENT().with_alpha(0.13)
    } else {
        Color::NONE
    };
    p.spawn((
        Node {
            // prototipo: item de 28 px
            height: px(28),
            padding: UiRect::axes(px(8), px(0)),
            border: UiRect::left(px(3)),
            border_radius: BorderRadius::all(px(6)),
            flex_shrink: 0.0,
            ..row(8)
        },
        BackgroundColor(idle),
        BorderColor::all(if on { ui::ACCENT() } else { Color::NONE }),
        ui::BtnStyle {
            idle,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        ui::Hotkey(it.key),
        Action::Go(it.screen),
    ))
    .with_children(|p| {
        let (font, color, icon) = if on {
            (&f.bold, ui::TEXT(), ui::ACCENT())
        } else {
            (&f.regular, ui::MUTED(), ui::MUTED())
        };
        ui::icon(p, f, it.icon, icon, 16.0);
        p.spawn(Node {
            flex_grow: 1.0,
            ..default()
        })
        .with_children(|p| txt(p, font, 14.0, color, it.name));
        if it.count > 0 {
            amber_badge(p, f, it.count);
        }
        txt(p, &f.bold, 11.0, ui::MUTED(), it.hint);
    });
}

fn group(p: P, f: &Fonts, s: &str) {
    p.spawn(Node {
        margin: UiRect::new(px(10), px(0), px(8), px(3)),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|p| txt(p, &f.bold, 11.0, ui::MUTED(), s));
}

/// A barra lateral: no desktop a completa (C5), na janela estreita o
/// trilho (C3). O celular a mostra inteira pelo "Mais".
fn sidebar(p: P, g: &Game, f: &Fonts) {
    if rail(g) {
        return rail_bar(p, g, f);
    }
    full_sidebar(p, g, f);
}

fn full_sidebar(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    p.spawn((
        Node {
            width: if g.phone || g.menu {
                Val::Percent(100.0)
            } else {
                px(SIDEBAR_W)
            },
            // celular e "Mais": dentro da area que rola, cresce com os itens
            height: if g.phone || g.menu {
                Val::Auto
            } else {
                Val::Percent(100.0)
            },
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(px(10), px(16)),
            row_gap: px(1),
            border: UiRect::right(px(1)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(ui::SURFACE()),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        p.spawn(Node {
            padding: UiRect::new(px(8), px(0), px(0), px(12)),
            ..col(2)
        })
        .with_children(|p| {
            p.spawn(Node {
                align_items: AlignItems::End,
                ..row(6)
            })
            .with_children(|p| {
                txt(p, &f.display, 20.0, ui::ACCENT(), "UaiFoot");
                txt(p, &f.bold, 12.0, ui::MUTED(), "1.0");
            });
            let year = c.date().rsplit('/').next().unwrap_or_default().to_owned();
            txt(p, &f.regular, 12.0, ui::MUTED(), trf!("Temporada {}", year));
        });
        // E4/item 22: em janela baixa (1366x768) a lista rola e o
        // "Salvar"/"Sair ao título" ficam fixos no pe, sempre a vista
        p.spawn((
            Scrollable,
            SideScroll,
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                overflow: Overflow::scroll_y(),
                // a barra de rolagem (6 px) nao cobre as teclas da direita
                padding: UiRect::right(px(8)),
                ..col(1)
            },
        ))
        .with_children(|p| {
            for (name, items) in nav_groups(c) {
                group(p, f, name);
                for it in &items {
                    nav(p, g, f, it);
                }
            }
        });
        p.spawn(Node {
            min_height: px(10),
            ..default()
        });
        save_and_quit(p, f, false);
    });
}

/// "Salvar F5" e "Sair ao título Ctrl+Q" (C2), no pe da barra; no trilho, so
/// os icones.
fn save_and_quit(p: P, f: &Fonts, icons_only: bool) {
    let mut save = p.spawn((
        Node {
            height: px(32),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(7)),
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..row(8)
        },
        BackgroundColor(Color::NONE),
        BorderColor::all(if icons_only {
            Color::NONE
        } else {
            ui::BORDER()
        }),
        ui::BtnStyle {
            idle: Color::NONE,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        ui::Hotkey(KeyCode::F5),
        Action::Save,
    ));
    save.with_children(|p| {
        if icons_only {
            ui::icon(p, f, "saves", ui::MUTED(), 18.0);
            return;
        }
        txt(p, &f.bold, 13.0, ui::MUTED(), tr!("Salvar"));
        ui::kbd(p, f, "F5");
    });
    // Ctrl+Q sai pelo `hotkeys` (o `Hotkey` nao leva modificador)
    p.spawn((
        Node {
            height: px(32),
            padding: UiRect::axes(px(if icons_only { 0 } else { 10 }), px(0)),
            margin: UiRect::top(px(4)),
            border_radius: BorderRadius::all(px(6)),
            justify_content: if icons_only {
                JustifyContent::Center
            } else {
                JustifyContent::Start
            },
            flex_shrink: 0.0,
            ..row(8)
        },
        BackgroundColor(Color::NONE),
        ui::BtnStyle {
            idle: Color::NONE,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        Action::SaveAndExit,
    ))
    .with_children(|p| {
        ui::icon(
            p,
            f,
            "sair",
            ui::MUTED(),
            if icons_only { 18.0 } else { 14.0 },
        );
        if icons_only {
            return;
        }
        p.spawn(Node {
            flex_grow: 1.0,
            ..default()
        })
        .with_children(|p| txt(p, &f.bold, 13.0, ui::MUTED(), tr!("Sair ao título")));
        txt(p, &f.bold, 11.0, ui::MUTED(), "Ctrl+Q");
    });
}

/// Os itens que o trilho mostra, em grupos (tela 50); o resto fica no "Mais".
const SHOWN: [&[Screen]; 3] = [
    &[Screen::Hub, Screen::Offers, Screen::Inbox, Screen::Calendar],
    &[
        Screen::Squad,
        Screen::Tactics,
        Screen::Matches,
        Screen::Finance,
        Screen::Contratacoes,
    ],
    &[Screen::Table],
];

/// O "Mais" aberto no compacto (tela 57): popover ao lado do trilho com as
/// telas que o trilho nao mostra, cada uma com a tecla; Esc, a propria tecla
/// ou um clique fora fecham. E uma camada [`Modal`]: o foco e as teclas
/// ficam nele enquanto aberto.
fn more_popover(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let rest: Vec<NavItem> = nav_groups(c)
        .into_iter()
        .flat_map(|g| g.1)
        .filter(|it| !SHOWN.iter().any(|grp| grp.contains(&it.screen)))
        .collect();
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        GlobalZIndex(18),
        Modal,
        Action::Menu,
    ))
    .with_children(|p| {
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(8),
                bottom: px(10),
                width: px(260),
                padding: UiRect::all(px(8)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(10)),
                ..col(2)
            },
            BackgroundColor(ui::ELEVATED()),
            BorderColor::all(ui::BORDER()),
            ui::elevation(2),
            // o clique dentro do popover nao chega ao fundo que fecha
            Action::Noop,
        ))
        .with_children(|p| {
            p.spawn(Node {
                padding: UiRect::new(px(4), px(0), px(2), px(6)),
                ..spaced(8)
            })
            .with_children(|p| {
                txt(p, &f.bold, 11.0, ui::MUTED(), tr!("MAIS TELAS"));
                p.spawn((
                    Node::default(),
                    BackgroundColor(Color::NONE),
                    ui::BtnStyle {
                        idle: Color::NONE,
                        hover: ui::SUBTLE(),
                    },
                    bevy::picking::hover::Hovered::default(),
                    ui::Hotkey(KeyCode::Escape),
                    Action::Menu,
                ))
                .with_children(|p| ui::kbd(p, f, tr!("Esc")));
            });
            for it in &rest {
                nav(p, g, f, it);
            }
            p.spawn((
                Node {
                    margin: UiRect::top(px(4)),
                    padding: UiRect::new(px(4), px(0), px(6), px(0)),
                    border: UiRect::top(px(1)),
                    ..default()
                },
                BorderColor::all(ui::BORDER()),
            ))
            .with_children(|p| {
                p.spawn(row(4)).with_children(|p| {
                    // as setas so existem na fonte mono
                    txt(p, &f.mono, 11.0, ui::MUTED(), "↑ ↓");
                    let t = tr!("escolhe · Enter abre · a letra abre direto");
                    txt(p, &f.regular, 11.0, ui::MUTED(), t);
                });
            });
        });
    });
}

/// O "Mais" aberto no celular (tela 67): folha que sobe de baixo, acima da
/// barra de navegacao, com as telas que a barra nao mostra em grade de 3.
fn more_sheet(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    const BAR: [Screen; 4] = [Screen::Hub, Screen::Offers, Screen::Inbox, Screen::Squad];
    let rest: Vec<NavItem> = nav_groups(c)
        .into_iter()
        .flat_map(|g| g.1)
        .filter(|it| !BAR.contains(&it.screen) && it.screen != Screen::Tactics)
        .collect();
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(58),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::End,
            ..default()
        },
        BackgroundColor(ui::SCRIM()),
        GlobalZIndex(18),
        Modal,
        Action::Menu,
    ))
    .with_children(|p| {
        p.spawn((
            Node {
                width: Val::Percent(100.0),
                max_height: Val::Percent(85.0),
                padding: UiRect::new(px(14), px(14), px(8), px(14)),
                border: UiRect::new(px(1), px(1), px(1), px(0)),
                border_radius: BorderRadius::top(px(16)),
                overflow: Overflow::scroll_y(),
                ..col(10)
            },
            BackgroundColor(ui::ELEVATED()),
            BorderColor::all(ui::BORDER()),
            ui::elevation(2),
            Action::Noop,
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: px(40),
                    height: px(4),
                    align_self: AlignSelf::Center,
                    border_radius: BorderRadius::all(px(2)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(ui::MUTED()),
            ));
            p.spawn(spaced(8)).with_children(|p| {
                txt(p, &f.bold, 15.0, ui::TEXT(), tr!("Mais telas"));
                txt(
                    p,
                    &f.regular,
                    11.0,
                    ui::MUTED(),
                    tr!("toque fora para fechar"),
                );
            });
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(8),
                row_gap: px(8),
                ..default()
            })
            .with_children(|p| {
                for it in &rest {
                    p.spawn((
                        Node {
                            // 3 por linha: (100% - 2 vaos de 8) / 3
                            width: Val::Percent(31.5),
                            height: px(74),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            row_gap: px(8),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(10)),
                            ..default()
                        },
                        BackgroundColor(ui::SURFACE()),
                        BorderColor::all(ui::BORDER()),
                        ui::BtnStyle {
                            idle: ui::SURFACE(),
                            hover: ui::SUBTLE(),
                        },
                        bevy::picking::hover::Hovered::default(),
                        Action::Go(it.screen),
                    ))
                    .with_children(|p| {
                        ui::icon(p, f, it.icon, ui::TEXT(), 22.0);
                        // "Treinos & Base" nao cabe no ladrilho: so "Treinos"
                        let name = it.name.split(" & ").next().unwrap_or(it.name);
                        txt(p, &f.bold, 12.0, ui::TEXT(), name);
                    });
                }
            });
        });
    });
}

/// O trilho de 60 px da janela estreita (C3, tela 50): os itens mais usados
/// so com o icone e "Mais" (⋯), que abre o menu inteiro no lugar do
/// conteudo. O menu completo fica montado e escondido para as teclas.
fn rail_bar(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let all: Vec<NavItem> = nav_groups(c).into_iter().flat_map(|g| g.1).collect();
    p.spawn((
        Node {
            width: px(RAIL_W),
            height: Val::Percent(100.0),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::axes(px(8), px(14)),
            row_gap: px(4),
            border: UiRect::right(px(1)),
            ..default()
        },
        BackgroundColor(ui::SURFACE()),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        p.spawn(Node {
            margin: UiRect::bottom(px(8)),
            ..default()
        })
        .with_children(|p| txt(p, &f.display, 20.0, ui::ACCENT(), "U"));
        for (i, group) in SHOWN.iter().enumerate() {
            let items: Vec<&NavItem> = all.iter().filter(|it| group.contains(&it.screen)).collect();
            if items.is_empty() {
                continue;
            }
            if i > 0 {
                rail_sep(p);
            }
            for it in items {
                let on = g.screen == it.screen;
                rail_item(p, f, it.icon, Action::Go(it.screen), on, it.count);
            }
        }
        rail_sep(p);
        rail_item(p, f, "mais", Action::Menu, g.menu, 0);
        p.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        p.spawn(Node {
            width: Val::Percent(100.0),
            ..col(0)
        })
        .with_children(|p| save_and_quit(p, f, true));
        // escondido: as teclas de todas as telas continuam valendo
        p.spawn(Node {
            display: Display::None,
            ..default()
        })
        .with_children(|p| {
            for it in &all {
                nav(p, g, f, it);
            }
        });
    });
}

fn rail_sep(p: P) {
    p.spawn((
        Node {
            width: px(32),
            height: px(1),
            margin: UiRect::vertical(px(4)),
            ..default()
        },
        BackgroundColor(ui::BORDER()),
    ));
}

fn rail_item(p: P, f: &Fonts, icon: &str, action: Action, on: bool, count: usize) {
    let idle = if on {
        ui::ACCENT().with_alpha(0.13)
    } else {
        Color::NONE
    };
    p.spawn((
        Node {
            width: px(44),
            height: px(40),
            border_radius: BorderRadius::all(px(8)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(idle),
        ui::BtnStyle {
            idle,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        action,
    ))
    .with_children(|p| {
        let color = if on { ui::ACCENT() } else { ui::MUTED() };
        ui::icon(p, f, icon, color, 20.0);
        if count > 0 {
            p.spawn(Node {
                position_type: PositionType::Absolute,
                right: px(-2),
                top: px(-4),
                ..default()
            })
            .with_children(|p| amber_badge(p, f, count));
        }
    });
}

/// A barra de cima (C6): Voltar, escudo, nome e data, o proximo jogo e o
/// saldo; a direita o "+1 dia", a acao principal e a ajuda. Na janela
/// estreita somem o proximo jogo e o saldo; no celular a acao principal vai
/// para o botao fixo acima da barra de baixo ([`phone_cta`]).
fn topbar(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let home = c.home();
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            min_height: px(60),
            padding: UiRect::axes(px(if g.phone { 12 } else { 22 }), px(8)),
            border: UiRect::bottom(px(1)),
            flex_shrink: 0.0,
            ..row(12)
        },
        BackgroundColor(ui::SURFACE()),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        if !g.history.is_empty() && !g.phone {
            let bs = Some((KeyCode::Backspace, ""));
            // janela estreita: so a seta, para o topo caber
            let t = if g.compact { "‹" } else { tr!("‹ Voltar") };
            button(p, f, Kind::Ghost, t, Action::Back, bs);
        }
        if let Some(club) = &home.club {
            crest(
                p,
                f,
                &club.name,
                Some(club.id),
                &c.club_colors(club.id),
                30.0,
            );
        }
        p.spawn(col(0)).with_children(|p| {
            let name = home
                .club
                .as_ref()
                .map_or(tr!("Sem clube").into(), |c| c.name.clone());
            txt(p, &f.bold, 15.0, ui::TEXT(), name);
            txt(p, &f.regular, 12.0, ui::MUTED(), c.date());
        });
        if let Some(m) = home.next_match.as_ref().filter(|_| !g.compact) {
            p.spawn((
                Node {
                    padding: UiRect::axes(px(12), px(7)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(7)),
                    ..row(6)
                },
                BorderColor::all(ui::BORDER()),
                BackgroundColor(ui::ELEVATED()),
            ))
            .with_children(|p| {
                let side = if m.home { tr!("Casa") } else { tr!("Fora") };
                let when = short_date(&m.date);
                let t = trf!("Próximo: {} vs {} · {}", side, m.opponent.name, when);
                txt(p, &f.bold, 13.0, ui::TEXT(), t);
            });
        }
        p.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        // C6/C10: "Saldo" e o dinheiro do clube (Caixa e so a de entrada)
        let saldo = uaifoot_engine::views::financas_view(&c.session.sim_state().world)
            .map(|v| v.caixa.0)
            .filter(|_| !g.compact && home.club.is_some());
        if let Some(cents) = saldo {
            p.spawn((
                Node {
                    padding: UiRect::axes(px(12), px(7)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(7)),
                    ..default()
                },
                BorderColor::all(ui::BORDER()),
            ))
            .with_children(|p| {
                let t = trf!("Saldo {}", ui::money(cents));
                txt(p, &f.bold, 13.0, ui::TEXT(), t);
            });
        }
        if !g.phone {
            primary_actions(p, g, f, c, true);
        }
        let help = Some((KeyCode::Slash, ""));
        button(p, f, Kind::Chip, "?", Action::Help, help);
    });
}

/// O "+1 dia" (`with_day`) e a acao principal do momento: Avancar, Parar, Ir
/// para o jogo, Apito inicial, Proxima temporada ou as decisoes pendentes.
fn primary_actions(p: P, g: &Game, f: &Fonts, c: &Career, with_day: bool) {
    let blocking = c.blocking().len();
    let space = Some((KeyCode::Space, tr!("Espaço")));
    // C7: o "+1 dia" fica a vista, desabilitado com o motivo, quando o
    // dia nao pode virar (pre-jogo, jogo do dia, fim da temporada)
    let day_off = |p: P, why: &str| {
        if with_day {
            ui::button_off(p, f, Kind::Secondary, tr!("+1 dia"), Some("D"), why, "");
        }
    };
    if blocking > 0 && g.screen != Screen::Inbox {
        day_off(p, tr!("Responda as decisões pendentes antes"));
        let t = trf!("Decisões pendentes ({})", blocking);
        button(p, f, Kind::Warn, &t, Action::Go(Screen::Inbox), space);
    } else if g.screen == Screen::PreMatch
        && let Some(why) = c
            .pre_match()
            .shown()
            .flatten()
            .as_ref()
            .and_then(block_reason)
    {
        // trava de escalacao: o motor recusaria o apito
        crate::ui::button_off(
            p,
            f,
            Kind::Primary,
            tr!("Apito inicial"),
            None,
            tr!("Escalação inválida"),
            &why,
        );
    } else if g.screen == Screen::PreMatch {
        day_off(p, tr!("Dia de jogo: comece a partida"));
        let a = Action::StartMatch;
        button(p, f, Kind::Primary, tr!("Apito inicial"), a, space);
    } else if c.pre_match().shown().flatten().is_some() {
        day_off(p, tr!("Dia de jogo: comece a partida"));
        let go = Action::Go(Screen::PreMatch);
        button(p, f, Kind::Primary, tr!("Ir para o jogo"), go, space);
    } else if g.screen == Screen::SeasonEnd {
        day_off(p, tr!("A temporada acabou"));
        let a = Action::AfterSeason;
        button(p, f, Kind::Primary, tr!("Próxima temporada"), a, space);
    } else if g.auto {
        day_off(p, tr!("O avanço já está rodando"));
        let a = Action::ToggleAdvance;
        button(p, f, Kind::Secondary, tr!("Parar"), a, space);
    } else if !c.must_choose_offer() && c.offers().free_clubs.is_empty() {
        // modo livre: a escolha so vale no dia zero, entao nada de avancar antes
        if with_day {
            let d = Some((KeyCode::KeyD, "D"));
            button(p, f, Kind::Secondary, tr!("+1 dia"), Action::StepDay, d);
        }
        let a = Action::ToggleAdvance;
        // celular (tela 60): o botao fixo diz ate onde o avanco vai
        let until = c.home().next_match.as_ref().map(|m| short_date(&m.date));
        match until.filter(|_| !with_day) {
            Some(d) => phone_advance(p, f, &trf!("até o jogo · {}", d)),
            None => button(p, f, Kind::Primary, tr!("Avançar"), a, space),
        }
    }
}

/// O Avancar do celular (tela 60): largura cheia, com a sub-linha de ate onde
/// o avanco vai ("até o jogo · 11/01"). Mesma acao e tecla do botao do topo.
fn phone_advance(p: P, f: &Fonts, sub: &str) {
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(px(14), px(8)),
            border_radius: BorderRadius::all(px(10)),
            ..ui::col(1)
        },
        BackgroundColor(ui::ACCENT()),
        ui::BtnStyle {
            idle: ui::ACCENT(),
            hover: ui::ACCENT_HOVER(),
        },
        bevy::picking::hover::Hovered::default(),
        ui::Hotkey(KeyCode::Space),
        Action::ToggleAdvance,
    ))
    .with_children(|p| {
        p.spawn(Node {
            align_self: AlignSelf::Center,
            ..default()
        })
        .with_children(|p| txt(p, &f.bold, 16.0, ui::ON_ACCENT(), tr!("Avançar")));
        p.spawn(Node {
            align_self: AlignSelf::Center,
            ..default()
        })
        .with_children(|p| txt(p, &f.regular, 12.0, ui::ON_ACCENT(), sub));
    });
}

/// Celular (C4): a acao principal num botao fixo de largura cheia, acima da
/// barra de baixo.
fn phone_cta(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    p.spawn(Node {
        width: Val::Percent(100.0),
        padding: UiRect::new(px(12), px(12), px(6), px(8)),
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|p| primary_actions(p, g, f, c, false));
}

/// `(etiqueta, texto)` de um evento do mundo. O motor ja filtra o que e
/// noticia (`noticia` em `views::home`); tipo sem texto proprio (os que outras
/// frentes vierem a emitir) aparece com um texto generico, nunca some.
fn world_event(kind: &str, subjects: &[String]) -> Option<(&'static str, String)> {
    let club = subjects.first().map_or("clube", String::as_str);
    let who = || subjects.get(1).map_or(tr!("Um jogador"), String::as_str);
    let coach = || {
        subjects
            .get(1)
            .filter(|n| !n.is_empty())
            .map_or(tr!("o treinador").to_owned(), |n| n.clone())
    };
    let pair = || match subjects {
        [a, b, ..] => format!("{a} x {b}"),
        _ => tr!("O jogo").into(),
    };
    Some(match kind {
        "partidaNaoRealizada" => (tr!("Jogo"), trf!("{} não aconteceu.", pair())),
        "vitoriaPorWo" => (tr!("Jogo"), trf!("{} termina em W.O.", pair())),
        "tecnicoDemitido" => (tr!("Técnicos"), trf!("{} demite {}.", club, coach())),
        "tecnicoContratado" => (
            tr!("Técnicos"),
            trf!("{} anuncia {} como técnico.", club, coach()),
        ),
        "ultimatoDado" => (
            tr!("Técnicos"),
            trf!("Diretoria do {} dá ultimato ao treinador.", club),
        ),
        "reuniaoDeAlerta" => (
            tr!("Técnicos"),
            trf!("Diretoria do {} chama o treinador para uma conversa.", club),
        ),
        "sondagensNoUltimato" => (
            tr!("Técnicos"),
            trf!("{} já sonda outros treinadores no mercado.", club),
        ),
        "protestoDaTorcida" => (
            tr!("Torcida"),
            trf!("Torcida do {} protesta contra o time.", club),
        ),
        "conviteDeSelecao" => (tr!("Seleção"), trf!("{} convida um treinador.", club)),
        "janelaDeConvocacao" => (
            tr!("Seleção"),
            trf!("{}: abriu a janela de convocação.", club),
        ),
        "recordeDeGoleada" => (tr!("Recorde"), trf!("{} aplica goleada histórica.", club)),
        "recordeDeArtilheiro" => (
            tr!("Recorde"),
            trf!("{} vira o artilheiro histórico do {}.", who(), club),
        ),
        "recordeDeInvencibilidade" => (
            tr!("Recorde"),
            trf!("{} bate o recorde de invencibilidade.", club),
        ),
        "classicoDisputado" => (tr!("Clássico"), trf!("Clássico encerrado: {}.", pair())),
        "premioConcedido" => (
            tr!("Prêmios"),
            trf!(
                "{} leva o prêmio de {}.",
                club,
                premio_nome(subjects.get(1).map_or("", String::as_str))
            ),
        ),
        "craqueConquistado" => (
            tr!("Prêmios"),
            trf!("{} conquista o título de Craque.", club),
        ),
        "mercado" => return mercado::feed_text(subjects),
        "estadioAlugado" => (tr!("Estádio"), trf!("Estádio do {} recebe um show.", club)),
        "propostaPatrocinio" => (tr!("Patrocínio"), trf!("Marca faz proposta ao {}.", club)),
        "metaDePatrocinio" => (
            tr!("Patrocínio"),
            trf!("{} bate a meta e ganha bônus.", club),
        ),
        "patrocinioEncerrado" => (
            tr!("Patrocínio"),
            trf!("Patrocínio do {} chega ao fim.", club),
        ),
        // C1: o campeao (ou o lider garantido) e a competicao
        "competicaoEncerrada" => (
            tr!("Título"),
            trf!(
                "{} é campeão: {}.",
                club,
                subjects.get(1).map_or("", String::as_str)
            ),
        ),
        "liderGarantido" => (
            tr!("Título"),
            trf!(
                "{} não pode mais ser alcançado na liderança: {}.",
                club,
                subjects.get(1).map_or("", String::as_str)
            ),
        ),
        "viradaDeTemporada" => (
            tr!("Temporada"),
            tr!("Temporada encerrada. Bola rolando em um novo ciclo.").into(),
        ),
        "mesIniciado" => (tr!("Calendário"), tr!("Começa um novo mês.").into()),
        "jogadorLesionado" => (tr!("Lesão"), trf!("{} se machuca ({}).", who(), club)),
        "lesaoEmTreino" => (
            tr!("Lesão"),
            trf!("{} se lesiona no treino ({}).", who(), club),
        ),
        "cartaoVermelho" => (tr!("Expulsão"), trf!("{} é expulso ({}).", who(), club)),
        "relatorioFinanceiro" => (tr!("Finanças"), trf!("Balanço do mês do {} fechado.", club)),
        "salariosAtrasados" => (tr!("Finanças"), trf!("{} atrasa os salários.", club)),
        "vendaForcada" => (
            tr!("Finanças"),
            trf!(
                "{} é obrigado a vender {} para fechar as contas.",
                club,
                who()
            ),
        ),
        // tipo novo (mercado, rumores...): texto generico com os envolvidos
        other => {
            let title = trait_name(other);
            let mut chars = title.chars();
            let mut t: String = chars
                .next()
                .map(|c| c.to_uppercase().chain(chars).collect())
                .unwrap_or_default();
            if !subjects.is_empty() {
                t = format!("{t}: {}", subjects.join(", "));
            }
            (tr!("Mundo"), format!("{t}."))
        }
    })
}

/// O nome de um tipo de premio (Story 14.3).
fn premio_nome(chave: &str) -> &'static str {
    match chave {
        "tecnicoDoMes" => tr!("Técnico do Mês"),
        "tecnicoDoAno" => tr!("Melhor Técnico"),
        "tecnicoRevelacao" => tr!("Técnico Revelação"),
        "melhorClube" => tr!("Melhor Clube"),
        "melhorPais" => tr!("Melhor País"),
        "melhorDaPosicao" => tr!("Melhor da Posição"),
        "bolaDeOuro" => tr!("Bola de Ouro"),
        "artilheiro" => tr!("Artilharia"),
        _ => tr!("Prêmio"),
    }
}

/// O resumo de um dia para o modal "Avançando…" (FR-19): resultados das
/// suas competicoes, eventos nao silenciosos e itens novos na Caixa.
pub fn day_log(c: &Career, day: uaifoot_engine::Date) -> crate::DayLog {
    const MAX_RESULTS: usize = 6;
    let d = c.day_digest(day);
    let mut lines = Vec::new();
    for r in d.results.iter().take(MAX_RESULTS) {
        let tag = if r.mine {
            tr!("Seu jogo")
        } else {
            tr!("Resultado")
        };
        let t = format!("{} {} x {} {}", r.home, r.score[0], r.score[1], r.away);
        lines.push((tag, t));
    }
    if d.results.len() > MAX_RESULTS {
        let more = d.results.len() - MAX_RESULTS;
        lines.push((
            tr!("Resultado"),
            trf!("e mais {} jogo(s) nas suas competições", more),
        ));
    }
    for e in &d.events {
        lines.extend(world_event(&e.kind, &e.subjects));
    }
    for i in c.inbox().iter().filter(|i| i.created_on == d.date) {
        let (title, text) = inbox_text(c, i);
        let tag = if i.kind == InboxKindDto::Proposta {
            tr!("Proposta")
        } else {
            tr!("Caixa")
        };
        lines.push((tag, format!("{title}. {text}")));
    }
    crate::DayLog {
        date: short_date(&d.date),
        weekday: weekday(day, true),
        lines,
    }
}

/// O dia da semana de `d`, curto ("Sex") ou inteiro ("Sexta-feira").
pub fn weekday(d: uaifoot_engine::Date, short: bool) -> &'static str {
    use uaifoot_core::Weekday as W;
    match (d.weekday(), short) {
        (W::Segunda, true) => tr!("Seg"),
        (W::Terca, true) => tr!("Ter"),
        (W::Quarta, true) => tr!("Qua"),
        (W::Quinta, true) => tr!("Qui"),
        (W::Sexta, true) => tr!("Sex"),
        (W::Sabado, true) => tr!("Sáb"),
        (W::Domingo, true) => tr!("Dom"),
        (W::Segunda, false) => tr!("Segunda-feira"),
        (W::Terca, false) => tr!("Terça-feira"),
        (W::Quarta, false) => tr!("Quarta-feira"),
        (W::Quinta, false) => tr!("Quinta-feira"),
        (W::Sexta, false) => tr!("Sexta-feira"),
        (W::Sabado, false) => tr!("Sábado"),
        (W::Domingo, false) => tr!("Domingo"),
    }
}

/// Quantos dias faltam para o proximo jogo do clube (`None` sem jogo marcado).
fn days_to_match(c: &Career) -> Option<i32> {
    let m = c.home().next_match?;
    let mut it = m.date.split('-').map(|x| x.parse::<i32>().ok());
    let (y, mo, d) = (it.next()??, it.next()??, it.next()??);
    let date = uaifoot_engine::Date::new(y, u8::try_from(mo).ok()?, u8::try_from(d).ok()?).ok()?;
    Some(date.days_since(c.today()).max(0))
}

/// O modal "Avançando…" (tela 24, E8): a data de hoje, quanto falta para o
/// jogo, os ultimos dias do mais novo e o resumo; "Parar" e "Ir para o jogo"
/// enquanto corre, "Fechar" e "Ir para o jogo" quando para. Clicar fora nao
/// fecha: so a confirmacao.
fn advancing_overlay(p: P, g: &Game, f: &Fonts, a: &crate::Advancing) {
    const SHOWN: usize = 5;
    // linhas por dia; o resto fica no Feed
    const DAY_LINES: usize = 3;
    let Some(c) = &g.career else { return };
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
        GlobalZIndex(15),
        Modal,
        Action::Noop,
    ))
    .with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(if g.phone { 340 } else { 640 }),
                max_width: Val::Percent(96.0),
                min_height: px(if g.phone { 0 } else { 520 }),
                max_height: Val::Percent(90.0),
                padding: UiRect::all(px(26)),
                row_gap: px(14),
                overflow: Overflow::clip(),
                ..card_node()
            },
        )
        .insert((Action::Noop, modal_shadow()))
        .with_children(|p| {
            p.spawn(spaced(12)).with_children(|p| {
                let t = if a.stopped {
                    tr!("AVANÇO PARADO")
                } else {
                    tr!("AVANÇANDO")
                };
                txt(p, &f.bold, 12.0, ui::ACCENT(), t);
                let names = [
                    tr!("Lento"),
                    tr!("Normal"),
                    tr!("Rápido"),
                    tr!("Instantâneo"),
                ];
                let i = crate::career::Ritmo::ALL
                    .iter()
                    .position(|r| *r == g.prefs.ritmo)
                    .unwrap_or(1);
                txt(
                    p,
                    &f.regular,
                    13.0,
                    ui::MUTED(),
                    trf!("Ritmo: {}", names[i]),
                );
            });
            p.spawn(Node {
                align_items: AlignItems::End,
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(8),
                ..spaced(12)
            })
            .with_children(|p| {
                let today = c.today();
                let d = format!(
                    "{}, {:02}/{:02}",
                    weekday(today, false),
                    today.day(),
                    today.month()
                );
                txt(p, &f.display, 30.0, ui::TEXT(), d);
                if let Some(n) = days_to_match(c) {
                    p.spawn(Node {
                        width: px(200),
                        align_items: AlignItems::End,
                        ..col(6)
                    })
                    .with_children(|p| {
                        let t = match n {
                            0 => tr!("hoje tem jogo").to_owned(),
                            1 => tr!("falta 1 dia para o jogo").to_owned(),
                            _ => trf!("faltam {} dias para o jogo", n),
                        };
                        txt(p, &f.regular, 12.0, ui::MUTED(), t);
                        // quanto do caminho ate o jogo ja passou neste avanco
                        let done = a.days.len() as f32;
                        let frac = done / (done + n as f32).max(1.0);
                        ui::meter(p, (frac * 100.0) as u8, ui::ACCENT());
                    });
                }
            });
            // os dias encolhem e cortam; o rodape com os botoes fica sempre a vista
            p.spawn(Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_height: px(0),
                overflow: Overflow::clip(),
                ..col(0)
            })
            .with_children(|p| {
                // parado, o modal nunca diz que ainda simula (bug 30 de 16/12)
                if a.days.is_empty() && !a.stopped {
                    label(p, f, tr!("Simulando o dia…"));
                }
                for d in a.days.iter().rev().take(SHOWN) {
                    p.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::vertical(px(12)),
                            border: UiRect::bottom(px(1)),
                            align_items: AlignItems::Start,
                            ..row(14)
                        },
                        BorderColor::all(ui::BORDER()),
                    ))
                    .with_children(|p| {
                        p.spawn(Node {
                            width: px(50),
                            flex_shrink: 0.0,
                            ..col(0)
                        })
                        .with_children(|p| {
                            txt(p, &f.bold, 15.0, ui::TEXT(), d.date.clone());
                            txt(p, &f.regular, 12.0, ui::MUTED(), d.weekday);
                        });
                        p.spawn(Node {
                            flex_grow: 1.0,
                            flex_shrink: 1.0,
                            ..col(6)
                        })
                        .with_children(|p| {
                            if d.lines.is_empty() {
                                label(p, f, tr!("Dia tranquilo, nada de novo."));
                            }
                            for (tag, t) in d.lines.iter().take(DAY_LINES) {
                                p.spawn(row(8)).with_children(|p| {
                                    pill(p, f, *tag, day_tag_color(tag));
                                    txt(p, &f.regular, 14.0, ui::TEXT(), t.clone());
                                });
                            }
                            if d.lines.len() > DAY_LINES {
                                let more = d.lines.len() - DAY_LINES;
                                label(p, f, trf!("e mais {} no Feed", more));
                            }
                        });
                    });
                }
            });
            p.spawn(Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                flex_shrink: 0.0,
                row_gap: px(8),
                ..row(10)
            })
            .with_children(|p| {
                p.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                })
                .with_children(|p| {
                    txt(p, &f.regular, 13.0, ui::MUTED(), advance_summary(a));
                });
                let esc = Some((KeyCode::Escape, tr!("Esc")));
                if a.stopped {
                    button(p, f, Kind::Ghost, tr!("Fechar"), Action::Dismiss, esc);
                } else {
                    button(p, f, Kind::Ghost, tr!("Parar"), Action::ToggleAdvance, esc);
                }
                if a.arrived || (!a.stopped && days_to_match(c).is_some()) {
                    let enter = Some((KeyCode::Enter, tr!("Enter")));
                    let t = tr!("Ir para o jogo");
                    button(p, f, Kind::Primary, t, Action::AdvanceGo, enter);
                }
            });
        });
    });
}

/// A cor da etiqueta de um dia do avanco (as tags ja vem traduzidas).
fn day_tag_color(tag: &str) -> Color {
    let is = |keys: &[&str]| keys.contains(&tag);
    if is(&[tr!("Seu jogo"), tr!("Proposta")]) {
        ui::ACCENT()
    } else if is(&[tr!("Lesão"), tr!("Expulsão"), tr!("Técnicos")]) {
        ui::DANGER()
    } else if is(&[tr!("Caixa")]) {
        ui::WARN()
    } else {
        ui::INFO()
    }
}

/// "Resumo: N dias · 2 Seu jogo · 1 Lesão": o que os dias do avanco
/// trouxeram, contado por etiqueta.
fn advance_summary(a: &crate::Advancing) -> String {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for (tag, _) in a.days.iter().flat_map(|d| &d.lines) {
        match counts.iter_mut().find(|(t, _)| t == tag) {
            Some((_, n)) => *n += 1,
            None => counts.push((tag, 1)),
        }
    }
    let mut parts = vec![trf!("{} dia(s)", a.days.len())];
    parts.extend(counts.iter().take(4).map(|(t, n)| format!("{n} {t}")));
    trf!("Resumo: {}", parts.join(" · "))
}

/// A sombra dos modais (D8: o nivel mais alto de elevacao).
pub fn modal_shadow() -> BoxShadow {
    ui::elevation(3)
}

/// `(dd/mm, etiqueta, texto)`: seus resultados e os fatos do mundo, do mais novo.
fn world_feed(c: &Career) -> Vec<(String, &'static str, String)> {
    let mut out: Vec<(String, String, &'static str, String)> = c
        .home()
        .feed
        .iter()
        .filter_map(|e| {
            let (tag, text) = world_event(&e.kind, &e.subjects)?;
            Some((e.date.clone(), short_date(&e.date), tag, text))
        })
        .collect();
    // resultados da ultima semana nas suas competicoes: os seus e alguns outros
    for back in 1..=7 {
        let Ok(day) = c.today().add_days(-back) else {
            break;
        };
        let d = c.day_digest(day);
        let others = d.results.iter().filter(|r| !r.mine).take(3);
        for r in d.results.iter().filter(|r| r.mine).chain(others) {
            let tag = if r.mine {
                tr!("Seu jogo")
            } else {
                tr!("Resultado")
            };
            let t = format!("{} {} x {} {}", r.home, r.score[0], r.score[1], r.away);
            out.push((d.date.clone(), short_date(&d.date), tag, t));
        }
    }
    out.sort_by(|a, b| b.0.cmp(&a.0));
    out.into_iter().map(|(_, d, tag, t)| (d, tag, t)).collect()
}

/// Tipos que o filtro do feed oferece (um por vez).
fn feed_tipos() -> [(EventKind, &'static str); 7] {
    [
        (EventKind::Mercado, tr!("Mercado")),
        (EventKind::ClassicoDisputado, tr!("Clássicos")),
        (EventKind::CraqueDoJogoEleito, tr!("Craque do jogo")),
        (EventKind::TecnicoDemitido, tr!("Demissões")),
        (EventKind::TecnicoContratado, tr!("Técnicos contratados")),
        (EventKind::PremioConcedido, tr!("Prêmios")),
        (EventKind::RecordeDeGoleada, tr!("Recordes")),
    ]
}

const FEED_POR_PAGINA: usize = 40;

/// Story 8.9: o feed do mundo inteiro, filtrado por clube, competição e tipo.
fn feed(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let w = &c.session.sim_state().world;
    let fl = g.feed;
    let base = crate::FeedFiltro { pagina: 0, ..fl };
    let req = uaifoot_engine::views::FeedRequest {
        filtro_clube: if fl.meu_clube { c.my_club() } else { None },
        filtro_competicao: fl.competicao.map(uaifoot_engine::CompetitionId),
        filtro_tipo: fl.tipo,
        offset: fl.pagina * FEED_POR_PAGINA,
        limit: FEED_POR_PAGINA,
    };
    let (itens, total) = uaifoot_engine::views::feed_page(w, &req);
    title_mono(p, f, tr!("Feed do mundo"));
    sized_card(p, card_node()).with_children(|p| {
        let items = [
            (false, tr!("Todos os clubes"), !fl.meu_clube),
            (true, tr!("Meu clube"), fl.meu_clube),
        ];
        chips(p, f, &items, |v, _| {
            Action::Feed(crate::FeedFiltro {
                meu_clube: v,
                ..base
            })
        });
        let comps: Vec<(Option<u32>, String)> = std::iter::once((None, tr!("Todas").to_owned()))
            .chain(
                c.my_tables()
                    .into_iter()
                    .filter_map(|t| Some((Some(c.competition_id(&t.0)?), t.0))),
            )
            .collect();
        let items: Vec<_> = comps
            .iter()
            .map(|(id, n)| (*id, n.as_str(), *id == fl.competicao))
            .collect();
        chips(p, f, &items, |v, _| {
            Action::Feed(crate::FeedFiltro {
                competicao: v,
                ..base
            })
        });
        let mut items = vec![(None, tr!("Notícias"), fl.tipo.is_none())];
        items.extend(
            feed_tipos()
                .iter()
                .map(|(k, n)| (Some(*k), *n, fl.tipo == Some(*k))),
        );
        chips(p, f, &items, |v, _| {
            Action::Feed(crate::FeedFiltro { tipo: v, ..base })
        });
    });
    sized_card(p, card_node()).with_children(|p| {
        let ate = (req.offset + itens.len()).min(total);
        label(
            p,
            f,
            trf!(
                "{} evento(s) · {} a {}",
                total,
                (req.offset + 1).min(total),
                ate
            ),
        );
        if itens.is_empty() {
            label(
                p,
                f,
                tr!("Nada com esses filtros nesta temporada nem na anterior."),
            );
        }
        for e in &itens {
            let (tag, t) =
                world_event(&e.kind, &e.subjects).unwrap_or((tr!("Evento"), e.kind.clone()));
            p.spawn(row(12)).with_children(|p| {
                txt(p, &f.mono, 12.0, ui::MUTED(), short_date(&e.date));
                pill(p, f, tag, ui::INFO());
                body(p, f, t);
            });
        }
        p.spawn(row(8)).with_children(|p| {
            if fl.pagina > 0 {
                let a = Action::Feed(crate::FeedFiltro {
                    pagina: fl.pagina - 1,
                    ..fl
                });
                button(p, f, Kind::Chip, tr!("Mais novos"), a, None);
            }
            if ate < total {
                let a = Action::Feed(crate::FeedFiltro {
                    pagina: fl.pagina + 1,
                    ..fl
                });
                button(p, f, Kind::Chip, tr!("Mais antigos"), a, None);
            }
        });
    });
}

// ================================================================ titulo e assistente

fn title(p: P, g: &Game, f: &Fonts) {
    centered(p).with_children(|p| {
        p.spawn(Node {
            align_items: AlignItems::Start,
            width: px(480),
            max_width: Val::Percent(100.0),
            ..col(14)
        })
        .with_children(|p| {
            pill(p, f, tr!("Motor em Rust · 100% offline"), ui::WARN());
            p.spawn(row(14)).with_children(|p| {
                txt(p, &f.mono, 64.0, ui::TEXT(), "UaiFoot");
                txt(p, &f.mono, 64.0, ui::ACCENT(), "1.0");
            });
            txt(
                p,
                &f.regular,
                17.0,
                ui::MUTED(),
                tr!(
                    "Futebol brasileiro em que o mundo vive sozinho. Você é o técnico: \
                 comece de baixo e construa uma carreira de décadas."
                ),
            );
            p.spawn(Node {
                height: px(8),
                ..default()
            });
            p.spawn(Node {
                width: Val::Percent(100.0),
                ..col(10)
            })
            .with_children(|p| {
                let enter = Some((KeyCode::Enter, tr!("Enter")));
                if g.has_save {
                    // story 16.1: o save mais recente, lido do `.meta`
                    if let Some(s) = crate::career::list_saves().first() {
                        continue_card(p, f, s);
                    }
                    button(
                        p,
                        f,
                        Kind::Primary,
                        tr!("Continuar carreira"),
                        Action::Continue,
                        enter,
                    );
                    let n = Some((KeyCode::KeyN, "N"));
                    button(
                        p,
                        f,
                        Kind::Secondary,
                        tr!("Novo jogo (assistente)"),
                        Action::NewGame,
                        n,
                    );
                } else {
                    button(
                        p,
                        f,
                        Kind::Primary,
                        tr!("Novo jogo (assistente)"),
                        Action::NewGame,
                        enter,
                    );
                }
                let l = Some((KeyCode::KeyL, "L"));
                let go = Action::Go(Screen::Saves);
                button(p, f, Kind::Secondary, tr!("Carregar jogo"), go, l);
                let e = Some((KeyCode::KeyE, "E"));
                let ed = Action::Ed(crate::editor::Ed::Start);
                button(p, f, Kind::Secondary, tr!("Editor de packs"), ed, e);
                // no navegador quem fecha e a aba
                if !cfg!(target_arch = "wasm32") {
                    button(
                        p,
                        f,
                        Kind::Ghost,
                        tr!("Sair"),
                        Action::Quit,
                        Some((KeyCode::Escape, tr!("Esc"))),
                    );
                }
            });
        });
        p.spawn(Node {
            height: px(40),
            ..default()
        });
        label(
            p,
            f,
            tr!("Espaço (Avançar) · letras abrem as telas · Esc (Voltar)"),
        );
    });
}

/// O que "Continuar" abre: escudo, técnico, clube, temporada e data.
fn continue_card(p: P, f: &Fonts, s: &crate::career::SaveSlot) {
    sized_card(
        p,
        Node {
            width: Val::Percent(100.0),
            ..card_node()
        },
    )
    .with_children(|p| {
        p.spawn(row(12)).with_children(|p| {
            save_crest(p, f, s, 40.0);
            p.spawn(col(2)).with_children(|p| {
                strong(p, f, format!("{} — {}", s.coach, s.club));
                label(
                    p,
                    f,
                    trf!("Temporada {} · {}{}", s.season, s.date, auto_tag(s)),
                );
            });
        });
    });
}

/// Escudo do clube do save; as cores vêm do `.meta`.
pub fn save_crest(p: P, f: &Fonts, s: &crate::career::SaveSlot, size: f32) {
    let colors = s.colors.clone().unwrap_or_else(|| {
        let (a, b) = ui::CLUB_FALLBACK;
        (a.into(), b.into())
    });
    // antes de abrir o save nao ha PNGs: o escudo sai pelas cores
    crest(p, f, &s.club, None, &colors, size);
}

/// ` · autosave` quando o último a gravar foi o autosave.
pub fn auto_tag(s: &crate::career::SaveSlot) -> &'static str {
    if s.auto { tr!(" · autosave") } else { "" }
}

fn input_box(p: P, f: &Fonts, value: &str, focused: bool, field: Field) {
    input_box_act(p, f, value, focused, Action::WizFocus(field));
}

/// [`input_box`] cujo clique dispara `action`.
fn input_box_act(p: P, f: &Fonts, value: &str, focused: bool, action: Action) {
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(px(12), px(9)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            ..row(2)
        },
        BackgroundColor(ui::BG()),
        BorderColor::all(if focused { ui::ACCENT() } else { ui::BORDER() }),
        ui::BtnStyle {
            idle: ui::BG(),
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        action,
    ))
    .with_children(|p| {
        txt(p, &f.regular, 16.0, ui::TEXT(), value.to_owned());
        if focused {
            txt(p, &f.regular, 16.0, ui::ACCENT(), "|");
        }
    });
}

fn attrs() -> [&'static str; 6] {
    [
        tr!("Tática"),
        tr!("Leitura de jogo"),
        tr!("Motivação"),
        tr!("Gestão de elenco"),
        tr!("Desenvolvimento"),
        tr!("Negociação"),
    ]
}

fn wiz_steps() -> [&'static str; 4] {
    [
        tr!("1. Mundo e seed"),
        tr!("2. Ficha do técnico"),
        tr!("3. Opções"),
        tr!("4. Resumo"),
    ]
}

fn licenses() -> [(Licenca, &'static str); 4] {
    [
        (Licenca::C, tr!("CBF C")),
        (Licenca::B, tr!("CBF B")),
        (Licenca::A, tr!("CBF A")),
        (Licenca::Pro, tr!("CBF Pro")),
    ]
}

fn coach_styles() -> [(PlayStyle, &'static str); 8] {
    [
        (PlayStyle::MarcacaoAlta, tr!("Marcação alta")),
        (PlayStyle::MarcacaoMedia, tr!("Marcação média")),
        (PlayStyle::MarcacaoBaixa, tr!("Marcação baixa")),
        (PlayStyle::ToqueCurto, tr!("Toque curto")),
        (PlayStyle::BolaLonga, tr!("Bola longa")),
        (PlayStyle::ContraAtaque, tr!("Contra-ataque")),
        (PlayStyle::AtacarPeloMeio, tr!("Pelo meio")),
        (PlayStyle::AtacarPelasLaterais, tr!("Pelas laterais")),
    ]
}

fn pasts() -> [(Option<NivelPassado>, &'static str); 4] {
    [
        (None, tr!("Nenhum")),
        (Some(NivelPassado::Amador), tr!("Amador")),
        (Some(NivelPassado::Profissional), tr!("Profissional")),
        (Some(NivelPassado::Internacional), tr!("Internacional")),
    ]
}

fn past_pos() -> [(Position, &'static str); 12] {
    [
        (Position::Gol, tr!("GOL")),
        (Position::Zag, tr!("ZAG")),
        (Position::Ld, tr!("LD")),
        (Position::Le, tr!("LE")),
        (Position::Ala, tr!("ALA")),
        (Position::Vol, tr!("VOL")),
        (Position::Mc, tr!("MC")),
        (Position::Mei, tr!("MEI")),
        (Position::Pd, tr!("PD")),
        (Position::Pe, tr!("PE")),
        (Position::Sa, tr!("SA")),
        (Position::Ca, tr!("CA")),
    ]
}

/// Pretensão salarial anual, em centavos (as faixas das divisões vão de
/// R$ 180 mil na estadual a R$ 6 mi na Série A).
fn salarios() -> [(i64, &'static str); 5] {
    [
        (0, tr!("Sem exigência")),
        (30_000_000, tr!("R$ 300 mil")),
        (100_000_000, tr!("R$ 1 mi")),
        (250_000_000, tr!("R$ 2,5 mi")),
        (500_000_000, tr!("R$ 5 mi")),
    ]
}

fn divs() -> [&'static str; 5] {
    [
        tr!("Série A"),
        tr!("Série B"),
        tr!("Série C"),
        tr!("Série D"),
        tr!("Estaduais"),
    ]
}

fn name_of<T: PartialEq + Copy>(list: &[(T, &'static str)], v: T) -> &'static str {
    list.iter().find(|(x, _)| *x == v).map_or("", |(_, n)| n)
}

/// Assistente de novo jogo em 4 etapas, como no prototipo.
fn new_game(p: P, g: &Game, f: &Fonts) {
    let w = &g.wizard;
    centered(p).with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(820),
                max_width: Val::Percent(100.0),
                max_height: Val::Percent(96.0),
                overflow: Overflow::scroll_y(),
                ..card_node()
            },
        )
        // a rolagem sobrevive a reconstrucao de cada clique
        .insert((Scrollable, ScrollPosition(Vec2::new(0.0, g.scroll))))
        .with_children(|p| {
            overline(p, f, tr!("Novo jogo"));
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                ..row(8)
            })
            .with_children(|p| {
                for (i, s) in wiz_steps().iter().enumerate() {
                    let i = i as u8;
                    let color = match i.cmp(&w.step) {
                        std::cmp::Ordering::Equal => ui::ACCENT(),
                        std::cmp::Ordering::Less => ui::TEXT(),
                        std::cmp::Ordering::Greater => ui::MUTED(),
                    };
                    pill(p, f, *s, color);
                }
            });
            match w.step {
                0 => wiz_world(p, w, f),
                1 => wiz_coach(p, w, f),
                2 => wiz_options(p, w, f),
                _ => wiz_summary(p, w, f),
            }
            p.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                margin: UiRect::top(px(8)),
                ..row(10)
            })
            .with_children(|p| {
                let esc = Some((KeyCode::Escape, tr!("Esc")));
                let back = if w.step == 0 {
                    Action::Go(Screen::Title)
                } else {
                    Action::WizStep(w.step - 1)
                };
                button(p, f, Kind::Ghost, tr!("Voltar"), back, esc);
                let enter = Some((KeyCode::Enter, tr!("Enter")));
                if w.step < 3 {
                    // tira o "N. " do passo; uma traducao sem ele sai inteira
                    let step = wiz_steps()[usize::from(w.step) + 1];
                    let step = step.split_once(". ").map_or(step, |(_, t)| t);
                    let next = trf!("Próximo: {}", step);
                    button(
                        p,
                        f,
                        Kind::Primary,
                        &next,
                        Action::WizStep(w.step + 1),
                        enter,
                    );
                } else {
                    let ok = w.points_left() == 0;
                    let kind = if ok { Kind::Primary } else { Kind::Secondary };
                    button(
                        p,
                        f,
                        kind,
                        tr!("Começar carreira"),
                        Action::StartCareer,
                        enter,
                    );
                }
            });
        });
    });
}

fn wiz_world(p: P, w: &crate::Wizard, f: &Fonts) {
    title_mono(p, f, tr!("Mundo e seed"));
    label(
        p,
        f,
        tr!("Mesmo pack + mesma seed + mesmas decisões = o mesmo mundo."),
    );
    kv(
        p,
        f,
        tr!("Pack"),
        w.pack.as_ref().map_or("—".into(), |(_, id)| id.clone()),
    );
    // story 16.3: um .uaipack de fora entra pela mesma importacao dos saves
    p.spawn(row(8)).with_children(|p| {
        button(
            p,
            f,
            Kind::Chip,
            tr!("Importar .uaipack"),
            Action::ImportSaves,
            None,
        );
        #[cfg(not(target_arch = "wasm32"))]
        label(
            p,
            f,
            trf!("lê de {}", crate::career::exchange_dir().display()),
        );
    });
    // story 15.4: os exportados pelo editor de packs tambem servem
    if w.packs.len() > 1 {
        let names: Vec<String> = w.packs.iter().map(|n| editor::pack_label(n)).collect();
        let items: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(i, n)| (i, n.as_str(), i == w.pack_idx))
            .collect();
        chips(p, f, &items, |i, _| Action::WizPack(i));
    }
    label(p, f, tr!("Seed (clique para digitar)"));
    p.spawn(row(6)).with_children(|p| {
        p.spawn(Node {
            flex_grow: 1.0,
            ..default()
        })
        .with_children(|p| {
            input_box(p, f, &w.seed, w.focus == Some(Field::Seed), Field::Seed);
        });
        button(p, f, Kind::Chip, tr!("Sortear"), Action::WizSeed, None);
    });
    overline(p, f, tr!("Países ativos (ligas simuladas)"));
    let nomes: Vec<String> = w
        .paises
        .iter()
        .map(|c| trf!("{} · {} clubes", c.nome, c.clubes))
        .collect();
    let items: Vec<_> = w
        .paises
        .iter()
        .zip(&nomes)
        .map(|(c, n)| (c.id, n.as_str(), w.ativos.contains(&c.id)))
        .collect();
    toggles(p, f, &items, |v, _| Action::WizPais(v));
    let limite = crate::Wizard::limite_paises();
    if w.ativos.len() > limite {
        txt(
            p,
            &f.bold,
            14.0,
            ui::WARN(),
            trf!(
                "Mais de {} países ativos: os dias ficam mais lentos e o save maior.",
                limite
            ),
        );
    } else {
        label(
            p,
            f,
            tr!("Os outros países seguem como seleções e adversários continentais, sem liga."),
        );
    }
    if w.grupos.is_empty() {
        return;
    }
    overline(
        p,
        f,
        tr!("Competições (desligadas não geram jogos nem vagas)"),
    );
    let nomes: Vec<String> = w
        .grupos
        .iter()
        .map(|(g, comps)| format!("{} ({})", grupo_nome(*g), comps.len()))
        .collect();
    let items: Vec<_> = w
        .grupos
        .iter()
        .zip(&nomes)
        .map(|((g, _), n)| (*g, n.as_str(), !w.desligados.contains(g)))
        .collect();
    toggles(p, f, &items, |v, _| Action::WizGrupo(v));
}

/// FR-51: o nome do grupo de competicoes no assistente.
fn grupo_nome(g: uaifoot_engine::GrupoCompeticao) -> &'static str {
    use uaifoot_engine::GrupoCompeticao as G;
    match g {
        G::Estaduais => tr!("Estaduais"),
        G::CopasRegionais => tr!("Copas regionais"),
        G::Continentais => tr!("Continentais"),
        G::Selecoes => tr!("Seleções"),
    }
}

fn wiz_coach(p: P, w: &crate::Wizard, f: &Fonts) {
    title_mono(p, f, tr!("Ficha do técnico"));
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(16)
    })
    .with_children(|p| {
        p.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            ..col(6)
        })
        .with_children(|p| {
            label(p, f, tr!("Nome (clique para digitar)"));
            input_box(p, f, &w.name, w.focus == Some(Field::Name), Field::Name);
        });
        p.spawn(col(6)).with_children(|p| {
            label(p, f, tr!("Idade (25 a 75)"));
            p.spawn(row(8)).with_children(|p| {
                button(p, f, Kind::Chip, "-", Action::WizAge(-1), None);
                txt(p, &f.mono, 17.0, ui::TEXT(), w.age.to_string());
                button(p, f, Kind::Chip, "+", Action::WizAge(1), None);
            });
        });
    });
    label(p, f, tr!("Nacionalidade"));
    let items: Vec<_> = w
        .nations
        .iter()
        .enumerate()
        .map(|(i, (_, n))| (i, n.as_str(), i == w.nation))
        .collect();
    chips(p, f, &items, |i, _| Action::WizNation(i));
    label(
        p,
        f,
        tr!("Estado natal (clubes do seu estado preferem você)"),
    );
    let items: Vec<_> = crate::UFS
        .iter()
        .enumerate()
        .map(|(i, u)| (i, *u, i == w.uf))
        .collect();
    chips(p, f, &items, |i, _| Action::WizUf(i));
    label(p, f, tr!("Licença"));
    let items = licenses().map(|(l, n)| (l, n, l == w.license));
    chips(p, f, &items, |l, _| Action::WizLicense(l));
    label(
        p,
        f,
        tr!("Estilo de jogo (pesa na afinidade com os clubes)"),
    );
    let items = coach_styles().map(|(s, n)| (s, n, s == w.style));
    chips(p, f, &items, |s, _| Action::WizStyle(s));
    label(
        p,
        f,
        tr!("Passado como atleta (sem passado, só Série D e estaduais fazem proposta)"),
    );
    let items = pasts().map(|(v, n)| (v, n, v == w.past));
    chips(p, f, &items, |v, _| Action::WizPast(v));
    if w.past.is_some() {
        label(p, f, tr!("Posição em que jogou"));
        let items = past_pos().map(|(v, n)| (v, n, v == w.past_pos));
        chips(p, f, &items, |v, _| Action::WizPastPos(v));
    }
    label(p, f, tr!("Formação preferida"));
    let items: Vec<_> = w
        .formations
        .iter()
        .map(|fm| (fm.clone(), fm.as_str(), *fm == w.formation))
        .collect();
    chips(p, f, &items, |v, _| Action::WizFormation(v));
    label(
        p,
        f,
        tr!("Pretensão salarial por ano (quanto mais alta, menos clubes pequenos ligam)"),
    );
    let items = salarios().map(|(v, n)| (v, n, v == w.salario));
    chips(p, f, &items, |v, _| Action::WizSalario(v));
    label(p, f, tr!("Divisão mais baixa que aceita treinar"));
    let items = [1u8, 2, 3, 4, 5].map(|d| (d, divs()[usize::from(d - 1)], d == w.div_min));
    chips(p, f, &items, |v, _| Action::WizDivMin(v));
    label(
        p,
        f,
        tr!("Seleção-alvo (o sonho: a tela Seleção mostra o caminho até ela)"),
    );
    let mut items: Vec<_> = vec![(None, tr!("Nenhuma"), w.alvo.is_none())];
    items.extend(
        w.nations
            .iter()
            .map(|(id, n)| (Some(*id), n.as_str(), w.alvo == Some(*id))),
    );
    chips(p, f, &items, |v, _| Action::WizAlvo(v));
    label(p, f, tr!("Apresentação (opcional, clique para digitar)"));
    // vazio, um espaco mantem a altura da caixa
    let bio = if w.bio.is_empty() { " " } else { &w.bio };
    input_box(p, f, bio, w.focus == Some(Field::Bio), Field::Bio);
    p.spawn(spaced(8)).with_children(|p| {
        label(p, f, tr!("Atributos (1 a 20, soma 30)"));
        p.spawn(row(10)).with_children(|p| {
            let left = w.points_left();
            let color = if left == 0 { ui::ACCENT() } else { ui::WARN() };
            txt(p, &f.bold, 15.0, color, trf!("{} ponto(s) livres", left));
            if let Some(r) = w.reputation() {
                let t = trf!("Reputação inicial: {}", ui::decimal(r, 3, 1));
                pill(p, f, t, ui::INFO());
            }
        });
    });
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(8),
        ..row(12)
    })
    .with_children(|p| {
        for (i, name) in attrs().iter().enumerate() {
            p.spawn((
                Node {
                    width: px(370),
                    max_width: Val::Percent(100.0),
                    padding: UiRect::axes(px(12), px(6)),
                    border_radius: BorderRadius::all(px(8)),
                    ..spaced(8)
                },
                BackgroundColor(ui::ELEVATED()),
            ))
            .with_children(|p| {
                body(p, f, *name);
                p.spawn(row(8)).with_children(|p| {
                    button(p, f, Kind::Chip, "-", Action::WizAttr(i, -1), None);
                    p.spawn(Node {
                        width: px(24),
                        justify_content: JustifyContent::Center,
                        ..default()
                    })
                    .with_children(|p| {
                        txt(p, &f.mono, 17.0, ui::TEXT(), w.attrs[i].to_string());
                    });
                    button(p, f, Kind::Chip, "+", Action::WizAttr(i, 1), None);
                });
            });
        }
    });
}

fn wiz_options(p: P, w: &crate::Wizard, f: &Fonts) {
    title_mono(p, f, tr!("Opções"));
    label(
        p,
        f,
        tr!("Tudo aqui muda depois em Configurações, inclusive o VAR por competição."),
    );
    overline(p, f, tr!("Nível de caos"));
    let items = [
        (0, tr!("Calmo")),
        (25, tr!("Baixo")),
        (50, tr!("Padrão")),
        (75, tr!("Alto")),
        (100, tr!("Máximo")),
    ]
    .map(|(v, n)| (v, n, w.caos == v));
    chips(p, f, &items, |v, _| Action::WizCaos(v));
    overline(p, f, tr!("Autosave"));
    let items = [
        (1, tr!("Todo dia")),
        (7, tr!("Semanal")),
        (15, tr!("Quinzenal")),
        (30, tr!("Mensal")),
    ]
    .map(|(v, n)| (v, n, w.autosave == v));
    chips(p, f, &items, |v, _| Action::WizAutosave(v));
    wiz_difficulty(p, w, f);
}

/// Preset de dificuldade (FR-43): os multiplicadores do personalizado vao de
/// 50% a 200%.
fn wiz_difficulty(p: P, w: &crate::Wizard, f: &Fonts) {
    use uaifoot_engine::{DifficultyPreset as D, Dificuldade};
    overline(p, f, tr!("Modo de jogo"));
    let items = [
        (false, tr!("Carreira (propostas)"), !w.livre),
        (true, tr!("Livre (escolha qualquer clube)"), w.livre),
    ];
    chips(p, f, &items, |v, _| Action::WizLivre(v));
    overline(p, f, tr!("Dificuldade"));
    let cur = w.dificuldade;
    let custom = D::Personalizado(cur.dificuldade());
    let items = [
        (D::Classico, tr!("Clássico")),
        (D::Desafiador, tr!("Desafiador (Overhaul)")),
        (custom, tr!("Personalizado")),
    ]
    .map(|(v, n)| {
        (
            v,
            n,
            std::mem::discriminant(&v) == std::mem::discriminant(&cur),
        )
    });
    chips(p, f, &items, |v, _| Action::WizDificuldade(v));
    let D::Personalizado(d) = cur else {
        return;
    };
    type Campo = fn(&mut Dificuldade) -> &mut u16;
    let campos: [(&str, Campo); 4] = [
        (tr!("Fadiga"), |d| &mut d.fadiga_bps),
        (tr!("Duração das lesões"), |d| &mut d.lesao_bps),
        (tr!("Agressividade da IA no mercado"), |d| {
            &mut d.ia_mercado_bps
        }),
        (tr!("Rigor da diretoria"), |d| &mut d.diretoria_bps),
    ];
    for (nome, campo) in campos {
        overline(p, f, nome);
        let mut copia = d;
        let atual = *campo(&mut copia);
        let items = [
            (5_000, "50%"),
            (7_500, "75%"),
            (10_000, "100%"),
            (15_000, "150%"),
            (20_000, "200%"),
        ]
        .map(|(v, n)| {
            let mut novo = d;
            *campo(&mut novo) = v;
            (D::Personalizado(novo), n, atual == v)
        });
        chips(p, f, &items, |v, _| Action::WizDificuldade(v));
    }
}

fn wiz_summary(p: P, w: &crate::Wizard, f: &Fonts) {
    title_mono(p, f, tr!("Resumo"));
    let nation = w.nations.get(w.nation).map_or("—", |n| n.1.as_str());
    kv(p, f, tr!("Técnico"), w.name.trim().to_owned());
    kv(
        p,
        f,
        tr!("Idade · nacionalidade · estado"),
        trf!("{} anos · {} · {}", w.age, nation, crate::UFS[w.uf]),
    );
    kv(p, f, tr!("Licença"), name_of(&licenses(), w.license).into());
    kv(
        p,
        f,
        tr!("Estilo"),
        name_of(&coach_styles(), w.style).into(),
    );
    let passado = match w.past {
        Some(_) => format!(
            "{} · {}",
            name_of(&pasts(), w.past),
            name_of(&past_pos(), w.past_pos)
        ),
        None => name_of(&pasts(), w.past).into(),
    };
    kv(p, f, tr!("Passado"), passado);
    kv(p, f, tr!("Formação preferida"), w.formation.clone());
    kv(
        p,
        f,
        tr!("Pretensões"),
        trf!(
            "{} · até a {}",
            name_of(&salarios(), w.salario),
            divs()[usize::from(w.div_min.clamp(1, 5) - 1)]
        ),
    );
    let alvo = w
        .alvo
        .and_then(|a| w.nations.iter().find(|n| n.0 == a))
        .map_or(tr!("Nenhuma").into(), |n| n.1.clone());
    kv(p, f, tr!("Seleção-alvo"), alvo);
    if !w.bio.trim().is_empty() {
        kv(p, f, tr!("Apresentação"), w.bio.trim().to_owned());
    }
    let attrs = attrs()
        .iter()
        .zip(w.attrs)
        .map(|(n, v)| format!("{n} {v}"))
        .collect::<Vec<_>>()
        .join(" · ");
    kv(p, f, tr!("Atributos"), attrs);
    kv(p, f, tr!("Seed"), w.seed.clone());
    let ativos: Vec<&str> = w
        .paises
        .iter()
        .filter(|c| w.ativos.contains(&c.id))
        .map(|c| c.nome.as_str())
        .collect();
    kv(p, f, tr!("Países ativos"), ativos.join(", "));
    if !w.desligados.is_empty() {
        let fora: Vec<&str> = w.desligados.iter().map(|&g| grupo_nome(g)).collect();
        kv(p, f, tr!("Competições desligadas"), fora.join(", "));
    }
    kv(
        p,
        f,
        tr!("Caos · autosave"),
        trf!("{} · a cada {} dia(s)", w.caos, w.autosave),
    );
    let dif = match w.dificuldade {
        uaifoot_engine::DifficultyPreset::Classico => tr!("Clássico"),
        uaifoot_engine::DifficultyPreset::Desafiador => tr!("Desafiador (Overhaul)"),
        uaifoot_engine::DifficultyPreset::Personalizado(_) => tr!("Personalizado"),
    };
    kv(p, f, tr!("Dificuldade"), dif.into());
    let modo = if w.livre {
        tr!("Livre")
    } else {
        tr!("Carreira")
    };
    kv(p, f, tr!("Modo"), modo.into());
    match w.reputation() {
        Some(r) => kv(
            p,
            f,
            tr!("Reputação inicial"),
            trf!("{} de 10", ui::decimal(r, 3, 1)),
        ),
        None => txt(
            p,
            &f.bold,
            14.0,
            ui::WARN(),
            tr!("Ficha incompleta: confira o nome e distribua os 30 pontos."),
        ),
    }
    label(
        p,
        f,
        tr!("Depois de começar, as propostas dos clubes chegam nos primeiros dias."),
    );
}

// ================================================================ propostas

/// Story 18.3: a divisão no país do clube; fora do Brasil, pelo número.
// ponytail: o Brasil pelo nome do pack; um nome de divisão por liga quando
// outro pack trouxer séries próprias
fn division_of(d: u8, country: &str) -> String {
    match country {
        "Brasil" | "" => division_name(d),
        _ => trf!("Divisão {} · {}", d, country),
    }
}

fn division_name(d: u8) -> String {
    match d {
        1..=4 => trf!("Série {}", ["A", "B", "C", "D"][usize::from(d - 1)]),
        _ => tr!("Estadual").into(),
    }
}

fn kv(p: P, f: &Fonts, k: &str, v: String) {
    p.spawn(spaced(8)).with_children(|p| {
        label(p, f, k);
        strong(p, f, v);
    });
}

/// Modo livre: o catalogo de clubes por divisao; um clique assume o clube.
fn free_clubs(p: P, g: &Game, f: &Fonts, o: &uaifoot_engine::views::OffersView) {
    let Some(c) = &g.career else { return };
    label(
        p,
        f,
        tr!("Modo livre: escolha qualquer clube para começar. Sem propostas nem disputa."),
    );
    let div = g
        .club_division
        .unwrap_or(o.divisions.first().copied().unwrap_or(1));
    let names: Vec<_> = o.divisions.iter().map(|&d| (d, division_name(d))).collect();
    let items: Vec<_> = names
        .iter()
        .map(|(d, n)| (*d, n.as_str(), *d == div))
        .collect();
    chips(p, f, &items, |d, _| Action::ClubDivision(Some(d)));
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(10),
        ..row(10)
    })
    .with_children(|p| {
        for fc in o.free_clubs.iter().filter(|x| x.division == div) {
            sized_card(
                p,
                Node {
                    width: px(250),
                    ..card_node()
                },
            )
            .with_children(|p| {
                p.spawn(row(10)).with_children(|p| {
                    crest(
                        p,
                        f,
                        &fc.club.name,
                        Some(fc.club.id),
                        &c.club_colors(fc.club.id),
                        36.0,
                    );
                    p.spawn(col(0)).with_children(|p| {
                        txt(p, &f.bold, 15.0, ui::TEXT(), fc.club.name.clone());
                        let uf = fc.state.clone().unwrap_or_default();
                        label(p, f, format!("{} {uf}", division_name(fc.division)));
                    });
                });
                button(
                    p,
                    f,
                    Kind::Primary,
                    tr!("Assumir"),
                    Action::ChooseClub(fc.club.id),
                    None,
                );
            });
        }
    });
}

fn offers(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let o = c.offers();
    title_mono(p, f, tr!("Mercado de técnicos"));
    if !o.free_clubs.is_empty() {
        return free_clubs(p, g, f, &o);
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
                if offer.round > 0 {
                    pill(p, f, tr!("Contraproposta da diretoria"), ui::INFO());
                }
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

/// `?`: os atalhos de teclado (todos tem botao equivalente).
fn help_overlay(p: P, f: &Fonts) {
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
        Action::Dismiss,
    ))
    .with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(1060),
                max_width: Val::Percent(96.0),
                max_height: Val::Percent(92.0),
                padding: UiRect::all(px(26)),
                row_gap: px(18),
                ..card_node()
            },
        )
        .insert((Action::Noop, modal_shadow()))
        .with_children(|p| {
            p.spawn(spaced(12)).with_children(|p| {
                txt(p, &f.display, 24.0, ui::TEXT(), tr!("Atalhos"));
                let esc = Some((KeyCode::Escape, tr!("Esc")));
                button(p, f, Kind::Ghost, tr!("Fechar"), Action::Dismiss, esc);
            });
            let telas: [(&str, &str); 18] = [
                ("H", tr!("Início")),
                ("I", tr!("Caixa de entrada")),
                ("C", tr!("Calendário")),
                ("E", tr!("Elenco")),
                ("A", tr!("Tática")),
                ("P", tr!("Partidas")),
                ("R", tr!("Treinos & Base")),
                ("F", tr!("Finanças")),
                ("M", tr!("Meu clube")),
                ("J", tr!("Contratações")),
                ("B", tr!("Clubes")),
                ("N", tr!("Feed")),
                ("T", tr!("Competições")),
                ("O", tr!("Técnicos")),
                ("L", tr!("Seleção")),
                ("K", tr!("Carreira")),
                ("V", tr!("Saves")),
                ("G", tr!("Configurações")),
            ];
            let acoes = [
                (
                    tr!("Espaço"),
                    tr!("botão principal (Avançar, Apito, Continuar)"),
                ),
                ("D", tr!("+1 dia")),
                ("F5", tr!("salvar")),
                ("Ctrl+K", tr!("buscar qualquer nome")),
                (tr!("Esc"), tr!("voltar ou fechar")),
                ("X", tr!("comparar jogadores")),
                ("Ctrl+Q", tr!("sair ao título")),
            ];
            let ao_vivo = [
                ("Q W E R Y", tr!("postura")),
                (tr!("Espaço"), tr!("pausar")),
                ("1 2 3", tr!("velocidade")),
                ("T", tr!("substituir")),
                ("F", tr!("outras formações")),
                ("S", tr!("pular para o fim")),
                ("Tab", tr!("fila de avisos")),
            ];
            let column = |p: P, title: Option<&str>, items: &[(&str, &str)]| {
                p.spawn(Node {
                    min_width: px(220),
                    flex_grow: 1.0,
                    ..col(8)
                })
                .with_children(|p| {
                    // a coluna sem titulo continua a anterior (Telas em duas)
                    txt(p, &f.bold, 12.0, ui::MUTED(), title.unwrap_or(" "));
                    for (k, v) in items {
                        p.spawn(row(10)).with_children(|p| {
                            ui::kbd(p, f, k);
                            txt(p, &f.regular, 14.0, ui::TEXT(), *v);
                        });
                    }
                });
            };
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(16),
                align_items: AlignItems::Start,
                ..row(24)
            })
            .with_children(|p| {
                column(p, Some(tr!("TELAS")), &telas[..9]);
                column(p, None, &telas[9..]);
                column(p, Some(tr!("AÇÕES")), &acoes);
                column(p, Some(tr!("AO VIVO")), &ao_vivo);
            });
            p.spawn((
                Node {
                    padding: UiRect::axes(px(12), px(10)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(ui::ELEVATED()),
            ))
            .with_children(|p| {
                let t =
                    tr!("Com um modal aberto, só os atalhos dele valem (ex.: 1 2 3 na preleção).");
                txt(p, &f.regular, 13.0, ui::TEXT(), t);
            });
        });
    });
}

/// Dialogo da acao irreversivel: valores e consequencia antes de assinar.
fn accept_dialog(p: P, g: &Game, f: &Fonts, id: u32) {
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

// ================================================================ inicio

fn hub(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let home = c.home();
    let club_name = home
        .club
        .as_ref()
        .map(|c| c.name.clone())
        .unwrap_or_default();
    p.spawn(col(2)).with_children(|p| {
        title_mono(p, f, trf!("Painel do Técnico — {}", club_name));
        let (coach, _) = c.coach().unwrap_or_default();
        label(p, f, coach);
    });
    let blocking = c.blocking().len();
    if blocking > 0 {
        p.spawn((
            Node {
                padding: UiRect::axes(px(16), px(12)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(12)),
                ..spaced(10)
            },
            BackgroundColor(ui::WARN().with_alpha(0.1)),
            BorderColor::all(ui::WARN().with_alpha(0.45)),
        ))
        .with_children(|p| {
            body(
                p,
                f,
                trf!(
                    "Avanço pausado: {} decisão(ões) urgente(s) na Caixa de entrada.",
                    blocking
                ),
            );
            let go = Action::Go(Screen::Inbox);
            button(
                p,
                f,
                Kind::Warn,
                tr!("Ir para a Caixa de entrada"),
                go,
                None,
            );
        });
    }
    // story 8.7: o choque de agenda e a convocacao aberta, a um clique
    clash_card(p, c, f);
    if c.callup_open() && c.my_nation().is_some() {
        p.spawn(spaced(10)).with_children(|p| {
            body(p, f, tr!("Convocação aberta: escolha a lista da seleção."));
            let go = Action::Go(Screen::National);
            button(p, f, Kind::Secondary, tr!("Convocar"), go, None);
        });
    }
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(18)
    })
    .with_children(|p| {
        p.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            ..col(18)
        })
        .with_children(|p| {
            next_match_card(p, c, f);
            p.spawn(Node {
                align_items: AlignItems::Stretch,
                ..row(18)
            })
            .with_children(|p| {
                if let Some(conf) = &home.confidence {
                    sized_card(p, grow()).with_children(|p| {
                        overline(p, f, tr!("Confiança"));
                        for (name, v) in
                            [(tr!("Diretoria"), conf.board), (tr!("Torcida"), conf.fans)]
                        {
                            p.spawn(spaced(8)).with_children(|p| {
                                label(p, f, name);
                                // a palavra junto do numero: nada so pela cor
                                let t = format!("{v} · {}", tone_word(v));
                                txt(p, &f.mono, 14.0, tone(v), t);
                            });
                            ui::meter(p, v, tone(v));
                        }
                        if conf.goal.is_some() {
                            txt(
                                p,
                                &f.bold,
                                14.0,
                                ui::WARN(),
                                tr!("Sob meta curta da diretoria."),
                            );
                        }
                        let world = &c.session.sim_state().world;
                        for (marca, metas) in uaifoot_engine::views::metas_de_patrocinio(world) {
                            for m in &metas {
                                let t = trf!("Meta {}: {}", marca, gestao::texto_meta(m));
                                label(p, f, t);
                            }
                        }
                    });
                }
                if let Some(st) = &home.main_standings {
                    sized_card(p, grow()).with_children(|p| {
                        overline(p, f, tr!("Sua posição"));
                        p.spawn(row(10)).with_children(|p| {
                            let pos = format!("{}º", st.my_position);
                            txt(p, &f.mono, 40.0, ui::TEXT(), pos);
                            label(p, f, trf!("de {}", st.total));
                        });
                        label(p, f, st.competition_name.clone());
                    });
                }
            });
            sized_card(p, card_node()).with_children(|p| {
                let items = world_feed(c);
                p.spawn(spaced(8)).with_children(|p| {
                    overline(p, f, tr!("Feed do mundo"));
                    p.spawn(row(8)).with_children(|p| {
                        label(p, f, trf!("{} evento(s)", items.len()));
                        let go = Action::Go(Screen::Feed);
                        button(p, f, Kind::Chip, tr!("Ver tudo e filtrar"), go, None);
                    });
                });
                if items.is_empty() {
                    label(p, f, tr!("Nada rolou ainda. Avance o calendário."));
                }
                for (d, tag, t) in items.into_iter().take(6) {
                    p.spawn(row(12)).with_children(|p| {
                        txt(p, &f.mono, 12.0, ui::MUTED(), d);
                        pill(p, f, tag, ui::INFO());
                        body(p, f, t);
                    });
                }
            });
        });
        if let Some(st) = &home.main_standings {
            sized_card(
                p,
                Node {
                    width: px(380),
                    max_width: Val::Percent(100.0),
                    ..card_node()
                },
            )
            .with_children(|p| {
                p.spawn(spaced(8)).with_children(|p| {
                    overline(p, f, st.competition_name.clone());
                    button(
                        p,
                        f,
                        Kind::Chip,
                        tr!("Ver todas"),
                        Action::Go(Screen::Table),
                        None,
                    );
                });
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
    });
}

fn next_match_card(p: P, c: &Career, f: &Fonts) {
    let home = c.home();
    sized_card(p, card_node()).with_children(|p| {
        p.spawn(spaced(8)).with_children(|p| {
            overline(p, f, tr!("Próximo compromisso"));
            if let Some(m) = &home.next_match {
                p.spawn(row(8)).with_children(|p| {
                    if m.derby {
                        pill(p, f, tr!("CLÁSSICO"), ui::ACCENT());
                    }
                    txt(p, &f.mono, 13.0, ui::MUTED(), fmt_date(&m.date));
                });
            }
        });
        let Some(m) = &home.next_match else {
            label(p, f, tr!("Sem jogo marcado por enquanto."));
            return;
        };
        let mine = home.club.as_ref().map(|c| (c.id, c.name.clone()));
        let opp = Some((m.opponent.id, m.opponent.name.clone()));
        let letters = ui::letters_for(mine.as_ref().map_or("", |x| x.1.as_str()), &m.opponent.name);
        let (a, b) = if m.home { (mine, opp) } else { (opp, mine) };
        p.spawn(Node {
            justify_content: JustifyContent::Center,
            ..row(18)
        })
        .with_children(|p| {
            for (i, side) in [a, b].into_iter().enumerate() {
                if i == 1 {
                    txt(p, &f.mono, 18.0, ui::MUTED(), "vs");
                }
                let Some((id, name)) = side else { continue };
                p.spawn(Node {
                    width: px(170),
                    align_items: AlignItems::Center,
                    ..col(6)
                })
                .with_children(|p| {
                    ui::crest_n(p, f, &name, Some(id), &c.club_colors(id), 50.0, letters);
                    p.spawn((
                        Text::new(name),
                        TextFont::from(f.bold.clone()).with_font_size(FontSize::Px(15.0)),
                        TextColor(ui::TEXT()),
                        TextLayout {
                            justify: Justify::Center,
                            ..default()
                        },
                    ));
                    label(p, f, trf!("força {}", c.club_strength(id)));
                });
            }
        });
        let round = m.round.map(|r| trf!(" · rodada {}", r)).unwrap_or_default();
        p.spawn(spaced(8)).with_children(|p| {
            p.spawn(col(2)).with_children(|p| {
                body(
                    p,
                    f,
                    format!(
                        "{}{round}",
                        m.competition
                            .clone()
                            .unwrap_or_else(|| tr!("Amistoso").into())
                    ),
                );
                label(p, f, m.stadium.clone().unwrap_or_default());
            });
            let go = Action::Go(Screen::Tactics);
            button(p, f, Kind::Secondary, tr!("Ajustar tática"), go, None);
        });
    });
}

fn zone_color(z: Option<uaifoot_engine::views::home::ZoneToneDto>) -> Option<Color> {
    use uaifoot_engine::views::home::ZoneToneDto as Z;
    z.map(|z| match z {
        Z::Promotion => ui::ACCENT(),
        Z::Qualification => ui::INFO(),
        Z::Relegation => ui::DANGER(),
        #[allow(unreachable_patterns)]
        _ => Color::NONE,
    })
}

/// Uma linha de tabela: colunas `(texto, largura)`; largura 0 = estica.
fn standing_row(p: P, f: &Fonts, me: bool, cols: &[(String, f32)], zone: Option<Color>) {
    standing_row_l(p, f, me, cols, zone, cols.len() - 1, None);
}

/// Uma tabela de classificacao: clubes clicaveis, zona em cor e em texto.
/// `sortable`: os titulos ordenam pela `g.sort`.
fn standings(
    p: P,
    g: &Game,
    f: &Fonts,
    rows: &[&uaifoot_engine::views::StandingView],
    me: Option<uaifoot_engine::ClubId>,
    sortable: bool,
) {
    let head = [
        ("#", 30.0, sortable),
        (tr!("Clube"), 0.0, sortable),
        ("J", 30.0, sortable),
        ("V", 30.0, sortable),
        ("E", 30.0, sortable),
        ("D", 30.0, sortable),
        (tr!("SG"), 40.0, sortable),
        ("P", 34.0, sortable),
        (tr!("Zona"), 130.0, false),
    ];
    sort_head(p, g, f, standing_node(), &head);
    for r in rows {
        let zone = r.zona_tipo.map(|z| {
            use uaifoot_core::rules::ZoneKind as K;
            match z {
                K::Promotion => ui::ACCENT(),
                K::Qualification => ui::INFO(),
                K::Relegation => ui::DANGER(),
                #[allow(unreachable_patterns)]
                _ => Color::NONE,
            }
        });
        // a zona tambem em texto: nada so por cor (NFR-5, FR-9)
        let cols = [
            (r.posicao.to_string(), 30.0),
            (r.nome.clone(), 0.0),
            (r.jogos.to_string(), 30.0),
            (r.vitorias.to_string(), 30.0),
            (r.empates.to_string(), 30.0),
            (r.derrotas.to_string(), 30.0),
            (format!("{:+}", r.saldo), 40.0),
            (r.pontos.to_string(), 34.0),
            (r.zona.clone().unwrap_or_default(), 130.0),
        ];
        let link = Some((1, Action::OpenClub(r.clube.0)));
        standing_row_l(p, f, Some(r.clube) == me, &cols, zone, 7, link);
    }
}

fn standing_node() -> Node {
    let node = Node {
        padding: UiRect::axes(px(8), px(5)),
        border: UiRect::left(px(3)),
        border_radius: BorderRadius::all(px(6)),
        ..row(6)
    };
    if !phone() {
        return node;
    }
    // celular: a linha vira cartao; as colunas quebram embaixo do nome
    Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(4),
        padding: UiRect::all(px(10)),
        margin: UiRect::bottom(px(6)),
        border: UiRect::new(px(3), px(1), px(1), px(1)),
        ..node
    }
}

/// Linha de tabela com a coluna `bold` (os pontos) em negrito e, opcional,
/// a coluna de `link` clicavel (FR-18).
fn standing_row_l(
    p: P,
    f: &Fonts,
    me: bool,
    cols: &[(String, f32)],
    zone: Option<Color>,
    bold: usize,
    link: Option<(usize, Action)>,
) {
    // fase 4: linhas alternadas (zebra) e hover
    let n = ROW_N.get();
    ROW_N.set(n + 1);
    let idle = if me {
        ui::ACCENT().with_alpha(0.13)
    } else if phone() {
        ui::ELEVATED().with_alpha(0.5)
    } else if n % 2 == 1 {
        ui::zebra()
    } else {
        Color::NONE
    };
    p.spawn((
        standing_node(),
        BackgroundColor(idle),
        BorderColor::all(zone.unwrap_or(Color::NONE)),
        ui::RowHover(idle),
        bevy::picking::hover::Hovered::default(),
    ))
    .with_children(|p| {
        let head = if phone() {
            HEAD.with(|h| h.borrow().clone())
        } else {
            Vec::new()
        };
        for (i, (s, w)) in cols.iter().enumerate() {
            let font = if me || i == bold { &f.bold } else { &f.regular };
            // celular: cada valor com o seu titulo ("J 10"), sem largura fixa
            let tag = head.get(i).filter(|h| *w > 0.0 && !h.is_empty());
            let node = match tag {
                Some(_) => Node {
                    margin: UiRect::right(px(10)),
                    column_gap: px(4),
                    align_items: AlignItems::Center,
                    ..default()
                },
                None => cell(*w),
            };
            p.spawn(node).with_children(|p| {
                if let Some(h) = tag {
                    txt(p, &f.regular, 12.0, ui::MUTED(), h.clone());
                }
                match &link {
                    Some((l, a)) if *l == i => browse::small_link(p, f, s, a.clone()),
                    _ => txt(p, font, 14.0, ui::TEXT(), s.clone()),
                }
            });
        }
    });
}

// ================================================================ caixa de entrada

fn inbox_text(c: &Career, item: &InboxItemDto) -> (&'static str, String) {
    match item.kind {
        InboxKindDto::Diretoria => (
            tr!("A diretoria quer falar com você"),
            if c.home().confidence.is_some_and(|x| x.goal.is_some()) {
                tr!("A paciência acabou: cumpra a meta curta de pontos ou será demitido.").into()
            } else {
                tr!("Os resultados preocupam. A diretoria cobra reação.").into()
            },
        ),
        InboxKindDto::Proposta => (
            tr!("Proposta de clube"),
            item.offer
                .as_ref()
                .map(|o| {
                    trf!(
                        "{} oferece {} por {} ano(s).",
                        o.club.name,
                        ui::money(o.salary.0),
                        o.duration_years
                    )
                })
                .unwrap_or_default(),
        ),
        InboxKindDto::ConviteSelecao => (
            tr!("Convite da seleção"),
            if c.career_view().exclusividade_ativa {
                tr!("A federação quer você no comando da seleção, mas o seu contrato é exclusivo: peça a liberação à diretoria antes de aceitar.").into()
            } else {
                tr!("A federação quer você no comando da seleção.").into()
            },
        ),
        InboxKindDto::Contrato => match c.career_view().exclusividade_resposta {
            Some(r)
                if format!(
                    "{:04}-{:02}-{:02}",
                    r.data.year(),
                    r.data.month(),
                    r.data.day()
                ) == item.created_on =>
            {
                match r.recusa {
                    None => (
                        tr!("Exclusividade retirada"),
                        tr!("A diretoria liberou você: agora pode acumular uma seleção.").into(),
                    ),
                    Some(m) => (
                        tr!("Exclusividade mantida"),
                        trf!("A diretoria recusou: {}", exclusivity_reason(&m)),
                    ),
                }
            }
            _ => (
                tr!("Resposta da diretoria"),
                tr!("A diretoria não aceitou o pedido de renovação agora.").into(),
            ),
        },
        InboxKindDto::Convocacao => (
            tr!("Data FIFA"),
            tr!("Hora de convocar. O auxiliar sugere a lista padrão.").into(),
        ),
        InboxKindDto::TaxaLicenca => (
            tr!("Licença suspensa"),
            trf!(
                "Sem patrimônio para a taxa anual da licença: até {} pague, ou as propostas seguem vendo o nível abaixo. O pagamento sai assim que houver saldo.",
                fmt_date(&item.deadline)
            ),
        ),
        InboxKindDto::CandidaturaRecusada => (
            tr!("Candidatura recusada"),
            item.offer
                .as_ref()
                .map(|o| {
                    trf!(
                        "{} preferiu outro nome. Reputação, licença e títulos pesam na escolha.",
                        o.club.name
                    )
                })
                .unwrap_or_default(),
        ),
        InboxKindDto::Mercado => mercado::inbox_text(&c.session.sim_state().world, item.item_id),
        #[allow(unreachable_patterns)]
        _ => (tr!("Aviso"), tr!("Há uma novidade para você.").into()),
    }
}

fn action_name(key: &str) -> &'static str {
    match key {
        "accept" => tr!("Aceitar"),
        "decline" => tr!("Recusar"),
        "acknowledge" => tr!("Ciente"),
        "counter" => tr!("Contrapropor"),
        "promise" => tr!("Prometer"),
        "sell" => tr!("Colocar à venda"),
        "offerDemand" => tr!("Aceitar o pedido"),
        "withdraw" => tr!("Desistir"),
        "callup" => tr!("Convocar"),
        "grant" => tr!("Atender"),
        "tryoutDefault" => tr!("Aprovar os melhores"),
        "tryoutNone" => tr!("Dispensar todos"),
        _ => tr!("Responder"),
    }
}

fn inbox(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let mut items = c.inbox();
    items.reverse();
    title_mono(p, f, tr!("Caixa de entrada"));
    label(
        p,
        f,
        tr!("Itens urgentes travam o Avançar. Sem resposta até o prazo, vale a política padrão."),
    );
    let is_pending = |i: &&InboxItemDto| i.status == InboxStatusDto::Pending;
    let pending_n = items.iter().filter(is_pending).count();
    let urgent_n = items.iter().filter(is_pending).filter(|i| i.urgent).count();
    // D5: filtro da lista e segmentado
    let tabs: Vec<(String, u8)> = [
        (0, tr!("Todas"), items.len()),
        (1, tr!("Pendentes"), pending_n),
        (2, tr!("Urgentes"), urgent_n),
    ]
    .into_iter()
    .map(|(t, name, n)| (format!("{name} {n}"), t))
    .collect();
    let items_seg: Vec<_> = tabs
        .iter()
        .map(|(s, t)| (s.as_str(), Action::InboxTab(*t), g.inbox_tab == *t))
        .collect();
    ui::segmented(p, f, &items_seg);
    gestao::sponsor_offers(p, g, f);
    // levas de proposta em que o tecnico assinou com alguem
    let signed: Vec<String> = items
        .iter()
        .filter(|i| {
            i.kind == InboxKindDto::Proposta
                && matches!(i.status, InboxStatusDto::Answered | InboxStatusDto::Queued)
        })
        .map(|i| i.created_on.clone())
        .collect();
    items.retain(|i| match g.inbox_tab {
        1 => is_pending(&i),
        2 => is_pending(&i) && i.urgent,
        _ => true,
    });
    if items.is_empty() {
        let (title, text) = if g.inbox_tab == 0 {
            (
                tr!("Nada por aqui ainda"),
                tr!("Propostas, avisos e decisões chegam aqui conforme os dias passam."),
            )
        } else {
            (
                tr!("Nenhuma decisão pendente"),
                tr!("Tudo respondido por enquanto."),
            )
        };
        ui::empty_state(p, f, "caixa", title, text, None);
    }
    let mut first_default = true;
    for item in items.iter().take(30) {
        let pending = item.status == InboxStatusDto::Pending;
        let (head, text) = inbox_text(c, item);
        let urgent = pending && item.urgent;
        let border = if urgent { ui::WARN() } else { ui::BORDER() };
        sized_card(p, card_node())
            .insert(BorderColor::all(border))
            .with_children(|p| {
                p.spawn(spaced(8)).with_children(|p| {
                    p.spawn(row(10)).with_children(|p| {
                        match (pending, urgent) {
                            (true, true) => pill(p, f, tr!("Urgente"), ui::WARN()),
                            (true, false) => pill(p, f, tr!("Pendente"), ui::INFO()),
                            _ => pill(p, f, tr!("Resolvido"), ui::MUTED()),
                        }
                        strong(p, f, head);
                    });
                    let when = if pending {
                        trf!("prazo {}", short_date(&item.deadline))
                    } else {
                        short_date(&item.created_on)
                    };
                    txt(p, &f.mono, 12.0, ui::MUTED(), when);
                });
                body(p, f, text);
                if !pending {
                    // o que foi decidido e por quem
                    let chosen = item
                        .chosen_action_id
                        .and_then(|id| item.actions.iter().find(|a| a.action_id == id))
                        .map(|a| action_name(&a.label_key));
                    let why = match (item.status, chosen) {
                        (InboxStatusDto::Queued, Some(a)) => {
                            trf!("Resposta enviada: {}. Vale quando o dia virar.", a)
                        }
                        // fechado antes do prazo: outra escolha encerrou o item
                        (InboxStatusDto::Expired, _)
                            if item.kind == InboxKindDto::Proposta
                                && signed.contains(&item.created_on) =>
                        {
                            tr!("Recusada ao assinar com outro clube.").into()
                        }
                        (InboxStatusDto::Expired, Some(a)) => {
                            trf!("O prazo venceu e o auxiliar decidiu: {}.", a)
                        }
                        (InboxStatusDto::Expired, None) => tr!("O prazo venceu.").into(),
                        (_, Some(a)) => trf!("Decisão: {}.", a),
                        _ => tr!("Resolvido.").into(),
                    };
                    label(p, f, why);
                    return;
                }
                p.spawn(row(10)).with_children(|p| {
                    // item 6: o convite com contrato exclusivo pede a liberacao
                    let v = c.career_view();
                    if item.kind == InboxKindDto::ConviteSelecao && v.exclusividade_pode_pedir {
                        let a = Action::AskExclusivityRelease;
                        button(
                            p,
                            f,
                            Kind::Secondary,
                            tr!("Pedir liberação à diretoria"),
                            a,
                            None,
                        );
                    }
                    for a in item.actions.iter().filter(|a| a.direct) {
                        let t = action_name(&a.label_key);
                        let kind = if a.is_default {
                            Kind::Primary
                        } else {
                            Kind::Secondary
                        };
                        let key = (a.is_default && first_default)
                            .then_some((KeyCode::Enter, tr!("Enter")));
                        if key.is_some() {
                            first_default = false;
                        }
                        button(
                            p,
                            f,
                            kind,
                            t,
                            Action::Respond(item.item_id, a.action_id),
                            key,
                        );
                    }
                });
            });
    }
}

// ================================================================ calendario

fn weekdays() -> [&'static str; 7] {
    ["dom", "seg", "ter", "qua", "qui", "sex", tr!("sáb")]
}
fn months() -> [&'static str; 12] {
    [
        tr!("Janeiro"),
        tr!("Fevereiro"),
        tr!("Março"),
        tr!("Abril"),
        tr!("Maio"),
        tr!("Junho"),
        tr!("Julho"),
        tr!("Agosto"),
        tr!("Setembro"),
        tr!("Outubro"),
        tr!("Novembro"),
        tr!("Dezembro"),
    ]
}

fn calendar(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let Some(v) = c.calendar(g.cal_offset).shown() else {
        return crate::erros::view_falhou(p, f);
    };
    let me = c.my_club();
    p.spawn(spaced(10)).with_children(|p| {
        let month = months()[usize::from(v.month.clamp(1, 12) - 1)];
        title_mono(p, f, trf!("Calendário — {} {}", month, v.year));
        p.spawn(row(8)).with_children(|p| {
            let l = Some((KeyCode::ArrowLeft, "<"));
            button(
                p,
                f,
                Kind::Chip,
                tr!("‹ Mês anterior"),
                Action::CalMonth(-1),
                l,
            );
            button(
                p,
                f,
                Kind::Chip,
                tr!("Hoje"),
                Action::CalMonth(-g.cal_offset),
                None,
            );
            let r = Some((KeyCode::ArrowRight, ">"));
            button(
                p,
                f,
                Kind::Chip,
                tr!("Próximo mês ›"),
                Action::CalMonth(1),
                r,
            );
        });
    });
    let today_day = v
        .today
        .as_deref()
        .and_then(|t| v.days.iter().find(|d| d.date == t))
        .map(|d| d.day);
    // o dia do detalhe: o escolhido, hoje se e este mes, ou o dia 1
    let sel = match g.cal_day {
        0 => today_day.unwrap_or(1),
        d => d,
    };
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(16)
    })
    .with_children(|p| {
        sized_card(p, grow()).with_children(|p| {
            label(p, f, tr!("Borda grossa: o dia aberto no detalhe ao lado."));
            p.spawn(row(6)).with_children(|p| {
                for wd in weekdays() {
                    p.spawn(Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        justify_content: JustifyContent::Center,
                        ..default()
                    })
                    .with_children(|p| txt(p, &f.bold, 12.0, ui::MUTED(), wd.to_uppercase()));
                }
            });
            let first = v.days.first().map_or(0, |d| usize::from(d.weekday % 7));
            let cells: Vec<Option<&uaifoot_engine::views::calendar::CalendarDayEntry>> =
                std::iter::repeat_n(None, first)
                    .chain(v.days.iter().map(Some))
                    .collect();
            for week in cells.chunks(7) {
                p.spawn(row(6)).with_children(|p| {
                    for i in 0..7 {
                        let d = week.get(i).copied().flatten();
                        cal_cell(p, f, d, me, sel, today_day, g.compact);
                    }
                });
            }
            p.spawn(row(14)).with_children(|p| {
                for (name, color) in [
                    (tr!("C em casa"), ui::ACCENT()),
                    (tr!("F fora"), ui::INFO()),
                    (tr!("Data FIFA / prazo"), ui::WARN()),
                ] {
                    pill(p, f, name, color);
                }
                let t = tr!("sigla do adversário · nome inteiro na dica");
                txt(p, &f.regular, 12.0, ui::MUTED(), t);
            });
        });
        p.spawn(Node {
            width: px(320),
            max_width: Val::Percent(100.0),
            ..col(14)
        })
        .with_children(|p| {
            sized_card(p, card_node()).with_children(|p| {
                let day = v.days.iter().find(|d| d.day == sel);
                p.spawn(spaced(8)).with_children(|p| {
                    overline(p, f, tr!("Detalhe do dia"));
                    if let Some(d) = day {
                        let wd = weekdays()[usize::from(d.weekday % 7)];
                        txt(
                            p,
                            &f.mono,
                            13.0,
                            ui::INFO(),
                            format!("{wd} {}", fmt_date(&d.date)),
                        );
                    }
                });
                match day.filter(|d| !d.events.is_empty()) {
                    None => label(p, f, tr!("Nenhum compromisso oficial neste dia.")),
                    Some(d) => {
                        for e in &d.events {
                            commitment(p, c, f, e, me);
                        }
                    }
                }
            });
            sized_card(p, card_node()).with_children(|p| {
                p.spawn(spaced(8)).with_children(|p| {
                    overline(p, f, tr!("Próximos compromissos"));
                    label(p, f, format!("{}", v.upcoming.len()));
                });
                if v.upcoming.is_empty() {
                    label(p, f, tr!("Nada marcado por enquanto."));
                }
                for e in v.upcoming.iter().take(5) {
                    p.spawn(row(10)).with_children(|p| {
                        txt(p, &f.mono, 12.0, ui::MUTED(), short_date(&e.date));
                        commitment(p, c, f, e, me);
                    });
                }
            });
        });
    });
}

/// Rotulo curto do compromisso: `(C) Rival`, `(F) Rival`, data FIFA, prazo.
fn commitment_label(
    e: &uaifoot_engine::views::calendar::UpcomingCommitment,
    me: Option<uaifoot_engine::ClubId>,
) -> (String, Color) {
    use uaifoot_engine::views::calendar::CommitmentKind as K;
    match (&e.kind, &e.matchup) {
        (K::FifaDate, _) => (tr!("Data FIFA").into(), ui::WARN()),
        (K::BoardDeadline, _) => (tr!("Prazo da diretoria").into(), ui::WARN()),
        (_, Some(m)) => {
            let home = Some(m.home.id) == me.map(|x| x.0);
            let rival = if home { &m.away.name } else { &m.home.name };
            let side = if home { "C" } else { "F" };
            let color = if home { ui::ACCENT() } else { ui::INFO() };
            match m.score {
                Some([a, b]) => (format!("({side}) {rival} {a}x{b}"), color),
                None => (format!("({side}) {rival}"), color),
            }
        }
        (K::ConditionalMatch, None) => (tr!("Se classificar").into(), ui::MUTED()),
        (_, None) => (tr!("A definir").into(), ui::MUTED()),
    }
}

/// Um compromisso com o adversario e a competicao clicaveis (FR-18).
fn commitment(
    p: P,
    c: &Career,
    f: &Fonts,
    e: &uaifoot_engine::views::calendar::UpcomingCommitment,
    me: Option<uaifoot_engine::ClubId>,
) {
    let (t, color) = commitment_label(e, me);
    p.spawn(col(2)).with_children(|p| {
        match &e.matchup {
            Some(m) => {
                let home = Some(m.home.id) == me.map(|x| x.0);
                let rival = if home { &m.away } else { &m.home };
                p.spawn(row(4)).with_children(|p| {
                    let side = if home { "(C)" } else { "(F)" };
                    txt(p, &f.bold, 14.0, color, side);
                    browse::small_link(p, f, &rival.name, Action::OpenClub(rival.id));
                    if let Some([a, b]) = m.score {
                        txt(p, &f.mono, 14.0, color, format!("{a}x{b}"));
                    }
                });
            }
            None => txt(p, &f.bold, 14.0, color, t),
        }
        match &e.competition {
            Some(comp) => browse::comp_link(p, c, f, comp),
            // item 28: jogo sem competicao e amistoso
            None if e.matchup.is_some() => label(p, f, tr!("Amistoso")),
            None => {}
        }
    });
}

fn cal_cell(
    p: P,
    f: &Fonts,
    d: Option<&uaifoot_engine::views::calendar::CalendarDayEntry>,
    me: Option<uaifoot_engine::ClubId>,
    sel: u8,
    today: Option<u8>,
    compact: bool,
) {
    let node = Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(62),
        padding: UiRect::all(px(6)),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(8)),
        overflow: Overflow::clip(),
        ..col(3)
    };
    let Some(d) = d else {
        p.spawn(node);
        return;
    };
    let on = d.day == sel;
    // o dia aberto tem a borda grossa: a forma marca, nao so a cor
    let node = Node {
        border: UiRect::all(px(if on { 3 } else { 1 })),
        ..node
    };
    let idle = if on { ui::SUBTLE() } else { ui::BG() };
    p.spawn((
        node,
        BackgroundColor(idle),
        BorderColor::all(if today == Some(d.day) || on {
            ui::ACCENT()
        } else {
            ui::BORDER()
        }),
        ui::BtnStyle {
            idle,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        Action::CalDay(d.day),
    ))
    .with_children(|p| {
        p.spawn(spaced(4)).with_children(|p| {
            txt(p, &f.bold, 13.0, ui::TEXT(), d.day.to_string());
            if today == Some(d.day) {
                txt(p, &f.bold, 12.0, ui::ACCENT(), tr!("HOJE"));
            }
        });
        // E21: chip com C/F e a sigla do adversario; o nome inteiro fica na dica
        for e in d.events.iter().take(2) {
            let (_, color) = commitment_label(e, me);
            p.spawn((
                Node {
                    padding: UiRect::axes(px(4), px(1)),
                    border_radius: BorderRadius::all(px(4)),
                    align_items: AlignItems::Center,
                    column_gap: px(4),
                    align_self: AlignSelf::Start,
                    ..default()
                },
                BackgroundColor(color.with_alpha(0.16)),
            ))
            .with_children(|p| match &e.matchup {
                Some(m) => {
                    let home = Some(m.home.id) == me.map(|x| x.0);
                    let rival = if home { &m.away.name } else { &m.home.name };
                    p.spawn((
                        Node {
                            width: px(14),
                            height: px(14),
                            border_radius: BorderRadius::all(px(3)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(color),
                    ))
                    .with_children(|p| {
                        let side = if home { tr!("C") } else { tr!("F") };
                        txt(p, &f.bold, 10.0, ui::ink_on(color), side);
                    });
                    let mut t = ui::initials(rival, 3);
                    if let Some([a, b]) = m.score {
                        t = format!("{t} {a}x{b}");
                    }
                    txt(p, &f.bold, 12.0, color, t);
                }
                None => {
                    let (t, color) = commitment_label(e, me);
                    let short: String = t.chars().take(if compact { 9 } else { 15 }).collect();
                    txt(p, &f.bold, 12.0, color, short);
                }
            });
        }
        let full: Vec<String> = d.events.iter().map(|e| commitment_label(e, me).0).collect();
        if !full.is_empty() {
            ui::tip_node(p, f, &full.join(" · "), "");
        }
    });
}

// ================================================================ elenco

fn status_pill(p: P, f: &Fonts, s: &SquadStatusDto) {
    match s {
        SquadStatusDto::Apto => pill(p, f, tr!("Apto"), ui::MUTED()),
        SquadStatusDto::Pendurado => pill(p, f, tr!("Pendurado"), ui::WARN()),
        SquadStatusDto::Duvida => pill(p, f, tr!("Dúvida"), ui::WARN()),
        SquadStatusDto::Suspenso { jogos } => pill(p, f, trf!("Suspenso {}j", jogos), ui::DANGER()),
        SquadStatusDto::Lesionado { dias } => pill(p, f, trf!("Lesão {}d", dias), ui::DANGER()),
    }
}

/// Nome de jogador que abre a ficha (FR-18: todo nome e clicavel).
fn player_link(p: P, f: &Fonts, id: u32, name: &str) {
    p.spawn((
        Node {
            padding: UiRect::axes(px(4), px(1)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(Color::NONE),
        ui::BtnStyle {
            idle: Color::NONE,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        Action::OpenPlayer(id),
    ))
    .with_children(|p| ui::link_label(p, &f.bold, 14.0, name.to_owned()));
}

fn attr_name(key: &str) -> &str {
    match key {
        "finalizacao" => tr!("Finalização"),
        "passe" => tr!("Passe"),
        "drible" => tr!("Drible"),
        "cruzamento" => tr!("Cruzamento"),
        "desarme" => tr!("Desarme"),
        "cabeceio" => tr!("Cabeceio"),
        "velocidade" => tr!("Velocidade"),
        "resistencia" => tr!("Resistência"),
        "forca" => tr!("Força"),
        "posicionamento" => tr!("Posicionamento"),
        "decisao" => tr!("Decisão"),
        "lideranca" => tr!("Liderança"),
        "temperamento" => tr!("Temperamento"),
        "reflexo" => tr!("Reflexo"),
        "saida_do_gol" | "saidaDoGol" => tr!("Saída do gol"),
        k => k,
    }
}

/// A ficha em gaveta: abre de qualquer nome; Esc ou o fundo fecham.
fn player_drawer(p: P, g: &Game, f: &Fonts, id: u32) {
    use uaifoot_engine::dto::AttributeGroupKey as K;
    let Some(c) = &g.career else { return };
    let Some(v) = c.player(id).shown() else {
        return;
    };
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::End,
            ..default()
        },
        BackgroundColor(ui::SCRIM()),
        GlobalZIndex(20),
        Modal,
        Action::Dismiss,
    ))
    .with_children(|p| {
        p.spawn((
            Scrollable,
            Node {
                width: px(440),
                max_width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(22)),
                row_gap: px(14),
                overflow: Overflow::scroll_y(),
                border: UiRect::left(px(1)),
                ..default()
            },
            BackgroundColor(ui::SURFACE()),
            BorderColor::all(ui::BORDER()),
            // clicar dentro nao fecha
            Action::OpenPlayer(id),
            modal_shadow(),
        ))
        .with_children(|p| {
            p.spawn(spaced(8)).with_children(|p| {
                overline(p, f, tr!("Ficha do jogador"));
                p.spawn(row(6)).with_children(|p| {
                    let (t, k) = if g.compare.contains(&id) {
                        (tr!("Comparando"), Kind::ChipOn)
                    } else if g.compare.is_empty() {
                        (tr!("Comparar"), Kind::Chip)
                    } else {
                        (tr!("Comparar com o marcado"), Kind::Chip)
                    };
                    button(p, f, k, t, Action::Compare(id), Some((KeyCode::KeyX, "X")));
                    let esc = Some((KeyCode::Escape, tr!("Esc")));
                    button(p, f, Kind::Chip, tr!("Fechar"), Action::Dismiss, esc);
                });
            });
            p.spawn(row(12)).with_children(|p| {
                let num = v.shirt_number.map(|n| n.to_string()).unwrap_or("–".into());
                txt(p, &f.mono, 32.0, ui::ACCENT(), num);
                p.spawn(col(2)).with_children(|p| {
                    txt(p, &f.display, 22.0, ui::TEXT(), v.name.clone());
                    let club = v
                        .club
                        .as_ref()
                        .map_or(tr!("Sem clube").into(), |c| c.name.clone());
                    label(
                        p,
                        f,
                        trf!(
                            "{} · {} · {} anos · {}",
                            crate::i18n::td(&v.pos),
                            club,
                            v.age,
                            v.nation_name
                        ),
                    );
                });
            });
            p.spawn(row(8)).with_children(|p| {
                badge(p, f, v.overall);
                browse::watch_button(p, c, f, id, true);
                status_pill(p, f, &v.status_tag);
                for t in &v.traits {
                    pill(p, f, trait_name(t), ui::INFO());
                }
            });
            let meu = v.club.as_ref().map(|k| k.id) == c.my_club().map(|k| k.0);
            if meu && let Some(n) = v.shirt_number {
                // story 11.10: a camisa; quem ja a usa fica com a deste
                let (fila, pede) = c.shirt(id);
                p.spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: px(6),
                    ..row(8)
                })
                .with_children(|p| {
                    label(p, f, tr!("Camisa"));
                    let atual = fila.unwrap_or(n);
                    if atual > 1 {
                        button(p, f, Kind::Chip, "-", Action::Shirt(id, atual - 1), None);
                    }
                    txt(p, &f.mono, 16.0, ui::TEXT(), atual.to_string());
                    if atual < 99 {
                        button(p, f, Kind::Chip, "+", Action::Shirt(id, atual + 1), None);
                    }
                    if let Some(q) = pede.filter(|&q| q != atual) {
                        let t = trf!("Dar a {} (a do setor)", q);
                        button(p, f, Kind::Secondary, &t, Action::Shirt(id, q), None);
                    }
                    if fila.is_some_and(|x| x != n) {
                        label(p, f, tr!("muda no próximo dia"));
                    }
                });
            }
            if c.my_club().is_some() {
                sized_card(p, card_node()).with_children(|p| {
                    overline(p, f, tr!("Mercado"));
                    mercado::acoes(p, c, f, id, false);
                    mercado::aposentar(p, g, c, f, id);
                });
            }
            sized_card(p, card_node()).with_children(|p| {
                overline(p, f, tr!("Estado"));
                for (k, x, cor) in [
                    (tr!("Condição"), v.condition, condition_tone(v.condition)),
                    (tr!("Moral"), v.morale, tone(v.morale)),
                    (tr!("Forma"), v.form, tone(v.form)),
                ] {
                    p.spawn(spaced(8)).with_children(|p| {
                        label(p, f, k);
                        txt(p, &f.mono, 14.0, cor, format!("{x}%"));
                    });
                }
                let media = v
                    .avg_rating_tenths
                    .map_or("s/n".into(), |t| ui::decimal(t, 1, 1));
                kv(
                    p,
                    f,
                    tr!("Média na temporada"),
                    trf!("{} ({} jogo(s))", media, v.matches_played),
                );
                if let Some(b) = &v.potential_band {
                    let s = match b {
                        uaifoot_engine::dto::PotentialBandDto::Medio => tr!("Médio"),
                        uaifoot_engine::dto::PotentialBandDto::Alto => tr!("Alto"),
                        uaifoot_engine::dto::PotentialBandDto::MuitoAlto => tr!("Muito alto"),
                    };
                    kv(p, f, tr!("Potencial"), s.into());
                }
            });
            for grp in &v.attribute_groups {
                let name = match grp.group {
                    K::Tecnicos => tr!("Técnicos"),
                    K::Fisicos => tr!("Físicos"),
                    K::Mentais => tr!("Mentais"),
                    K::Goleiro => tr!("Goleiro"),
                };
                sized_card(p, card_node()).with_children(|p| {
                    overline(p, f, name);
                    for a in &grp.attributes {
                        p.spawn(spaced(8)).with_children(|p| {
                            label(p, f, attr_name(&a.key));
                            txt(p, &f.mono, 14.0, ovr_color(a.value), a.value.to_string());
                        });
                    }
                });
            }
        });
    });
}

/// Dois jogadores lado a lado (story 21-1): o maior valor de cada linha em
/// destaque e com seta, para nao depender so da cor.
fn compare_overlay(p: P, g: &Game, f: &Fonts, a: u32, b: u32) {
    let Some(c) = &g.career else { return };
    let (Some(x), Some(y)) = (c.player(a).shown(), c.player(b).shown()) else {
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
        GlobalZIndex(21),
        Modal,
        Action::Dismiss,
    ))
    .with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(640),
                max_height: Val::Percent(92.0),
                overflow: Overflow::scroll_y(),
                row_gap: px(4),
                ..card_node()
            },
        )
        .insert((
            Scrollable,
            ScrollPosition(Vec2::new(0.0, g.scroll)),
            Action::Noop,
            modal_shadow(),
        ))
        .with_children(|p| {
            p.spawn(spaced(8)).with_children(|p| {
                overline(p, f, tr!("Comparar jogadores"));
                let esc = Some((KeyCode::Escape, tr!("Esc")));
                button(p, f, Kind::Chip, tr!("Fechar"), Action::Dismiss, esc);
            });
            let line = |p: P, k: &str, va: String, vb: String, na: i32, nb: i32, bold: bool| {
                p.spawn((
                    Node {
                        padding: UiRect::axes(px(6), px(3)),
                        border: UiRect::top(px(1)),
                        ..row(8)
                    },
                    BorderColor::all(ui::BORDER().with_alpha(0.5)),
                ))
                .with_children(|p| {
                    p.spawn(cell(0.0)).with_children(|p| {
                        let font = if bold { &f.bold } else { &f.regular };
                        txt(p, font, 14.0, ui::MUTED(), k.to_owned());
                    });
                    for (v, me, other) in [(va, na, nb), (vb, nb, na)] {
                        p.spawn(cell(150.0)).with_children(|p| {
                            let (color, t) = if me > other {
                                (ui::ACCENT(), format!("{v} ▲"))
                            } else {
                                (ui::TEXT(), v)
                            };
                            txt(p, &f.mono, 14.0, color, t);
                        });
                    }
                });
            };
            p.spawn(row(8)).with_children(|p| {
                p.spawn(cell(0.0));
                for v in [&x, &y] {
                    p.spawn(Node {
                        width: px(150),
                        ..col(0)
                    })
                    .with_children(|p| {
                        txt(p, &f.bold, 15.0, ui::TEXT(), v.name.clone());
                        let club = v
                            .club
                            .as_ref()
                            .map_or(tr!("Sem clube").into(), |c| c.name.clone());
                        label(p, f, format!("{} · {club}", crate::i18n::td(&v.pos)));
                    });
                }
            });
            let n = |v: u8| v.to_string();
            line(
                p,
                tr!("Força"),
                n(x.overall),
                n(y.overall),
                x.overall.into(),
                y.overall.into(),
                true,
            );
            // mais novo nao e "melhor": sem destaque na idade
            line(p, tr!("Idade"), n(x.age), n(y.age), 0, 0, false);
            for (k, va, vb) in [
                (tr!("Condição"), x.condition, y.condition),
                (tr!("Moral"), x.morale, y.morale),
                (tr!("Forma"), x.form, y.form),
            ] {
                line(
                    p,
                    k,
                    format!("{va}%"),
                    format!("{vb}%"),
                    va.into(),
                    vb.into(),
                    false,
                );
            }
            for (ga, gb) in x.attribute_groups.iter().zip(&y.attribute_groups) {
                for (aa, ab) in ga.attributes.iter().zip(&gb.attributes) {
                    line(
                        p,
                        attr_name(&aa.key),
                        n(aa.value),
                        n(ab.value),
                        aa.value.into(),
                        ab.value.into(),
                        false,
                    );
                }
            }
        });
    });
}

fn squad(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let Some(v) = c.squad().shown() else {
        return crate::erros::view_falhou(p, f);
    };
    let list = if g.squad_youth {
        &v.youth
    } else {
        &v.professionals
    };
    p.spawn(spaced(10)).with_children(|p| {
        p.spawn(col(2)).with_children(|p| {
            let club = c.home().club.map(|c| c.name).unwrap_or_default();
            title_mono(p, f, trf!("Elenco — {}", club));
            let n = (v.professionals.len(), v.youth.len());
            label(p, f, trf!("{} profissionais · {} na base sub-21", n.0, n.1));
        });
        let go = Action::Go(Screen::Tactics);
        button(p, f, Kind::Secondary, tr!("Ir para Tática"), go, None);
    });
    // D5: os dois filtros do elenco sao segmentados
    p.spawn(row(10)).with_children(|p| {
        let pro = trf!("Profissionais {}", v.professionals.len());
        let base = trf!("Sub-21 {}", v.youth.len());
        ui::segmented(
            p,
            f,
            &[
                (&pro, Action::SquadYouth(false), !g.squad_youth),
                (&base, Action::SquadYouth(true), g.squad_youth),
            ],
        );
        let names = [tr!("Todas"), tr!("GOL"), tr!("DEF"), tr!("MEI"), tr!("ATA")];
        let items: Vec<_> = (0u8..)
            .zip(names)
            .map(|(i, n)| (n, Action::SquadFilter(i), g.squad_filter == i))
            .collect();
        ui::segmented(p, f, &items);
    });
    p.spawn(row(10)).with_children(|p| {
        filter_box(p, g, f, tr!("Filtrar por nome ou posição"));
        label(p, f, tr!("Clique no título de uma coluna para ordenar."));
    });
    let sector_ok = |s: &PlayerSectorDto| match g.squad_filter {
        1 => matches!(s, PlayerSectorDto::Goleiro),
        2 => matches!(s, PlayerSectorDto::Defesa),
        3 => matches!(s, PlayerSectorDto::Meio),
        4 => matches!(s, PlayerSectorDto::Ataque),
        _ => true,
    };
    let node = Node {
        padding: UiRect::all(px(8)),
        row_gap: px(2),
        ..card_node()
    };
    let mut rows: Vec<_> = list
        .iter()
        .filter(|pl| sector_ok(&pl.sector) && passes(g, &[&pl.name, &pl.pos]))
        .collect();
    sort_rows(g, &mut rows, |pl, col| match col {
        0 => num(pl.shirt_number.unwrap_or(0)),
        1 => text(&pl.pos),
        2 => text(&pl.name),
        3 => num(pl.age),
        4 => num(pl.overall),
        5 => num(pl.condition),
        6 => num(pl.morale),
        7 => num(pl.salary.map_or(0, |s| s.0)),
        _ => text(pl.contract_end.as_deref().unwrap_or("")),
    });
    sized_card(p, node).with_children(|p| {
        let head = Node {
            padding: UiRect::axes(px(10), px(6)),
            ..row(10)
        };
        sort_head(
            p,
            g,
            f,
            head,
            &[
                ("Nº", 34.0, true),
                (tr!("POS"), 52.0, true),
                (tr!("JOGADOR"), 0.0, true),
                (tr!("IDADE"), 52.0, true),
                (tr!("FORÇA"), 58.0, true),
                (tr!("CONDIÇÃO"), 120.0, true),
                (tr!("MORAL"), 60.0, true),
                (tr!("SALÁRIO"), 96.0, true),
                (tr!("CONTRATO"), 70.0, true),
                (tr!("SITUAÇÃO"), 110.0, false),
                (tr!("COMPARAR"), 86.0, false),
                (tr!("MERCADO"), 130.0, false),
            ],
        );
        if rows.is_empty() {
            label(p, f, tr!("Ninguém com esse filtro."));
        }
        for pl in rows {
            p.spawn((
                Node {
                    padding: UiRect::axes(px(10), px(6)),
                    border: UiRect::top(px(1)),
                    // celular: cartao, o nome na primeira linha
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: px(6),
                    ..row(10)
                },
                BorderColor::all(ui::BORDER().with_alpha(0.6)),
            ))
            .with_children(|p| {
                let num = pl.shirt_number.map(|n| n.to_string()).unwrap_or_default();
                p.spawn(cell(34.0))
                    .with_children(|p| txt(p, &f.mono, 13.0, ui::MUTED(), num));
                p.spawn(cell(52.0))
                    .with_children(|p| pill(p, f, crate::i18n::td(&pl.pos), ui::MUTED()));
                p.spawn(Node {
                    flex_grow: 1.0,
                    width: if g.phone {
                        Val::Percent(100.0)
                    } else {
                        Val::Auto
                    },
                    ..row(8)
                })
                .with_children(|p| {
                    player_link(p, f, pl.id, &pl.name);
                    if pl.is_captain {
                        pill(p, f, "C", ui::WARN());
                    }
                    if let Some(t) = pl.traits.first() {
                        label(p, f, format!("· {}", trait_name(t)));
                    }
                });
                p.spawn(cell(52.0))
                    .with_children(|p| txt(p, &f.mono, 13.0, ui::TEXT(), pl.age.to_string()));
                p.spawn(cell(58.0))
                    .with_children(|p| badge(p, f, pl.overall));
                p.spawn(Node {
                    width: px(120),
                    ..row(8)
                })
                .with_children(|p| {
                    p.spawn(cell(64.0)).with_children(|p| {
                        ui::meter(p, pl.condition, condition_tone(pl.condition))
                    });
                    txt(p, &f.mono, 12.0, ui::MUTED(), format!("{}%", pl.condition));
                });
                p.spawn(cell(60.0)).with_children(|p| {
                    txt(p, &f.mono, 13.0, tone(pl.morale), format!("{}%", pl.morale));
                });
                let salario = pl.salary.map(|s| ui::money(s.0)).unwrap_or_default();
                p.spawn(cell(96.0))
                    .with_children(|p| txt(p, &f.mono, 12.0, ui::TEXT(), salario));
                // o fim do contrato vale a partir de 1º/jan: o último ano é o anterior
                let ate = pl
                    .contract_end
                    .as_deref()
                    .and_then(|d| d.get(..4)?.parse::<i32>().ok())
                    .map(|a| trf!("até {}", a - 1))
                    .unwrap_or_default();
                p.spawn(cell(70.0))
                    .with_children(|p| txt(p, &f.mono, 12.0, ui::MUTED(), ate));
                p.spawn(cell(110.0))
                    .with_children(|p| status_pill(p, f, &pl.status_tag));
                p.spawn(cell(86.0)).with_children(|p| {
                    let on = g.compare.contains(&pl.id);
                    let (k, t) = if on {
                        (Kind::ChipOn, "×")
                    } else {
                        (Kind::Chip, "+")
                    };
                    button(p, f, k, t, Action::Compare(pl.id), None);
                });
                p.spawn(Node {
                    width: px(130),
                    ..row(6)
                })
                .with_children(|p| {
                    mercado::renovar_chip(p, c, f, pl.id);
                    let on = g.expanded == Some(pl.id);
                    let k = if on { Kind::ChipOn } else { Kind::Chip };
                    button(p, f, k, "⋯", Action::Expand(pl.id), None);
                });
                // o menu de ações de mercado abre embaixo da linha
                if g.expanded == Some(pl.id) {
                    p.spawn(Node {
                        width: Val::Percent(100.0),
                        ..default()
                    })
                    .with_children(|p| mercado::acoes(p, c, f, pl.id, true));
                }
            });
        }
    });
}

// ================================================================ tatica

fn styles() -> [(PlayStyleDto, &'static str); 8] {
    [
        (PlayStyleDto::MarcacaoAlta, tr!("Marcação alta")),
        (PlayStyleDto::MarcacaoMedia, tr!("Marcação média")),
        (PlayStyleDto::MarcacaoBaixa, tr!("Marcação baixa")),
        (PlayStyleDto::ToqueCurto, tr!("Toque curto")),
        (PlayStyleDto::BolaLonga, tr!("Bola longa")),
        (PlayStyleDto::ContraAtaque, tr!("Contra-ataque")),
        (PlayStyleDto::AtacarPeloMeio, tr!("Pelo meio")),
        (PlayStyleDto::AtacarPelasLaterais, tr!("Pelas laterais")),
    ]
}

fn postures() -> [(Posture, PostureDto, &'static str); 5] {
    [
        (Posture::Retranca, PostureDto::Retranca, tr!("Retranca")),
        (Posture::Defensiva, PostureDto::Defensiva, tr!("Defensiva")),
        (
            Posture::Equilibrada,
            PostureDto::Equilibrada,
            tr!("Equilibrada"),
        ),
        (Posture::Ofensiva, PostureDto::Ofensiva, tr!("Ofensiva")),
        (
            Posture::TudoAoAtaque,
            PostureDto::TudoAoAtaque,
            tr!("Tudo ao ataque"),
        ),
    ]
}

fn chips<T: Clone>(p: P, f: &Fonts, items: &[(T, &str, bool)], act: impl Fn(T, bool) -> Action) {
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(6)
    })
    .with_children(|p| {
        for (v, name, on) in items {
            let kind = if *on { Kind::ChipOn } else { Kind::Chip };
            button(p, f, kind, name, act(v.clone(), *on), None);
        }
    });
}

/// Opcoes liga/desliga (varias ao mesmo tempo), com o chip de ✓ (D9). Para
/// escolher uma entre varias fica o [`chips`].
fn toggles<T: Clone>(p: P, f: &Fonts, items: &[(T, &str, bool)], act: impl Fn(T, bool) -> Action) {
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(6)
    })
    .with_children(|p| {
        for (v, name, on) in items {
            ui::toggle_chip(p, f, name, *on, act(v.clone(), *on));
        }
    });
}

fn tactics(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let Some(t) = c.tactics().shown() else {
        return crate::erros::view_falhou(p, f);
    };
    let Some(panel) = &t.panel else {
        label(p, f, tr!("Sem clube, sem tática."));
        return;
    };
    p.spawn(spaced(10)).with_children(|p| {
        p.spawn(col(2)).with_children(|p| {
            title_mono(p, f, trf!("Tática — {}", panel.formation_id));
            let s = &panel.strength;
            label(
                p,
                f,
                trf!(
                    "Força {} · defesa {} · meio {} · ataque {}",
                    s.overall,
                    s.defense,
                    s.midfield,
                    s.attack
                ),
            );
            label(
                p,
                f,
                tr!("Clique num jogador e depois em outro (titular ou reserva) para trocar."),
            );
        });
        p.spawn(row(8)).with_children(|p| {
            button(
                p,
                f,
                Kind::Secondary,
                tr!("Escalação automática"),
                Action::AutoLineup,
                None,
            );
            // E26 (tela 08): o que e raro fica no menu "···"
            p.spawn(Node::default()).with_children(|p| {
                let kind = if g.tactic_menu {
                    Kind::ChipOn
                } else {
                    Kind::Secondary
                };
                button(p, f, kind, "⋯", Action::TacticMenu, None);
                if g.tactic_menu {
                    tactic_menu(p, f);
                }
            });
        });
    });
    // camisa verde no gramado verde vira a alternativa do kit
    let kit = c
        .my_club()
        .map_or(ui::ACCENT(), |id| c.shirt_on_grass(id.0));
    let starters: Vec<_> = t.players.iter().filter(|p| p.slot.is_some()).collect();
    // o motor decide as trocas (goleiro so por goleiro); a tela so desenha
    let sugs = &t.suggestions;
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(18)
    })
    .with_children(|p| {
        let look = if g.phone {
            lineup::Look::phone(480.0)
        } else if g.compact {
            lineup::Look::for_height(470.0)
        } else {
            lineup::Look::for_height(680.0)
        };
        // as funcoes-chave na camisa, na ordem do prototipo (C F P E)
        let roles = |id: u32| {
            let mut r = Vec::new();
            if panel.captain_id == id {
                r.push("C");
            }
            if panel.free_kick_taker_id == Some(id) {
                r.push("F");
            }
            if panel.penalty_order.first() == Some(&id) {
                r.push("P");
            }
            if panel.corner_taker_id == Some(id) {
                r.push("E");
            }
            r
        };
        let pad: u8 = if g.phone { 8 } else { 14 };
        sized_card(
            p,
            Node {
                padding: UiRect::all(px(pad)),
                row_gap: px(8),
                flex_shrink: 0.0,
                // o cartao abraca o campo; a legenda quebra linha
                width: px(look.height * 470.0 / 680.0 + 2.0 * f32::from(pad) + 2.0),
                max_width: Val::Percent(100.0),
                ..card_node()
            },
        )
        .with_children(|p| {
            lineup::pitch(
                p,
                f,
                &starters,
                &t.grid,
                kit,
                look,
                g.tactic_pick,
                &|id| Action::TacticPick(id),
                &|pl| lineup::Mark {
                    // o cartao ambar na camisa e o pendurado (`08-tatica`)
                    yellow: pl.hanging,
                    roles: roles(pl.id),
                    fit: lineup::fit_of(pl, &t.problems),
                    ..default()
                },
            );
            // a legenda do prototipo, com o cartao ambar desenhado (a fonte
            // nao tem o glifo do retangulo)
            p.spawn(Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: px(5),
                ..default()
            })
            .with_children(|p| {
                label(
                    p,
                    f,
                    tr!("-N% perda por jogar fora da posição · C F P E funções ·"),
                );
                lineup::card_mark(p);
                label(p, f, tr!("pendurado · + lesionado"));
                // a linha sob o nome (pedido de 16/12/2026)
                label(p, f, tr!("· sob o nome: condição % e força na vaga"));
            });
        });
        sized_card(
            p,
            Node {
                width: px(380),
                max_width: Val::Percent(100.0),
                ..card_node()
            },
        )
        .with_children(|p| {
            overline(p, f, tr!("Formação"));
            let fm: Vec<_> = panel
                .formations
                .iter()
                .map(|x| (x.clone(), x.as_str(), *x == panel.formation_id))
                .collect();
            chips(p, f, &fm, |id, _| {
                Action::Tactic(TacticChangeDto::Formacao { formation_id: id })
            });
            overline(p, f, tr!("Postura"));
            let ps: Vec<_> = postures()
                .iter()
                .map(|(_, dto, name)| (*dto, *name, panel.posture == *dto))
                .collect();
            chips(p, f, &ps, |posture, _| {
                Action::Tactic(TacticChangeDto::Postura { posture })
            });
            overline(p, f, tr!("Estilos"));
            let st: Vec<_> = styles()
                .iter()
                .map(|(dto, name)| (*dto, *name, panel.styles.contains(dto)))
                .collect();
            toggles(p, f, &st, |style, on| {
                Action::Tactic(TacticChangeDto::Estilo { style, active: !on })
            });
            overline(p, f, tr!("Funções-chave"));
            let starters: Vec<u32> = panel.starters.iter().map(|s| s.player_id).collect();
            let name = |id: u32| {
                t.players
                    .iter()
                    .find(|p| p.id == id)
                    .map_or("—".to_owned(), |p| {
                        format!("{} ({})", p.name, crate::i18n::td(&p.pos))
                    })
            };
            key_role(
                p,
                f,
                tr!("Capitão"),
                Some(panel.captain_id),
                &starters,
                &name,
                &|id| Action::Tactic(TacticChangeDto::Capitao { player_id: id }),
            );
            key_role(
                p,
                f,
                tr!("Faltas"),
                panel.free_kick_taker_id,
                &starters,
                &name,
                &|id| {
                    Action::Tactic(TacticChangeDto::Falta {
                        player_id: Some(id),
                    })
                },
            );
            key_role(
                p,
                f,
                tr!("Escanteios"),
                panel.corner_taker_id,
                &starters,
                &name,
                &|id| {
                    Action::Tactic(TacticChangeDto::Escanteio {
                        player_id: Some(id),
                    })
                },
            );
            if let Some(id) = g.tactic_pick
                && let Some(st) = panel.starters.iter().find(|s| s.player_id == id)
            {
                starter_orders(p, f, st, &name(id), &panel.mark_targets);
            }
            penalty_order(p, f, &panel.penalty_order, &name);
            let short = |id: u32| {
                t.players
                    .iter()
                    .find(|p| p.id == id)
                    .map_or_else(String::new, |p| {
                        format!("{} ({})", p.name, crate::i18n::td(&p.pos))
                    })
            };
            lineup::problems_card(p, f, &t.problems, &short);
            lineup::suggestion_card(p, f, sugs, &short, &|s| {
                Action::SwapLineup(s.out, s.inn, s.moved)
            });
            // o titular escolhido no campo liga a lista: o clique troca com ele
            // (`08-tatica`, "Reservas · clique para trocar com Dassu")
            let picked_starter = g.tactic_pick.and_then(|id| {
                t.players
                    .iter()
                    .find(|p| p.id == id && p.slot.is_some())
                    .map(|p| p.name.split_whitespace().next().unwrap_or_default())
            });
            match picked_starter {
                Some(n) => overline(p, f, trf!("Reservas · clique para trocar com {}", n)),
                None => overline(p, f, tr!("Reservas")),
            }
            for pl in t.players.iter().filter(|p| p.slot.is_none()).take(12) {
                let picked = g.tactic_pick == Some(pl.id);
                let star = sugs.iter().find(|s| s.inn == pl.id);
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
                        flex_wrap: FlexWrap::Wrap,
                        ..spaced(8)
                    },
                    BackgroundColor(bg),
                    ui::BtnStyle {
                        idle: bg,
                        hover: ui::ELEVATED(),
                    },
                    bevy::picking::hover::Hovered::default(),
                    Action::TacticPick(pl.id),
                ))
                .with_children(|p| {
                    p.spawn(row(8)).with_children(|p| {
                        p.spawn(cell(40.0))
                            .with_children(|p| pill(p, f, crate::i18n::td(&pl.pos), ui::MUTED()));
                        player_link(p, f, pl.id, &pl.name);
                        if pl.hanging {
                            lineup::card_mark(p);
                        }
                    });
                    // condicao (cor da classe) e forca, como na camisa
                    txt(
                        p,
                        &f.mono,
                        12.0,
                        condition_tone(pl.condition),
                        format!("{}% · {}", pl.condition, pl.strength),
                    );
                    if let Some(s) = star {
                        let t = trf!(
                            "Auxiliar: no lugar de {}: {}",
                            short(s.out),
                            lineup::reason(s)
                        );
                        txt(p, &f.bold, 12.0, ui::ACCENT(), t);
                    }
                });
            }
        });
    });
}

fn roles() -> [(RoleDto, &'static str); 4] {
    [
        (RoleDto::Padrao, tr!("Padrão")),
        (RoleDto::Marcador, tr!("Marcador")),
        (RoleDto::Armador, tr!("Armador")),
        (RoleDto::Finalizador, tr!("Finalizador")),
    ]
}

fn stances() -> [(Option<StanceDto>, &'static str); 3] {
    [
        (None, tr!("Livre")),
        (Some(StanceDto::SubirAoAtaque), tr!("Subir ao ataque")),
        (Some(StanceDto::FicarNaDefesa), tr!("Ficar na defesa")),
    ]
}

/// Funcao e instrucoes do titular escolhido no campo (FR-16).
fn starter_orders(
    p: P,
    f: &Fonts,
    st: &TacticsStarterDto,
    name: &str,
    targets: &[uaifoot_engine::dto::MarkTargetDto],
) {
    let id = st.player_id;
    p.spawn((
        Node {
            padding: UiRect::all(px(10)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..col(8)
        },
        BorderColor::all(ui::WARN().with_alpha(0.6)),
    ))
    .with_children(|p| {
        overline(p, f, tr!("Jogador escolhido"));
        strong(p, f, name.to_owned());
        label(p, f, tr!("Função"));
        let roles: Vec<_> = roles()
            .iter()
            .map(|(r, n)| (*r, *n, st.role == *r))
            .collect();
        chips(p, f, &roles, |role, _| {
            Action::Tactic(TacticChangeDto::Funcao {
                player_id: id,
                role,
            })
        });
        label(p, f, tr!("Postura individual"));
        let stances: Vec<_> = stances()
            .iter()
            .map(|(s, n)| (*s, *n, st.stance == *s))
            .collect();
        let mark_id = st.mark_id;
        chips(p, f, &stances, |stance, _| {
            Action::Tactic(TacticChangeDto::Instrucoes {
                player_id: id,
                stance,
                mark_id,
            })
        });
        label(p, f, tr!("Marcar um adversário"));
        if targets.is_empty() {
            label(p, f, tr!("Sem próximo adversário definido."));
        }
        let mut marks = vec![(None, tr!("Ninguém").to_owned(), st.mark_id.is_none())];
        marks.extend(targets.iter().map(|t| {
            (
                Some(t.id),
                format!("{} {}", crate::i18n::td(&t.pos), t.name),
                st.mark_id == Some(t.id),
            )
        }));
        let marks: Vec<_> = marks
            .iter()
            .map(|(v, n, on)| (*v, n.as_str(), *on))
            .collect();
        let stance = st.stance;
        chips(p, f, &marks, |mark_id, _| {
            Action::Tactic(TacticChangeDto::Instrucoes {
                player_id: id,
                stance,
                mark_id,
            })
        });
        label(p, f, tr!("Clique em outro jogador para trocar os dois."));
    });
}

/// A ordem completa dos cobradores de penalti, com setas para subir e descer.
fn penalty_order(p: P, f: &Fonts, order: &[u32], name: &dyn Fn(u32) -> String) {
    overline(p, f, tr!("Ordem dos pênaltis"));
    let moved = |i: usize, j: usize| {
        let mut v = order.to_vec();
        v.swap(i, j);
        Action::Tactic(TacticChangeDto::Penaltis { player_ids: v })
    };
    for (i, &id) in order.iter().enumerate() {
        p.spawn(spaced(6)).with_children(|p| {
            p.spawn(row(6)).with_children(|p| {
                p.spawn(cell(22.0))
                    .with_children(|p| txt(p, &f.mono, 13.0, ui::MUTED(), format!("{}", i + 1)));
                label(p, f, name(id));
            });
            p.spawn(row(4)).with_children(|p| {
                if i > 0 {
                    button(p, f, Kind::Chip, "↑", moved(i, i - 1), None);
                }
                if i + 1 < order.len() {
                    button(p, f, Kind::Chip, "↓", moved(i, i + 1), None);
                }
            });
        });
    }
}

/// Uma funcao-chave: quem a tem e as setas que passam ao titular vizinho.
fn key_role(
    p: P,
    f: &Fonts,
    role: &str,
    current: Option<u32>,
    starters: &[u32],
    name: &dyn Fn(u32) -> String,
    make: &dyn Fn(u32) -> Action,
) {
    let n = starters.len();
    let at = current.and_then(|c| starters.iter().position(|&s| s == c));
    p.spawn(spaced(8)).with_children(|p| {
        p.spawn(Node {
            flex_grow: 1.0,
            ..col(0)
        })
        .with_children(|p| {
            label(p, f, role);
            strong(p, f, current.map_or(tr!("Ninguém").into(), name));
        });
        if n == 0 {
            return;
        }
        p.spawn(row(6)).with_children(|p| {
            let prev = starters[at.map_or(n - 1, |i| (i + n - 1) % n)];
            let next = starters[at.map_or(0, |i| (i + 1) % n)];
            button(p, f, Kind::Chip, "‹", make(prev), None);
            button(p, f, Kind::Chip, "›", make(next), None);
        });
    });
}

// ================================================================ competicoes

fn table(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let me = c.my_club();
    title_mono(p, f, tr!("Competições"));
    // Story 20.1: as continentais de todas as confederacoes, com ou sem tabela
    let continentais = c.continental_competitions();
    if !continentais.is_empty() {
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(8),
            align_items: AlignItems::Center,
            ..row(8)
        })
        .with_children(|p| {
            label(p, f, tr!("Continentais:"));
            for (id, nome) in continentais {
                button(p, f, Kind::Chip, &nome, Action::OpenCompetition(id), None);
            }
        });
    }
    let tables = c.my_tables();
    // item 23: "Outras competicoes" e a aba de indice `OUTRAS`, depois das
    // tabelas do clube (como no prototipo, a direita das abas)
    let outras = g.comp_tab == OUTRAS || tables.is_empty();
    let tab = g.comp_tab.min(tables.len().saturating_sub(1));
    // D5: cada competicao e uma vista: abas sublinhadas
    let mut items: Vec<_> = tables
        .iter()
        .enumerate()
        .map(|(i, (name, ..))| (name.as_str(), Action::CompTab(i), !outras && i == tab))
        .collect();
    items.push((tr!("Outras competições ▾"), Action::CompTab(OUTRAS), outras));
    ui::tabs(p, f, &items);
    if outras {
        other_competitions(p, g, c, f);
        return;
    }
    let (name, rows, scorers, assists) = &tables[tab];
    p.spawn(row(10)).with_children(|p| {
        filter_box(p, g, f, tr!("Filtrar por clube"));
        label(p, f, tr!("Clique no título de uma coluna para ordenar."));
    });
    let mut rows: Vec<_> = rows.iter().filter(|r| passes(g, &[&r.nome])).collect();
    sort_rows(g, &mut rows, |r, col| match col {
        0 => num(r.posicao),
        1 => text(&r.nome),
        2 => num(r.jogos),
        3 => num(r.vitorias),
        4 => num(r.empates),
        5 => num(r.derrotas),
        6 => num(r.saldo),
        _ => num(r.pontos),
    });
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(18)
    })
    .with_children(|p| {
        sized_card(p, grow()).with_children(|p| {
            p.spawn(spaced(8)).with_children(|p| {
                overline(p, f, name.clone());
                if let Some(id) = c.competition_id(name) {
                    let a = Action::OpenCompetition(id);
                    button(p, f, Kind::Chip, tr!("Todas as fases e chaves"), a, None);
                }
            });
            standings(p, g, f, &rows, me, true);
        });
        p.spawn(col(18)).with_children(|p| {
            let empty = tr!("Ninguém marcou ainda. Jogue a primeira rodada.");
            ranking_card(p, f, tr!("Artilharia"), empty, scorers);
            ranking_card(
                p,
                f,
                tr!("Assistências"),
                tr!("Nenhuma assistência ainda."),
                assists,
            );
        });
    });
}

/// Item 23: a aba "Outras competições" de [`table`].
const OUTRAS: usize = usize::MAX;

/// Item 23 de 16/12/2026: todas as competições do mundo na temporada,
/// agrupadas por continente e país, com filtro por nome, país ou continente.
fn other_competitions(p: P, g: &Game, c: &Career, f: &Fonts) {
    use uaifoot_core::rules::Confederation as K;
    let continente = |k: Option<K>| match k {
        Some(K::Conmebol) => tr!("América do Sul"),
        Some(K::Uefa) => tr!("Europa"),
        Some(K::Concacaf) => tr!("América do Norte e Central"),
        Some(K::Caf) => tr!("África"),
        Some(K::Afc) => tr!("Ásia"),
        Some(K::Ofc) => tr!("Oceania"),
        None => tr!("Outras"),
    };
    p.spawn(row(10)).with_children(|p| {
        filter_box(p, g, f, tr!("Filtrar por nome, país ou continente"));
    });
    // grupos na ordem: continentais, seleções, depois continente e país
    let mut grupos: std::collections::BTreeMap<(u8, String, String), Vec<(u32, String)>> =
        Default::default();
    for x in c.world_competitions() {
        let cont = continente(x.continente);
        let (ordem, titulo) = if x.continental {
            (0, trf!("Continentais · {}", cont))
        } else if x.selecoes {
            (1, tr!("Seleções").to_owned())
        } else {
            (2, x.pais.clone().unwrap_or_else(|| tr!("Outras").into()))
        };
        if !passes(g, &[&x.nome, &titulo, cont]) {
            continue;
        }
        grupos
            .entry((ordem, cont.to_owned(), titulo))
            .or_default()
            .push((x.id.0, x.nome));
    }
    if grupos.is_empty() {
        label(p, f, tr!("Nenhuma competição com esse filtro."));
        return;
    }
    sized_card(p, card_node()).with_children(|p| {
        for ((ordem, cont, titulo), lista) in grupos {
            let t = if ordem == 2 {
                format!("{titulo} · {cont}")
            } else {
                titulo
            };
            overline(p, f, t);
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(8),
                ..row(8)
            })
            .with_children(|p| {
                for (id, nome) in lista {
                    button(p, f, Kind::Chip, &nome, Action::OpenCompetition(id), None);
                }
            });
        }
    });
}

/// Os dez primeiros de um ranking de jogadores (gols ou assistencias),
/// clicaveis e com o clube.
pub fn ranking_card(
    p: P,
    f: &Fonts,
    title: &str,
    empty: &str,
    list: &[uaifoot_engine::views::ScorerView],
) {
    sized_card(
        p,
        Node {
            width: px(300),
            max_width: Val::Percent(100.0),
            ..card_node()
        },
    )
    .with_children(|p| {
        overline(p, f, title);
        if list.is_empty() {
            label(p, f, empty);
        }
        for (i, s) in list.iter().take(10).enumerate() {
            p.spawn(row(10)).with_children(|p| {
                p.spawn(cell(22.0))
                    .with_children(|p| txt(p, &f.mono, 13.0, ui::MUTED(), (i + 1).to_string()));
                p.spawn(Node {
                    flex_grow: 1.0,
                    ..col(0)
                })
                .with_children(|p| {
                    player_link(p, f, s.jogador.0, &s.nome);
                    label(p, f, s.nome_clube.clone());
                });
                txt(p, &f.mono, 15.0, ui::ACCENT(), s.gols.to_string());
            });
        }
    });
}

// ================================================================ carreira

fn career(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let (name, rep) = c.coach().unwrap_or_default();
    let v = c.career_view();
    let home = c.home();
    title_mono(p, f, trf!("Carreira — {}", name));
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(18)
    })
    .with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(420),
                max_width: Val::Percent(100.0),
                ..card_node()
            },
        )
        .with_children(|p| {
            overline(p, f, tr!("Reputação"));
            p.spawn(row(10)).with_children(|p| {
                let r = ui::decimal(rep, 3, 1);
                txt(p, &f.mono, 40.0, ui::TEXT(), r);
                label(p, f, tr!("de 10"));
            });
            ui::meter(p, (rep / 100).min(100) as u8, ui::ACCENT());
            label(
                p,
                f,
                tr!("Resultados acima do esperado, títulos e acessos sobem a reputação e trazem propostas melhores."),
            );
        });
        sized_card(p, grow()).with_children(|p| {
            overline(p, f, tr!("Contrato"));
            let (Some(k), Some(club)) = (&v.contrato, &home.club) else {
                label(p, f, tr!("Sem contrato. As propostas chegam na Caixa de entrada."));
                return;
            };
            p.spawn(row(12)).with_children(|p| {
                crest(p, f, &club.name, Some(club.id), &c.club_colors(club.id), 40.0);
                strong(p, f, club.name.clone());
            });
            kv(p, f, tr!("Salário"), ui::money(k.salary.0));
            let d = k.end_date;
            kv(p, f, tr!("Até"), format!("{:02}/{:02}/{}", d.day(), d.month(), d.year()));
            if let Some(m) = v.multa_saida {
                kv(p, f, tr!("Multa para sair"), ui::money(m.0));
            }
            if v.exclusividade_ativa {
                pill(p, f, tr!("Exclusividade"), ui::WARN());
                label(p, f, exclusivity_hint());
                if v.exclusividade_pode_pedir {
                    let a = Action::AskExclusivityRelease;
                    button(p, f, Kind::Chip, tr!("Pedir liberação"), a, None);
                } else if let Some(d) = v.exclusividade_proximo_pedido {
                    let d = format!("{:02}/{:02}/{}", d.day(), d.month(), d.year());
                    label(p, f, trf!("Novo pedido a partir de {}.", d));
                }
            }
            if let Some(r) = v.exclusividade_resposta {
                let t = match r.recusa {
                    None => tr!("A diretoria retirou a exclusividade.").to_owned(),
                    Some(m) => trf!("Liberação recusada: {}", exclusivity_reason(&m)),
                };
                label(p, f, t);
            }
            // story 8.6: renovar, pedir aumento ou sair
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(6),
                ..row(8)
            })
            .with_children(|p| {
                if v.pode_pedir_renovacao {
                    let (a, b) = (Action::AskRaise(10), Action::AskRaise(25));
                    button(p, f, Kind::Chip, tr!("Renovar com +10%"), a, None);
                    button(p, f, Kind::Chip, tr!("Renovar com +25%"), b, None);
                } else {
                    label(p, f, tr!("Renovação já pedida ou a diretoria não quer conversar agora."));
                }
                if v.pode_pedir_demissao {
                    let a = Action::AskResign(true);
                    button(p, f, Kind::Warn, tr!("Pedir demissão"), a, None);
                }
            });
        });
    });
    attrs_card(p, c, f);
    vacancies_card(p, c, f);
    awards_card(p, c, f);
    history_card(p, c, f);
    license_card(p, c, f);
    wealth_card(p, c, f);
}

/// Item 6 de 16/12/2026: o que a exclusividade faz, em uma linha.
fn exclusivity_hint() -> &'static str {
    tr!("Exclusividade: o contrato impede assumir uma seleção ao mesmo tempo.")
}

/// Item 6: o motivo da diretoria para manter a exclusividade.
fn exclusivity_reason(m: &uaifoot_engine::MotivoExclusividade) -> String {
    use uaifoot_engine::MotivoExclusividade as M;
    match *m {
        M::ConfiancaBaixa { confianca, minima } => {
            trf!(
                "a confiança dela em você é {}, e ela exige {}.",
                confianca,
                minima
            )
        }
        M::ReputacaoBaixa { reputacao, minima } => trf!(
            "sua reputação é {}, e ela exige {}.",
            ui::decimal(u32::from(reputacao), 3, 1),
            ui::decimal(u32::from(minima), 3, 1)
        ),
    }
}

/// Story 8.6: confirma o pedido de demissão, com a multa que sai do patrimônio.
fn resign_dialog(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let v = c.career_view();
    overlay(p).with_children(|p| {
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
            overline(p, f, tr!("Pedir demissão"));
            let multa = v.multa_saida.map_or(0, |m| m.0);
            kv(
                p,
                f,
                tr!("Multa"),
                if multa == 0 {
                    tr!("Sem multa (cláusula de saída)").into()
                } else {
                    ui::money(multa)
                },
            );
            let saldo = c.wealth().balance.0;
            kv(p, f, tr!("Patrimônio"), ui::money(saldo));
            if saldo < multa {
                let t = trf!("Faltam {} para pagar a multa.", ui::money(multa - saldo));
                txt(p, &f.bold, 14.0, ui::WARN(), t);
            }
            body(
                p,
                f,
                tr!("O contrato acaba no próximo dia e as propostas voltam a chegar. A multa sai do seu patrimônio."),
            );
            p.spawn(Node {
                justify_content: JustifyContent::End,
                ..row(10)
            })
            .with_children(|p| {
                let esc = Some((KeyCode::Escape, tr!("Esc")));
                button(p, f, Kind::Ghost, tr!("Cancelar"), Action::Dismiss, esc);
                let enter = Some((KeyCode::Enter, tr!("Enter")));
                button(p, f, Kind::Warn, tr!("Pedir demissão"), Action::Resign, enter);
            });
        });
    });
}

/// Story 14.4: a carreira por decadas, temporada a temporada, e os recordes.
fn history_card(p: P, c: &Career, f: &Fonts) {
    let h = c.career_history();
    sized_card(p, grow()).with_children(|p| {
        overline(p, f, tr!("Histórico de carreira"));
        if h.decadas.is_empty() {
            label(
                p,
                f,
                tr!("Cada temporada encerrada entra aqui: clubes, campanha, títulos e prêmios."),
            );
            return;
        }
        for (k, v) in &h.recordes {
            let nome = match *k {
                "melhorAproveitamento" => tr!("Melhor aproveitamento"),
                "melhorRanking" => tr!("Melhor posição no ranking"),
                "maisTitulosNumAno" => tr!("Mais títulos num ano"),
                "jogos" => tr!("Jogos na carreira"),
                "titulos" => tr!("Títulos na carreira"),
                _ => tr!("Prêmios na carreira"),
            };
            kv(p, f, nome, v.clone());
        }
        for d in &h.decadas {
            overline(
                p,
                f,
                trf!(
                    "Década de {} · {} jogos · {}% · {} título(s)",
                    d.inicio,
                    d.jogos,
                    d.aproveitamento_bps / 100,
                    d.titulos
                ),
            );
            for t in d.temporadas.iter().take(10) {
                let mut linha = format!(
                    "{} · {}V {}E {}D · {}%",
                    if t.vinculos.is_empty() {
                        tr!("Sem clube").to_owned()
                    } else {
                        t.vinculos.join(" / ")
                    },
                    t.vitorias,
                    t.empates,
                    t.derrotas,
                    t.aproveitamento_bps / 100
                );
                if t.nota_media > 0 {
                    linha += &trf!(" · nota {}", ui::decimal(t.nota_media, 2, 2));
                }
                if t.posicao_ranking > 0 {
                    linha += &trf!(" · {}º no ranking", t.posicao_ranking);
                }
                kv(p, f, &t.temporada.to_string(), linha);
                if !t.titulos.is_empty() {
                    label(p, f, trf!("Títulos: {}", t.titulos.join(", ")));
                }
                if !t.premios.is_empty() {
                    let nomes: Vec<String> = t.premios.iter().map(award_line).collect();
                    label(p, f, trf!("Prêmios: {}", nomes.join(", ")));
                }
            }
        }
    });
}

/// FR-53: os cargos vagos e a candidatura.
fn vacancies_card(p: P, c: &Career, f: &Fonts) {
    let vagas = c.vacancies();
    sized_card(p, grow()).with_children(|p| {
        overline(p, f, tr!("Vagas abertas"));
        if vagas.is_empty() {
            label(
                p,
                f,
                tr!("Nenhum cargo vago agora. Demissões abrem vagas ao longo da temporada."),
            );
            return;
        }
        label(
            p,
            f,
            tr!("A resposta depende da sua reputação, da licença e do histórico de títulos e prêmios."),
        );
        for (id, nome, selecao, desde) in vagas.iter().take(10) {
            p.spawn(row(10)).with_children(|p| {
                if *selecao {
                    pill(p, f, tr!("Seleção"), ui::WARN());
                }
                browse::club_link(p, f, *id, nome);
                label(p, f, trf!("vaga desde {}", desde));
                button(
                    p,
                    f,
                    Kind::Chip,
                    tr!("Candidatar-se"),
                    Action::ApplyVacancy(*id),
                    None,
                );
            });
        }
    });
}

/// O texto de um premio: tipo, posicao ou competicao e mes.
fn award_line(a: &uaifoot_engine::views::PremioView) -> String {
    let mut t = premio_nome(a.tipo).to_owned();
    if let Some(pos) = a.posicao {
        t = trf!("Melhor {}", format!("{:?}", pos));
    }
    if let Some(c) = &a.competicao {
        t = format!("{t} · {c}");
    }
    if a.mes > 0 {
        t = format!("{t} ({:02}/{})", a.mes, a.temporada);
    } else {
        t = format!("{t} {}", a.temporada);
    }
    t
}

/// Story 14.3: galeria de trofeus do usuario e os premios do mundo.
fn awards_card(p: P, c: &Career, f: &Fonts) {
    let meus = c.awards(true);
    let todos = c.awards(false);
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(18)
    })
    .with_children(|p| {
        sized_card(p, grow()).with_children(|p| {
            overline(p, f, tr!("Galeria de troféus"));
            if meus.is_empty() {
                label(
                    p,
                    f,
                    tr!(
                        "Nenhum prêmio ainda. Técnico do mês sai todo dia 1; os anuais, na virada."
                    ),
                );
            }
            // os titulos da carreira antes dos premios; C1: os da sala de
            // trofeus, gravados no dia em que a competicao acaba
            let sala = c.my_coach().and_then(|k| c.coach_trophies(k));
            let mut titulos: Vec<(u16, String, String)> = sala
                .iter()
                .flat_map(|s| &s.clubs)
                .flat_map(|k| {
                    k.titles
                        .iter()
                        .map(|(a, n)| (*a, n.clone(), k.name.clone()))
                })
                .collect();
            titulos.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            for (ano, nome, clube) in titulos {
                p.spawn(row(8)).with_children(|p| {
                    pill(p, f, tr!("Título"), ui::ACCENT());
                    strong(p, f, format!("{nome} {ano}"));
                    label(p, f, clube);
                });
            }
            for a in meus.iter().take(12) {
                p.spawn(row(8)).with_children(|p| {
                    pill(p, f, tr!("Troféu"), ui::WARN());
                    strong(p, f, award_line(a));
                });
            }
        });
        sized_card(p, grow()).with_children(|p| {
            overline(p, f, tr!("Prêmios do futebol"));
            if todos.is_empty() {
                label(
                    p,
                    f,
                    tr!("O histórico de premiações começa no fim do primeiro mês."),
                );
            }
            for a in todos.iter().take(14) {
                let quem = match &a.vinculo {
                    Some(v) => format!("{} ({v})", a.vencedor),
                    None => a.vencedor.clone(),
                };
                kv(p, f, &award_line(a), quem);
            }
        });
    });
}

/// Story 14.1: os seis atributos, que sobem na virada com jogos e titulos.
fn attrs_card(p: P, c: &Career, f: &Fonts) {
    let Some(attrs) = c.coach_attrs() else { return };
    sized_card(p, grow()).with_children(|p| {
        overline(p, f, tr!("Atributos do técnico"));
        for (k, v) in attrs {
            let nome = match k {
                "tatica" => tr!("Tática"),
                "leitura_de_jogo" => tr!("Leitura de jogo"),
                "motivacao" => tr!("Motivação"),
                "gestao_de_elenco" => tr!("Gestão de elenco"),
                "desenvolvimento" => tr!("Desenvolvimento"),
                _ => tr!("Negociação"),
            };
            kv(p, f, nome, format!("{v} / 20"));
            ui::meter(p, v.saturating_mul(5), ui::ACCENT());
        }
        label(
            p,
            f,
            tr!(
                "Jogos e títulos da temporada viram pontos na virada; cursos de licença somam mais."
            ),
        );
    });
}

/// Story 14.2: licenca, curso em andamento e a inscricao no proximo.
fn license_card(p: P, c: &Career, f: &Fonts) {
    let Some((l, curso, suspensa)) = c.license() else {
        return;
    };
    let nome = |l: Licenca| match l {
        Licenca::C => "C",
        Licenca::B => "B",
        Licenca::A => "A",
        Licenca::Pro => tr!("Pro"),
    };
    sized_card(p, grow()).with_children(|p| {
        overline(p, f, tr!("Licença"));
        kv(p, f, tr!("Nível"), nome(l).to_owned());
        if suspensa {
            pill(p, f, tr!("Suspensa: taxa anual em atraso"), ui::WARN());
            label(
                p,
                f,
                tr!("Até pagar, as propostas consideram o nível abaixo."),
            );
        }
        match (curso, l.proxima()) {
            (Some((d, fim)), _) => {
                kv(
                    p,
                    f,
                    tr!("Curso em andamento"),
                    trf!("{} até {}", nome(d), fim),
                );
                label(
                    p,
                    f,
                    tr!("Em dia de aula, o auxiliar comanda o jogo do clube."),
                );
            }
            (None, Some(prox)) => button(
                p,
                f,
                Kind::Secondary,
                &trf!("Fazer curso da licença {}", nome(prox)),
                Action::EnrollCourse,
                None,
            ),
            (None, None) => label(p, f, tr!("Licença máxima.")),
        }
    });
}

/// FR-57: saldo pessoal e extrato por temporada (o caixa do clube fica fora).
fn wealth_card(p: P, c: &Career, f: &Fonts) {
    let w = c.wealth();
    sized_card(p, grow()).with_children(|p| {
        overline(p, f, tr!("Patrimônio"));
        txt(p, &f.mono, 28.0, ui::TEXT(), ui::money(w.balance.0));
        if w.seasons.is_empty() {
            label(
                p,
                f,
                tr!("Salário e bônus entram todo mês; cursos e multas saem daqui."),
            );
        }
        for (i, t) in w.seasons.iter().take(5).enumerate() {
            kv(
                p,
                f,
                &trf!("Temporada {}", t.season),
                format!("+{} / {}", ui::money(t.credits.0), ui::money(t.debits.0)),
            );
            // o extrato completo so da temporada corrente
            if i == 0 {
                for e in t.entries.iter().rev().take(8) {
                    kv(
                        p,
                        f,
                        wealth_kind(&e.kind),
                        format!("{} · {}", e.date, ui::money(e.amount.0)),
                    );
                }
            }
        }
    });
}

fn wealth_kind(kind: &str) -> &'static str {
    match kind {
        "salarioClube" => tr!("Salário do clube"),
        "salarioSelecao" => tr!("Salário da seleção"),
        "bonusMeta" => tr!("Bônus por meta"),
        "multaRescisoria" => tr!("Multa rescisória"),
        "cursoLicenca" => tr!("Curso de licença"),
        "taxaLicenca" => tr!("Taxa anual da licença"),
        _ => tr!("Lançamento"),
    }
}

// ================================================================ pre-jogo

/// Por que o apito esta travado: o primeiro titular impedido ou a primeira
/// trava de posicao; `None` com o apito liberado.
fn block_reason(m: &uaifoot_engine::dto::PreMatchDto) -> Option<String> {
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

fn pre_match(p: P, g: &Game, f: &Fonts) {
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
            button(
                p,
                f,
                Kind::Ghost,
                tr!("Simular direto"),
                Action::SkipMatch,
                s,
            );
            let go = Action::Go(Screen::Tactics);
            button(p, f, Kind::Secondary, tr!("Ajustar tática"), go, None);
        });
    });
    if let Some(reason) = &m.lineup_block_reason {
        txt(
            p,
            &f.bold,
            15.0,
            ui::WARN(),
            trf!("Escalação inválida: {}", reason),
        );
    }
    // o auxiliar indica trocas antes do apito; cada uma e um clique
    if let Some(t) = c.tactics().shown() {
        let name = |id: u32| {
            t.players
                .iter()
                .find(|p| p.id == id)
                .map_or_else(String::new, |p| {
                    format!("{} ({})", p.name, crate::i18n::td(&p.pos))
                })
        };
        lineup::problems_card(p, f, &m.lineup_problems, &name);
        lineup::suggestion_card(p, f, &t.suggestions, &name, &|s| {
            Action::SwapLineup(s.out, s.inn, s.moved)
        });
    }
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(18)
    })
    .with_children(|p| {
        for side in [&m.home, &m.away] {
            sized_card(p, grow()).with_children(|p| {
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
                for pl in &side.lineup {
                    p.spawn(spaced(8)).with_children(|p| {
                        p.spawn(row(8)).with_children(|p| {
                            p.spawn(cell(44.0)).with_children(|p| {
                                pill(p, f, crate::i18n::td(&pl.player.pos), ui::MUTED())
                            });
                            player_link(p, f, pl.player.id, &pl.player.name);
                        });
                        // condicao na cor da classe e a forca na vaga
                        p.spawn(row(8)).with_children(|p| {
                            let c = pl.player.condition;
                            txt(p, &f.mono, 12.0, condition_tone(c), format!("{c}%"));
                            badge(p, f, pl.overall);
                        });
                    });
                }
            });
        }
    });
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

// ================================================================ ao vivo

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
        use crate::audio::{Sfx, tocar};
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
                tocar(s, g.prefs.volume);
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
                let side = side_of(&m, e).unwrap_or(0);
                let teams = [&m.user_match.home, &m.user_match.away];
                let som = if teams[side].is_user {
                    crate::audio::Sfx::Gol
                } else {
                    crate::audio::Sfx::GolAdversario
                };
                crate::audio::tocar(som, g.prefs.volume);
            }
            "cartaoAmarelo" | "cartaoVermelho" => {
                crate::audio::tocar(crate::audio::Sfx::Cartao, g.prefs.volume);
            }
            _ => {}
        }
        if e.kind == "golMarcado" || e.kind == "golContraMarcado" {
            let side = side_of(&m, e).unwrap_or(0);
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

fn event_text(e: &MatchEventDto) -> Option<(String, Color)> {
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
        "golContraMarcado" => (trf!("Gol contra de {} ({})", who, club), ui::ACCENT()),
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

fn scoreboard(p: P, c: &Career, f: &Fonts, m: &MatchLiveDto, minute: String) {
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
fn live_kits(g: &Game, m: &MatchLiveDto) -> [Color; 2] {
    let Some(c) = g.career.as_ref() else {
        return [ui::ACCENT(), ui::MUTED()];
    };
    let kit = [&m.home_kit.shirt, &m.away_kit.shirt];
    let club = [m.user_match.home.club.id, m.user_match.away.club.id];
    let first = usize::from(!m.user_match.home.is_user);
    let opts = |i: usize| c.shirt_options(club[i], Some(kit[i].as_str()).filter(|k| !k.is_empty()));
    let (a, b) = (opts(first), opts(1 - first));
    let mine = ui::pick_shirt(&a, Some(kit[1 - first]));
    let theirs = ui::pick_shirt(&b, mine.map(String::as_str));
    let mut out = [mine, theirs].map(|k| k.map_or(ui::MUTED(), |k| ui::hex(k)));
    if first == 1 {
        out.swap(0, 1);
    }
    out
}

fn pitch(p: P, f: &Fonts, g: &Game, m: &MatchLiveDto) {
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

fn stats(p: P, f: &Fonts, m: &MatchLiveDto) {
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
                event_text(e).map(|(t, c)| (t, c, min))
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
fn round_scores(p: P, c: &Career, f: &Fonts, m: &MatchLiveDto, n: usize) {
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

fn live(p: P, g: &Game, f: &Fonts) {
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
        live_tabs(p, g, f, &m);
        // G2: a faixa de avisos fica sob o placar, na propria linha
        ao_vivo::strip(p, g, f, &m);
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
    if g.live.halftime {
        halftime(p, g, f, &m);
    }
    // uma camada modal por vez: com a gaveta aberta o gol fica so na faixa
    if g.live.goal_flash > 0.0 && g.live.subs.is_none() {
        goal_modal(p, g, c, f, &m);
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
        ui::hex(&c.club_colors(scorer.club.id).0)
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
                    let t = Some((KeyCode::KeyT, "T"));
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

fn live_topbar(p: P, g: &Game, c: &Career, f: &Fonts, m: &MatchLiveDto) {
    let u = &m.user_match;
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(px(22), px(10)),
            border: UiRect::bottom(px(1)),
            ..spaced(12)
        },
        BackgroundColor(ui::SURFACE()),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        p.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            ..row(10)
        })
        .with_children(|p| {
            if !g.compact {
                txt(p, &f.mono, 18.0, ui::TEXT(), "UaiFoot");
                pill(p, f, m.competition_name.clone(), ui::MUTED());
                if m.user_match.derby {
                    pill(p, f, tr!("CLÁSSICO"), ui::ACCENT());
                }
            }
        });
        p.spawn((
            Node {
                padding: UiRect::axes(px(16), px(6)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(12)),
                ..row(14)
            },
            BackgroundColor(ui::BG()),
            BorderColor::all(ui::BORDER()),
        ))
        .insert(Node {
            padding: UiRect::axes(px(16), px(6)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(12)),
            flex_shrink: 0.0,
            ..row(14)
        })
        .with_children(|p| {
            for (i, s) in [&u.home, &u.away].into_iter().enumerate() {
                if i == 1 {
                    let score = format!("{}  -  {}", u.home.goals, u.away.goals);
                    txt(p, &f.mono, 30.0, ui::TEXT(), score);
                }
                let draw = |p: P| {
                    p.spawn(col(0)).with_children(|p| {
                        let color = if s.is_user { ui::ACCENT() } else { ui::TEXT() };
                        txt(p, &f.bold, 16.0, color, s.club.name.clone());
                        if s.is_user {
                            txt(p, &f.bold, 10.0, ui::ACCENT(), tr!("VOCÊ"));
                        }
                    });
                };
                if i == 0 {
                    ui::crest_n(
                        p,
                        f,
                        &s.club.name,
                        Some(s.club.id),
                        &c.club_colors(s.club.id),
                        30.0,
                        ui::letters_for(&u.home.club.name, &u.away.club.name),
                    );
                    draw(p);
                } else {
                    draw(p);
                    ui::crest_n(
                        p,
                        f,
                        &s.club.name,
                        Some(s.club.id),
                        &c.club_colors(s.club.id),
                        30.0,
                        ui::letters_for(&u.home.club.name, &u.away.club.name),
                    );
                }
            }
            pill(p, f, minute_text(m), ui::ACCENT());
        });
        p.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            justify_content: JustifyContent::End,
            ..row(6)
        })
        .with_children(|p| {
            let (pause, kind) = if g.live.paused {
                (tr!("Continuar"), Kind::Primary)
            } else {
                (tr!("Pausar"), Kind::Secondary)
            };
            // janela estreita: os atalhos seguem valendo, sem a dica na tela
            let hint = |h: &'static str| if g.compact { "" } else { h };
            let space = Some((KeyCode::Space, hint(tr!("Espaço"))));
            button(p, f, kind, pause, Action::TogglePause, space);
            for (s, name, key, h) in [
                (1, "1×", KeyCode::Digit1, "1"),
                (2, "2×", KeyCode::Digit2, "2"),
                (4, "4×", KeyCode::Digit3, "3"),
            ] {
                let kind = if g.live.speed == s {
                    Kind::ChipOn
                } else {
                    Kind::Chip
                };
                button(p, f, kind, name, Action::Speed(s), Some((key, hint(h))));
            }
            button(
                p,
                f,
                Kind::Chip,
                tr!("Pular"),
                Action::SkipMatch,
                Some((KeyCode::KeyS, hint("S"))),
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
    let _ = g;
    if !team.shootout_takers.is_empty() {
        shootout_takers(p, f, team);
        return;
    }
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(6)
    })
    .with_children(|p| {
        txt(p, &f.bold, 11.0, ui::MUTED(), tr!("POSTURA:"));
        let keys = [
            KeyCode::KeyQ,
            KeyCode::KeyW,
            KeyCode::KeyE,
            KeyCode::KeyR,
            KeyCode::KeyY,
        ];
        let hints = ["Q", "W", "E", "R", "Y"];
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
                Some((KeyCode::KeyT, "T")),
            );
        } else {
            let why = crate::ao_vivo::motivo_sem_troca(team).unwrap_or_default();
            ui::button_off(p, f, Kind::Secondary, &t, Some("T"), &why, "");
        }
    });
}

/// FR-58: na disputa de penaltis, quem cobra o proximo; sem clique, vale a
/// ordem da Tatica (o primeiro, marcado).
fn shootout_takers(p: P, f: &Fonts, team: &uaifoot_engine::dto::LiveTeamDto) {
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(6)
    })
    .with_children(|p| {
        txt(p, &f.bold, 11.0, ui::MUTED(), tr!("PRÓXIMO BATEDOR:"));
        for (i, &id) in team.shootout_takers.iter().enumerate() {
            let name = team
                .players
                .iter()
                .find(|lp| lp.player.id == id)
                .map_or_else(|| format!("#{id}"), |lp| lp.player.name.clone());
            let kind = if i == 0 { Kind::ChipOn } else { Kind::Chip };
            button(p, f, kind, &name, Action::LiveTaker(id), None);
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

fn live_table(p: P, c: &Career, f: &Fonts) {
    let Some(t) = c.live_table().shown().flatten() else {
        return;
    };
    let me = c.my_club();
    sized_card(p, card_node()).with_children(|p| {
        p.spawn(spaced(8)).with_children(|p| {
            overline(p, f, tr!("Classificação ao vivo"));
            txt(p, &f.bold, 11.0, ui::ACCENT(), tr!("EM TEMPO REAL"));
        });
        let head = [
            ("#", 26.0),
            ("Δ", 26.0),
            (tr!("Clube"), 0.0),
            ("P", 30.0),
            (tr!("SG"), 36.0),
        ];
        table_head(p, f, &head);
        for r in &t.agora {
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
    });
}

fn overlay<'a>(p: &'a mut ChildSpawnerCommands<'_>) -> EntityCommands<'a> {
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

fn user_goals(m: &MatchLiveDto) -> (u8, u8) {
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
                        let t = Some((KeyCode::KeyT, "T"));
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

// ================================================================ pos-jogo

/// Nota de 0 a 10 em meios pontos.
fn stars(half: u8) -> String {
    ui::decimal(u16::from(half) * 5, 1, 1)
}

fn post_match(p: P, g: &Game, f: &Fonts) {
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
                    let mut any = false;
                    let mut gols: Vec<_> = [&u.home, &u.away]
                        .into_iter()
                        .flat_map(|s| s.scorers.iter().map(move |g| (s, g)))
                        .collect();
                    gols.sort_by_key(|(_, g)| g.minute);
                    for (s, gl) in gols {
                        any = true;
                        let og = if gl.own_goal { tr!(" (contra)") } else { "" };
                        p.spawn(row(6)).with_children(|p| {
                            txt(p, &f.mono, 14.0, ui::ACCENT(), format!("{}'", gl.minute));
                            player_link(p, f, gl.player_id, &gl.player_name);
                            label(p, f, format!("{og} — {}", s.club.name));
                        });
                    }
                    if !any {
                        label(p, f, tr!("Ninguém balançou a rede."));
                    }
                });
                stats(p, f, &m);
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

// ================================================================ fim de temporada

fn comment(k: &str) -> &str {
    match k {
        "metaNaoCumprida" => tr!("A meta não foi cumprida."),
        "metaCumprida" => tr!("A meta foi cumprida."),
        "metaSuperada" => tr!("A meta foi superada!"),
        "titulo" | "campeao" => tr!("Teve título na temporada!"),
        "rebaixamento" | "rebaixado" => tr!("O clube caiu de divisão."),
        "acesso" | "promovido" => tr!("O clube subiu de divisão!"),
        "financasSaudaveis" => tr!("As contas fecharam no azul."),
        "financasEmCrise" => tr!("O clube termina o ano no vermelho."),
        "baseRevelada" => tr!("A base revelou jogadores para o elenco."),
        _ => k,
    }
}

fn season_end(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let v = c.season_end();
    let mine: Vec<String> = c.my_tables().into_iter().map(|(n, ..)| n).collect();
    title_mono(
        p,
        f,
        trf!("Temporada {} encerrada", v.season_year.unwrap_or_default()),
    );
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(18)
    })
    .with_children(|p| {
        if let Some(b) = &v.board_evaluation {
            sized_card(
                p,
                Node {
                    width: px(420),
                    max_width: Val::Percent(100.0),
                    ..card_node()
                },
            )
            .with_children(|p| {
                overline(p, f, tr!("Avaliação da diretoria"));
                p.spawn(row(14)).with_children(|p| {
                    crest(
                        p,
                        f,
                        &b.club.name,
                        Some(b.club.id),
                        &c.club_colors(b.club.id),
                        50.0,
                    );
                    let grade = ui::decimal(
                        u16::from(b.grade_whole) * 10 + u16::from(b.grade_decimal),
                        1,
                        1,
                    );
                    txt(p, &f.mono, 52.0, tone(b.grade_whole * 10), grade);
                });
                for k in &b.comment_keys {
                    body(p, f, comment(k));
                }
                let next = v.next_season_year.unwrap_or_default();
                let goal = b.next_season_goal_position;
                label(p, f, trf!("Meta para {}: terminar até {}º.", next, goal));
            });
        }
        sized_card(p, grow()).with_children(|p| {
            overline(p, f, tr!("Campeões"));
            let shown = v.competitions.iter().filter(|x| {
                mine.contains(&x.name) || x.name.starts_with("Serie") || x.name.starts_with("Série")
            });
            for x in shown.take(10) {
                let Some(ch) = &x.champion else { continue };
                p.spawn(spaced(8)).with_children(|p| {
                    p.spawn(row(8)).with_children(|p| {
                        let id = x.competition_id;
                        ui::trophy(p, f, id, c.trophy_kind(id), 24.0);
                        browse::link(p, f, &x.name, Action::OpenCompetition(id));
                    });
                    browse::club_link(p, f, ch.id, &ch.name);
                });
            }
            if let Some(b) = &v.best_player {
                overline(p, f, tr!("Craque da temporada"));
                p.spawn(row(6)).with_children(|p| {
                    player_link(p, f, b.player_id, &b.name);
                    browse::club_link(p, f, b.club.id, &b.club.name);
                });
            }
        });
    });
}

fn dismissal(p: P, _g: &Game, f: &Fonts) {
    centered(p).with_children(|p| {
        overline(p, f, tr!("Fim da linha"));
        txt(p, &f.mono, 48.0, ui::DANGER(), tr!("Você foi demitido"));
        body(
            p,
            f,
            tr!("A diretoria perdeu a paciência. O mercado não esquece, mas sempre há um clube precisando de alguém."),
        );
        let space = Some((KeyCode::Space, tr!("Espaço")));
        button(p, f, Kind::Primary, tr!("Procurar emprego"), Action::AfterSeason, space);
    });
}

// ================================================================ partidas, tecnicos, selecao, configuracoes

fn matches(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let me = c.my_club().map(|x| x.0);
    let year = c.session.sim_state().world.data.year();
    title_mono(p, f, trf!("Partidas — temporada {}", year));
    let (mut v, mut e, mut d) = (0, 0, 0);
    let mut rows = Vec::new();
    for off in -12..=12 {
        let Some(cal) = c.calendar(off).shown() else {
            continue;
        };
        if cal.year != year {
            continue;
        }
        for day in &cal.days {
            for ev in &day.events {
                let Some(m) = &ev.matchup else { continue };
                if let (Some([a, b]), Some(me)) = (m.score, me) {
                    let (mine, theirs) = if m.home.id == me { (a, b) } else { (b, a) };
                    match mine.cmp(&theirs) {
                        std::cmp::Ordering::Greater => v += 1,
                        std::cmp::Ordering::Equal => e += 1,
                        std::cmp::Ordering::Less => d += 1,
                    }
                }
                rows.push((
                    day.date.clone(),
                    ev.competition.clone().unwrap_or_default(),
                    m.clone(),
                ));
            }
        }
    }
    label(p, f, trf!("{} jogos · {}V {}E {}D", rows.len(), v, e, d));
    filter_box(p, g, f, tr!("Filtrar por clube ou competição"));
    rows.retain(|(_, comp, m)| passes(g, &[comp, &m.home.name, &m.away.name]));
    sized_card(p, card_node()).with_children(|p| {
        if rows.is_empty() {
            label(p, f, tr!("Nenhuma partida marcada nesta temporada."));
        }
        for (date, comp, m) in rows {
            p.spawn(row(14)).with_children(|p| {
                p.spawn(cell(64.0))
                    .with_children(|p| txt(p, &f.mono, 13.0, ui::MUTED(), short_date(&date)));
                p.spawn(cell(230.0))
                    .with_children(|p| browse::comp_link(p, c, f, &comp));
                let score = m.score.map_or("—".into(), |[a, b]| format!("{a} x {b}"));
                p.spawn(Node {
                    flex_grow: 1.0,
                    ..row(10)
                })
                .with_children(|p| {
                    browse::club_link(p, f, m.home.id, &m.home.name);
                    txt(p, &f.mono, 15.0, ui::ACCENT(), score);
                    browse::club_link(p, f, m.away.id, &m.away.name);
                });
            });
        }
    });
}

fn coaches(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    title_mono(p, f, tr!("Técnicos — ranking nacional"));
    label(
        p,
        f,
        tr!("Atualizado no início de cada mês pelos resultados e pela reputação."),
    );
    filter_box(p, g, f, tr!("Filtrar por técnico ou clube"));
    let club_name = |x: &crate::career::CoachRow| {
        x.club
            .as_ref()
            .map_or(tr!("Sem clube"), |c| &c.1)
            .to_owned()
    };
    let mut list: Vec<_> = c
        .coaches()
        .into_iter()
        .filter(|x| passes(g, &[&x.name, &club_name(x)]))
        .collect();
    sort_rows(g, &mut list, |x, col| match col {
        // sem posicao (0) vai para o fim
        0 => num(if x.pos == 0 { u32::MAX } else { x.pos }),
        1 => num(x.var),
        2 => text(&x.name),
        3 => text(&club_name(x)),
        4 => num(x.rep),
        _ => num(x.salary),
    });
    sized_card(p, card_node()).with_children(|p| {
        let head = [
            ("#", 34.0, true),
            ("Δ", 34.0, true),
            (tr!("Técnico"), 0.0, true),
            (tr!("Clube"), 220.0, true),
            (tr!("Rep."), 54.0, true),
            (tr!("Salário"), 120.0, true),
        ];
        sort_head(p, g, f, standing_node(), &head);
        // E20 (tela 18): sem filtro nem ordem, os 5 primeiros, "··· N técnicos"
        // e o seu entorno (2 acima e 2 abaixo); o resto pelo filtro
        let mine = list.iter().position(|x| x.me);
        let gap = match mine {
            Some(i) if g.sort.is_none() && g.filter.trim().is_empty() && i > 7 => Some((5, i - 2)),
            _ => None,
        };
        let hidden = gap.map_or(0, |(a, b)| b - a);
        let around = mine.map_or(0, |i| i + 3);
        for (i, x) in list.into_iter().enumerate() {
            if let Some((a, b)) = gap {
                if i == a {
                    coach_gap(p, f, hidden);
                }
                if (a..b).contains(&i) || i >= around {
                    continue;
                }
            }
            let bg = if x.me {
                ui::ACCENT().with_alpha(0.13)
            } else {
                Color::NONE
            };
            p.spawn((standing_node(), BackgroundColor(bg)))
                .with_children(|p| {
                    let pos = if x.pos == 0 {
                        "—".into()
                    } else {
                        x.pos.to_string()
                    };
                    let delta = match x.var {
                        0 => "-".into(),
                        v => format!("{v:+}"),
                    };
                    for (t, w) in [(pos, 34.0), (delta, 34.0)] {
                        p.spawn(cell(w))
                            .with_children(|p| txt(p, &f.regular, 14.0, ui::TEXT(), t));
                    }
                    p.spawn(cell(0.0)).with_children(|p| {
                        browse::small_link(p, f, &x.name, Action::OpenCoach(x.id));
                    });
                    p.spawn(cell(220.0)).with_children(|p| match &x.club {
                        Some((id, n)) => browse::small_link(p, f, n, Action::OpenClub(*id)),
                        None => label(p, f, tr!("Sem clube")),
                    });
                    let rep = if x.rep == 0 {
                        "—".into()
                    } else {
                        ui::decimal(x.rep, 3, 1)
                    };
                    let sal = if x.salary == 0 {
                        "—".into()
                    } else {
                        ui::money(x.salary)
                    };
                    for (t, w) in [(rep, 54.0), (sal, 120.0)] {
                        p.spawn(cell(w))
                            .with_children(|p| txt(p, &f.regular, 14.0, ui::TEXT(), t));
                    }
                });
        }
    });
}

/// O menu "···" da Tatica (E26): exportar, importar e o rodizio, abaixo do
/// botao, alinhado a direita. Esc ou um item fecha.
fn tactic_menu(p: P, f: &Fonts) {
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(100.0),
            right: px(0),
            width: px(260),
            margin: UiRect::top(px(6)),
            padding: UiRect::all(px(6)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..col(2)
        },
        BackgroundColor(ui::SUBTLE()),
        BorderColor::all(ui::BORDER()),
        GlobalZIndex(25),
        Modal,
        modal_shadow(),
    ))
    .with_children(|p| {
        let r = Some((KeyCode::KeyR, "R"));
        for (t, a, k) in [
            (tr!("Exportar tática"), Action::ExportTactic, None),
            (tr!("Importar tática"), Action::ImportTactic, None),
            (tr!("Sugestão de rodízio"), Action::Rotation, r),
        ] {
            let mut e = p.spawn((
                Node {
                    padding: UiRect::axes(px(12), px(9)),
                    border_radius: BorderRadius::all(px(6)),
                    ..spaced(12)
                },
                BackgroundColor(Color::NONE),
                ui::BtnStyle {
                    idle: Color::NONE,
                    hover: ui::ELEVATED(),
                },
                bevy::picking::hover::Hovered::default(),
                a,
            ));
            if let Some((code, _)) = k {
                e.insert(crate::Hotkey(code));
            }
            e.with_children(|p| {
                txt(p, &f.regular, 14.0, ui::TEXT(), t);
                if let Some((_, hint)) = k {
                    ui::kbd(p, f, hint);
                }
            });
        }
        // Esc fecha sem escolher
        p.spawn((
            Node {
                display: Display::None,
                ..default()
            },
            crate::Hotkey(KeyCode::Escape),
            Action::TacticMenu,
        ));
    });
}

/// A linha "··· N técnicos" entre o topo do ranking e o seu entorno.
fn coach_gap(p: P, f: &Fonts, hidden: usize) {
    p.spawn((standing_node(), BackgroundColor(ui::SURFACE())))
        .with_children(|p| {
            p.spawn(cell(68.0))
                .with_children(|p| txt(p, &f.bold, 14.0, ui::MUTED(), "···"));
            p.spawn(cell(0.0)).with_children(|p| {
                let t = trf!("{} técnicos · filtre ou ordene para ver todos", hidden);
                txt(p, &f.regular, 13.0, ui::MUTED(), t);
            });
        });
}

fn national(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    title_mono(p, f, tr!("Seleção"));
    clash_card(p, c, f);
    callup_card(p, g, c, f);
    match c.national() {
        Ok(n) => {
            sized_card(p, card_node()).with_children(|p| {
                overline(p, f, tr!("Caminho até a seleção-alvo"));
                let w = &c.session.sim_state().world;
                let nome = w
                    .selecoes
                    .get(uaifoot_engine::NationId(n.alvo.id))
                    .ok()
                    .and_then(|x| w.nomes.get(x.nome).ok())
                    .unwrap_or_default()
                    .to_owned();
                // a selecao e um clube do mundo: o nome abre a ficha dela
                let time = w
                    .clubes
                    .iter()
                    .find(|(_, k)| k.selecao == Some(uaifoot_engine::NationId(n.alvo.id)));
                match time {
                    Some((id, _)) => browse::club_link(p, f, id.0, &nome),
                    None => strong(p, f, nome),
                }
                let pct = (u32::from(n.reputacao_atual) * 100
                    / u32::from(n.reputacao_exigida.max(1)))
                .min(100);
                ui::meter(p, pct as u8, ui::ACCENT());
                label(
                    p,
                    f,
                    trf!(
                        "Reputação {} de {} exigidos · faltam {}",
                        n.reputacao_atual,
                        n.reputacao_exigida,
                        n.faltante
                    ),
                );
                if n.cargo_ocupado {
                    txt(
                        p,
                        &f.bold,
                        14.0,
                        ui::WARN(),
                        tr!("O cargo está ocupado agora."),
                    );
                }
                if let Some(o) = n.ocupante.filter(|o| !o.usuario)
                    && let Some(v) = c.coach_sheet(o.tecnico).shown()
                {
                    p.spawn(row(6)).with_children(|p| {
                        label(p, f, tr!("Técnico atual:"));
                        browse::coach_link(p, f, o.tecnico, &v.nome);
                    });
                }
            });
        }
        Err(_) => {
            sized_card(p, card_node()).with_children(|p| {
                body(p, f, tr!("Você ainda não tem uma seleção-alvo."));
                label(
                    p,
                    f,
                    tr!("Os convites de seleção chegam pela Caixa de entrada quando a sua reputação cresce. \
                     Aceitar exige contrato sem exclusividade com o clube."),
                );
            });
        }
    }
    national_ranking(p, c, f);
}

/// Story 8.7: clube e selecao no mesmo dia: o tecnico escolhe qual dirige ao
/// vivo; a outra fica com o auxiliar.
fn clash_card(p: P, c: &Career, f: &Fonts) {
    let Some((dia, clube, selecao, escolha)) = c.clash() else {
        return;
    };
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, trf!("Choque de agenda · {}", dia));
        label(
            p,
            f,
            tr!("Clube e seleção jogam no mesmo dia. Escolha a partida que você dirige; o auxiliar comanda a outra (sem escolha, vale a da seleção)."),
        );
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(6),
            ..row(8)
        })
        .with_children(|p| {
            for (tag, (id, nome)) in [(tr!("Clube"), clube), (tr!("Seleção"), selecao)] {
                let k = if escolha == Some(id) {
                    Kind::ChipOn
                } else {
                    Kind::Chip
                };
                button(p, f, k, &format!("{tag}: {nome}"), Action::ChooseMatch(id), None);
            }
        });
    });
}

/// Story 8.7: a convocacao propria numa tabela dos elegiveis; a lista comeca
/// pela sugestao do auxiliar.
fn callup_card(p: P, g: &Game, c: &Career, f: &Fonts) {
    let Some(n) = c.my_nation() else { return };
    let aberta = c.callup_open();
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("Convocação"));
        if !aberta {
            label(
                p,
                f,
                tr!("A lista abre na Caixa de entrada antes de cada data FIFA; aqui você escolhe os nomes."),
            );
            return;
        }
        let lista = g.callup.clone().unwrap_or_else(|| c.callup_suggestion());
        let elegiveis = c.eligible(n);
        let (min, max, gol_min) = c.callup_limits();
        let gols = elegiveis
            .iter()
            .filter(|e| e.5 && lista.contains(&e.0))
            .count();
        let ok = (usize::from(min)..=usize::from(max)).contains(&lista.len())
            && gols >= usize::from(gol_min);
        p.spawn(spaced(8)).with_children(|p| {
            let t = trf!("{} de {} a {} · {} goleiro(s), mínimo {}", lista.len(), min, max, gols, gol_min);
            txt(p, &f.bold, 14.0, if ok { ui::ACCENT() } else { ui::WARN() }, t);
            p.spawn(row(8)).with_children(|p| {
                if g.callup.is_some() {
                    button(p, f, Kind::Ghost, tr!("Sugestão do auxiliar"), Action::CallupReset, None);
                }
                let k = if ok { Kind::Primary } else { Kind::Secondary };
                button(p, f, k, tr!("Confirmar convocação"), Action::CallupSend, None);
            });
        });
        table_head(
            p,
            f,
            &[("", 34.0), (tr!("Atleta"), 0.0), (tr!("Pos"), 46.0), (tr!("Clube"), 160.0), (tr!("Força"), 50.0)],
        );
        // "-" tira da lista, "+" poe; a forca vai de 0 a 100
        // ponytail: os 60 mais fortes e os ja escolhidos; filtro por nome se
        // um pack real trouxer milhares
        let mostrar = elegiveis
            .iter()
            .enumerate()
            .filter(|(i, e)| *i < 60 || lista.contains(&e.0))
            .map(|(_, e)| e);
        for (id, nome, pos, clube, forca, _) in mostrar {
            let dentro = lista.contains(id);
            p.spawn(row(8)).with_children(|p| {
                p.spawn(cell(34.0)).with_children(|p| {
                    let k = if dentro { Kind::ChipOn } else { Kind::Chip };
                    let marca = if dentro { "-" } else { "+" };
                    button(p, f, k, marca, Action::CallupToggle(*id), None);
                });
                p.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    ..default()
                })
                .with_children(|p| player_link(p, f, *id, nome));
                p.spawn(cell(46.0))
                    .with_children(|p| txt(p, &f.mono, 13.0, ui::MUTED(), pos.clone()));
                p.spawn(cell(160.0))
                    .with_children(|p| label(p, f, clube.clone()));
                p.spawn(cell(50.0))
                    .with_children(|p| txt(p, &f.mono, 13.0, ui::TEXT(), (forca / 100).to_string()));
            });
        }
    });
}

/// FR-59: o ranking mundial de selecoes, que tambem monta os potes dos sorteios.
fn national_ranking(p: P, c: &Career, f: &Fonts) {
    let w = &c.session.sim_state().world;
    let ranking = uaifoot_engine::views::ranking_selecoes_view(w);
    if ranking.is_empty() {
        return;
    }
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("Ranking mundial de seleções"));
        label(
            p,
            f,
            tr!("Resultados ponderados pela força do adversário e pelo peso do jogo; define os potes dos sorteios."),
        );
        // ponytail: so as 30 primeiras; paginar se um pack grande pedir
        for r in ranking.iter().take(30) {
            p.spawn(row(10)).with_children(|p| {
                p.spawn(cell(30.0))
                    .with_children(|p| txt(p, &f.mono, 13.0, ui::MUTED(), r.posicao.to_string()));
                p.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                })
                .with_children(|p| browse::club_link(p, f, r.clube.0, &r.nome));
                label(p, f, trf!("{} jogos", r.jogos));
                txt(p, &f.mono, 15.0, ui::ACCENT(), r.pontos.to_string());
            });
        }
    });
}

/// Tipos de evento que o jogador pode mandar parar o avanco, ir ao feed ou calar.
const EVENT_KINDS: [(EventKind, &str); 10] = [
    (EventKind::JogadorLesionado, k!("Lesão no elenco")),
    (EventKind::CartaoVermelho, k!("Expulsão")),
    (EventKind::TecnicoDemitido, k!("Técnico demitido")),
    (EventKind::TecnicoContratado, k!("Técnico contratado")),
    (EventKind::ReuniaoDeAlerta, k!("Reunião de alerta")),
    (EventKind::UltimatoDado, k!("Ultimato da diretoria")),
    (EventKind::ProtestoDaTorcida, k!("Protesto da torcida")),
    (EventKind::ConviteDeSelecao, k!("Convite de seleção")),
    (EventKind::JanelaDeConvocacao, k!("Janela de convocação")),
    (EventKind::ViradaDeTemporada, k!("Virada de temporada")),
];

/// Sobre (story 15.6, AD-18): versao do jogo, do formato do save e o
/// `pack_id` do pack da carreira aberta.
fn about(p: P, g: &Game, f: &Fonts) {
    use uaifoot_engine::FORMAT_VERSION;
    let pack = g
        .career
        .as_ref()
        .map(|c| c.session.sim_state().opcoes_fixas.pack_id.clone())
        .filter(|id| !id.is_empty());
    settings_card(p, f, tr!("Sobre")).with_children(|p| {
        let kv = |p: P, k: &str, v: String| {
            p.spawn(Node {
                padding: UiRect::vertical(px(5)),
                ..spaced(12)
            })
            .with_children(|p| {
                txt(p, &f.regular, 14.0, ui::MUTED(), k);
                // E9/item 22: o `pack_id` (hash de 64 letras) quebra em
                // qualquer letra em vez de vazar pela borda no celular
                p.spawn((
                    Node {
                        min_width: px(0),
                        flex_shrink: 1.0,
                        ..default()
                    },
                    Text::new(v),
                    TextFont::from(f.bold.clone())
                        .with_font_size(FontSize::Px(14.0 * ui::font_pct() as f32 / 100.0)),
                    TextColor(ui::TEXT()),
                    TextLayout::linebreak(bevy::text::LineBreak::AnyCharacter),
                ));
            });
        };
        kv(
            p,
            tr!("Versão do jogo"),
            format!("UaiFoot {}", env!("CARGO_PKG_VERSION")),
        );
        // so o numero: a versao semantica do formato nasce no release (1.0.0)
        kv(p, tr!("Formato do save"), FORMAT_VERSION.to_string());
        kv(
            p,
            tr!("Pack carregado"),
            pack.unwrap_or_else(|| tr!("nenhum").to_owned()),
        );
        // E22: as threads do motor (75% das do aparelho; no navegador, 1)
        let (motor, total) = engine_threads();
        kv(p, tr!("Threads do motor"), trf!("{} de {}", motor, total));
        label(p, f, tr!("Versão e formato lidos do próprio jogo."));
    });
}

/// `(threads do motor, threads do aparelho)`.
#[cfg(not(target_arch = "wasm32"))]
fn engine_threads() -> (usize, usize) {
    let total = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    (uaifoot_engine::threads_do_motor(), total)
}

/// No navegador o motor roda sem threads.
#[cfg(target_arch = "wasm32")]
fn engine_threads() -> (usize, usize) {
    (1, 1)
}

/// Uma linha das Configuracoes (tela 23): o nome e a explicacao a esquerda,
/// o controle a direita.
fn setting(p: P, f: &Fonts, name: &str, sub: &str, control: impl FnOnce(P)) {
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::vertical(px(10)),
            border: UiRect::bottom(px(1)),
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(8),
            ..spaced(16)
        },
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        p.spawn(col(2)).with_children(|p| {
            txt(p, &f.bold, 15.0, ui::TEXT(), name);
            if !sub.is_empty() {
                txt(p, &f.regular, 12.0, ui::MUTED(), sub);
            }
        });
        control(p);
    });
}

/// O titulo de um cartao das Configuracoes.
fn settings_card<'a>(
    p: &'a mut ChildSpawnerCommands<'_>,
    f: &Fonts,
    title: &str,
) -> EntityCommands<'a> {
    let mut e = sized_card(
        p,
        Node {
            row_gap: px(0),
            ..card_node()
        },
    );
    e.with_children(|p| txt(p, &f.bold, 16.0, ui::TEXT(), title));
    e
}

/// Configuracoes (tela 23, G9): aparencia, jogo, som e "Sobre" com as
/// preferencias do aparelho (`prefs.txt`, fora do save) e, abaixo, as opcoes
/// ajustaveis do save.
fn settings(p: P, g: &Game, f: &Fonts) {
    use crate::career::{Prefs, Ritmo};
    title_mono(p, f, tr!("Configurações"));
    let pr = g.prefs;
    let seg = |p: P, items: Vec<(&str, Prefs, bool)>| {
        let items: Vec<_> = items
            .into_iter()
            .map(|(n, v, on)| (n, Action::Prefs(v), on))
            .collect();
        ui::segmented(p, f, &items);
    };
    let wide = !g.phone && !g.compact;
    p.spawn(Node {
        width: Val::Percent(100.0),
        align_items: AlignItems::Start,
        flex_direction: if wide {
            FlexDirection::Row
        } else {
            FlexDirection::Column
        },
        column_gap: px(18),
        row_gap: px(18),
        ..default()
    })
    .with_children(|p| {
        let half = || Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            width: if wide { Val::Auto } else { Val::Percent(100.0) },
            ..col(18)
        };
        p.spawn(Node {
            flex_grow: 1.3,
            ..half()
        })
        .with_children(|p| {
            settings_card(p, f, tr!("Aparência e acessibilidade")).with_children(|p| {
                setting(p, f, tr!("Idioma"), "", |p| {
                    let items = crate::i18n::Lang::ALL
                        .map(|lang| (lang.name(), Prefs { lang, ..pr }, pr.lang == lang));
                    seg(p, items.into());
                });
                setting(p, f, tr!("Tema"), "", |p| {
                    let t = |light, system_theme| Prefs {
                        light,
                        system_theme,
                        ..pr
                    };
                    let sys = pr.system_theme;
                    seg(
                        p,
                        vec![
                            (tr!("Escuro"), t(false, false), !sys && !pr.light),
                            (tr!("Claro"), t(true, false), !sys && pr.light),
                            (tr!("Sistema"), t(pr.light, true), sys),
                        ],
                    );
                });
                setting(
                    p,
                    f,
                    tr!("Tamanho da fonte"),
                    tr!("ajusta toda a interface"),
                    |p| {
                        let items = [
                            (90, tr!("Pequena")),
                            (100, tr!("Normal")),
                            (115, tr!("Grande")),
                            (130, tr!("Muito grande")),
                        ]
                        .map(|(font_pct, n)| {
                            (n, Prefs { font_pct, ..pr }, pr.font_pct == font_pct)
                        });
                        seg(p, items.into());
                    },
                );
                setting(
                    p,
                    f,
                    tr!("Movimento"),
                    tr!("reduzido tira confete e transições"),
                    |p| {
                        let m = |reduce_motion| Prefs {
                            reduce_motion,
                            ..pr
                        };
                        seg(
                            p,
                            vec![
                                (tr!("Normal"), m(false), !pr.reduce_motion),
                                (tr!("Reduzido"), m(true), pr.reduce_motion),
                            ],
                        );
                    },
                );
            });
            settings_card(p, f, tr!("Jogo")).with_children(|p| {
                setting(
                    p,
                    f,
                    tr!("Ritmo do avanço"),
                    tr!("tempo de cada dia no modal de avanço"),
                    |p| {
                        let names = [
                            tr!("Lento"),
                            tr!("Normal"),
                            tr!("Rápido"),
                            tr!("Instantâneo"),
                        ];
                        let items = Ritmo::ALL
                            .into_iter()
                            .zip(names)
                            .map(|(ritmo, n)| (n, Prefs { ritmo, ..pr }, pr.ritmo == ritmo))
                            .collect();
                        seg(p, items);
                    },
                );
                setting(
                    p,
                    f,
                    tr!("Pausar a partida em"),
                    tr!("o gol pausa 3 s; a expulsão espera você"),
                    |p| {
                        p.spawn(row(6)).with_children(|p| {
                            let goal = Prefs {
                                pause_goal: !pr.pause_goal,
                                ..pr
                            };
                            ui::toggle_chip(p, f, tr!("Gol"), pr.pause_goal, Action::Prefs(goal));
                            let red = Prefs {
                                pause_red: !pr.pause_red,
                                ..pr
                            };
                            let a = Action::Prefs(red);
                            ui::toggle_chip(p, f, tr!("Expulsão"), pr.pause_red, a);
                        });
                    },
                );
                setting(p, f, tr!("Velocidade do ao vivo"), "", |p| {
                    let items = [(1, "1×"), (2, "2×"), (3, "4×")]
                        .map(|(speed, n)| (n, Prefs { speed, ..pr }, pr.speed == speed));
                    seg(p, items.into());
                });
                game_options(p, g, f);
            });
        });
        p.spawn(half()).with_children(|p| {
            settings_card(p, f, tr!("Som")).with_children(|p| {
                let levels = [
                    (0, tr!("Desligado")),
                    (30, tr!("Baixo")),
                    (60, tr!("Médio")),
                    (100, tr!("Alto")),
                ];
                setting(p, f, tr!("Sons da interface"), "", |p| {
                    let items = levels.map(|(ui_volume, n)| {
                        (n, Prefs { ui_volume, ..pr }, pr.ui_volume == ui_volume)
                    });
                    seg(p, items.into());
                });
                setting(
                    p,
                    f,
                    tr!("Som da partida"),
                    tr!("apito, gol e cartão"),
                    |p| {
                        let items = levels
                            .map(|(volume, n)| (n, Prefs { volume, ..pr }, pr.volume == volume));
                        seg(p, items.into());
                    },
                );
            });
            about(p, g, f);
        });
    });
    save_options(p, g, f);
}

/// Nivel de caos, autosave e seed: as opcoes do save no cartao "Jogo".
fn game_options(p: P, g: &Game, f: &Fonts) {
    use uaifoot_engine::OpcaoAjustavel as O;
    let Some(c) = &g.career else { return };
    let Some(o) = c.settings() else { return };
    setting(
        p,
        f,
        tr!("Nível de caos"),
        tr!("zebras, lesões e viradas inesperadas"),
        |p| {
            let items: Vec<_> = [
                (0, tr!("Calmo")),
                (25, tr!("Baixo")),
                (50, tr!("Padrão")),
                (75, tr!("Alto")),
                (100, tr!("Máximo")),
            ]
            .into_iter()
            .map(|(v, n)| (n, Action::Opt(vec![O::NivelCaos(v)]), o.caos == v))
            .collect();
            ui::segmented(p, f, &items);
        },
    );
    setting(p, f, tr!("Autosave"), "", |p| {
        let items: Vec<_> = [
            (1, tr!("Todo dia")),
            (7, tr!("Semanal")),
            (15, tr!("Quinzenal")),
            (30, tr!("Mensal")),
        ]
        .into_iter()
        .map(|(v, n)| {
            (
                n,
                Action::Opt(vec![O::AutosaveDias(v)]),
                o.autosave_dias == v,
            )
        })
        .collect();
        ui::segmented(p, f, &items);
    });
    label(
        p,
        f,
        trf!("Seed do mundo: {}", c.session.sim_state().opcoes_fixas.seed),
    );
}

/// O VAR e as prioridades dos eventos: opcoes do save fora da tela 23.
fn save_options(p: P, g: &Game, f: &Fonts) {
    use uaifoot_engine::OpcaoAjustavel as O;
    let Some(c) = &g.career else { return };
    let Some(o) = c.settings() else { return };
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("VAR por competição"));
        label(
            p,
            f,
            tr!("Só as competições cujo regulamento prevê VAR podem ligá-lo."),
        );
        // uma linha por nome: a escolha vale para todas as edicoes
        let mut names: Vec<&str> = Vec::new();
        for v in o.var_por_competicao.iter().filter(|v| v.var_available) {
            if names.contains(&v.name.as_str()) {
                continue;
            }
            names.push(&v.name);
            let comps: Vec<_> = o
                .var_por_competicao
                .iter()
                .filter(|x| x.var_available && x.name == v.name)
                .map(|x| uaifoot_engine::CompetitionId(x.competition_id))
                .collect();
            p.spawn(spaced(8)).with_children(|p| {
                body(p, f, v.name.clone());
                let items = [
                    (true, tr!("Ligado"), v.enabled),
                    (false, tr!("Desligado"), !v.enabled),
                ];
                chips(p, f, &items, |ativo, _| {
                    Action::Opt(
                        comps
                            .iter()
                            .map(|&comp| O::VarCompeticao { comp, ativo })
                            .collect(),
                    )
                });
            });
        }
        let without = o
            .var_por_competicao
            .iter()
            .filter(|v| !v.var_available)
            .count();
        if without > 0 {
            label(
                p,
                f,
                trf!("{} competição(ões) sem VAR no regulamento.", without),
            );
        }
    });
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("Interrupções e prioridade dos eventos"));
        label(
            p,
            f,
            tr!(
                "Interrompe: para o avanço automático. Feed: aparece no feed do mundo. \
             Silencioso: não aparece. Sem escolha, vale o padrão do jogo."
            ),
        );
        for (kind, name) in EVENT_KINDS {
            let set = o
                .prioridades
                .iter()
                .find(|(k, _)| *k == kind)
                .map(|(_, p)| *p)
                .or_else(|| {
                    o.interrupcoes
                        .contains(&kind)
                        .then_some(EventPriority::Interrompe)
                });
            p.spawn(spaced(8)).with_children(|p| {
                p.spawn(row(8)).with_children(|p| {
                    body(p, f, crate::i18n::t(name));
                    if set.is_none() {
                        label(p, f, tr!("(padrão)"));
                    }
                });
                let items = [
                    (EventPriority::Interrompe, tr!("Interrompe"), false),
                    (EventPriority::Feed, tr!("Feed"), false),
                    (EventPriority::Silencioso, tr!("Silencioso"), false),
                ]
                .map(|(v, n, _)| (v, n, set == Some(v)));
                chips(p, f, &items, |prioridade, _| {
                    Action::Opt(vec![O::Prioridade {
                        tipo: kind,
                        prioridade,
                    }])
                });
            });
        }
    });
}
