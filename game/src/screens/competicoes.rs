//! Competições: a tabela de classificação (linhas com zona de
//! acesso/rebaixamento), as chaves do mata-mata, as outras competições e o
//! cartão de ranking.

use super::*;
use crate::career::{Career, Shown};
use crate::ui::{Kind, button, col, label, overline, row, txt};
use crate::{Action, Game, Screen};

pub(super) fn zone_color(z: Option<uaifoot_engine::views::home::ZoneToneDto>) -> Option<Color> {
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
pub(super) fn standing_row(p: P, f: &Fonts, me: bool, cols: &[(String, f32)], zone: Option<Color>) {
    standing_row_l(p, f, me, cols, zone, cols.len() - 1, None);
}

/// Uma tabela de classificacao: clubes clicaveis, zona em cor e em texto.
/// `sortable`: os titulos ordenam pela `g.sort`.
pub(super) fn standings(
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

pub(super) fn standing_node() -> Node {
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
pub(super) fn standing_row_l(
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

pub(super) fn table(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let me = c.my_club();
    p.spawn(spaced(10)).with_children(|p| {
        title_mono(p, f, tr!("Competições"));
        // frente UP: premios por temporada e os rankings
        p.spawn(row(8)).with_children(|p| {
            let premios = Action::Up(crate::up::Up::AbrirPremios(None));
            button(p, f, Kind::Secondary, tr!("Prêmios"), premios, None);
            let r = Action::Go(Screen::Rankings);
            button(p, f, Kind::Secondary, tr!("Rankings"), r, None);
        });
    });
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
    // frente UP (item 1 da 4.3): as copas so de mata-mata em que o clube
    // esta viram abas depois das tabelas
    let copas: Vec<(u32, String)> = c
        .my_knockouts()
        .into_iter()
        .filter(|(_, n)| !tables.iter().any(|t| &t.0 == n))
        .collect();
    let abas = tables.len() + copas.len();
    // item 23: "Outras competicoes" e a aba de indice `OUTRAS`, depois das
    // tabelas do clube (como no prototipo, a direita das abas)
    let outras = g.comp_tab == OUTRAS || abas == 0;
    let tab = g.comp_tab.min(abas.saturating_sub(1));
    // D5: cada competicao e uma vista: abas sublinhadas
    let mut items: Vec<_> = tables
        .iter()
        .map(|(name, ..)| name.as_str())
        .chain(copas.iter().map(|(_, n)| n.as_str()))
        .enumerate()
        .map(|(i, name)| (name, Action::CompTab(i), !outras && i == tab))
        .collect();
    // story 8.3 (tela 16b): a aba Estaduais, antes de "Outras", so quando o
    // mundo tem Estadual
    let estaduais = crate::fu3::estaduais(&c.session.sim_state().world);
    let na_aba_estaduais = g.comp_tab == ESTADUAIS && !estaduais.is_empty();
    let outras = outras && !na_aba_estaduais;
    if let Some(i) = items.iter().position(|x| x.2)
        && na_aba_estaduais
    {
        items[i].2 = false;
    }
    if !estaduais.is_empty() {
        let a = Action::CompTab(ESTADUAIS);
        items.push((tr!("Estaduais"), a, na_aba_estaduais));
    }
    items.push((tr!("Outras competições ▼"), Action::CompTab(OUTRAS), outras));
    ui::tabs(p, f, &items);
    if na_aba_estaduais {
        aba_estaduais(p, g, c, f, &estaduais);
        return;
    }
    if outras {
        other_competitions(p, g, c, f);
        return;
    }
    if let Some((id, _)) = copas.get(tab.wrapping_sub(tables.len())) {
        chaves_da(p, g, f, c, *id);
        return;
    }
    let (name, rows, scorers, assists) = &tables[tab];
    p.spawn(row(10)).with_children(|p| {
        filter_box(p, g, f, tr!("Filtrar por clube"));
        // no celular a ordem sai da faixa "Ordenar" (tela 216b)
        if !g.phone {
            label(p, f, tr!("Clique no título de uma coluna para ordenar."));
        }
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
            // story 8.2 (tela 16): o resumo do regulamento sob a tabela, as
            // zonas da definicao com a faixa ("Semifinal · os 4 primeiros")
            if let Some(r) = c
                .competition_id(name)
                .and_then(|id| crate::fu3::regulamento(&c.session.sim_state().world, id))
            {
                zonas(p, f, &r);
            }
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
    // frente UP (item 1): o mata-mata da mesma competicao, quando ja abriu
    if let Some(id) = c.competition_id(name) {
        chaves_da(p, g, f, c, id);
    }
}

/// Story 8.2 (tela 16): uma etiqueta por zona da tabela, na cor dela, com a
/// faixa em texto ao lado.
fn zonas(p: P, f: &Fonts, r: &crate::fu3::Regulamento) {
    use uaifoot_core::rules::ZoneKind as Z;
    let zonas: Vec<_> = r.linhas.iter().filter(|l| l.zona.is_some()).collect();
    if zonas.is_empty() {
        return;
    }
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Center,
        row_gap: px(6),
        margin: UiRect::top(px(8)),
        ..row(10)
    })
    .with_children(|p| {
        for l in zonas {
            let cor = match l.zona {
                Some(Z::Promotion) => ui::ACCENT(),
                Some(Z::Relegation) => ui::DANGER_TEXT(),
                _ => ui::INFO(),
            };
            let (faixa, nome) = l.valor.split_once(" · ").unwrap_or(("", &l.valor));
            pill(p, f, nome.to_owned(), cor);
            label(p, f, faixa.to_owned());
        }
    });
}

/// Frente UP (item 1 da 4.3, tela 82): as chaves abertas da competicao `id`.
fn chaves_da(p: P, g: &Game, f: &Fonts, c: &Career, id: u32) {
    use uaifoot_engine::views::PhaseSheetView as F;
    let Some(v) = c.competition_sheet(id).shown() else {
        return;
    };
    for fase in &v.fases {
        if let F::Chave(b) = fase {
            overline(p, f, tr!("Mata-mata"));
            chave::bracket(p, g, f, b);
        }
    }
}

/// Item 23: a aba "Outras competições" de [`table`].
const OUTRAS: usize = usize::MAX;

/// Story 8.3: a aba "Estaduais" de [`table`].
const ESTADUAIS: usize = usize::MAX - 1;

/// Story 8.3 (tela 16b): um estado por linha, em ordem de UF, com as
/// divisões (abrem a ficha, com o regulamento e o acesso entre elas), o
/// campeão e o vice da última edição encerrada da 1ª divisão e os clubes. A
/// UF do clube do usuário fica em destaque. Filtra por UF, competição ou
/// clube campeão.
fn aba_estaduais(p: P, g: &Game, c: &Career, f: &Fonts, lista: &[crate::fu3::Estadual]) {
    p.spawn(row(10)).with_children(|p| {
        filter_box(p, g, f, tr!("Filtrar por UF, competição ou clube"));
    });
    let minha = c
        .my_club()
        .and_then(|me| crate::fu3::uf_do_clube(&c.session.sim_state().world, me));
    let linhas: Vec<_> = lista
        .iter()
        .filter(|e| {
            let nomes: Vec<&str> = e.divisoes.iter().map(|d| d.1.as_str()).collect();
            let campeao = e.campeao.as_ref().map_or("", |x| x.1.as_str());
            let mut campos = vec![e.uf.as_str(), campeao];
            campos.extend(nomes);
            passes(g, &campos)
        })
        .collect();
    sized_card(p, card_node()).with_children(|p| {
        let head = [
            (tr!("UF"), 40.0),
            (tr!("Divisões"), 0.0),
            (tr!("Campeão"), 200.0),
            (tr!("Vice"), 200.0),
            (tr!("Clubes"), 60.0),
        ];
        table_head(p, f, &head);
        if linhas.is_empty() {
            label(p, f, tr!("Nenhum estado com esse filtro."));
        }
        for e in linhas {
            let me = minha.as_deref() == Some(e.uf.as_str());
            let bg = if me {
                ui::ACCENT().with_alpha(0.13)
            } else {
                Color::NONE
            };
            p.spawn((
                Node {
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(8), px(6)),
                    border_radius: BorderRadius::all(px(6)),
                    flex_wrap: if g.phone {
                        FlexWrap::Wrap
                    } else {
                        FlexWrap::NoWrap
                    },
                    row_gap: px(6),
                    ..row(10)
                },
                BackgroundColor(bg),
            ))
            .with_children(|p| {
                p.spawn(cell(40.0))
                    .with_children(|p| txt(p, &f.bold, 14.0, ui::TEXT(), e.uf.clone()));
                p.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_width: px(140),
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: px(6),
                    ..row(6)
                })
                .with_children(|p| {
                    for (id, nome) in &e.divisoes {
                        button(p, f, Kind::Chip, nome, Action::OpenCompetition(*id), None);
                    }
                });
                p.spawn(cell(200.0)).with_children(|p| match &e.campeao {
                    Some((id, n, ano)) => {
                        browse::small_link(p, f, &format!("{n} ({ano})"), Action::OpenClub(*id));
                    }
                    None => txt(p, &f.regular, 14.0, ui::MUTED(), "—"),
                });
                p.spawn(cell(200.0)).with_children(|p| match &e.vice {
                    Some((id, n)) => browse::small_link(p, f, n, Action::OpenClub(*id)),
                    None => txt(p, &f.regular, 14.0, ui::MUTED(), "—"),
                });
                p.spawn(cell(60.0))
                    .with_children(|p| txt(p, &f.regular, 14.0, ui::TEXT(), e.clubes.to_string()));
            });
        }
    });
    label(
        p,
        f,
        tr!(
            "Campeão e vice da última edição encerrada da 1ª divisão. Cada divisão abre a ficha com o regulamento."
        ),
    );
}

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
    let todas = c.world_competitions();
    let chip_row = |p: P, lista: &[(u32, String)]| {
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(8),
            ..row(8)
        })
        .with_children(|p| {
            for (id, nome) in lista {
                button(p, f, Kind::Chip, nome, Action::OpenCompetition(*id), None);
            }
        });
    };
    // com filtro: os grupos que casam, em lista (o filtro ja limita a tela)
    if !g.filter.trim().is_empty() {
        let mut grupos: std::collections::BTreeMap<(u8, String, String), Vec<(u32, String)>> =
            Default::default();
        for x in todas {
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
                chip_row(p, &lista);
            }
        });
        return;
    }
    // FU3 (tela 16c): sem filtro, cada continente mostra as continentais e
    // os paises com o numero de competicoes; so as do pais aberto entram na
    // tela (a ficha de cada uma se monta ao abrir)
    type Continente = (
        Vec<(u32, String)>,
        std::collections::BTreeMap<String, Vec<(u32, String)>>,
    );
    let mut por_cont: std::collections::BTreeMap<String, Continente> = Default::default();
    let mut selecoes = Vec::new();
    for x in todas {
        if x.selecoes {
            selecoes.push((x.id.0, x.nome));
            continue;
        }
        let e = por_cont
            .entry(continente(x.continente).to_owned())
            .or_default();
        match x.pais {
            Some(pais) if !x.continental => e.1.entry(pais).or_default().push((x.id.0, x.nome)),
            _ => e.0.push((x.id.0, x.nome)),
        }
    }
    sized_card(p, card_node()).with_children(|p| {
        if !selecoes.is_empty() {
            overline(p, f, tr!("Seleções"));
            chip_row(p, &selecoes);
        }
        for (cont, (continentais, paises)) in &por_cont {
            if !continentais.is_empty() {
                overline(p, f, trf!("Continentais · {}", cont));
                chip_row(p, continentais);
            }
            if paises.is_empty() {
                continue;
            }
            overline(p, f, trf!("Países · {}", cont));
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(8),
                ..row(8)
            })
            .with_children(|p| {
                for (pais, lista) in paises {
                    let on = g.fu3.pais.as_ref() == Some(pais);
                    let k = if on { Kind::ChipOn } else { Kind::Chip };
                    let t = format!("{pais} · {}", lista.len());
                    let a = Action::Fu3(crate::fu3::Acao::Pais(pais.clone()));
                    button(p, f, k, &t, a, None);
                }
            });
            if let Some((pais, lista)) = g.fu3.pais.as_ref().and_then(|x| paises.get_key_value(x)) {
                p.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::all(px(12)),
                        border_radius: BorderRadius::all(px(8)),
                        ..col(8)
                    },
                    BackgroundColor(ui::ELEVATED()),
                ))
                .with_children(|p| {
                    txt(p, &f.bold, 14.0, ui::TEXT(), pais.clone());
                    chip_row(p, lista);
                });
            }
        }
        label(
            p,
            f,
            tr!("Só as competições do país escolhido entram na tela; cada uma abre a ficha (tabela e regulamento) sob demanda."),
        );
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
