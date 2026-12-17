//! Cada tela e reconstruida do zero a partir das Views do motor quando o
//! `Game` fica sujo: nenhuma regra mora aqui. O layout segue o prototipo
//! `Docs/prototipo-final-uaifoot.html`: barra lateral, topo com o Avancar,
//! conteudo rolavel e ticker no rodape.
//!
//! Este arquivo so tem o despacho por [`Screen`] ([`build`]), o toast e os
//! blocos comuns (tabelas ordenaveis, filtro, cartoes, pilulas, datas); cada
//! tela ou area mora no seu modulo em `screens/` (casca, avanco, titulo,
//! novo_jogo, ofertas, competicoes, partida, config...).

use bevy::prelude::*;

use crate::ui::{self, Fonts, card, col, heading, label, row, strong, txt};
use crate::{Action, Field, Game, Screen, Toast};

mod ao_vivo;
mod atalhos;
mod avanco;
mod browse;
mod caixa;
mod calendario;
mod carreira;
mod casca;
mod chave;
mod comparar;
mod competicoes;
mod config;
mod confirmar;
mod dia_de_jogo;
mod editor;
mod elenco;
mod fim_temporada;
mod gestao;
mod inicio;
mod lineup;
mod mercado;
mod novo_jogo;
mod ofertas;
mod partida;
mod partidas;
mod premios;
mod proposta;
mod salas;
mod selecao;
mod tatica;
mod tecnicos;
mod titulo;
mod trofeu;

pub use avanco::day_log;
use avanco::*;
pub use caixa::{InboxSel, cota_sel};
use caixa::{action_name, inbox_text};
use calendario::*;
use carreira::{career, exclusivity_hint, exclusivity_reason};
use casca::*;
use competicoes::*;
use config::*;
pub use confirmar::Confirmar;
use dia_de_jogo::{block_reason, post_match, pre_match, stars};
use elenco::{attr_name, player_drawer, player_link};
use fim_temporada::comment;
pub(crate) use lineup::reason;
use novo_jogo::{input_box, input_box_act, new_game};
use ofertas::*;
use partida::*;
pub use partida::{GOAL_PAUSE, follow_ball, texto_gol_contra};
use partidas::*;
pub use proposta::{passo as passo_da_proposta, pedido as pedido_da_proposta};
use selecao::*;
use tatica::{chips, postures, toggles};
use tecnicos::*;
use titulo::*;

/// Arranjo de celular, para os blocos sem `&Game` (linhas de tabela). Espelha
/// `Game::phone`; quem muda e `fit_ui`.
pub static PHONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(crate) fn phone() -> bool {
    #[cfg(test)]
    if let Some((p, _)) = ARRANJO_TESTE.get() {
        return p;
    }
    PHONE.load(std::sync::atomic::Ordering::Relaxed)
}

#[cfg(test)]
thread_local! {
    /// Arranjo (celular, largo) só desta thread, para a varredura de layout
    /// dos testes: mexer no `PHONE`/`WIDE` globais trocava o arranjo dos
    /// outros testes que rodam em paralelo.
    pub(crate) static ARRANJO_TESTE: std::cell::Cell<Option<(bool, bool)>> =
        const { std::cell::Cell::new(None) };
}

/// Arranjo largo (largura logica >= `WIDE_FROM`): as telas podem abrir uma
/// coluna a mais (Inicio em 3 colunas, Elenco com a ficha ao lado). Quem
/// muda e `fit_ui`.
pub static WIDE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Ver [`WIDE`].
#[allow(dead_code)]
pub fn wide() -> bool {
    #[cfg(test)]
    if let Some((_, w)) = ARRANJO_TESTE.get() {
        return w;
    }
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
    p.spawn(fixed_head(Node {
        width: Val::Percent(100.0),
        ..col(0)
    }))
    .with_children(|p| standing_row(p, f, false, &cols, None));
    // o titulo nao conta: a primeira linha de dados e a 0
    ROW_N.set(0);
}

/// O titulo de uma tabela que fica preso no alto da area que rola enquanto
/// a tabela passa (decisao de 17/12/2026, "Sim, fixo"): `main::fixed_heads`
/// desloca o no ate o topo da area, sem sair da propria tabela. O fundo e o
/// do cartao, para as linhas passarem por baixo.
#[derive(Component)]
pub struct FixedHead;

/// O no do titulo com [`FixedHead`], o fundo do cartao e acima das linhas.
fn fixed_head(node: Node) -> impl Bundle {
    (node, FixedHead, BackgroundColor(ui::SURFACE()), ZIndex(1))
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

/// Uma area [`Scrollable`] cujas linhas (os filhos diretos) so aparecem
/// inteiras: a que a borda corta fica escondida (14B, a narracao do ao vivo
/// compacto). Ver [`crate::sistemas::linhas_inteiras`].
#[derive(Component)]
pub struct LinhasInteiras;

/// Uma faixa que rola para o lado (FU3: a postura do ao vivo no celular):
/// dedo arrastado na horizontal, roda horizontal ou Shift+roda. A posicao vai
/// para `Game::live.ext.postura_x` (a unica faixa assim por enquanto).
#[derive(Component)]
pub struct ScrollX;

/// Uma area [`Scrollable`] que nao guarda a posicao em `Game::scroll` (a
/// lista da barra lateral): so a area da tela volta onde estava.
#[derive(Component)]
pub struct SideScroll;

pub fn build(p: P, g: &Game, f: &Fonts) {
    match g.screen {
        Screen::Title => title(p, g, f),
        Screen::NewGame => new_game(p, g, f),
        Screen::Offers => shell(p, g, f, offers),
        Screen::Hub => shell(p, g, f, inicio::hub),
        Screen::Inbox => shell(p, g, f, caixa::inbox),
        Screen::Calendar => shell(p, g, f, calendar),
        Screen::Squad => shell(p, g, f, elenco::squad),
        Screen::Tactics => shell(p, g, f, tatica::tactics),
        Screen::Table => shell(p, g, f, table),
        Screen::Career => shell(p, g, f, career),
        Screen::Matches => shell(p, g, f, matches),
        Screen::Coaches => shell(p, g, f, coaches),
        Screen::National => shell(p, g, f, national),
        Screen::Settings => shell(p, g, f, settings),
        Screen::Atalhos => shell(p, g, f, atalhos::atalhos),
        Screen::PreMatch => shell(p, g, f, pre_match),
        Screen::SeasonEnd => shell(p, g, f, fim_temporada::season_end),
        Screen::Live => live(p, g, f),
        Screen::PostMatch => post_match(p, g, f),
        // tela 30: a demissao e uma modal sobre o Inicio
        Screen::Dismissal => shell(p, g, f, inicio::hub),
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
        Screen::Premios => shell(p, g, f, premios::premios),
        Screen::Rankings => shell(p, g, f, premios::rankings),
        Screen::ClubTrophies => shell(p, g, f, salas::club_room),
        Screen::CoachTrophies => shell(p, g, f, salas::coach_room),
    }
    if let Some(q) = &g.search {
        browse::search_overlay(p, g, f, q);
    }
    if let Some(slot) = &g.confirm_delete {
        browse::delete_dialog(p, f, slot);
    }
    if let (Screen::Offers, Some(id)) = (g.screen, g.confirm) {
        accept_dialog(p, g, f, id);
    }
    if let Some(id) = g.drawer {
        player_drawer(p, g, f, id);
    }
    if g.compare_open {
        comparar::overlay(p, g, f);
    }
    if g.help {
        help_overlay(p, f);
    }
    confirmar::confirmacao(p, g, f);
    confirmar::autosave_falhou(p, g, f);
    confirmar::abrindo(p, g, f);
    if g.screen == Screen::Dismissal {
        dia_de_jogo::demissao(p, g, f);
    }
    proposta::modal(p, g, f);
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
    if let Some((msg, _)) = &g.toast {
        toast(p, g, f, msg, g.toast_erro);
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
    let cols: Vec<_> = (0u8..).zip(cols).map(|(i, c)| (i, c.0, c.1, c.2)).collect();
    sort_head_k(p, g, f, node, &cols);
}

/// [`sort_head`] com a chave de ordenacao de cada coluna explicita: com
/// colunas escondidas (story 8.1) a posicao na tela nao e mais a chave.
fn sort_head_k(p: P, g: &Game, f: &Fonts, node: Node, cols: &[(u8, &str, f32, bool)]) {
    if g.phone {
        ordenar_celular(p, g, f, cols);
        let cols: Vec<_> = cols.iter().map(|c| (c.1, c.2)).collect();
        return table_head(p, f, &cols);
    }
    p.spawn(fixed_head(node)).with_children(|p| {
        for &(i, t, w, sortable) in cols {
            let (t, w, sortable) = (&t, &w, &sortable);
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

/// FR-50 no celular (tela 216b): sem os titulos das colunas, a ordem sai
/// de uma faixa "Ordenar" com um chip por coluna ordenavel, que rola de lado
/// (`ScrollX`); o chip ativo mostra o sentido e tocar de novo o inverte.
fn ordenar_celular(p: P, g: &Game, f: &Fonts, cols: &[(u8, &str, f32, bool)]) {
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            flex_shrink: 0.0,
            align_items: AlignItems::Center,
            overflow: Overflow::scroll_x(),
            // a faixa rola de lado; quebrar a linha seria o que o celular faz
            // com o `row`
            flex_wrap: FlexWrap::NoWrap,
            ..row(6)
        },
        ScrollPosition::default(),
        ScrollX,
    ))
    .with_children(|p| {
        txt(p, &f.regular, 12.0, ui::MUTED(), tr!("Ordenar"));
        for &(i, t, _, sortable) in cols {
            if !sortable || t.is_empty() {
                continue;
            }
            let on = g.sort.filter(|s| s.0 == i);
            let (kind, t) = match on {
                Some((_, desc)) => (
                    ui::Kind::ChipOn,
                    format!("{t} {}", if desc { "▼" } else { "▲" }),
                ),
                None => (ui::Kind::Chip, t.to_owned()),
            };
            ui::button(p, f, kind, &t, Action::Sort(i), None);
        }
    });
}

/// A sombra dos modais (D8: o nivel mais alto de elevacao).
pub fn modal_shadow() -> BoxShadow {
    ui::elevation(3)
}

fn kv(p: P, f: &Fonts, k: &str, v: String) {
    p.spawn(spaced(8)).with_children(|p| {
        label(p, f, k);
        strong(p, f, v);
    });
}
