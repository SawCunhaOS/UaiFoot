//! Épico 10: Treinos & Base. Só lê as Views do motor e manda pedidos.

use crate::career::Shown;
use bevy::prelude::*;
use uaifoot_core::{Atividade, AvisoTreino, Intensidade, PedidoClube, PlanoTreino};
use uaifoot_engine::dto::PotentialBandDto;
use uaifoot_engine::views::gestao::financas;

use super::{P, card_node, sized_card, title_mono};
use crate::ui::{self, Fonts, Kind, body, button, label, overline, row};
use crate::{Action, Game};
use uaifoot_core::gestao::estadio::{ConfigEstadio, Manutencao, SetorEstadio, TipoObra};
use uaifoot_core::gestao::patrocinio::{Cota, RespostaPatrocinio, Termos};

fn dias() -> [&'static str; 7] {
    [
        tr!("Seg"),
        tr!("Ter"),
        tr!("Qua"),
        tr!("Qui"),
        tr!("Sex"),
        tr!("Sáb"),
        tr!("Dom"),
    ]
}

fn atividades() -> [(Atividade, &'static str); 6] {
    [
        (Atividade::Fisico, tr!("Físico")),
        (Atividade::Tatico, tr!("Tático")),
        (Atividade::Tecnico, tr!("Técnico§treino")),
        (Atividade::BolasParadas, tr!("Bolas paradas")),
        (Atividade::Recuperacao, tr!("Recuperação")),
        (Atividade::Folga, tr!("Folga")),
    ]
}

fn nome_atividade(a: Atividade) -> &'static str {
    atividades()
        .iter()
        .find(|(x, _)| *x == a)
        .map_or("", |(_, n)| n)
}

fn aviso(a: AvisoTreino) -> &'static str {
    match a {
        AvisoTreino::FisicoNaVespera => tr!("Treino físico na véspera do jogo."),
        AvisoTreino::SemTatico => tr!("Nenhum treino tático na semana."),
        AvisoTreino::ForteComTimeDesgastado => tr!("Intensidade forte com o time desgastado."),
    }
}

fn definir(clube: uaifoot_core::ClubId, plano: Option<PlanoTreino>) -> Action {
    Action::Clube(PedidoClube::DefinirTreino { clube, plano })
}

/// Treinos & Base (stories 10.4 e 10.5).
pub fn training(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let world = &c.session.sim_state().world;
    title_mono(p, f, tr!("Treinos & Base Sub-21"));
    let Some(v) = uaifoot_engine::views::treino_view(world) else {
        label(p, f, tr!("Sem clube no momento."));
        return;
    };
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("Intensidade da semana"));
        p.spawn(row(6)).with_children(|p| {
            for (i, nome) in [
                (Intensidade::Leve, tr!("Leve")),
                (Intensidade::Normal, tr!("Normal")),
                (Intensidade::Forte, tr!("Forte")),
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
            button(p, f, kind, tr!("Plano padrão"), definir(v.clube, None), None);
            // FR-56: o auxiliar planeja; mexer no plano o retoma
            let kind = if v.delegado { Kind::ChipOn } else { Kind::Ghost };
            let delegar = Action::Clube(PedidoClube::DelegarTreino {
                clube: v.clube,
                delegar: !v.delegado,
            });
            button(p, f, kind, tr!("Delegar ao auxiliar"), delegar, None);
        });
        if v.delegado {
            label(
                p,
                f,
                tr!("O auxiliar planeja a semana: recuperação depois do jogo, bolas paradas na véspera e carga leve com o elenco cansado. Mudar um dia retoma o treino."),
            );
        }
        overline(p, f, tr!("Plano por dia (dia de jogo é fixo)"));
        for (d, nome_dia) in dias().iter().enumerate() {
            let jogo = v
                .semana
                .iter()
                .any(|(data, _, j)| *j && data.weekday() as usize == d);
            p.spawn(row(6)).with_children(|p| {
                p.spawn(Node {
                    width: px(44),
                    ..default()
                })
                .with_children(|p| ui::txt(p, &f.bold, 14.0, ui::TEXT(), *nome_dia));
                for (a, nome) in atividades() {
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
                    ui::txt(p, &f.bold, 13.0, ui::WARN(), tr!("jogo nesta semana"));
                }
            });
        }
    });
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("Efeito previsto para o próximo jogo"));
        let prev = &v.previsao;
        let quando = prev
            .proximo_jogo
            .map_or(tr!("sem jogo marcado").to_owned(), |d| {
                format!("{:02}/{:02}", d.day(), d.month())
            });
        body(
            p,
            f,
            trf!(
                "Condição média hoje {}%, prevista no jogo ({}) {}%.",
                prev.condicao_atual,
                quando,
                prev.condicao_prevista
            ),
        );
        let hoje = v
            .semana
            .first()
            .map(|(_, a, j)| {
                if *j {
                    tr!("dia de jogo")
                } else {
                    nome_atividade(*a)
                }
            })
            .unwrap_or_default();
        label(p, f, trf!("Hoje: {}.", hoje));
        for a in &prev.avisos {
            ui::txt(p, &f.bold, 14.0, ui::WARN(), format!("⚠ {}", aviso(*a)));
        }
    });
    base(p, g, f, v.clube);
    amistosos(p, g, f);
    torneio(p, g, f);
}

/// Story 19.2: a peneira aberta. Cada candidato mostra só a faixa de
/// potencial (CPE); marcar e aprovar em dois cliques.
fn peneira(p: P, g: &Game, f: &Fonts) {
    use uaifoot_core::living_world::peneira as pn;
    use uaifoot_core::mercado::PedidoMercado;
    let Some(c) = &g.career else { return };
    let w = &c.session.sim_state().world;
    let Some(pen) = &w.mercado.peneira else {
        return;
    };
    let na_fila = uaifoot_core::mercado::pedidos::na_fila(w)
        .any(|q| matches!(q, PedidoMercado::Peneira { .. }));
    let vagas = pn::vagas(w, pen.clube);
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, trf!("Peneira da base ({})", pen.candidatos.len()));
        if na_fila {
            label(p, f, tr!("Decisão enviada: vale no próximo dia."));
            return;
        }
        label(
            p,
            f,
            trf!("Marque quem entra nos juniores ({} vaga(s) no teto da academia). Sem decisão no prazo, entram os de maior potencial.", vagas),
        );
        for (i, cand) in pen.candidatos.iter().enumerate() {
            let i = i as u8;
            let j = &cand.jogador;
            let pais = w
                .selecoes
                .get(j.pais)
                .ok()
                .and_then(|n| w.nomes.get(n.nome).ok())
                .unwrap_or("?");
            let pot = match w.regras_jogadores.faixa_potencial(j.potencial) {
                uaifoot_core::rules::PotentialBand::MuitoAlto => tr!("Muito alto"),
                uaifoot_core::rules::PotentialBand::Alto => tr!("Alto"),
                uaifoot_core::rules::PotentialBand::Medio => tr!("Médio"),
            };
            let pos = j
                .posicoes
                .keys()
                .next()
                .map_or(String::new(), |p| format!("{p:?}").to_uppercase());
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
                .with_children(|p| ui::txt(p, &f.bold, 14.0, ui::TEXT(), cand.nome.clone()));
                let cols = [
                    (pos, 50.0),
                    (trf!("{} anos", j.idade_em(w.data)), 70.0),
                    (trf!("força {}", financas::forca(w, j)), 80.0),
                    (pais.to_owned(), 100.0),
                    (trf!("potencial {}", pot), 140.0),
                ];
                for (t, wd) in cols {
                    p.spawn(Node {
                        width: px(wd),
                        ..default()
                    })
                    .with_children(|p| ui::txt(p, &f.regular, 14.0, ui::MUTED(), t));
                }
                let marcado = g.peneira.contains(&i);
                let (kind, t) = if marcado {
                    (Kind::ChipOn, tr!("Aprovado"))
                } else {
                    (Kind::Chip, tr!("Aprovar"))
                };
                button(p, f, kind, t, Action::PeneiraMarcar(i), None);
            });
        }
        p.spawn(row(8)).with_children(|p| {
            let mut escolhidos: Vec<u8> = g
                .peneira
                .iter()
                .copied()
                .filter(|&i| usize::from(i) < pen.candidatos.len())
                .collect();
            escolhidos.sort_unstable();
            if escolhidos.len() > vagas {
                label(p, f, tr!("Acima do teto da academia."));
            } else {
                let t = trf!("Confirmar {} aprovado(s)", escolhidos.len());
                let act = Action::Mercado(PedidoMercado::Peneira { escolhidos });
                button(p, f, Kind::Primary, &t, act, None);
            }
            let act = Action::Mercado(PedidoMercado::Peneira {
                escolhidos: Vec::new(),
            });
            button(p, f, Kind::Ghost, tr!("Dispensar todos"), act, None);
        });
    });
}

/// A base sub-21: juniores e o botão Promover (story 10.5).
fn base(p: P, g: &Game, f: &Fonts, clube: uaifoot_core::ClubId) {
    peneira(p, g, f);
    let Some(c) = &g.career else { return };
    let world = &c.session.sim_state().world;
    let pendentes = uaifoot_core::promocoes_pendentes(world);
    let youth = c.squad().shown().map(|s| s.youth).unwrap_or_default();
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, trf!("Elenco sub-21 ({})", youth.len()));
        label(
            p,
            f,
            tr!("Promover sobe o júnior ao profissional antes dos jogos do próximo dia."),
        );
        for j in youth {
            let id = uaifoot_core::PlayerId(j.id);
            let pot = match j.potential_band {
                Some(PotentialBandDto::MuitoAlto) => tr!("Muito alto"),
                Some(PotentialBandDto::Alto) => tr!("Alto"),
                _ => tr!("Médio"),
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
                .with_children(|p| ui::txt(p, &f.bold, 14.0, ui::TEXT(), j.name.clone()));
                let cols = [
                    (crate::i18n::td(&j.pos).to_owned(), 50.0),
                    (trf!("{} anos", j.age), 70.0),
                    (trf!("força {}", j.overall), 80.0),
                    (pot.to_owned(), 90.0),
                ];
                for (t, w) in cols {
                    p.spawn(Node {
                        width: px(w),
                        ..default()
                    })
                    .with_children(|p| ui::txt(p, &f.regular, 14.0, ui::MUTED(), t));
                }
                if pendentes.contains(&id) {
                    ui::txt(p, &f.bold, 13.0, ui::ACCENT(), "promovido");
                } else {
                    let act = Action::Clube(PedidoClube::PromoverJunior { clube, jogador: id });
                    button(p, f, Kind::Secondary, tr!("Promover"), act, None);
                }
            });
        }
    });
}

/// FR-60: o torneio amistoso do clube (tabela, jogos e campeão) ou, sem um em
/// andamento, a criação em um clique: convidados que aceitam e a primeira data
/// que serve a todos.
fn torneio(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let w = &c.session.sim_state().world;
    let atual = uaifoot_engine::views::torneio_view(w);
    let dd = |d: uaifoot_core::Date| format!("{:02}/{:02}", d.day(), d.month());
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("Torneio amistoso"));
        if let Some(t) = &atual {
            let formula = if t.mata_mata {
                "mata-mata"
            } else {
                tr!("pontos corridos")
            };
            ui::txt(p, &f.bold, 14.0, ui::TEXT(), format!("{} · {formula}", t.nome));
            if let Some(campeao) = &t.campeao {
                ui::txt(p, &f.bold, 14.0, ui::ACCENT(), trf!("Campeão: {}", campeao));
            }
            if !t.mata_mata {
                for (i, (_, nome, pts, j, saldo)) in t.tabela.iter().enumerate() {
                    label(p, f, trf!("{}. {} · {} pts · {} J · saldo {}", i + 1, nome, pts, j, saldo));
                }
            }
            for j in &t.jogos {
                let placar = j
                    .placar
                    .map_or("×".to_owned(), |[a, b]| format!("{a} × {b}"));
                label(
                    p,
                    f,
                    format!("{} · {} {placar} {}", dd(j.data), j.mandante, j.visitante),
                );
            }
        }
        if atual.as_ref().is_some_and(|t| t.campeao.is_none()) {
            return;
        }
        label(
            p,
            f,
            tr!("Na pré-temporada: a sede é o seu estádio, os jogos rendem bilheteria e o campeão ganha moral."),
        );
        p.spawn(row(6)).with_children(|p| {
            for (n, mata_mata, nome) in [
                (4, false, tr!("Quadrangular (pontos corridos)")),
                (4, true, tr!("Quadrangular (mata-mata)")),
                (3, false, tr!("Triangular")),
            ] {
                match uaifoot_engine::views::proposta_torneio(c.session.sim_state(), n, mata_mata) {
                    Some(pedido) => {
                        let inicio = match &pedido {
                            PedidoClube::CriarTorneio { inicio, .. } => dd(*inicio),
                            _ => String::new(),
                        };
                        let t = format!("{nome} · {inicio}");
                        button(p, f, Kind::Chip, &t, Action::Clube(pedido), None);
                    }
                    None => label(p, f, trf!("{}: sem data ou convidados", nome)),
                }
            }
        });
    });
}

/// Amistosos (story 10.6): os marcados com Cancelar e sugestões de data livre
/// contra clubes da mesma divisão.
fn amistosos(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let Some(v) = uaifoot_engine::views::amistosos_view(c.session.sim_state()) else {
        return;
    };
    let dd = |d: uaifoot_core::Date| format!("{:02}/{:02}", d.day(), d.month());
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("Amistosos"));
        for m in &v.marcados {
            p.spawn(Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                ..row(8)
            })
            .with_children(|p| {
                let mando = if m.em_casa { tr!("Casa") } else { tr!("Fora") };
                p.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                })
                .with_children(|p| {
                    let t = trf!("{} · {} vs {}", dd(m.data), mando, m.adversario);
                    ui::txt(p, &f.bold, 14.0, ui::TEXT(), t);
                });
                let act = Action::Clube(PedidoClube::CancelarAmistoso {
                    clube: v.clube,
                    partida: m.partida,
                });
                button(p, f, Kind::Ghost, tr!("Cancelar"), act, None);
            });
        }
        // item 28: o pedido fica na fila e vira partida ao avançar o dia
        for (d, em_casa, adversario) in &v.na_fila {
            let mando = if *em_casa { tr!("Casa") } else { tr!("Fora") };
            label(
                p,
                f,
                trf!(
                    "{} · {} vs {} (confirma ao avançar o dia)",
                    dd(*d),
                    mando,
                    adversario
                ),
            );
        }
        marcar_amistoso(p, g, f, &v);
    });
}

/// Datas livres por página e adversários à vista na tela 10b.
const DATAS_POR_PAGINA: usize = 4;
const RIVAIS_A_VISTA: usize = 8;

/// Story 10.6 (tela 10b): data (entre as livres, com ‹ ›), mando (Casa ou
/// Fora) e adversário (os primeiros da lista do motor, por divisão e
/// região); o resumo e "Marcar amistoso" mandam o pedido com os três. Já vem
/// escolhido o primeiro de cada, então um clique marca.
fn marcar_amistoso(p: P, g: &Game, f: &Fonts, v: &uaifoot_engine::views::AmistososView) {
    use crate::fu3::Acao;
    let fu = &g.fu3;
    let dd = |d: uaifoot_core::Date| {
        format!(
            "{} {:02}/{:02}",
            super::avanco::weekday(d, true),
            d.day(),
            d.month()
        )
    };
    ui::txt(p, &f.bold, 15.0, ui::TEXT(), tr!("Marcar amistoso"));
    if v.datas_livres.is_empty() || v.adversarios.is_empty() {
        label(p, f, tr!("Sem data livre nos próximos 60 dias."));
        return;
    }
    let paginas = v.datas_livres.len().div_ceil(DATAS_POR_PAGINA);
    let pagina = fu.am_pagina.min(paginas - 1);
    let data = fu
        .am_data
        .filter(|d| v.datas_livres.contains(d))
        .unwrap_or(v.datas_livres[0]);
    let rival = fu
        .am_rival
        .and_then(|r| v.adversarios.iter().find(|a| a.0.0 == r))
        .unwrap_or(&v.adversarios[0]);
    let linha = |p: P, rotulo: &str, corpo: &dyn Fn(P)| {
        p.spawn(Node {
            align_items: AlignItems::Center,
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(6),
            ..row(6)
        })
        .with_children(|p| {
            p.spawn(Node {
                width: px(90),
                ..default()
            })
            .with_children(|p| label(p, f, rotulo));
            corpo(p);
        });
    };
    let kind = |on: bool| if on { Kind::ChipOn } else { Kind::Chip };
    linha(p, tr!("Data"), &|p| {
        if pagina > 0 {
            button(p, f, Kind::Chip, "‹", Action::Fu3(Acao::AmPagina(-1)), None);
        }
        for d in v
            .datas_livres
            .iter()
            .skip(pagina * DATAS_POR_PAGINA)
            .take(DATAS_POR_PAGINA)
        {
            let a = Action::Fu3(Acao::AmData(*d));
            button(p, f, kind(*d == data), &dd(*d), a, None);
        }
        if pagina + 1 < paginas {
            button(p, f, Kind::Chip, "›", Action::Fu3(Acao::AmPagina(1)), None);
        }
    });
    linha(p, tr!("Mando"), &|p| {
        ui::segmented(
            p,
            f,
            &[
                (tr!("Casa"), Action::Fu3(Acao::AmFora(false)), !fu.am_fora),
                (tr!("Fora"), Action::Fu3(Acao::AmFora(true)), fu.am_fora),
            ],
        );
    });
    linha(p, tr!("Adversário"), &|p| {
        for a in v.adversarios.iter().take(RIVAIS_A_VISTA) {
            let t = trf!("{} · {}ª div.", a.1, a.2);
            let act = Action::Fu3(Acao::AmRival(a.0.0));
            button(p, f, kind(a.0 == rival.0), &t, act, None);
        }
    });
    p.spawn(Node {
        width: Val::Percent(100.0),
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        ..row(8)
    })
    .with_children(|p| {
        let mando = if fu.am_fora { tr!("Fora") } else { tr!("Casa") };
        label(p, f, trf!("{} · {} vs {}", dd(data), mando, rival.1));
        let act = Action::Clube(PedidoClube::MarcarAmistoso {
            clube: v.clube,
            adversario: rival.0,
            data,
            em_casa: !fu.am_fora,
        });
        button(p, f, Kind::Primary, tr!("Marcar amistoso"), act, None);
    });
}

fn categoria(c: financas::Categoria) -> &'static str {
    use financas::Categoria as C;
    match c {
        C::Bilheteria => tr!("Bilheteria"),
        C::Tv => tr!("Cota de TV"),
        C::Premiacao => tr!("Premiação"),
        C::Vendas => tr!("Venda de atletas"),
        C::Emprestimo => tr!("Empréstimo"),
        C::Folha => tr!("Folha salarial"),
        C::Bicho => tr!("Bicho"),
        C::Manutencao => tr!("Manutenção do estádio"),
        C::Juros => tr!("Juros"),
        C::Amortizacao => tr!("Parcela de empréstimo"),
        C::Compras => tr!("Compra de atletas"),
        C::Luvas => tr!("Luvas"),
        C::Multas => tr!("Multas de atletas"),
        C::Obras => tr!("Obras"),
        C::Aluguel => tr!("Aluguel do estádio"),
        C::Patrocinio => tr!("Patrocínio"),
    }
}

fn meses() -> [&'static str; 12] {
    [
        tr!("Jan"),
        tr!("Fev"),
        tr!("Mar"),
        tr!("Abr"),
        tr!("Mai"),
        tr!("Jun"),
        tr!("Jul"),
        tr!("Ago"),
        tr!("Set"),
        tr!("Out"),
        tr!("Nov"),
        tr!("Dez"),
    ]
}

fn valor(p: P, f: &Fonts, v: i64) {
    let cor = if v < 0 { ui::DANGER() } else { ui::ACCENT() };
    ui::txt(p, &f.mono, 14.0, cor, ui::money(v));
}

/// Uma linha rótulo à esquerda e valor à direita.
fn linha(p: P, f: &Fonts, rotulo: String, v: i64) {
    p.spawn(Node {
        width: Val::Percent(100.0),
        justify_content: JustifyContent::SpaceBetween,
        ..row(8)
    })
    .with_children(|p| {
        ui::txt(p, &f.regular, 14.0, ui::TEXT(), rotulo);
        valor(p, f, v);
    });
}

/// Finanças (story 10.7): caixa, folha, o mês corrente e os meses fechados.
pub fn finance(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    title_mono(p, f, tr!("Finanças"));
    let Some(v) = uaifoot_engine::views::financas_view(&c.session.sim_state().world) else {
        label(p, f, tr!("Sem clube no momento."));
        return;
    };
    p.spawn(row(12)).with_children(|p| {
        for (t, x, cor) in [
            (tr!("Saldo§dinheiro"), v.caixa.0, ui::ACCENT()),
            (
                tr!("Receita (12 meses fechados)"),
                v.receita_anual.0,
                ui::INFO(),
            ),
            (tr!("Folha salarial/mês"), v.folha_mensal.0, ui::WARN()),
        ] {
            sized_card(p, card_node()).with_children(|p| {
                overline(p, f, t);
                let cor = if x < 0 { ui::DANGER() } else { cor };
                ui::txt(p, &f.mono, 24.0, cor, ui::money(x));
            });
        }
    });
    if v.meses_vermelho > 0 {
        let t = trf!(
            "Caixa no vermelho há {} mês(es): salários atrasados derrubam a moral e, \
             a partir do 3º, a diretoria vende atletas e veta contratações.",
            v.meses_vermelho
        );
        ui::txt(p, &f.bold, 14.0, ui::DANGER(), t);
    }
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("Orçamento da diretoria"));
        linha(p, f, tr!("Verba para reforços").to_owned(), v.orcamento.0);
        linha(
            p,
            f,
            tr!("Teto da folha mensal").to_owned(),
            v.teto_salarial.0,
        );
        overline(p, f, tr!("Empréstimo bancário"));
        match v.emprestimo {
            Some(e) => {
                linha(p, f, tr!("Saldo devedor").to_owned(), -e.saldo.0);
                linha(p, f, tr!("Parcela mensal").to_owned(), -e.parcela.0);
                let act = Action::Clube(PedidoClube::QuitarEmprestimo { clube: v.clube });
                button(p, f, Kind::Secondary, tr!("Quitar"), act, None);
            }
            None => {
                label(
                    p,
                    f,
                    trf!(
                        "Teto do banco: {}. Juros de 24% em 12 parcelas.",
                        ui::money(v.teto_emprestimo.0)
                    ),
                );
                p.spawn(row(6)).with_children(|p| {
                    for parte in [4, 2, 1] {
                        let valor = uaifoot_core::Money(v.teto_emprestimo.0 / parte);
                        // tela 72: confirma antes de pegar
                        let act = Action::Confirmar(Some(super::Confirmar::Emprestimo {
                            valor: valor.0,
                        }));
                        let t = trf!("Pedir {}", ui::money(valor.0));
                        button(p, f, Kind::Chip, &t, act, None);
                    }
                });
            }
        }
    });
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("Mês corrente"));
        if v.mes.is_empty() {
            label(p, f, tr!("Nenhum lançamento ainda."));
        }
        for (cat, x) in &v.mes {
            linha(p, f, categoria(*cat).to_owned(), x.0);
        }
    });
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("Relatórios mensais"));
        if v.historico.is_empty() {
            label(p, f, tr!("O primeiro fecha no dia 1."));
        }
        for r in &v.historico {
            let mes = meses()[usize::from(r.mes.clamp(1, 12) - 1)];
            let t = trf!("{}/{} · caixa {}", mes, r.ano, ui::money(r.caixa_final.0));
            linha(p, f, t, r.saldo().0);
        }
    });
}

// ================================================================ Meu clube (épico 12)

/// IDs de `Game::expanded` das confirmações da tela.
const CONFIRMA_OBRA: u32 = 9_000;
/// Liga os botões de preço à competição do próximo jogo.
const PRECO_DA_COMPETICAO: u32 = 9_200;

fn nome_setor(s: SetorEstadio) -> &'static str {
    match s {
        SetorEstadio::Arquibancada => tr!("Arquibancada"),
        SetorEstadio::Cadeiras => tr!("Cadeiras"),
        SetorEstadio::Camarotes => tr!("Camarotes"),
        SetorEstadio::Visitante => tr!("Visitante"),
    }
}

fn nome_obra(t: TipoObra) -> &'static str {
    match t {
        TipoObra::AmpliacaoArquibancada => tr!("Ampliar arquibancada"),
        TipoObra::AmpliacaoCadeiras => tr!("Ampliar cadeiras"),
        TipoObra::Camarotes => tr!("Novos camarotes"),
        TipoObra::Cobertura => tr!("Cobertura"),
        TipoObra::Gramado => tr!("Reforma do gramado"),
        TipoObra::Iluminacao => tr!("Iluminação"),
        TipoObra::Ct => tr!("Centro de treinamento"),
        TipoObra::Base => tr!("Categoria de base"),
    }
}

pub fn nome_cota(c: Cota) -> &'static str {
    match c {
        Cota::Master => tr!("Master"),
        Cota::Material => tr!("Material esportivo"),
        Cota::Secundaria => tr!("Secundária"),
        Cota::NamingRights => tr!("Naming rights"),
    }
}

pub(super) fn dd(d: uaifoot_core::Date) -> String {
    format!("{:02}/{:02}/{}", d.day(), d.month(), d.year())
}

fn pct(bps: u32) -> String {
    format!("{}%", bps / 100)
}

/// Uma linha com colunas de largura fixa e botões no fim.
fn linha_cols(p: P, f: &Fonts, cols: &[(String, f32)], botoes: impl FnOnce(P)) {
    p.spawn(Node {
        width: Val::Percent(100.0),
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        ..row(8)
    })
    .with_children(|p| {
        for (i, (t, w)) in cols.iter().enumerate() {
            p.spawn(Node {
                width: px(*w),
                ..default()
            })
            .with_children(|p| {
                let (fonte, cor) = if i == 0 {
                    (&f.bold, ui::TEXT())
                } else {
                    (&f.regular, ui::MUTED())
                };
                ui::txt(p, fonte, 14.0, cor, t.clone());
            });
        }
        botoes(p);
    });
}

/// Story 12.5: estádio, obras, patrocínios, diretoria e troféus.
pub fn my_club(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let state = c.session.sim_state();
    let world = &state.world;
    title_mono(p, f, tr!("Meu clube"));
    let Some(v) = uaifoot_engine::views::meu_clube_view(world, state.opcoes_fixas.seed) else {
        label(p, f, tr!("Sem clube no momento."));
        return;
    };
    p.spawn(row(12)).with_children(|p| {
        let lotacao = pct(v.publico.lotacao_bps());
        let cards = [
            (
                tr!("Público projetado"),
                format!("{} ({lotacao})", v.publico.total()),
                ui::INFO(),
            ),
            (
                tr!("Renda por jogo"),
                ui::money(v.publico.renda.0),
                ui::ACCENT(),
            ),
            (
                tr!("Gramado"),
                format!("{}/100", v.gramado),
                gramado_cor(v.gramado),
            ),
            (
                tr!("Fator casa"),
                format!("+{}%", ui::decimal(v.fator_casa_bps - 10_000, 2, 1)),
                ui::WARN(),
            ),
        ];
        for (t, x, cor) in cards {
            sized_card(p, card_node()).with_children(|p| {
                overline(p, f, t);
                ui::txt(p, &f.mono, 22.0, cor, x);
            });
        }
    });
    estadio(p, g, f, &v);
    obras(p, g, f, &v);
    patrocinios(p, f, world, &v);
    sponsor_offers(p, g, f);
    diretoria(p, c, f, &v);
}

fn gramado_cor(g: u8) -> Color {
    match g {
        0..=39 => ui::DANGER(),
        40..=69 => ui::WARN(),
        _ => ui::ACCENT(),
    }
}

fn estadio(p: P, g: &Game, f: &Fonts, v: &uaifoot_engine::views::MeuClubeView) {
    let Some(c) = &g.career else { return };
    let world = &c.session.sim_state().world;
    let competicao = world
        .partidas
        .iter()
        .filter(|(_, x)| x.mandante == v.clube && x.resultado.is_none() && x.data >= world.data)
        .min_by_key(|(id, x)| (x.data, *id))
        .and_then(|(_, x)| x.fase)
        .map(|k| k.competicao);
    let so_competicao = g.expanded == Some(PRECO_DA_COMPETICAO) && competicao.is_some();
    sized_card(p, card_node()).with_children(|p| {
        let contra = v
            .contra
            .as_ref()
            .map_or(tr!("um jogo de liga hoje").to_owned(), |c| trf!("o próximo jogo, contra {}", c));
        overline(p, f, trf!("{} · projeção para {}", v.estadio, contra));
        if let Some(k) = competicao {
            let nome = world
                .competicoes
                .get(k)
                .map_or_else(|_| tr!("competição").to_owned(), |x| x.def.nome.clone());
            let kind = if so_competicao { Kind::ChipOn } else { Kind::Chip };
            let t = trf!("Preços só para {}", nome);
            p.spawn(row(6)).with_children(|p| {
                button(p, f, kind, &t, Action::Expand(PRECO_DA_COMPETICAO), None);
            });
        }
        linha_cols(
            p,
            f,
            &[
                (tr!("Setor").into(), 120.0),
                (tr!("Lugares").into(), 120.0),
                (tr!("Ocupação").into(), 80.0),
                (tr!("Público").into(), 80.0),
                (tr!("Preço").into(), 90.0),
            ],
            |_| {},
        );
        for (i, s) in v.setores.iter().enumerate() {
            let ocup = if s.disponiveis == 0 {
                0
            } else {
                u64::from(s.publico) * 10_000 / u64::from(s.disponiveis)
            };
            let lugares = if s.disponiveis < s.lugares {
                trf!("{} de {}", s.disponiveis, s.lugares)
            } else {
                s.lugares.to_string()
            };
            linha_cols(
                p,
                f,
                &[
                    (nome_setor(s.setor).into(), 120.0),
                    (lugares, 120.0),
                    (pct(ocup as u32), 80.0),
                    (s.publico.to_string(), 80.0),
                    (ui::money(s.preco), 90.0),
                ],
                |p| {
                    let passo = (s.referencia / 10).max(100);
                    for (rotulo, delta) in [("−", -passo), ("+", passo)] {
                        let mut cfg = v.config.clone();
                        let mut precos: [i64; 4] =
                            std::array::from_fn(|j| v.setores.get(j).map_or(0, |x| x.preco));
                        precos[i] = (precos[i] + delta).max(0);
                        match (so_competicao, competicao) {
                            (true, Some(k)) => {
                                cfg.por_competicao.insert(k, precos);
                            }
                            _ => cfg.precos = Some(precos),
                        }
                        let act = Action::Clube(PedidoClube::DefinirEstadio {
                            clube: v.clube,
                            config: cfg,
                        });
                        button(p, f, Kind::Chip, rotulo, act, None);
                    }
                },
            );
        }
        label(
            p,
            f,
            trf!("Sócios-torcedores: {} (vêm sempre e pagam com desconto). Preço acima da referência afasta público e irrita a torcida.", v.publico.socios),
        );
        overline(p, f, tr!("Gramado e estrutura"));
        let mut fatos = vec![trf!("Gramado {}/100", v.gramado)];
        fatos.push(if v.iluminacao { tr!("com iluminação") } else { tr!("sem iluminação") }.into());
        fatos.push(if v.cobertura { "coberto" } else { tr!("sem cobertura") }.into());
        if v.altitude_m > 0 {
            fatos.push(trf!("altitude {} m", v.altitude_m));
        }
        body(p, f, fatos.join(" · "));
        if !v.cumpre_exigencias {
            ui::txt(
                p,
                &f.bold,
                14.0,
                ui::DANGER(),
                tr!("O estádio não cumpre as exigências da divisão (capacidade ou iluminação): jogos oficiais em estádio emprestado, sem fator casa e com renda menor."),
            );
        }
        p.spawn(row(6)).with_children(|p| {
            label(p, f, tr!("Manutenção:"));
            for (m, nome) in [
                (Manutencao::Baixa, tr!("Baixa")),
                (Manutencao::Normal, tr!("Normal")),
                (Manutencao::Alta, tr!("Alta")),
            ] {
                let kind = if v.config.manutencao == m { Kind::ChipOn } else { Kind::Chip };
                let cfg = ConfigEstadio {
                    manutencao: m,
                    ..v.config.clone()
                };
                let act = Action::Clube(PedidoClube::DefinirEstadio {
                    clube: v.clube,
                    config: cfg,
                });
                button(p, f, kind, nome, act, None);
            }
            let kind = if v.config.aluguel { Kind::ChipOn } else { Kind::Chip };
            let cfg = ConfigEstadio {
                aluguel: !v.config.aluguel,
                ..v.config.clone()
            };
            let act = Action::Clube(PedidoClube::DefinirEstadio {
                clube: v.clube,
                config: cfg,
            });
            button(p, f, kind, tr!("Alugar para shows"), act, None);
        });
    });
}

fn obras(p: P, g: &Game, f: &Fonts, v: &uaifoot_engine::views::MeuClubeView) {
    let Some(c) = &g.career else { return };
    let world = &c.session.sim_state().world;
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, trf!("Obras · CT nível {}/{} · base nível {}/{}", v.ct, v.nivel_max, v.base, v.nivel_max));
        for (i, o) in v.obras.iter().enumerate() {
            let id = CONFIRMA_OBRA + i as u32;
            let pedida = world.comandos_do_usuario.iter().any(|x| {
                matches!(x, uaifoot_engine::UserCommand::Clube(PedidoClube::IniciarObra { tipo, .. }) if *tipo == o.tipo)
            });
            linha_cols(
                p,
                f,
                &[
                    (nome_obra(o.tipo).into(), 200.0),
                    (ui::money(o.custo.0), 110.0),
                    (trf!("{} dias", o.dias), 80.0),
                ],
                |p| {
                    if let Some(fim) = o.fim {
                        ui::txt(p, &f.bold, 13.0, ui::INFO(), trf!("em obra até {}", dd(fim)));
                    } else if pedida {
                        ui::txt(p, &f.bold, 13.0, ui::ACCENT(), tr!("começa no próximo avanço"));
                    } else if let Some(m) = o.bloqueio {
                        ui::txt(p, &f.regular, 13.0, ui::MUTED(), m);
                    } else if g.expanded == Some(id) {
                        let act = Action::Clube(PedidoClube::IniciarObra {
                            clube: v.clube,
                            tipo: o.tipo,
                        });
                        let t = trf!("Confirmar: {} em {} dias", ui::money(o.custo.0), o.dias);
                        button(p, f, Kind::Primary, &t, act, None);
                        button(p, f, Kind::Ghost, tr!("Cancelar"), Action::Expand(id), None);
                    } else {
                        button(p, f, Kind::Secondary, tr!("Iniciar"), Action::Expand(id), None);
                    }
                },
            );
        }
    });
}

/// Itens 8 e 16 (16/12/2026): o mínimo que a meta pede, em texto claro:
/// "Série A: terminar entre os 6 primeiros · bônus R$ 3 mi".
pub fn texto_meta(m: &uaifoot_engine::views::MetaView) -> String {
    use uaifoot_core::gestao::patrocinio::TipoMeta as T;
    let pede = match (m.tipo, m.alvo) {
        (T::Posicao, n) => trf!("terminar entre os {} primeiros", n),
        (T::Titulo, _) => tr!("ser campeão").into(),
        (T::Fase, 2) => tr!("chegar à final").into(),
        (T::Fase, 4) => tr!("chegar à semifinal").into(),
        (T::Fase, 8) => tr!("chegar às quartas de final").into(),
        (T::Fase, 16) => tr!("chegar às oitavas de final").into(),
        (T::Fase, n) => trf!("ficar entre os {} melhores", n),
        (T::Acesso, _) => tr!("subir de divisão").into(),
        (T::NaoCair, _) => tr!("não cair").into(),
        (T::Vitorias, n) => trf!("vencer {} jogos", n),
        (T::MediaPublico, n) => trf!("ter média de {} mil torcedores em casa", n),
    };
    trf!(
        "{}: {} · bônus {}",
        m.competicao,
        pede,
        ui::money(m.bonus.0)
    )
}

/// As metas dos termos, uma linha por competição.
fn metas(p: P, f: &Fonts, w: &uaifoot_core::World, clube: uaifoot_core::ClubId, t: &Termos) {
    for m in uaifoot_engine::views::metas_view(w, clube, t) {
        label(p, f, trf!("Mínimo para o bônus · {}", texto_meta(&m)));
    }
}

/// Decisão de 16/12/2026 (item 8), prancha 04b/104b/204b: as ofertas de
/// patrocínio abertas do clube do usuário, um cartão por cota, cada oferta
/// com Recusar, Contrapropor e Aceitar. O pedido leva a marca da oferta
/// escolhida, não só a melhor. Na Caixa e no Meu clube.
pub fn sponsor_offers(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let w = &c.session.sim_state().world;
    let Some(clube) = uaifoot_core::gestao::clube_do_usuario(w) else {
        return;
    };
    let ofertas = uaifoot_engine::views::inbox::inbox_view(w).patrocinios;
    for cota in Cota::ALL {
        let da_cota: Vec<_> = ofertas.iter().filter(|o| o.termos.cota == cota).collect();
        let Some(prazo) = da_cota.first().map(|o| o.prazo) else {
            continue;
        };
        sized_card(p, card_node()).with_children(|p| {
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                ..row(10)
            })
            .with_children(|p| {
                p.spawn(Node {
                    align_items: AlignItems::Center,
                    ..row(10)
                })
                .with_children(|p| {
                    let cota_txt = trf!("Patrocínio {}", nome_cota(cota)).to_uppercase();
                    super::pill(p, f, cota_txt, ui::WARN());
                    label(
                        p,
                        f,
                        trf!("{} ofertas para a mesma cota · escolha uma", da_cota.len()),
                    );
                });
                let faltam = prazo.days_since(w.data).max(0);
                label(
                    p,
                    f,
                    trf!("Responder até {} · faltam {} dias", dd(prazo), faltam),
                );
            });
            for o in &da_cota {
                oferta(p, f, w, clube, o);
            }
            label(
                p,
                f,
                trf!(
                    "Aceitar uma oferta fecha a cota: as outras saem da Caixa. Recusar tira só aquela marca, que não volta nesta temporada. Sem resposta até {}, a diretoria assina a melhor da cota.",
                    dd(prazo)
                ),
            );
        });
    }
}

/// O quadrado com as iniciais da marca (prancha 04b), numa cor fixa por marca.
fn selo_marca(p: P, f: &Fonts, nome: &str, marca: u16) {
    const CORES: [&str; 6] = ui::BRAND_COLORS;
    let cor = ui::hex(CORES[usize::from(marca) % CORES.len()]);
    p.spawn((
        Node {
            width: px(40),
            height: px(40),
            border_radius: BorderRadius::all(px(6)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(cor),
    ))
    .with_children(|p| ui::txt(p, &f.bold, 15.0, ui::ink_on(cor), ui::initials(nome, 2)));
}

/// Uma oferta da cota: marca, termos, valor e as três respostas.
pub(super) fn oferta(
    p: P,
    f: &Fonts,
    w: &uaifoot_core::World,
    clube: uaifoot_core::ClubId,
    o: &uaifoot_engine::views::inbox::PatrocinioPendenteView,
) {
    let t = &o.termos;
    let borda = if o.melhor_da_cota {
        ui::ACCENT()
    } else {
        ui::BORDER()
    };
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
            padding: UiRect::all(px(12)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BorderColor::all(borda),
    ))
    .with_children(|p| {
        p.spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Start,
            ..row(10)
        })
        .with_children(|p| {
            p.spawn(Node {
                align_items: AlignItems::Center,
                ..row(10)
            })
            .with_children(|p| {
                selo_marca(p, f, &o.marca, t.marca);
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    ..default()
                })
                .with_children(|p| {
                    p.spawn(Node {
                        align_items: AlignItems::Center,
                        ..row(8)
                    })
                    .with_children(|p| {
                        ui::txt(p, &f.bold, 15.0, ui::TEXT(), o.marca.clone());
                        if o.melhor_da_cota {
                            super::pill(p, f, tr!("melhor da cota"), ui::ACCENT());
                        }
                    });
                    label(
                        p,
                        f,
                        trf!("{} meses · bônus {}", t.meses, ui::money(t.bonus.0)),
                    );
                });
            });
            p.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::End,
                ..default()
            })
            .with_children(|p| {
                let cor = if o.melhor_da_cota {
                    ui::ACCENT()
                } else {
                    ui::TEXT()
                };
                ui::txt(p, &f.bold, 15.0, cor, trf!("{}/mês", ui::money(t.mensal.0)));
                let total = uaifoot_core::gestao::patrocinio::valor_total(t);
                label(p, f, trf!("{} no total", ui::money(total)));
            });
        });
        metas(p, f, w, clube, t);
        if o.na_fila {
            ui::txt(
                p,
                &f.bold,
                13.0,
                ui::ACCENT(),
                tr!("Na fila: vale no próximo dia"),
            );
            return;
        }
        let responder = |resposta| {
            Action::Clube(PedidoClube::ResponderPatrocinio {
                clube,
                cota: t.cota,
                marca: t.marca,
                resposta,
            })
        };
        p.spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..row(8)
        })
        .with_children(|p| {
            // tela 73: recusar pede confirmação
            let ask = Action::Confirmar(Some(super::Confirmar::RecusarPatrocinio {
                cota: t.cota,
                marca: t.marca,
            }));
            button(p, f, Kind::Danger, tr!("Recusar"), ask, None);
            p.spawn(row(8)).with_children(|p| {
                // contrapropor: 10% a mais no fixo, mesma duração
                let neg = RespostaPatrocinio::Negociar {
                    mensal: uaifoot_core::Money(t.mensal.0 * 11 / 10),
                    meses: t.meses,
                };
                button(
                    p,
                    f,
                    Kind::Secondary,
                    tr!("Contrapropor"),
                    responder(neg),
                    None,
                );
                let kind = if o.melhor_da_cota {
                    Kind::Primary
                } else {
                    Kind::Secondary
                };
                button(
                    p,
                    f,
                    kind,
                    tr!("Aceitar"),
                    responder(RespostaPatrocinio::Aceitar),
                    None,
                );
            });
        });
    });
}

fn patrocinios(p: P, f: &Fonts, w: &uaifoot_core::World, v: &uaifoot_engine::views::MeuClubeView) {
    sized_card(p, card_node()).with_children(|p| {
        overline(p, f, tr!("Patrocínios"));
        if v.cotas.iter().all(|k| k.contrato.is_none()) {
            label(
                p,
                f,
                tr!("Nenhuma cota. As marcas fazem propostas no dia 1 de cada mês."),
            );
        }
        for k in &v.cotas {
            // as ofertas abertas vêm logo abaixo, por cota (`sponsor_offers`)
            let Some((meses, pago, falta)) = k.contrato else {
                continue;
            };
            let t = &k.termos;
            linha_cols(
                p,
                f,
                &[
                    (format!("{} · {}", nome_cota(k.cota), k.marca), 260.0),
                    (trf!("{}/mês", ui::money(t.mensal.0)), 130.0),
                    (trf!("{} meses", meses), 80.0),
                    (trf!("pago {}", ui::money(pago.0)), 140.0),
                    (trf!("a conquistar {}", ui::money(falta.0)), 170.0),
                ],
                |p| {
                    if k.pedido {
                        ui::txt(p, &f.bold, 13.0, ui::ACCENT(), tr!("rescisão na fila"));
                    } else {
                        // tela 73b: a confirmação com a multa e o saldo depois
                        let ask = Action::Confirmar(Some(super::Confirmar::RescindirPatrocinio {
                            cota: k.cota,
                        }));
                        button(p, f, Kind::Ghost, tr!("Rescindir"), ask, None);
                    }
                },
            );
            metas(p, f, w, v.clube, t);
            label(p, f, tr!("Rebaixamento encerra o contrato."));
        }
    });
}

fn diretoria(p: P, c: &crate::career::Career, f: &Fonts, v: &uaifoot_engine::views::MeuClubeView) {
    let w = &c.session.sim_state().world;
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(12)
    })
    .with_children(|p| {
        sized_card(p, card_node()).with_children(|p| {
            overline(p, f, tr!("Diretoria"));
            let perfil = match v.perfil {
                uaifoot_core::rules::BoardProfile::Paciente => tr!("Paciente"),
                uaifoot_core::rules::BoardProfile::Exigente => tr!("Exigente"),
                uaifoot_core::rules::BoardProfile::Politica => tr!("Política"),
            };
            body(p, f, trf!("Perfil: {}", perfil));
            if let Some((d, t)) = v.confianca {
                body(
                    p,
                    f,
                    trf!("Confiança da diretoria: {}% · da torcida: {}%", d, t),
                );
            }
            for k in v.cotas.iter().filter(|k| k.contrato.is_some()) {
                for m in uaifoot_engine::views::metas_view(w, v.clube, &k.termos) {
                    label(p, f, trf!("Meta {}: {}", k.marca, texto_meta(&m)));
                }
            }
        });
        sized_card(p, card_node()).with_children(|p| {
            overline(p, f, trf!("Galeria de troféus ({})", v.trofeus.len()));
            if v.trofeus.is_empty() {
                label(p, f, tr!("Nenhum título ainda."));
            }
            for (ano, nome, comp) in &v.trofeus {
                p.spawn(row(8)).with_children(|p| {
                    let kind = c.trophy_kind(comp.0);
                    ui::trophy(p, f, comp.0, kind, 28.0);
                    body(p, f, format!("{ano} · {nome}"));
                });
            }
        });
    });
}
