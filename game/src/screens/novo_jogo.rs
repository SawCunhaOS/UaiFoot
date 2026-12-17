//! Novo jogo: a lista agrupada de países (passo Mundo, telas 01/101/201) e a
//! tabela de clubes do modo livre (telas 78/178/278).
//!
//! Os países vêm agrupados por continente (a confederação da seleção no pack),
//! com caixa de marcar em cada nível, ações em lote, busca e o peso da
//! escolha. A tabela de clubes filtra por país, divisão e nome ou UF, ordena
//! pelas colunas e mostra uma página por vez (o pack completo tem milhares de
//! clubes: nunca se montam todos os nós).

use uaifoot_engine::novo_jogo::{ClubeParaEscolha, Dificuldade, PaisDoPack};
use uaifoot_engine::{Confederation, Licenca, NivelPassado, PlayStyle, Position};

use super::*;
use super::{
    P, badge, card_node, division_name, filter_box, num, passes, pill, sized_card, sort_head,
    sort_rows, text,
};
use crate::ui::{self, Fonts, Kind, body, button, col, label, overline, row, txt};
use crate::{Action, Field, Game, Screen};

/// O nome do continente pela confederação.
fn continente(c: Option<Confederation>) -> &'static str {
    match c {
        Some(Confederation::Conmebol) => tr!("América do Sul"),
        Some(Confederation::Uefa) => tr!("Europa"),
        Some(Confederation::Concacaf) => tr!("América do Norte e Central"),
        Some(Confederation::Caf) => tr!("África"),
        Some(Confederation::Afc) => tr!("Ásia"),
        Some(Confederation::Ofc) => tr!("Oceania"),
        None => tr!("Outros"),
    }
}

/// A caixa de marcar: cheia com o ✓, parcial com o traço, vazia sem nada.
fn checkbox(p: P, f: &Fonts, on: Option<bool>, act: Action) {
    let fill = match on {
        Some(true) | None => ui::ACCENT(),
        Some(false) => Color::NONE,
    };
    p.spawn((
        Node {
            width: px(20),
            height: px(20),
            flex_shrink: 0.0,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(5)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(fill),
        BorderColor::all(if on == Some(false) {
            ui::BORDER()
        } else {
            ui::ACCENT()
        }),
        ui::BtnStyle {
            idle: fill,
            hover: ui::ACCENT().with_alpha(0.4),
        },
        bevy::picking::hover::Hovered::default(),
        act,
    ))
    .with_children(|p| match on {
        Some(true) => ui::icon(p, f, "check", ui::ink_on(ui::ACCENT()), 14.0),
        None => {
            p.spawn((
                Node {
                    width: px(10),
                    height: px(2),
                    ..default()
                },
                BackgroundColor(ui::ink_on(ui::ACCENT())),
            ));
        }
        Some(false) => {}
    });
}

/// O peso estimado da escolha: memória e tempo médio de um dia.
///
/// Reta pelos dois pontos medidos em 16/12/2026 com a CLI em release (18
/// threads): `uaifoot new` e `sim --days 30` (janeiro, com os estaduais),
/// pico de RSS do `/usr/bin/time`. `brasfoot-bra`, 830 clubes: 236 MiB e
/// 69 ms por dia; `brasfoot-full`, 8 396 clubes: 1 392 MiB e 1 764 ms.
/// É a média de janeiro: o dia mais cheio do `uaifoot bench` pesa bem mais
/// (400 ms no `bra`, 66 s no `full`).
// ponytail: reta de dois pontos (o tempo cresce um pouco mais que a reta);
// medir de novo se o motor mudar muito
fn peso(clubes: usize) -> (u64, u64) {
    let c = clubes as u64;
    let mib = BASE_MIB + c * KIB_POR_CLUBE / 1024;
    // a reta do tempo corta o zero perto de 520 clubes: abaixo, o piso
    let ms = (c * US_POR_CLUBE / 1000)
        .saturating_sub(DESCONTO_MS)
        .max(PISO_MS);
    (mib, ms)
}
const BASE_MIB: u64 = 109;
const KIB_POR_CLUBE: u64 = 156;
const US_POR_CLUBE: u64 = 224;
const DESCONTO_MS: u64 = 117;
const PISO_MS: u64 = 20;

/// Os países do passo Mundo: lote, busca, contador, peso e a lista agrupada.
pub(super) fn paises(p: P, g: &Game, f: &Fonts) {
    let w = &g.wizard;
    let marcados: Vec<&PaisDoPack> = w
        .paises
        .iter()
        .filter(|c| w.ativos.contains(&c.id))
        .collect();
    let clubes: usize = marcados.iter().map(|c| c.clubes).sum();
    p.spawn(Node {
        width: Val::Percent(100.0),
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(8)
    })
    .with_children(|p| {
        ui::overline(p, f, tr!("Países com liga simulada"));
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(6),
            ..row(6)
        })
        .with_children(|p| {
            let k = Kind::Chip;
            button(p, f, k, tr!("Selecionar todos"), Action::WizPaises(0), None);
            button(p, f, k, tr!("Limpar"), Action::WizPaises(1), None);
            button(p, f, k, tr!("Só o meu país"), Action::WizPaises(2), None);
        });
    });
    p.spawn(Node {
        width: Val::Percent(100.0),
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(12)
    })
    .with_children(|p| {
        filter_box(p, g, f, tr!("Buscar país"));
        p.spawn(col(2)).with_children(|p| {
            let n = match marcados.len() {
                1 => trf!("1 país · {} clubes selecionados", clubes),
                n => trf!("{} países · {} clubes selecionados", n, clubes),
            };
            txt(p, &f.bold, 14.0, ui::TEXT(), n);
            if clubes > 0 {
                let (mib, ms) = peso(clubes);
                let t = trf!("cerca de {} MB de memória · {} ms por dia", mib, ms);
                label(p, f, t);
            }
        });
    });
    let limite = crate::Wizard::limite_paises();
    if marcados.is_empty() {
        txt(
            p,
            &f.bold,
            14.0,
            ui::WARN(),
            tr!("Marque ao menos um país para seguir."),
        );
    } else if marcados.len() > limite {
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
    // os continentes na ordem em que aparece o maior país de cada um
    let mut grupos: Vec<Option<Confederation>> = Vec::new();
    for c in &w.paises {
        if !grupos.contains(&c.confederacao) {
            grupos.push(c.confederacao);
        }
    }
    let busca = !g.filter.trim().is_empty();
    sized_card(
        p,
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::all(px(6)),
            row_gap: px(2),
            ..card_node()
        },
    )
    .with_children(|p| {
        for conf in grupos {
            let todos: Vec<&PaisDoPack> =
                w.paises.iter().filter(|c| c.confederacao == conf).collect();
            let vis: Vec<&PaisDoPack> = todos
                .iter()
                .copied()
                .filter(|c| passes(g, &[&c.nome]))
                .collect();
            if vis.is_empty() {
                continue;
            }
            let on = todos.iter().filter(|c| w.ativos.contains(&c.id)).count();
            let estado = match on {
                0 => Some(false),
                n if n == todos.len() => Some(true),
                _ => None,
            };
            // com busca, os continentes com resultado abrem sozinhos
            let aberto = busca || w.abertos.contains(&conf);
            p.spawn(Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(px(10), px(8)),
                align_items: AlignItems::Center,
                ..row(10)
            })
            .with_children(|p| {
                checkbox(p, f, estado, Action::WizContinente(conf));
                p.spawn((
                    Node {
                        flex_grow: 1.0,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(px(6), px(2)),
                        border_radius: BorderRadius::all(px(6)),
                        ..row(8)
                    },
                    BackgroundColor(Color::NONE),
                    ui::BtnStyle {
                        idle: Color::NONE,
                        hover: ui::ELEVATED(),
                    },
                    bevy::picking::hover::Hovered::default(),
                    Action::WizAbrir(conf),
                ))
                .with_children(|p| {
                    let seta = if aberto { "▼" } else { "▶" };
                    txt(p, &f.mono, 12.0, ui::MUTED(), seta);
                    txt(p, &f.bold, 15.0, ui::TEXT(), continente(conf));
                    let n: usize = todos.iter().map(|c| c.clubes).sum();
                    let resumo = trf!("{} de {} países · {} clubes", on, todos.len(), n);
                    label(p, f, resumo);
                });
            });
            if !aberto {
                continue;
            }
            for c in vis {
                let on = w.ativos.contains(&c.id);
                p.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::new(px(40), px(10), px(6), px(6)),
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(px(6)),
                        ..row(10)
                    },
                    BackgroundColor(Color::NONE),
                    ui::BtnStyle {
                        idle: Color::NONE,
                        hover: ui::ELEVATED(),
                    },
                    bevy::picking::hover::Hovered::default(),
                    Action::WizPais(c.id),
                ))
                .with_children(|p| {
                    checkbox(p, f, Some(on), Action::WizPais(c.id));
                    p.spawn(Node {
                        flex_grow: 1.0,
                        ..default()
                    })
                    .with_children(|p| {
                        let cor = if on { ui::TEXT() } else { ui::MUTED() };
                        txt(p, &f.bold, 14.0, cor, c.nome.clone());
                    });
                    let info = trf!("{} clubes · {} competições", c.clubes, c.competicoes);
                    label(p, f, info);
                });
            }
        }
    });
}

/// As colunas da tabela de clubes, na ordem em que aparecem.
#[derive(Clone, Copy)]
enum Coluna {
    Clube,
    Pais,
    Divisao,
    Uf,
    Forca,
    Saldo,
    Dificuldade,
}

fn dificuldade(p: P, f: &Fonts, d: Dificuldade) {
    let (t, cor) = match d {
        Dificuldade::Facil => (tr!("Fácil"), ui::ACCENT()),
        Dificuldade::Medio => (tr!("Médio"), ui::WARN()),
        Dificuldade::Dificil => (tr!("Difícil"), ui::DANGER()),
    };
    pill(p, f, t, cor);
}

/// O nome da divisão no país do clube ("Série D" no Brasil).
fn divisao(c: &crate::career::Career, x: &ClubeParaEscolha) -> String {
    let pais = c.nome_do_pais(x.pais);
    if x.divisao == 0 {
        return tr!("Sem divisão").into();
    }
    match pais.as_str() {
        "Brasil" | "" => division_name(x.divisao),
        _ => trf!("Divisão {}", x.divisao),
    }
}

/// Tela 78: a tabela de clubes do modo livre, com o detalhe do escolhido.
pub(super) fn escolha(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let todos = c.clubes_para_escolha();
    label(
        p,
        f,
        tr!("Modo livre: escolha qualquer clube para começar. Sem propostas nem disputa."),
    );
    let mut paises: Vec<(uaifoot_engine::NationId, String)> = Vec::new();
    for x in todos {
        if !paises.iter().any(|(id, _)| *id == x.pais) {
            paises.push((x.pais, c.nome_do_pais(x.pais)));
        }
    }
    let pais = g
        .club_country
        .as_ref()
        .and_then(|n| paises.iter().find(|(_, x)| x == n).map(|(id, _)| *id));
    let mut divs: Vec<u8> = todos
        .iter()
        .filter(|x| pais.is_none_or(|p| x.pais == p))
        .map(|x| x.divisao)
        .collect();
    divs.sort_unstable();
    divs.dedup();
    // a divisão escolhida some quando o país não a tem: vale "todas"
    let div = g.club_division.filter(|d| divs.contains(d));
    // filtros: país (com mais de um), divisão, busca por nome ou UF
    p.spawn(Node {
        width: Val::Percent(100.0),
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(8),
        ..row(10)
    })
    .with_children(|p| {
        if paises.len() > 1 {
            let mut items: Vec<(&str, Action, bool)> = vec![(
                tr!("Todos os países"),
                Action::ClubCountry(None),
                pais.is_none(),
            )];
            for (id, n) in &paises {
                let a = Action::ClubCountry(Some(n.clone()));
                items.push((n.as_str(), a, pais == Some(*id)));
            }
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(6),
                ..row(6)
            })
            .with_children(|p| {
                for (t, a, on) in items {
                    let k = if on { Kind::ChipOn } else { Kind::Chip };
                    button(p, f, k, t, a, None);
                }
            });
        }
        let nomes: Vec<String> = divs
            .iter()
            .map(|&d| match paises.len() {
                1 if paises[0].1 == "Brasil" => division_name(d),
                _ => trf!("Divisão {}", d),
            })
            .collect();
        let mut items: Vec<(&str, Action, bool)> =
            vec![(tr!("Todas"), Action::ClubDivision(None), div.is_none())];
        for (d, n) in divs.iter().zip(&nomes) {
            items.push((n.as_str(), Action::ClubDivision(Some(*d)), div == Some(*d)));
        }
        ui::segmented(p, f, &items);
        filter_box(p, g, f, tr!("Buscar clube ou estado"));
    });
    let mut rows: Vec<&ClubeParaEscolha> = todos
        .iter()
        .filter(|x| pais.is_none_or(|p| x.pais == p))
        .filter(|x| div.is_none_or(|d| x.divisao == d))
        .filter(|x| passes(g, &[&x.nome, x.estado.as_deref().unwrap_or("")]))
        .collect();
    let mut cols: Vec<(Coluna, &str, f32)> = vec![(Coluna::Clube, tr!("CLUBE"), 0.0)];
    if !g.phone {
        if paises.len() > 1 && pais.is_none() {
            cols.push((Coluna::Pais, tr!("PAÍS"), 110.0));
        }
        cols.push((Coluna::Divisao, tr!("DIVISÃO"), 90.0));
        cols.push((Coluna::Uf, tr!("UF"), 40.0));
    }
    cols.push((Coluna::Forca, tr!("FORÇA"), 58.0));
    if !g.phone {
        cols.push((Coluna::Saldo, tr!("SALDO"), 96.0));
    }
    cols.push((Coluna::Dificuldade, tr!("DIFICULDADE"), 96.0));
    let kinds: Vec<Coluna> = cols.iter().map(|c| c.0).collect();
    sort_rows(g, &mut rows, |x, i| match kinds.get(usize::from(i)) {
        Some(Coluna::Pais) => text(&c.nome_do_pais(x.pais)),
        Some(Coluna::Divisao) => num(x.divisao),
        Some(Coluna::Uf) => text(x.estado.as_deref().unwrap_or("")),
        Some(Coluna::Forca) => num(x.forca),
        Some(Coluna::Saldo) => num(x.caixa.0),
        Some(Coluna::Dificuldade) => num(x.dificuldade as u8),
        _ => text(&x.nome),
    });
    let total = rows.len();
    let pick = g
        .escolha_pick
        .and_then(|id| todos.iter().find(|x| x.clube.0 == id))
        .or_else(|| rows.first().copied());
    p.spawn(Node {
        width: Val::Percent(100.0),
        align_items: AlignItems::Start,
        flex_direction: if g.phone {
            FlexDirection::ColumnReverse
        } else {
            FlexDirection::Row
        },
        ..row(14)
    })
    .with_children(|p| {
        sized_card(
            p,
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                width: if g.phone {
                    Val::Percent(100.0)
                } else {
                    Val::Auto
                },
                padding: UiRect::all(px(8)),
                row_gap: px(2),
                ..card_node()
            },
        )
        .with_children(|p| {
            let head = Node {
                padding: UiRect::axes(px(10), px(6)),
                ..row(10)
            };
            let spec: Vec<(&str, f32, bool)> = cols.iter().map(|c| (c.1, c.2, true)).collect();
            sort_head(p, g, f, head, &spec);
            if rows.is_empty() {
                label(p, f, tr!("Nenhum clube com esse filtro."));
            }
            for x in rows.iter().take(g.escolha_limite) {
                linha(p, c, f, x, &kinds, pick.is_some_and(|k| k.clube == x.clube));
            }
            let shown = total.min(g.escolha_limite);
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::axes(px(10), px(6)),
                ..row(10)
            })
            .with_children(|p| {
                ui::showing(p, f, shown, total);
                if shown < total {
                    let t = trf!(
                        "Mostrar mais {}",
                        (total - shown).min(crate::ESCOLHA_PAGINA)
                    );
                    button(p, f, Kind::Secondary, &t, Action::EscolhaMais, None);
                }
            });
        });
        if let Some(x) = pick {
            detalhe(p, g, c, f, x);
        }
    });
}

/// Uma linha da tabela: o clique escolhe o clube para o detalhe.
fn linha(
    p: P,
    c: &crate::career::Career,
    f: &Fonts,
    x: &ClubeParaEscolha,
    kinds: &[Coluna],
    on: bool,
) {
    let bg = if on {
        ui::ACCENT().with_alpha(0.10)
    } else {
        Color::NONE
    };
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(px(10), px(6)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            align_items: AlignItems::Center,
            flex_wrap: FlexWrap::NoWrap,
            ..row(10)
        },
        BackgroundColor(bg),
        BorderColor::all(if on { ui::ACCENT() } else { Color::NONE }),
        ui::BtnStyle {
            idle: bg,
            hover: ui::ELEVATED(),
        },
        bevy::picking::hover::Hovered::default(),
        Action::EscolhaPick(x.clube.0),
    ))
    .with_children(|p| {
        for k in kinds {
            let cell = |w: f32| Node {
                width: px(w),
                flex_shrink: 0.0,
                ..default()
            };
            match k {
                Coluna::Clube => {
                    p.spawn(Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        min_width: px(0),
                        align_items: AlignItems::Center,
                        overflow: Overflow::clip_x(),
                        // o nome corta no fim da célula, nunca desce para baixo do escudo
                        flex_wrap: FlexWrap::NoWrap,
                        ..row(8)
                    })
                    .with_children(|p| {
                        let cores = c.club_colors(x.clube.0);
                        ui::crest(p, f, &x.nome, Some(x.clube.0), &cores, 22.0);
                        txt(p, &f.bold, 14.0, ui::TEXT(), x.nome.clone());
                    });
                }
                Coluna::Pais => {
                    p.spawn(cell(110.0)).with_children(|p| {
                        label(p, f, c.nome_do_pais(x.pais));
                    });
                }
                Coluna::Divisao => {
                    p.spawn(cell(90.0))
                        .with_children(|p| label(p, f, divisao(c, x)));
                }
                Coluna::Uf => {
                    let uf = x.estado.clone().unwrap_or_default();
                    p.spawn(cell(40.0)).with_children(|p| label(p, f, uf));
                }
                Coluna::Forca => {
                    p.spawn(cell(58.0)).with_children(|p| badge(p, f, x.forca));
                }
                Coluna::Saldo => {
                    let cor = if x.caixa.0 < 0 {
                        ui::DANGER()
                    } else {
                        ui::TEXT()
                    };
                    let v = ui::money(x.caixa.0);
                    p.spawn(cell(96.0))
                        .with_children(|p| txt(p, &f.regular, 13.0, cor, v));
                }
                Coluna::Dificuldade => {
                    p.spawn(cell(96.0))
                        .with_children(|p| dificuldade(p, f, x.dificuldade));
                }
            }
        }
    });
}

/// O detalhe do clube escolhido (tela 78, à direita): estádio, folha, teto,
/// primeiro jogo, as metas da diretoria e "Assumir".
fn detalhe(p: P, g: &Game, c: &crate::career::Career, f: &Fonts, x: &ClubeParaEscolha) {
    sized_card(
        p,
        Node {
            width: if g.phone {
                Val::Percent(100.0)
            } else if g.compact {
                px(250)
            } else {
                px(300)
            },
            flex_shrink: 0.0,
            ..card_node()
        },
    )
    .with_children(|p| {
        p.spawn(Node {
            align_items: AlignItems::Center,
            ..row(10)
        })
        .with_children(|p| {
            let cores = c.club_colors(x.clube.0);
            ui::crest(p, f, &x.nome, Some(x.clube.0), &cores, 40.0);
            p.spawn(col(2)).with_children(|p| {
                txt(p, &f.bold, 16.0, ui::TEXT(), x.nome.clone());
                let mut sub = divisao(c, x);
                if let Some(uf) = &x.estado {
                    sub.push_str(&format!(" · {uf}"));
                }
                label(p, f, sub);
            });
        });
        let jogo = x
            .primeiro_jogo
            .as_ref()
            .map(|(d, _, adv)| format!("{:02}/{:02} · {adv}", d.day(), d.month()));
        let linhas = [
            (tr!("Estádio"), trf!("{} lugares", x.capacidade)),
            (tr!("Folha"), ui::money(x.folha.0)),
            (tr!("Teto"), ui::money(x.teto_folha.0)),
            (tr!("1º jogo"), jogo.unwrap_or_else(|| "—".into())),
        ];
        for (k, v) in linhas {
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                ..row(8)
            })
            .with_children(|p| {
                label(p, f, k);
                txt(p, &f.bold, 14.0, ui::TEXT(), v);
            });
        }
        if !x.metas.is_empty() {
            ui::overline(p, f, tr!("Meta da diretoria"));
            for m in &x.metas {
                use uaifoot_core::career::metas::AlvoMeta;
                let alvo = match m.alvo {
                    AlvoMeta::Posicao(n) => trf!("até o {}º", n),
                    AlvoMeta::Avancos(0) => tr!("participar").into(),
                    AlvoMeta::Avancos(n) => trf!("passar {} fases", n),
                };
                txt(p, &f.bold, 14.0, ui::TEXT(), format!("{}: {alvo}", m.nome));
            }
        }
        let t = trf!("Assumir {}", x.nome);
        let enter = Some((KeyCode::Enter, tr!("Enter")));
        button(
            p,
            f,
            Kind::Primary,
            &t,
            Action::ChooseClub(x.clube.0),
            enter,
        );
    });
}

pub(super) fn input_box(p: P, f: &Fonts, value: &str, focused: bool, field: Field) {
    input_box_act(p, f, value, focused, Action::WizFocus(field));
}

/// [`input_box`] cujo clique dispara `action`.
pub(super) fn input_box_act(p: P, f: &Fonts, value: &str, focused: bool, action: Action) {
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
pub(super) fn new_game(p: P, g: &Game, f: &Fonts) {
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
                0 => wiz_world(p, g, f),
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
                if w.step == 0 && w.ativos.is_empty() {
                    let why = tr!("Marque ao menos um país");
                    let step = wiz_steps()[1];
                    let step = step.split_once(". ").map_or(step, |(_, t)| t);
                    let t = trf!("Próximo: {}", step);
                    ui::button_off(p, f, Kind::Primary, &t, None, why, why);
                } else if w.step < 3 {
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

fn wiz_world(p: P, g: &Game, f: &Fonts) {
    let w = &g.wizard;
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
    novo_jogo::paises(p, g, f);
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

#[cfg(test)]
mod tests {
    /// A reta passa pelos dois pontos medidos (com o arredondamento) e o
    /// tempo nunca fica abaixo do piso.
    #[test]
    fn peso_bate_com_as_medidas() {
        assert_eq!(super::peso(830), (235, 68));
        assert_eq!(super::peso(8396), (1388, 1763));
        assert_eq!(super::peso(216).1, super::PISO_MS);
    }
}
