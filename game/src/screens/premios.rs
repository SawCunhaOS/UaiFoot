//! Frente UP: a tela de premios por temporada (item 19 da 4.3, desenho
//! `Docs/prototipo-telas/up/up-premios.png`) e a de rankings (Ranking CBF e
//! os internacionais de clubes e de ligas, `up-rankings.png`).
//!
//! Item 20: os premios de competicao saem so da competicao escolhida (pais
//! primeiro, depois a competicao), comecando no pais e na liga do clube do
//! usuario. Os gerais sao poucos por temporada e vem sempre.

use bevy::prelude::*;
use uaifoot_engine::views::{EscopoPremios, PremioView};

use super::{P, card_node, cell, chips, grow, pill, sized_card, spaced, title_mono};
use crate::ui::{self, Fonts, body, label, overline, row, strong, txt};
use crate::up::Up;
use crate::{Action, Game};

/// Quantas temporadas o seletor mostra (as mais recentes).
const ANOS_A_VISTA: usize = 6;

/// O premio do tipo `tipo` na lista, se houver.
fn de<'a>(v: &'a [PremioView], tipo: &str) -> Option<&'a PremioView> {
    v.iter().find(|p| p.tipo == tipo)
}

/// "Nome · clube" de um premiado.
fn quem(p: &PremioView) -> String {
    match &p.vinculo {
        Some(v) => format!("{} · {}", p.vencedor, v),
        None => p.vencedor.clone(),
    }
}

/// Um quadro dos premios gerais: rotulo, vencedor e a linha de baixo.
fn quadro(p: P, f: &Fonts, rotulo: &str, premio: Option<&PremioView>, detalhe: String) {
    sized_card(p, grow()).with_children(|p| {
        let cor = if rotulo == tr!("Bola de Ouro") {
            ui::WARN()
        } else {
            ui::MUTED()
        };
        txt(p, &f.bold, 12.0, cor, rotulo.to_uppercase());
        match premio {
            Some(x) => {
                let cor = if x.do_usuario {
                    ui::ACCENT()
                } else {
                    ui::TEXT()
                };
                txt(p, &f.bold, 17.0, cor, x.vencedor.clone());
                label(p, f, detalhe);
            }
            None => label(p, f, tr!("Não concedido")),
        }
    });
}

/// A selecao 4-3-3 desenhada no gramado: ataque em cima, goleiro embaixo.
/// As vagas seguem `FORMACAO_SELECAO` (0 GOL, 1 LD, 2 e 3 ZAG, 4 LE, 5 VOL,
/// 6 MC, 7 MEI, 8 PD, 9 CA, 10 PE).
fn campo(p: P, f: &Fonts, selecao: &[&PremioView]) {
    const LINHAS: [&[u8]; 4] = [&[10, 9, 8], &[7, 6, 5], &[4, 3, 2, 1], &[0]];
    p.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::all(px(16)),
            row_gap: px(16),
            border_radius: BorderRadius::all(px(8)),
            width: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(ui::PITCH),
    ))
    .with_children(|p| {
        for linha in LINHAS {
            p.spawn(Node {
                justify_content: JustifyContent::SpaceEvenly,
                width: Val::Percent(100.0),
                ..row(8)
            })
            .with_children(|p| {
                for vaga in linha {
                    let Some(x) = selecao.iter().find(|x| x.vaga == Some(*vaga)) else {
                        continue;
                    };
                    p.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        max_width: px(120),
                        ..default()
                    })
                    .with_children(|p| {
                        let pos = x.posicao.map(|q| format!("{q:?}").to_uppercase());
                        // goleiro na cor neutra do campo (decisao de 16/12)
                        let cor = if *vaga == 0 {
                            ui::KEEPER
                        } else {
                            ui::ON_PITCH
                        };
                        txt(p, &f.bold, 12.0, cor, pos.unwrap_or_default());
                        txt(p, &f.regular, 12.0, ui::ON_PITCH, x.vencedor.clone());
                    });
                }
            });
        }
    });
}

/// Item 19: os premios da temporada escolhida.
pub fn premios(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    title_mono(p, f, tr!("Prêmios"));
    let anos = c.award_years();
    let Some(&ultimo) = anos.first() else {
        ui::empty_state(
            p,
            f,
            "competicoes",
            tr!("Nenhum prêmio ainda"),
            tr!("Os prêmios saem no fim de cada temporada."),
            None,
        );
        return;
    };
    let ano = g.up.ano.filter(|a| anos.contains(a)).unwrap_or(ultimo);
    let itens: Vec<(String, Action, bool)> = anos
        .iter()
        .take(ANOS_A_VISTA)
        .map(|&a| (a.to_string(), Action::Up(Up::Ano(a)), a == ano))
        .collect();
    let itens: Vec<(&str, Action, bool)> = itens
        .iter()
        .map(|(s, a, on)| (s.as_str(), a.clone(), *on))
        .collect();
    ui::segmented(p, f, &itens);

    // os gerais: tecnicos, clube, Bola de Ouro, posicoes e a selecao geral
    let gerais = c.awards_of(ano, EscopoPremios::Gerais);
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Stretch,
        row_gap: px(12),
        ..row(12)
    })
    .with_children(|p| {
        let bola = de(&gerais, "bolaDeOuro");
        let d = bola.and_then(|x| x.vinculo.clone()).unwrap_or_default();
        quadro(p, f, tr!("Bola de Ouro"), bola, d);
        let tec = de(&gerais, "tecnicoDoAno");
        let d = tec.and_then(|x| x.vinculo.clone()).unwrap_or_default();
        quadro(p, f, tr!("Técnico do ano"), tec, d);
        let rev = de(&gerais, "tecnicoRevelacao");
        let d = rev.and_then(|x| x.vinculo.clone()).unwrap_or_default();
        quadro(p, f, tr!("Técnico revelação"), rev, d);
        let pais = de(&gerais, "melhorPais").map(|x| trf!("melhor país: {}", x.vencedor));
        quadro(
            p,
            f,
            tr!("Melhor clube"),
            de(&gerais, "melhorClube"),
            pais.unwrap_or_default(),
        );
    });

    // item 20: pais, depois competicao, e so entao os premios dela
    let paises = c.award_countries(ano);
    let meu = c.my_club();
    let pais =
        g.up.pais
            .filter(|x| paises.iter().any(|(id, _)| id == x))
            .or_else(|| {
                meu.and_then(|m| c.club_nation(m.0))
                    .filter(|x| paises.iter().any(|(id, _)| id == x))
            })
            .or_else(|| paises.first().map(|(id, _)| *id));
    let comps = pais.map(|x| c.award_comps(ano, x)).unwrap_or_default();
    let principal = meu
        .and_then(|m| c.club_season(m.0, ano))
        .and_then(|t| t.campanhas.first().map(|k| k.competicao.0));
    let comp =
        g.up.comp
            .filter(|x| comps.iter().any(|(id, _)| id == x))
            .or(principal.filter(|x| comps.iter().any(|(id, _)| id == x)))
            .or_else(|| comps.first().map(|(id, _)| *id));
    if !paises.is_empty() {
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            row_gap: px(8),
            ..row(10)
        })
        .with_children(|p| {
            label(p, f, tr!("País"));
            let it: Vec<_> = paises
                .iter()
                .map(|(id, n)| (*id, n.as_str(), Some(*id) == pais))
                .collect();
            chips(p, f, &it, |v, _| Action::Up(Up::Pais(v)));
        });
    }
    if !comps.is_empty() {
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            row_gap: px(8),
            ..row(10)
        })
        .with_children(|p| {
            label(p, f, tr!("Competição"));
            let it: Vec<_> = comps
                .iter()
                .map(|(id, n)| (*id, n.as_str(), Some(*id) == comp))
                .collect();
            chips(p, f, &it, |v, _| Action::Up(Up::Comp(v)));
        });
    }
    let da_comp = comp
        .map(|id| {
            c.awards_of(
                ano,
                EscopoPremios::Competicao(uaifoot_engine::CompetitionId(id)),
            )
        })
        .unwrap_or_default();
    let nome_comp = comp
        .and_then(|id| comps.iter().find(|(x, _)| *x == id))
        .map(|(_, n)| n.clone());
    p.spawn(Node {
        align_items: AlignItems::Start,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(16),
        ..row(16)
    })
    .with_children(|p| {
        // a selecao da competicao; sem ela, a geral
        let sel_comp: Vec<&PremioView> = da_comp
            .iter()
            .filter(|x| x.tipo == "selecaoDoAno")
            .collect();
        let sel_geral: Vec<&PremioView> =
            gerais.iter().filter(|x| x.tipo == "selecaoDoAno").collect();
        let (titulo, sel) = match (&nome_comp, sel_comp.is_empty()) {
            (Some(n), false) => (trf!("Seleção do {} · 4-3-3", n), sel_comp),
            _ => (tr!("Seleção do ano · 4-3-3").to_owned(), sel_geral.clone()),
        };
        sized_card(p, grow()).with_children(|p| {
            strong(p, f, titulo);
            if sel.is_empty() {
                label(p, f, tr!("Sem seleção nesta temporada."));
            } else {
                campo(p, f, &sel);
            }
        });
        sized_card(
            p,
            Node {
                width: if super::phone() {
                    Val::Percent(100.0)
                } else {
                    px(420)
                },
                ..card_node()
            },
        )
        .with_children(|p| {
            if let Some(n) = &nome_comp {
                strong(p, f, trf!("{} {}", n, ano));
                linha(
                    p,
                    f,
                    tr!("Craque do campeonato"),
                    de(&da_comp, "craqueDoCampeonato"),
                );
                let art = de(&da_comp, "artilheiro");
                p.spawn(spaced(8)).with_children(|p| {
                    pill(p, f, tr!("Artilheiro"), ui::WARN());
                    match art {
                        Some(x) => body(p, f, trf!("{} · {} gols", quem(x), x.metrica)),
                        None => label(p, f, "—"),
                    }
                });
            }
            // a selecao geral, posicao por posicao (os melhores do ano)
            overline(p, f, tr!("Seleção do ano (geral)"));
            if sel_geral.is_empty() {
                label(p, f, tr!("Sem seleção nesta temporada."));
            }
            for x in &sel_geral {
                p.spawn(row(8)).with_children(|p| {
                    p.spawn(cell(44.0)).with_children(|p| {
                        let pos = x.posicao.map(|q| format!("{q:?}").to_uppercase());
                        pill(p, f, pos.unwrap_or_default(), ui::MUTED());
                    });
                    body(p, f, quem(x));
                });
            }
        });
    });
}

/// Uma linha "rotulo · premiado" do cartao da competicao.
fn linha(p: P, f: &Fonts, rotulo: &str, x: Option<&PremioView>) {
    p.spawn(spaced(8)).with_children(|p| {
        pill(p, f, rotulo, ui::WARN());
        match x {
            Some(x) => body(p, f, quem(x)),
            None => label(p, f, "—"),
        }
    });
}

/// Linhas a vista antes do "··· N"; o usuario aparece sempre.
const TOPO: usize = 20;

/// Frente UP: Ranking CBF e os rankings internacionais de clubes e de ligas.
pub fn rankings(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    title_mono(p, f, tr!("Rankings"));
    let aba = g.up.ranking.min(2);
    let abas = [
        (tr!("Ranking CBF"), Action::Up(Up::Ranking(0)), aba == 0),
        (tr!("Clubes no mundo"), Action::Up(Up::Ranking(1)), aba == 1),
        (tr!("Ligas no mundo"), Action::Up(Up::Ranking(2)), aba == 2),
    ];
    if super::phone() {
        ui::segmented(p, f, &abas);
    } else {
        ui::tabs(p, f, &abas);
    }
    let meu = c.my_club().map(|m| m.0);
    // (posicao, clube, nome, detalhe, pontos ja formatados)
    let (nota, linhas): (String, Vec<(u32, Option<u32>, String, String, String)>) = match aba {
        0 => match c.cbf_ranking() {
            Some(v) => (
                trf!(
                    "Vale para as vagas de {} · pontos das últimas temporadas (títulos e campanhas)",
                    v.temporada
                ),
                v.linhas
                    .into_iter()
                    .map(|l| {
                        let pts = l.pontos.to_string();
                        (l.posicao, Some(l.clube.0), l.nome, String::new(), pts)
                    })
                    .collect(),
            ),
            None => (String::new(), Vec::new()),
        },
        a => {
            let (ano, v) = c.world_ranking(a == 2);
            let nota = if a == 2 {
                trf!(
                    "Vale para {} · média dos pontos dos clubes da liga nos torneios internacionais",
                    ano
                )
            } else {
                trf!(
                    "Vale para {} · 2 por vitória, 1 por empate e 8 por título internacional",
                    ano
                )
            };
            let linhas = v
                .into_iter()
                .map(|l| {
                    let pts = if a == 2 {
                        ui::decimal(i64::try_from(l.pontos).unwrap_or(i64::MAX), 3, 3)
                    } else {
                        l.pontos.to_string()
                    };
                    (l.posicao, l.clube.map(|k| k.0), l.nome, l.detalhe, pts)
                })
                .collect();
            (nota, linhas)
        }
    };
    if !nota.is_empty() {
        label(p, f, nota);
    }
    if linhas.is_empty() {
        let t = if aba == 0 {
            tr!("Este pack não tem Ranking CBF.")
        } else {
            tr!("Ninguém pontuou ainda nos torneios internacionais.")
        };
        ui::empty_state(p, f, "competicoes", tr!("Ranking vazio"), t, None);
        return;
    }
    let total = linhas.len();
    sized_card(
        p,
        Node {
            width: if super::phone() {
                Val::Percent(100.0)
            } else {
                px(760)
            },
            max_width: Val::Percent(100.0),
            row_gap: px(4),
            ..card_node()
        },
    )
    .with_children(|p| {
        let detalhe = aba != 0 && !super::phone();
        p.spawn(row(8)).with_children(|p| {
            for (t, w) in [
                ("#", 44.0),
                (if aba == 2 { tr!("LIGA") } else { tr!("CLUBE") }, 0.0),
            ] {
                p.spawn(cell(w)).with_children(|p| label(p, f, t));
            }
            if detalhe {
                let t = if aba == 2 {
                    tr!("CONFEDERAÇÃO")
                } else {
                    tr!("PAÍS")
                };
                p.spawn(cell(140.0)).with_children(|p| label(p, f, t));
            }
            p.spawn(cell(90.0))
                .with_children(|p| label(p, f, tr!("PONTOS ▼")));
        });
        let mostrar = |i: usize, clube: Option<u32>| i < TOPO || (clube.is_some() && clube == meu);
        let mut cortou = false;
        for (i, (pos, clube, nome, det, pts)) in linhas.iter().enumerate() {
            if !mostrar(i, *clube) {
                if !cortou {
                    cortou = true;
                    label(p, f, trf!("··· {} no total", total));
                }
                continue;
            }
            let eu = clube.is_some() && *clube == meu;
            let cor = if eu { ui::ACCENT() } else { ui::TEXT() };
            let mut e = p.spawn(Node {
                padding: UiRect::axes(px(6), px(4)),
                border_radius: BorderRadius::all(px(6)),
                ..row(8)
            });
            if eu {
                e.insert(BackgroundColor(ui::ELEVATED()));
            }
            e.with_children(|p| {
                p.spawn(cell(44.0))
                    .with_children(|p| txt(p, &f.mono, 13.0, cor, pos.to_string()));
                p.spawn(cell(0.0)).with_children(|p| match clube {
                    Some(id) => super::browse::club_link(p, f, *id, nome),
                    None => txt(p, &f.regular, 13.0, cor, nome.clone()),
                });
                if detalhe {
                    p.spawn(cell(140.0))
                        .with_children(|p| label(p, f, det.clone()));
                }
                p.spawn(cell(90.0))
                    .with_children(|p| txt(p, &f.mono, 13.0, cor, pts.clone()));
            });
        }
    });
}
