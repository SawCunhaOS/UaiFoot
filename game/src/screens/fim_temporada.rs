//! Frente UP (G10 e item 18 da 4.3): a tela de fim de temporada. Em cima, o
//! desenho da tela 29 (a faixa com a campanha do clube em cada competicao, a
//! avaliacao da diretoria, os destaques e os titulos da temporada); embaixo,
//! "O mundo em AAAA" (desenho `up/29b-fim-temporada-mundo.png`): campeoes,
//! acessos e rebaixamentos e premios.
//!
//! Item 20: o mundo mostrado e o do pais do clube e das competicoes que ele
//! disputou, nunca a lista do mundo inteiro; os premios completos ficam na
//! tela de premios, um clique adiante.

use uaifoot_engine::views::EscopoPremios;
use uaifoot_engine::views::temporada::CampanhaView;

use super::*;
use super::{P, card_node, grow, pill, sized_card, spaced, title_mono};
use crate::ui::{self, Fonts, Kind, body, button, label, overline, row, strong, txt};
use crate::up::Up;
use crate::{Action, Game};

/// "3º", "Campeão", "Vice": a campanha numa palavra.
fn resultado(k: &CampanhaView) -> (String, Color) {
    match k.posicao {
        _ if k.campeao => (tr!("Campeão").into(), ui::ACCENT()),
        Some(2) => (tr!("Vice").into(), ui::WARN()),
        Some(n) => (format!("{n}º"), ui::TEXT()),
        None => ("—".into(), ui::MUTED()),
    }
}

/// Um quadro da faixa (tela 29): a competicao, o resultado e o detalhe.
fn quadro(p: P, f: &Fonts, k: &CampanhaView, detalhe: String) {
    let (valor, cor) = resultado(k);
    p.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            min_width: px(if super::phone() { 0 } else { 130 }),
            flex_grow: if super::phone() { 1.0 } else { 0.0 },
            padding: UiRect::all(px(12)),
            row_gap: px(4),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        txt(p, &f.bold, 12.0, ui::MUTED(), k.nome.to_uppercase());
        txt(p, &f.bold, 22.0, cor, valor);
        if !detalhe.is_empty() {
            label(p, f, detalhe);
        }
    });
}

/// Item 18 / tela 29: a temporada que acabou.
pub fn season_end(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let v = c.season_end();
    let ano = v.season_year.unwrap_or_default();
    title_mono(p, f, tr!("Fim de temporada"));
    let meu = c.my_club().map(|m| m.0);
    let temporada = meu.and_then(|m| c.club_season(m, ano));
    let campanhas = temporada
        .as_ref()
        .map_or(&[][..], |t| t.campanhas.as_slice());
    let subiu = |id: u32| {
        v.competitions
            .iter()
            .any(|x| x.promoted.iter().any(|k| Some(k.id) == meu) && x.competition_id == id)
    };
    let caiu = |id: u32| {
        v.competitions
            .iter()
            .any(|x| x.relegated.iter().any(|k| Some(k.id) == meu) && x.competition_id == id)
    };

    // a faixa: a manchete pela liga (a competicao de mais jogos)
    sized_card(
        p,
        Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            row_gap: px(12),
            column_gap: px(12),
            ..card_node()
        },
    )
    .insert(BorderColor::all(ui::ACCENT()))
    .with_children(|p| {
        // frente S7 (desenho 29c): a taca grande ao lado da manchete do titulo
        p.spawn(row(16)).with_children(|p| {
            if let Some(k) = campanhas.first().filter(|k| k.campeao) {
                let id = k.competicao.0;
                let lado = if super::phone() { 64.0 } else { 96.0 };
                ui::trophy(p, f, id, c.trophy_kind(id), lado);
            }
            p.spawn(super::col_node(6)).with_children(|p| {
                let over = trf!("Temporada {} encerrada", ano).to_uppercase();
                txt(p, &f.bold, 12.0, ui::ACCENT(), over);
                let liga = campanhas.first();
                let nome = c.home().club.map(|k| k.name).unwrap_or_default();
                let (manchete, linha) = match liga {
                    Some(k) if k.campeao => (
                        trf!(
                            "Campeão {}!",
                            crate::i18n::comp(crate::i18n::Prep::De, &k.nome)
                        ),
                        trf!("O {} levou a taça.", nome),
                    ),
                    Some(k) if subiu(k.competicao.0) => (
                        tr!("Acesso!").to_owned(),
                        trf!(
                            "O {} terminou {} em {} e subiu.",
                            nome,
                            crate::i18n::comp(crate::i18n::Prep::Art, &k.nome),
                            resultado(k).0
                        ),
                    ),
                    Some(k) if caiu(k.competicao.0) => (
                        tr!("Rebaixado").to_owned(),
                        trf!(
                            "O {} terminou {} em {} e caiu.",
                            nome,
                            crate::i18n::comp(crate::i18n::Prep::Art, &k.nome),
                            resultado(k).0
                        ),
                    ),
                    Some(k) => (
                        trf!(
                            "{} {}§colocação na competição",
                            resultado(k).0,
                            crate::i18n::comp(crate::i18n::Prep::Em, &k.nome)
                        ),
                        trf!(
                            "O {} terminou {} em {}.",
                            nome,
                            crate::i18n::comp(crate::i18n::Prep::Art, &k.nome),
                            resultado(k).0
                        ),
                    ),
                    None => (
                        tr!("Temporada encerrada").to_owned(),
                        tr!("Sem campanha de clube nesta temporada.").to_owned(),
                    ),
                };
                let tam = if super::phone() { 22.0 } else { 30.0 };
                txt(p, &f.display, tam, ui::TEXT(), manchete);
                body(p, f, linha);
            });
        });
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(10),
            ..row(10)
        })
        .with_children(|p| {
            for k in campanhas.iter().take(4) {
                let detalhe = if subiu(k.competicao.0) {
                    tr!("acesso").to_owned()
                } else if caiu(k.competicao.0) {
                    tr!("rebaixado").to_owned()
                } else if k.total > 0 {
                    trf!("de {}", k.total)
                } else {
                    String::new()
                };
                quadro(p, f, k, detalhe);
            }
        });
    });

    p.spawn(Node {
        align_items: AlignItems::Start,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(16),
        ..row(16)
    })
    .with_children(|p| {
        // tela 29: as metas da temporada (diretoria, folha e patrocínios),
        // ao lado da avaliação da diretoria
        metas(p, c, f, ano, &v, campanhas);
        if let Some(b) = &v.board_evaluation {
            sized_card(p, grow()).with_children(|p| {
                strong(p, f, tr!("Diretoria"));
                p.spawn(spaced(8)).with_children(|p| {
                    let (t, cor) = if b.goal_achieved {
                        (tr!("cumprida"), ui::ACCENT())
                    } else {
                        (tr!("falhou"), ui::DANGER())
                    };
                    body(p, f, tr!("Meta da temporada"));
                    txt(p, &f.bold, 13.0, cor, t);
                });
                p.spawn(spaced(8)).with_children(|p| {
                    body(p, f, tr!("Nota"));
                    let nota = ui::decimal(u16::from(b.grade_tenths), 1, 1);
                    txt(p, &f.mono, 15.0, super::tone(b.grade_whole * 10), nota);
                });
                for k in &b.comment_keys {
                    label(p, f, super::comment(k));
                }
                let next = v.next_season_year.unwrap_or_default();
                let goal = b.next_season_goal_position;
                label(p, f, trf!("Meta para {}: terminar até {}º.", next, goal));
            });
        }
        // destaques do clube
        sized_card(p, grow()).with_children(|p| {
            strong(p, f, tr!("Destaques do clube"));
            let art = temporada.as_ref().and_then(|t| t.artilheiro.clone());
            p.spawn(spaced(8)).with_children(|p| {
                p.spawn(row(8)).with_children(|p| {
                    pill(p, f, tr!("Artilheiro"), ui::WARN());
                    body(p, f, art.as_ref().map_or("—".into(), |a| a.0.clone()));
                });
                if let Some((_, gols)) = art {
                    label(p, f, trf!("{} gols", gols));
                }
            });
            // o craque: o da liga do clube, se for dele; senao o melhor do ano
            let craque = campanhas.first().and_then(|k| {
                c.awards_of(ano, EscopoPremios::Competicao(k.competicao))
                    .into_iter()
                    .find(|x| x.tipo == "craqueDoCampeonato")
            });
            p.spawn(row(8)).with_children(|p| {
                pill(p, f, tr!("Craque"), ui::WARN());
                match (&craque, &v.best_player) {
                    (Some(x), _) => body(p, f, x.vencedor.clone()),
                    (None, Some(b)) => body(p, f, b.name.clone()),
                    _ => label(p, f, "—"),
                }
            });
        });
        // os titulos da temporada: do clube e do tecnico
        sized_card(p, grow()).with_children(|p| {
            strong(p, f, tr!("Títulos da temporada"));
            let do_clube: Vec<&CampanhaView> = campanhas.iter().filter(|k| k.campeao).collect();
            if do_clube.is_empty() {
                label(p, f, tr!("O clube não ganhou títulos."));
            }
            for k in do_clube {
                p.spawn(row(8)).with_children(|p| {
                    let id = k.competicao.0;
                    ui::trophy(p, f, id, c.trophy_kind(id), 24.0);
                    body(p, f, k.nome.clone());
                });
            }
            let meus: Vec<String> = c
                .my_coach()
                .and_then(|k| c.coach_trophies(k))
                .map(|s| {
                    let titulos = s.clubs.iter().flat_map(|k| {
                        k.titles
                            .iter()
                            .filter(|(a, _)| *a == ano)
                            .map(move |(_, n)| trf!("{} ({})", n, k.name))
                    });
                    let premios = s
                        .awards
                        .iter()
                        .filter(|a| a.temporada == ano && a.mes == 0)
                        .map(|a| super::premio_nome(a.tipo).to_owned());
                    titulos.chain(premios).collect()
                })
                .unwrap_or_default();
            overline(p, f, tr!("Do técnico"));
            if meus.is_empty() {
                label(p, f, tr!("Nenhum título nem prêmio."));
            }
            for t in meus {
                body(p, f, t);
            }
        });
    });

    mundo(p, g, f, ano, campanhas);
}

/// O cartão "Metas" da tela 29, com o que a temporada encerrada deixou: a
/// meta da diretoria (a posição na liga, cumprida ou não) e as metas de
/// patrocínio batidas, com o bônus. As metas de copa da diretoria não ficam
/// guardadas depois da virada (só a avaliação), então não aparecem.
fn metas(
    p: P,
    c: &crate::career::Career,
    f: &Fonts,
    ano: u16,
    v: &uaifoot_engine::views::career::SeasonEndView,
    campanhas: &[CampanhaView],
) {
    let world = &c.session.sim_state().world;
    let meu = c.my_club();
    let batidas: Vec<(uaifoot_core::gestao::patrocinio::Cota, i64)> = world
        .eventos_anterior
        .iter()
        .chain(world.eventos.iter())
        .filter(|e| e.date.year() == i32::from(ano))
        .filter_map(|e| match e.kind {
            uaifoot_core::GameEventKind::MetaDePatrocinio { clube, cota, bonus }
                if Some(clube) == meu =>
            {
                Some((cota, bonus.0))
            }
            _ => None,
        })
        .collect();
    sized_card(p, grow()).with_children(|p| {
        strong(p, f, tr!("Metas"));
        let linha = |p: P, o_que: String, estado: &str, cor: Color| {
            p.spawn(spaced(8)).with_children(|p| {
                p.spawn(row(8)).with_children(|p| {
                    p.spawn((
                        Node {
                            width: px(7),
                            height: px(7),
                            border_radius: BorderRadius::all(px(4)),
                            ..default()
                        },
                        BackgroundColor(cor),
                    ));
                    body(p, f, o_que);
                });
                txt(p, &f.bold, 13.0, cor, estado.to_owned());
            });
        };
        if let Some(b) = &v.board_evaluation {
            // a liga da avaliação: a primeira campanha com posição
            let liga = campanhas.iter().find(|k| k.posicao.is_some());
            let o_que = match liga {
                Some(k) => trf!("{}: terminou em {}º", k.nome, k.posicao.unwrap_or_default()),
                None => tr!("Meta da diretoria").to_owned(),
            };
            let (t, cor) = if b.goal_achieved {
                (tr!("cumprida"), ui::ACCENT())
            } else {
                (tr!("falhou"), ui::DANGER())
            };
            linha(p, o_que, t, cor);
        }
        for (cota, bonus) in &batidas {
            let o_que = trf!(
                "Patrocínio {}: bônus {}",
                super::gestao::nome_cota(*cota),
                ui::money(*bonus)
            );
            linha(p, o_que, tr!("batida"), ui::ACCENT());
        }
        if v.board_evaluation.is_none() && batidas.is_empty() {
            label(p, f, tr!("A diretoria não deixou metas nesta temporada."));
        } else if batidas.is_empty() {
            label(p, f, tr!("Nenhuma meta de patrocínio batida."));
        }
    });
}

/// "O mundo em AAAA" (desenho 29b): campeoes, acessos e rebaixamentos e os
/// premios, do pais do clube e das competicoes que ele disputou.
fn mundo(p: P, g: &Game, f: &Fonts, ano: u16, campanhas: &[CampanhaView]) {
    let Some(c) = &g.career else { return };
    let v = c.season_end();
    let meu = c.my_club().map(|m| m.0);
    let pais = meu.and_then(|m| c.club_nation(m));
    let do_pais = |clube: u32| pais.is_some() && c.club_nation(clube) == pais;
    let jogou = |id: u32| campanhas.iter().any(|k| k.competicao.0 == id);
    p.spawn(spaced(12)).with_children(|p| {
        txt(p, &f.bold, 18.0, ui::TEXT(), trf!("O mundo em {}", ano));
        let a = Action::Up(Up::AbrirPremios(Some(ano)));
        button(p, f, Kind::Secondary, tr!("Ver todos os prêmios"), a, None);
    });
    p.spawn(Node {
        align_items: AlignItems::Start,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(16),
        ..row(16)
    })
    .with_children(|p| {
        sized_card(p, grow()).with_children(|p| {
            strong(p, f, tr!("Campeões"));
            // as que o clube jogou primeiro, depois as outras do pais
            let mut campeoes: Vec<_> = v
                .competitions
                .iter()
                .filter_map(|x| Some((x, x.champion.as_ref()?)))
                .filter(|(x, ch)| jogou(x.competition_id) || do_pais(ch.id))
                .collect();
            campeoes.sort_by_key(|(x, _)| !jogou(x.competition_id));
            campeoes.truncate(10);
            if campeoes.is_empty() {
                label(p, f, tr!("Nenhum campeão no seu país."));
            }
            for (x, ch) in campeoes {
                p.spawn(row(8)).with_children(|p| {
                    let id = x.competition_id;
                    ui::trophy(p, f, id, c.trophy_kind(id), 24.0);
                    p.spawn(super::col_node(0)).with_children(|p| {
                        super::browse::small_link(p, f, &x.name, Action::OpenCompetition(id));
                        super::browse::small_link(p, f, &ch.name, Action::OpenClub(ch.id));
                    });
                });
            }
        });
        sized_card(p, grow()).with_children(|p| {
            strong(p, f, tr!("Acessos e rebaixamentos"));
            let mut algum = false;
            for x in &v.competitions {
                let sobe: Vec<&str> = x
                    .promoted
                    .iter()
                    .filter(|k| do_pais(k.id))
                    .map(|k| k.name.as_str())
                    .collect();
                let desce: Vec<&str> = x
                    .relegated
                    .iter()
                    .filter(|k| do_pais(k.id))
                    .map(|k| k.name.as_str())
                    .collect();
                if sobe.is_empty() && desce.is_empty() {
                    continue;
                }
                algum = true;
                overline(p, f, x.name.clone());
                if !sobe.is_empty() {
                    txt(
                        p,
                        &f.regular,
                        13.0,
                        ui::ACCENT(),
                        trf!("Sobem: {}", sobe.join(", ")),
                    );
                }
                if !desce.is_empty() {
                    txt(
                        p,
                        &f.regular,
                        13.0,
                        ui::DANGER(),
                        trf!("Caem: {}", desce.join(", ")),
                    );
                }
            }
            if !algum {
                label(p, f, tr!("Sem acessos nem rebaixamentos no seu país."));
            }
        });
        sized_card(p, grow()).with_children(|p| {
            strong(p, f, tr!("Prêmios"));
            let gerais = c.awards_of(ano, EscopoPremios::Gerais);
            let linha = |p: P, rotulo: String, quem: Option<String>| {
                p.spawn(spaced(8)).with_children(|p| {
                    txt(p, &f.bold, 12.0, ui::WARN(), rotulo.to_uppercase());
                    body(p, f, quem.unwrap_or_else(|| "—".into()));
                });
            };
            let de = |t: &str| {
                gerais
                    .iter()
                    .find(|x| x.tipo == t)
                    .map(|x| x.vencedor.clone())
            };
            linha(p, tr!("Bola de Ouro").into(), de("bolaDeOuro"));
            linha(p, tr!("Técnico do ano").into(), de("tecnicoDoAno"));
            if let Some(k) = campanhas.first() {
                let da = c.awards_of(ano, EscopoPremios::Competicao(k.competicao));
                let de = |t: &str| da.iter().find(|x| x.tipo == t);
                linha(
                    p,
                    trf!(
                        "Craque {}",
                        crate::i18n::comp(crate::i18n::Prep::De, &k.nome)
                    ),
                    de("craqueDoCampeonato").map(|x| x.vencedor.clone()),
                );
                linha(
                    p,
                    trf!(
                        "Artilheiro {}",
                        crate::i18n::comp(crate::i18n::Prep::De, &k.nome)
                    ),
                    // o premio vai ao clube, com o artilheiro no vinculo
                    // (frente VI: so o clube aparecia, como se fosse o jogador)
                    de("artilheiro").map(|x| match &x.vinculo {
                        Some(j) => format!("{j} · {} ({})", x.vencedor, x.metrica),
                        None => format!("{} ({})", x.vencedor, x.metrica),
                    }),
                );
            }
        });
    });
}

pub(super) fn comment(k: &str) -> &str {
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
