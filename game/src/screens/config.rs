//! Configurações e Sobre: os eventos que param o avanço, opções de jogo e de
//! save e a tela Sobre (com as threads do motor; no web, 1).

use super::*;
use crate::ui::{body, col, label, overline, row, txt};
use crate::{Action, Game};
use uaifoot_engine::{EventKind, EventPriority};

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
    use uaifoot_engine::{FORMAT_VERSION, formato_semver};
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
                // qualquer letra em vez de vazar pela borda no celular. A
                // coluna toma o resto da linha (`flex_grow` sobre base 0):
                // só com `min_width: 0` ela encolhia a zero e quebrava uma
                // letra por linha (14D)
                p.spawn((
                    Node {
                        min_width: px(0),
                        flex_basis: px(0),
                        flex_grow: 1.0,
                        ..default()
                    },
                    Text::new(v),
                    TextFont::from(f.bold.clone())
                        .with_font_size(FontSize::Px(14.0 * ui::font_pct() as f32 / 100.0)),
                    TextColor(ui::TEXT()),
                    TextLayout::new(
                        bevy::text::Justify::Right,
                        bevy::text::LineBreak::AnyCharacter,
                    ),
                ));
            });
        };
        kv(
            p,
            tr!("Versão do jogo"),
            format!("UaiFoot {}", env!("CARGO_PKG_VERSION")),
        );
        // a versao semantica do formato (1.0.0 no release) e o numero dele
        let semver = formato_semver(FORMAT_VERSION).unwrap_or("?");
        kv(
            p,
            tr!("Formato do save"),
            format!("{semver} ({FORMAT_VERSION})"),
        );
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
pub(super) fn settings(p: P, g: &Game, f: &Fonts) {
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
                // tela 83: os atalhos remapeaveis
                setting(
                    p,
                    f,
                    tr!("Atalhos do teclado"),
                    tr!("troque a tecla de cada tela e ação"),
                    |p| {
                        let a = Action::Go(crate::Screen::Atalhos);
                        ui::button(p, f, ui::Kind::Secondary, tr!("Trocar teclas"), a, None);
                    },
                );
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
                setting(
                    p,
                    f,
                    tr!("Sons da interface"),
                    tr!("cliques, avisos e mensagens"),
                    |p| {
                        let items = levels.map(|(ui_volume, n)| {
                            (n, Prefs { ui_volume, ..pr }, pr.ui_volume == ui_volume)
                        });
                        seg(p, items.into());
                    },
                );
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
