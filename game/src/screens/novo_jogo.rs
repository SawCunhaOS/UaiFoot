//! Novo jogo: a lista agrupada de países (passo Mundo, telas 01/101/201) e a
//! tabela de clubes do modo livre (telas 78/178/278).
//!
//! Os países vêm agrupados por continente (a confederação da seleção no pack),
//! com caixa de marcar em cada nível, ações em lote, busca e o peso da
//! escolha. A tabela de clubes filtra por país, divisão e nome ou UF, ordena
//! pelas colunas e mostra uma página por vez (o pack completo tem milhares de
//! clubes: nunca se montam todos os nós).

use bevy::prelude::*;
use uaifoot_engine::Confederation;
use uaifoot_engine::novo_jogo::{ClubeParaEscolha, Dificuldade, PaisDoPack};

use super::{
    P, badge, card_node, division_name, filter_box, num, passes, pill, sized_card, sort_head,
    sort_rows, text,
};
use crate::ui::{self, Fonts, Kind, button, col, label, row, txt};
use crate::{Action, Game};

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
