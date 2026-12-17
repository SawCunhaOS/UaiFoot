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
use uaifoot_engine::views::inbox::{InboxItemDto, InboxKindDto};
use uaifoot_engine::{
    EventKind, EventPriority, Licenca, NivelPassado, PlayStyle, Position, Posture, Prelecao,
};

use crate::career::Career;
use crate::ui::{
    self, Fonts, Kind, body, button, card, col, crest, heading, label, overline, row, strong, txt,
};
use crate::{Action, Ball, Disc, Field, Game, GoalFlash, Screen, Toast};

mod ao_vivo;
mod avanco;
mod browse;
mod caixa;
mod calendario;
mod carreira;
mod casca;
mod chave;
mod comparar;
mod competicoes;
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
mod premios;
mod proposta;
mod salas;
mod tatica;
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
pub use confirmar::Confirmar;
use dia_de_jogo::{block_reason, post_match, pre_match, stars};
use elenco::{attr_name, player_drawer, player_link};
pub(crate) use lineup::reason;
use novo_jogo::{input_box, input_box_act, new_game};
use ofertas::*;
use partida::*;
pub use partida::{GOAL_PAUSE, follow_ball};
pub use proposta::{passo as passo_da_proposta, pedido as pedido_da_proposta};
use tatica::{chips, postures, toggles};
use titulo::*;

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
    p.spawn(fixed_head(node)).with_children(|p| {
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
        "superouExpectativa" => tr!("O time foi além do esperado."),
        "dentroDoEsperado" => tr!("O time ficou dentro do esperado."),
        "abaixoDoEsperado" => tr!("O time ficou abaixo do esperado."),
        "temporadaExcelente" => tr!("Temporada excelente."),
        "temporadaInsatisfatoria" => tr!("Temporada insatisfatória."),
        _ => k,
    }
}

// ================================================================ partidas, tecnicos, selecao, configuracoes

fn matches(p: P, g: &Game, f: &Fonts) {
    use uaifoot_engine::CalendarEntryKind as K;
    let Some(c) = &g.career else { return };
    let me = c.my_club().map(|x| x.0);
    let year = c.session.sim_state().world.data.year();
    title_mono(p, f, trf!("Partidas — temporada {}", year));
    let (mut v, mut e, mut d) = (0, 0, 0);
    // plano perf E: a temporada numa consulta so (eram 25 meses do Calendario)
    let mut rows = Vec::new();
    for x in c.season_matches().shown().unwrap_or_default() {
        let K::Match {
            mandante,
            visitante,
            nomes: [casa, fora],
            placar,
            ..
        } = x.kind
        else {
            continue;
        };
        if let (Some([a, b]), Some(me)) = (placar, me) {
            let (mine, theirs) = if mandante.0 == me { (a, b) } else { (b, a) };
            match mine.cmp(&theirs) {
                std::cmp::Ordering::Greater => v += 1,
                std::cmp::Ordering::Equal => e += 1,
                std::cmp::Ordering::Less => d += 1,
            }
        }
        let date = format!(
            "{:04}-{:02}-{:02}",
            x.data.year(),
            x.data.month(),
            x.data.day()
        );
        let comp = x.competicao.unwrap_or_default();
        rows.push((date, comp, (mandante.0, casa), (visitante.0, fora), placar));
    }
    label(p, f, trf!("{} jogos · {}V {}E {}D", rows.len(), v, e, d));
    filter_box(p, g, f, tr!("Filtrar por clube ou competição"));
    rows.retain(|(_, comp, h, a, _)| passes(g, &[comp, &h.1, &a.1]));
    sized_card(p, card_node()).with_children(|p| {
        if rows.is_empty() {
            label(p, f, tr!("Nenhuma partida marcada nesta temporada."));
        }
        for (date, comp, home, away, placar) in rows {
            p.spawn(row(14)).with_children(|p| {
                p.spawn(cell(64.0))
                    .with_children(|p| txt(p, &f.mono, 13.0, ui::MUTED(), short_date(&date)));
                p.spawn(cell(230.0))
                    .with_children(|p| browse::comp_link(p, c, f, &comp));
                let score = placar.map_or("—".into(), |[a, b]| format!("{a} x {b}"));
                p.spawn(Node {
                    flex_grow: 1.0,
                    ..row(10)
                })
                .with_children(|p| {
                    browse::club_link(p, f, home.0, &home.1);
                    txt(p, &f.mono, 15.0, ui::ACCENT(), score);
                    browse::club_link(p, f, away.0, &away.1);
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
fn tactic_menu(p: P, f: &Fonts, others: &[String], compact: bool) {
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
        // B7: as formações que não cabem à vista
        if !others.is_empty() {
            txt(p, &f.regular, 12.0, ui::MUTED(), tr!("Outras formações"));
            let items: Vec<(&str, Action, bool)> = others
                .iter()
                .map(|x| {
                    let a = Action::Tactic(TacticChangeDto::Formacao {
                        formation_id: x.clone(),
                    });
                    (x.as_str(), a, false)
                })
                .collect();
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(6),
                ..row(6)
            })
            .with_children(|p| {
                for (t, a, _) in items {
                    button(p, f, Kind::Chip, t, a, None);
                }
            });
        }
        // no compacto, "Escalar melhores" também vem no menu
        if compact {
            button(
                p,
                f,
                Kind::Secondary,
                tr!("Escalar melhores"),
                Action::AutoLineup,
                None,
            );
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
            });
        }
    }
    convite_ajuda(p, f);
    national_ranking(p, c, f);
}

/// Item 9: como chega o convite de uma seleção e quem pode aceitá-lo (as
/// regras de `core::national::appointment::convidar`).
fn convite_ajuda(p: P, f: &Fonts) {
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("Como chega o convite"));
        label(
            p,
            f,
            tr!("Quando uma seleção fica sem técnico (demissão, saída ou fim do ciclo da Copa), ela convida um técnico cuja reputação passa da exigida por ela. O convite chega na Caixa de entrada."),
        );
        label(
            p,
            f,
            tr!("Técnico de clube também pode aceitar e dirigir os dois, com os salários somados, desde que o contrato com o clube não tenha exclusividade. Quando clube e seleção jogam no mesmo dia, você escolhe qual dirige; o outro fica com o auxiliar."),
        );
    });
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
