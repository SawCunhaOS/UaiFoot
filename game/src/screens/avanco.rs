//! O dia a dia do avanço: os fatos do mundo em texto (`world_event`), o
//! resumo de cada dia (`day_log`), o overlay "Avançando" e a tela de Notícias
//! (feed com filtros por tipo e paginação).

use super::*;
use crate::career::Career;
use crate::ui::{Kind, body, button, col, label, row, txt};
use crate::{Action, Game};
use uaifoot_engine::EventKind;
use uaifoot_engine::views::inbox::InboxKindDto;

/// `(etiqueta, texto)` de um evento do mundo. O motor ja filtra o que e
/// noticia (`noticia` em `views::home`); tipo sem texto proprio (os que outras
/// frentes vierem a emitir) aparece com um texto generico, nunca some.
/// Frente UP: o valor em centavos que o motor pos no sujeito `i`, ja formatado.
fn money_at(subjects: &[String], i: usize) -> Option<String> {
    subjects
        .get(i)
        .and_then(|s| s.parse::<i64>().ok())
        .map(ui::money)
}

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
            match money_at(subjects, 1) {
                Some(m) => trf!("{} bate a meta e ganha {} de bônus.", club, m),
                None => trf!("{} bate a meta e ganha bônus.", club),
            },
        ),
        // frente UP: o convite diz quem chama; Aceitar e Recusar ficam na linha
        "conviteTorneio" => (
            tr!("Amistoso"),
            trf!(
                "{} convida o {} para o seu torneio de pré-temporada.",
                subjects.get(1).map_or("Um clube", String::as_str),
                club
            ),
        ),
        "golMarcado" => (tr!("Gol"), trf!("{} marca para o {}.", who(), club)),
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
        // 4.3, itens 2 e 3: a diretoria agradece a classificacao
        "classificadoMataMata" => (
            tr!("Diretoria"),
            match money_at(subjects, 2) {
                Some(m) => trf!(
                    "A diretoria agradece: {} classificado para o mata-mata de {}. Bônus de {} no caixa.",
                    club,
                    subjects.get(1).map_or("", String::as_str),
                    m
                ),
                None => trf!(
                    "A diretoria agradece: {} classificado para o mata-mata de {}. O bônus já está no caixa.",
                    club,
                    subjects.get(1).map_or("", String::as_str)
                ),
            },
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
pub(super) fn premio_nome(chave: &str) -> &'static str {
    match chave {
        "tecnicoDoMes" => tr!("Técnico do Mês"),
        "tecnicoDoAno" => tr!("Melhor Técnico"),
        "tecnicoRevelacao" => tr!("Técnico Revelação"),
        "melhorClube" => tr!("Melhor Clube"),
        "melhorPais" => tr!("Melhor País"),
        "melhorDaPosicao" => tr!("Melhor da Posição"),
        "bolaDeOuro" => tr!("Bola de Ouro"),
        "artilheiro" => tr!("Artilharia"),
        "craqueDoCampeonato" => tr!("Craque do campeonato"),
        "selecaoDoAno" => tr!("Seleção do ano"),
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
pub(super) fn advancing_overlay(p: P, g: &Game, f: &Fonts, a: &crate::Advancing) {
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

/// `(dd/mm, etiqueta, texto)`: seus resultados e os fatos do mundo, do mais novo.
pub(super) fn world_feed(c: &Career) -> Vec<(String, &'static str, String)> {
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
fn feed_tipos() -> [(EventKind, &'static str); 10] {
    [
        // frente UP: os lances que o usuario procura no feed
        (EventKind::GolMarcado, tr!("Gols")),
        (EventKind::JogadorLesionado, tr!("Lesões")),
        (EventKind::CartaoVermelho, tr!("Expulsões")),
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

/// Uma linha do feed: o tipo e o texto; o convite de torneio ainda aberto
/// se responde nela (frente UP).
fn feed_linha(p: P, c: &Career, f: &Fonts, e: &uaifoot_engine::views::home::FeedItemDto) {
    let (tag, t) = world_event(&e.kind, &e.subjects).unwrap_or((tr!("Evento"), e.kind.clone()));
    p.spawn(row(12)).with_children(|p| {
        pill(p, f, tag, ui::INFO());
        body(p, f, t);
        if e.kind == "conviteTorneio"
            && let Some(clube) = c.open_invite()
        {
            let r = |aceitar| {
                Action::Clube(uaifoot_core::PedidoClube::ResponderConvite {
                    clube: uaifoot_engine::ClubId(clube),
                    aceitar,
                })
            };
            button(p, f, Kind::Ghost, tr!("Recusar"), r(false), None);
            button(p, f, Kind::Primary, tr!("Aceitar"), r(true), None);
        }
    });
}

/// Story 8.9: o feed do mundo inteiro, filtrado por clube, competição e tipo.
pub(super) fn feed(p: P, g: &Game, f: &Fonts) {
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
        // frente PQ (F10, desenho pq-01): um cabeçalho por dia e, no dia, os
        // eventos do mesmo tipo num grupo que abre no lugar
        let hoje = c.today();
        let rotulo = |iso: &str| {
            let dia = |n: i32| {
                hoje.add_days(n)
                    .ok()
                    .map(|d| format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day()))
            };
            let curta = short_date(iso);
            if dia(0).as_deref() == Some(iso) {
                trf!("Hoje · {}", curta)
            } else if dia(-1).as_deref() == Some(iso) {
                trf!("Ontem · {}", curta)
            } else {
                curta
            }
        };
        for dia in itens.chunk_by(|a, b| a.date == b.date) {
            let data = &dia[0].date;
            txt(p, &f.bold, 12.0, ui::MUTED(), rotulo(data).to_uppercase());
            // agrupa pela etiqueta que a linha mostra: o "mercado" do motor
            // traz compras e rumores, que viram grupos separados
            let linhas: Vec<_> = dia
                .iter()
                .map(|e| {
                    let (tag, t) = world_event(&e.kind, &e.subjects)
                        .unwrap_or((tr!("Evento"), e.kind.clone()));
                    (e, tag, t)
                })
                .collect();
            let mut tags: Vec<&str> = Vec::new();
            for (_, tag, _) in &linhas {
                if !tags.contains(tag) {
                    tags.push(tag);
                }
            }
            for tag in tags {
                let grupo: Vec<_> = linhas.iter().filter(|x| x.1 == tag).collect();
                if let [(e, ..)] = grupo.as_slice() {
                    feed_linha(p, c, f, e);
                    continue;
                }
                let chave = (data.clone(), tag.to_owned());
                let aberto = g.feed_abertos.contains(&chave);
                let primeira = &grupo[0].2;
                let n = grupo.len();
                p.spawn(row(12)).with_children(|p| {
                    pill(p, f, tag, ui::INFO());
                    p.spawn(Node {
                        flex_grow: 1.0,
                        min_width: px(0),
                        ..super::col_node(2)
                    })
                    .with_children(|p| {
                        let titulo = trf!("{} notícias de {}", n, tag.to_lowercase());
                        txt(p, &f.bold, 14.0, ui::TEXT(), titulo);
                        if !aberto {
                            let resumo = trf!("{} · e mais {}", primeira, n - 1);
                            txt(p, &f.regular, 12.0, ui::MUTED(), resumo);
                        }
                    });
                    let t = if aberto {
                        tr!("Recolher ‹").to_owned()
                    } else {
                        trf!("Ver {} ›", n)
                    };
                    let a = Action::FeedGrupo(chave.0.clone(), chave.1);
                    button(p, f, Kind::Chip, &t, a, None);
                });
                if aberto {
                    p.spawn(Node {
                        padding: UiRect::left(px(24)),
                        ..super::col_node(6)
                    })
                    .with_children(|p| {
                        for (e, ..) in grupo {
                            feed_linha(p, c, f, e);
                        }
                    });
                }
            }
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
