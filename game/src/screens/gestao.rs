//! Épico 10: Treinos & Base. Só lê as Views do motor e manda pedidos.

use bevy::prelude::*;
use uaifoot_core::{Atividade, AvisoTreino, Intensidade, PedidoClube, PlanoTreino};
use uaifoot_engine::dto::PotentialBandDto;

use super::{P, card_node, sized_card, title_mono};
use crate::ui::{self, Fonts, Kind, body, button, label, overline, row};
use crate::{Action, Game};

const DIAS: [&str; 7] = ["Seg", "Ter", "Qua", "Qui", "Sex", "Sáb", "Dom"];

const ATIVIDADES: [(Atividade, &str); 6] = [
    (Atividade::Fisico, "Físico"),
    (Atividade::Tatico, "Tático"),
    (Atividade::Tecnico, "Técnico"),
    (Atividade::BolasParadas, "Bolas paradas"),
    (Atividade::Recuperacao, "Recuperação"),
    (Atividade::Folga, "Folga"),
];

fn nome_atividade(a: Atividade) -> &'static str {
    ATIVIDADES
        .iter()
        .find(|(x, _)| *x == a)
        .map_or("", |(_, n)| n)
}

fn aviso(a: AvisoTreino) -> &'static str {
    match a {
        AvisoTreino::FisicoNaVespera => "Treino físico na véspera do jogo.",
        AvisoTreino::SemTatico => "Nenhum treino tático na semana.",
        AvisoTreino::ForteComTimeDesgastado => "Intensidade forte com o time desgastado.",
    }
}

fn definir(clube: uaifoot_core::ClubId, plano: Option<PlanoTreino>) -> Action {
    Action::Clube(PedidoClube::DefinirTreino { clube, plano })
}

/// Treinos & Base (stories 10.4 e 10.5).
pub fn training(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let world = &c.session.sim_state().world;
    title_mono(p, f, "Treinos & Base Sub-21");
    let Some(v) = uaifoot_engine::views::treino_view(world) else {
        label(p, f, "Sem clube no momento.");
        return;
    };
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, "Intensidade da semana");
        p.spawn(row(6)).with_children(|p| {
            for (i, nome) in [
                (Intensidade::Leve, "Leve"),
                (Intensidade::Normal, "Normal"),
                (Intensidade::Forte, "Forte"),
            ] {
                let kind = if v.plano.intensidade == i {
                    Kind::ChipOn
                } else {
                    Kind::Chip
                };
                let mut plano = v.plano.clone();
                plano.intensidade = i;
                button(p, f, kind, nome, definir(v.clube, Some(plano)), None);
            }
            let kind = if v.padrao { Kind::ChipOn } else { Kind::Ghost };
            button(p, f, kind, "Plano padrão", definir(v.clube, None), None);
        });
        overline(p, f, "Plano por dia (dia de jogo é fixo)");
        for (d, nome_dia) in DIAS.iter().enumerate() {
            let jogo = v
                .semana
                .iter()
                .any(|(data, _, j)| *j && data.weekday() as usize == d);
            p.spawn(row(6)).with_children(|p| {
                p.spawn(Node {
                    width: px(44),
                    ..default()
                })
                .with_children(|p| ui::txt(p, &f.bold, 14.0, ui::TEXT, *nome_dia));
                for (a, nome) in ATIVIDADES {
                    let kind = if v.plano.semana[d] == a {
                        Kind::ChipOn
                    } else {
                        Kind::Chip
                    };
                    let mut plano = v.plano.clone();
                    plano.semana[d] = a;
                    button(p, f, kind, nome, definir(v.clube, Some(plano)), None);
                }
                if jogo {
                    ui::txt(p, &f.bold, 13.0, ui::WARN, "jogo nesta semana");
                }
            });
        }
    });
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, "Efeito previsto para o próximo jogo");
        let prev = &v.previsao;
        let quando = prev
            .proximo_jogo
            .map_or("sem jogo marcado".to_owned(), |d| {
                format!("{:02}/{:02}", d.day(), d.month())
            });
        body(
            p,
            f,
            format!(
                "Condição média hoje {}%, prevista no jogo ({quando}) {}%.",
                prev.condicao_atual, prev.condicao_prevista
            ),
        );
        let hoje = v
            .semana
            .first()
            .map(|(_, a, j)| {
                if *j {
                    "dia de jogo"
                } else {
                    nome_atividade(*a)
                }
            })
            .unwrap_or_default();
        label(p, f, format!("Hoje: {hoje}."));
        for a in &prev.avisos {
            ui::txt(p, &f.bold, 14.0, ui::WARN, format!("⚠ {}", aviso(*a)));
        }
    });
    base(p, g, f, v.clube);
    amistosos(p, g, f);
}

/// A base sub-21: juniores e o botão Promover (story 10.5).
fn base(p: P, g: &Game, f: &Fonts, clube: uaifoot_core::ClubId) {
    let Some(c) = &g.career else { return };
    let world = &c.session.sim_state().world;
    let pendentes = uaifoot_core::promocoes_pendentes(world);
    let youth = c.squad().map(|s| s.youth).unwrap_or_default();
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, format!("Elenco sub-21 ({})", youth.len()));
        label(
            p,
            f,
            "Promover sobe o júnior ao profissional antes dos jogos do próximo dia.",
        );
        for j in youth {
            let id = uaifoot_core::PlayerId(j.id);
            let pot = match j.potential_band {
                Some(PotentialBandDto::MuitoAlto) => "Muito alto",
                Some(PotentialBandDto::Alto) => "Alto",
                _ => "Médio",
            };
            p.spawn(Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                ..row(8)
            })
            .with_children(|p| {
                p.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                })
                .with_children(|p| ui::txt(p, &f.bold, 14.0, ui::TEXT, j.name.clone()));
                let cols = [
                    (j.pos.clone(), 50.0),
                    (format!("{} anos", j.age), 70.0),
                    (format!("força {}", j.overall), 80.0),
                    (pot.to_owned(), 90.0),
                ];
                for (t, w) in cols {
                    p.spawn(Node {
                        width: px(w),
                        ..default()
                    })
                    .with_children(|p| ui::txt(p, &f.regular, 14.0, ui::MUTED, t));
                }
                if pendentes.contains(&id) {
                    ui::txt(p, &f.bold, 13.0, ui::ACCENT, "promovido");
                } else {
                    let act = Action::Clube(PedidoClube::PromoverJunior { clube, jogador: id });
                    button(p, f, Kind::Secondary, "Promover", act, None);
                }
            });
        }
    });
}

/// Amistosos (story 10.6): os marcados com Cancelar e sugestões de data livre
/// contra clubes da mesma divisão.
fn amistosos(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let Some(v) = uaifoot_engine::views::amistosos_view(&c.session.sim_state().world) else {
        return;
    };
    let dd = |d: uaifoot_core::Date| format!("{:02}/{:02}", d.day(), d.month());
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, "Amistosos");
        for m in &v.marcados {
            p.spawn(Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                ..row(8)
            })
            .with_children(|p| {
                let mando = if m.em_casa { "Casa" } else { "Fora" };
                p.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                })
                .with_children(|p| {
                    let t = format!("{} · {mando} vs {}", dd(m.data), m.adversario);
                    ui::txt(p, &f.bold, 14.0, ui::TEXT, t);
                });
                let act = Action::Clube(PedidoClube::CancelarAmistoso {
                    clube: v.clube,
                    partida: m.partida,
                });
                button(p, f, Kind::Ghost, "Cancelar", act, None);
            });
        }
        // ponytail: sugestões fixas (datas livres x clubes mais próximos da
        // divisão); um seletor livre de data e adversário se a tela pedir
        let datas = v.datas_livres.iter().skip(2).step_by(7).take(3);
        let rivais = v.adversarios.iter().take(3);
        label(p, f, "Marcar: data livre, em casa.");
        p.spawn(row(6)).with_children(|p| {
            for (d, a) in datas.zip(rivais) {
                let act = Action::Clube(PedidoClube::MarcarAmistoso {
                    clube: v.clube,
                    adversario: a.0,
                    data: *d,
                    em_casa: true,
                });
                button(
                    p,
                    f,
                    Kind::Chip,
                    &format!("{} vs {}", dd(*d), a.1),
                    act,
                    None,
                );
            }
        });
    });
}
