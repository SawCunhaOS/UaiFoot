//! Seleção: o convite e a convocação, o choque de datas clube x seleção e
//! o ranking das seleções.

use super::*;
use crate::career::{Career, Shown};
use crate::ui::{Kind, body, button, label, overline, row, strong, txt};
use crate::{Action, Game};

pub(super) fn national(p: P, g: &Game, f: &Fonts) {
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
pub(super) fn clash_card(p: P, c: &Career, f: &Fonts) {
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
