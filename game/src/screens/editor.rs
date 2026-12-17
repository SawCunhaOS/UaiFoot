//! Editor de packs (épico 15): packs instalados no topo, abas de clubes,
//! jogadores e competições, lista com busca à esquerda e o registro à direita.

use bevy::prelude::*;
use uaifoot_engine::{
    EntrySource, Familiarity, PackEditor, Pagina, Position, StageDef, Tiebreaker, Turnos, ZoneKind,
};

use super::{P, card_node, sized_card, title_mono};
use crate::editor::{Ed, Op, PAGE};
use crate::ui::{self, Fonts, Kind, body, button, col, label, overline, row, strong};
use crate::{Action, Game};

pub fn editor(p: P, g: &Game, f: &Fonts) {
    p.spawn(Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        padding: UiRect::all(px(if g.phone { 10 } else { 24 })),
        overflow: Overflow::scroll_y(),
        ..col(12)
    })
    .insert(super::Scrollable)
    .with_children(|p| {
        p.spawn(super::spaced(10)).with_children(|p| {
            p.spawn(row(12)).with_children(|p| {
                title_mono(p, f, tr!("Editor de packs"));
                // E24 (tela 32): o que se perde se sair sem exportar
                match g.editor.changes {
                    0 => {}
                    1 => super::pill(p, f, tr!("1 alteração não salva"), ui::WARN()),
                    n => super::pill(p, f, trf!("{} alterações não salvas", n), ui::WARN()),
                }
            });
            p.spawn(row(8)).with_children(|p| {
                if g.editor.ed.is_some() {
                    let x = Some((KeyCode::KeyX, "X"));
                    button(
                        p,
                        f,
                        Kind::Primary,
                        tr!("Exportar"),
                        Action::Ed(Ed::Export),
                        x,
                    );
                }
                let esc = Some((KeyCode::Escape, tr!("Esc")));
                button(
                    p,
                    f,
                    Kind::Ghost,
                    tr!("‹ Título"),
                    Action::Go(crate::Screen::Title),
                    esc,
                );
            });
        });
        packs(p, g, f);
        let Some(ed) = &g.editor.ed else {
            body(
                p,
                f,
                tr!("Escolha um pack para abrir. Os editados valem só para jogos novos."),
            );
            return;
        };
        status(p, f, ed);
        let tabs = [
            (0u8, trf!("Clubes ({})", ed.clubes("", 0, 0).total)),
            (1, trf!("Jogadores ({})", ed.jogadores("", 0, 0).total)),
            (2, trf!("Competições ({})", ed.competicoes("", 0, 0).total)),
        ];
        p.spawn(row(6)).with_children(|p| {
            let keys = [
                (KeyCode::Digit1, "1"),
                (KeyCode::Digit2, "2"),
                (KeyCode::Digit3, "3"),
            ];
            for ((t, n), key) in tabs.iter().zip(keys) {
                let kind = if g.editor.tab == *t {
                    Kind::ChipOn
                } else {
                    Kind::Chip
                };
                button(p, f, kind, n, Action::Ed(Ed::Tab(*t)), Some(key));
            }
        });
        // sem escolha, o detalhe mostra o primeiro da lista
        let mut first = None;
        p.spawn(Node {
            align_items: AlignItems::Start,
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(12),
            ..row(12)
        })
        .with_children(|p| {
            p.spawn(Node {
                width: px(420),
                max_width: Val::Percent(100.0),
                ..col(8)
            })
            .with_children(|p| list(p, g, f, ed, &mut first));
            sized_card(
                p,
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(420),
                    ..card_node()
                },
            )
            .with_children(|p| detail(p, g, f, ed, g.editor.sel.as_ref().or(first.as_ref())));
        });
    });
}

/// Nome curto de um pack instalado: o nome e o começo do hash.
pub fn pack_label(file: &str) -> String {
    if file.is_empty() {
        return tr!("Exemplo (embutido)").to_owned();
    }
    let stem = file.trim_end_matches(tr!(".uaipack"));
    stem.chars().take(36).collect()
}

fn packs(p: P, g: &Game, f: &Fonts) {
    let names: Vec<String> = g.editor.packs.iter().map(|n| pack_label(n)).collect();
    let items: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(i, n)| (i, n.as_str(), g.editor.open == Some(i)))
        .collect();
    p.spawn(row(10)).with_children(|p| {
        label(p, f, tr!("Packs instalados"));
        button(p, f, Kind::Chip, tr!("Importar"), Action::ImportSaves, None);
    });
    super::chips(p, f, &items, |i, _| Action::Ed(Ed::Open(i)));
    if !cfg!(target_arch = "wasm32") {
        brasfoot(p, g, f);
    }
}

/// Story 17.3: a base do Brasfoot (só lida) vira um pack instalado.
fn brasfoot(p: P, g: &Game, f: &Fonts) {
    let st = &g.editor;
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(8)
    })
    .with_children(|p| {
        label(p, f, tr!("Base do Brasfoot"));
        let focused = g.wizard.focus == Some(crate::Field::BfDir);
        let hint = crate::editor::bf_default_dir();
        let value = if st.bf_dir.is_empty() && !focused {
            hint.as_str()
        } else {
            st.bf_dir.as_str()
        };
        p.spawn(Node {
            width: px(340),
            max_width: Val::Percent(100.0),
            ..default()
        })
        .with_children(|p| super::input_box_act(p, f, value, focused, Action::Ed(Ed::BfFocus)));
        match &st.bf_job {
            Some(job) => {
                use std::sync::atomic::Ordering::Relaxed;
                let etapa = job.prog.etapa.load(Relaxed);
                let nome = match etapa {
                    0 => tr!("lendo a base"),
                    1 => tr!("montando o pack"),
                    _ => tr!("validando e instalando"),
                };
                label(
                    p,
                    f,
                    trf!(
                        "Importando… etapa {} de 3: {} · {} s",
                        etapa + 1,
                        nome,
                        job.shown
                    ),
                );
                // a barra anda por etapa (o importador não conta registros)
                p.spawn(Node {
                    width: px(160),
                    ..default()
                })
                .with_children(|p| ui::meter(p, (etapa + 1) * 33, ui::ACCENT()));
                if job.prog.cancelar.load(Relaxed) {
                    label(p, f, tr!("Cancelando…"));
                } else {
                    let esc = Some((KeyCode::Escape, tr!("Esc")));
                    let a = Action::Ed(Ed::BfCancel);
                    button(p, f, Kind::Secondary, tr!("Cancelar"), a, esc);
                }
            }
            None => {
                // story 17.3: os países por código (vazio = todos) e as imagens
                label(p, f, tr!("Países"));
                let focado = g.wizard.focus == Some(crate::Field::BfPaises);
                let paises = st.bf_paises();
                let valor = if paises.is_empty() && !focado {
                    tr!("todos")
                } else {
                    paises
                };
                p.spawn(Node {
                    width: px(120),
                    ..default()
                })
                .with_children(|p| {
                    let a = Action::Ed(Ed::BfPaisesFocus);
                    super::input_box_act(p, f, valor, focado, a);
                });
                let (kind, txt) = if st.bf_sem_imagens {
                    (Kind::Chip, tr!("Sem escudos e camisas"))
                } else {
                    (Kind::ChipOn, tr!("Com escudos e camisas"))
                };
                button(p, f, kind, txt, Action::Ed(Ed::BfImagens), None);
                let imp = Action::Ed(Ed::BfImport);
                let i = Some((KeyCode::KeyI, "I"));
                button(p, f, Kind::Secondary, tr!("Importar do Brasfoot"), imp, i);
            }
        }
    });
}

/// Válido ou o erro exato do `pack validate`, com ícone além da cor.
fn status(p: P, f: &Fonts, ed: &PackEditor) {
    p.spawn(row(8)).with_children(|p| {
        match ed.problema() {
            None => ui::txt(p, &f.bold, 15.0, ui::ACCENT(), tr!("Válido: pode exportar")),
            Some(e) => ui::txt(p, &f.bold, 15.0, ui::WARN(), trf!("Com erro: {}", e)),
        }
        label(p, f, ed.origem.clone());
    });
}

fn list(p: P, g: &Game, f: &Fonts, ed: &PackEditor, first: &mut Option<String>) {
    super::filter_box(p, g, f, tr!("Buscar por nome ou id"));
    let st = &g.editor;
    let tab = st.tab;
    let rows: Pagina<(String, String, String)> = {
        let page = |total: usize| st.page.min(total.saturating_sub(1) / PAGE) * PAGE;
        match tab {
            0 => {
                let total = ed.clubes(&g.filter, 0, 0).total;
                let pg = ed.clubes(&g.filter, page(total), PAGE);
                map(pg, |c| {
                    let uf = c.uf.unwrap_or_default();
                    (
                        c.id,
                        c.nome,
                        format!("{uf} · {}+{}", c.profissionais, c.juniores),
                    )
                })
            }
            1 => {
                let total = ed.jogadores(&g.filter, 0, 0).total;
                let pg = ed.jogadores(&g.filter, page(total), PAGE);
                map(pg, |j| {
                    let pos = j.posicao.map_or("—".into(), pos_name);
                    let jr = if j.junior { tr!(" · júnior") } else { "" };
                    (j.id, j.nome, format!("{pos} · {}{jr}", j.clube_nome))
                })
            }
            _ => {
                let total = ed.competicoes(&g.filter, 0, 0).total;
                let pg = ed.competicoes(&g.filter, page(total), PAGE);
                map(pg, |c| {
                    let info = trf!("{} clubes · {} fase(s)", c.participantes, c.fases);
                    (c.id, c.nome, info)
                })
            }
        }
    };
    first.clone_from(&rows.itens.first().map(|r| r.0.clone()));
    let start = st.page.min(rows.total.saturating_sub(1) / PAGE) * PAGE;
    p.spawn(super::spaced(8)).with_children(|p| {
        let last = (start + rows.itens.len()).min(rows.total);
        label(p, f, trf!("{}–{} de {}", start + 1, last, rows.total));
        p.spawn(row(6)).with_children(|p| {
            button(p, f, Kind::Chip, "◀", Action::Ed(Ed::Page(-1)), None);
            button(p, f, Kind::Chip, "▶", Action::Ed(Ed::Page(1)), None);
        });
    });
    sized_card(
        p,
        Node {
            padding: UiRect::all(px(6)),
            row_gap: px(0),
            ..card_node()
        },
    )
    .with_children(|p| {
        for (id, nome, info) in rows.itens {
            let on = st.sel.as_ref().or(first.as_ref()) == Some(&id);
            let bg = if on { ui::ELEVATED() } else { Color::NONE };
            p.spawn((
                Node {
                    padding: UiRect::axes(px(8), px(5)),
                    border_radius: BorderRadius::all(px(6)),
                    ..super::spaced(8)
                },
                BackgroundColor(bg),
                ui::BtnStyle {
                    idle: bg,
                    hover: ui::ELEVATED(),
                },
                bevy::picking::hover::Hovered::default(),
                Action::Ed(Ed::Pick(tab, id)),
            ))
            .with_children(|p| {
                strong(p, f, nome);
                label(p, f, info);
            });
        }
    });
}

fn map<T, U>(pg: Pagina<T>, f: impl Fn(T) -> U) -> Pagina<U> {
    Pagina {
        total: pg.total,
        itens: pg.itens.into_iter().map(f).collect(),
    }
}

fn detail(p: P, g: &Game, f: &Fonts, ed: &PackEditor, sel: Option<&String>) {
    let st = &g.editor;
    let Some(id) = sel else {
        body(p, f, tr!("Nada encontrado."));
        return;
    };
    match st.tab {
        0 => club_detail(p, g, f, ed, id),
        1 => player_detail(p, g, f, ed, id),
        _ => competition_detail(p, g, f, ed, id),
    }
}

pub fn pos_name(p: uaifoot_engine::Position) -> String {
    format!("{p:?}").to_uppercase()
}

/// Nome editável: clique para digitar, Enter aplica.
fn name_box(p: P, g: &Game, f: &Fonts, id: &str, nome: &str) {
    let st = &g.editor;
    let focused =
        g.wizard.focus == Some(crate::Field::EdName) && st.renaming.as_deref() == Some(id);
    let value = if focused { st.text.as_str() } else { nome };
    p.spawn(row(10)).with_children(|p| {
        p.spawn(Node {
            width: px(90),
            ..default()
        })
        .with_children(|p| label(p, f, tr!("Nome")));
        p.spawn(Node {
            flex_grow: 1.0,
            ..default()
        })
        .with_children(|p| {
            let act = Action::Ed(Ed::Rename(id.to_owned(), nome.to_owned()));
            super::input_box_act(p, f, value, focused, act);
        });
    });
}

/// `rótulo  ◀ valor ▶`: um passo para cada lado.
fn stepper(p: P, f: &Fonts, rotulo: &str, valor: String, act: impl Fn(i8) -> Action) {
    p.spawn(row(8)).with_children(|p| {
        p.spawn(Node {
            width: px(90),
            ..default()
        })
        .with_children(|p| label(p, f, rotulo.to_owned()));
        button(p, f, Kind::Chip, "◀", act(-1), None);
        p.spawn(Node {
            min_width: px(60),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|p| strong(p, f, valor));
        button(p, f, Kind::Chip, "▶", act(1), None);
    });
}

fn swatch(p: P, hex: &str) {
    p.spawn((
        Node {
            width: px(18),
            height: px(18),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(4)),
            ..default()
        },
        BackgroundColor(ui::hex(hex)),
        BorderColor::all(ui::BORDER()),
    ));
}

/// Profissionais por setor e o mínimo do pack: 3 GOL, 8 DEF, 7 MEI, 5 ATA.
fn setor(p: Position) -> usize {
    match p {
        Position::Gol => 0,
        Position::Zag | Position::Ld | Position::Le | Position::Ala => 1,
        Position::Vol | Position::Mc | Position::Mei => 2,
        _ => 3,
    }
}

fn natural(j: &uaifoot_engine::JogadorFonte) -> Option<Position> {
    j.posicoes
        .iter()
        .find(|&(_, &f)| f == Familiarity::Natural)
        .map(|(&p, _)| p)
}

fn club_detail(p: P, g: &Game, f: &Fonts, ed: &PackEditor, id: &str) {
    let Some(c) = ed.clube(id) else { return };
    let edit = |op: Op| Action::Ed(Ed::Edit(c.id.clone(), op));
    p.spawn(super::spaced(8)).with_children(|p| {
        overline(p, f, trf!("Clube · id {} (não muda)", c.id));
        button(
            p,
            f,
            Kind::Chip,
            tr!("+ Novo clube"),
            Action::Ed(Ed::NewClub),
            None,
        );
    });
    name_box(p, g, f, &c.id, &c.nome);
    imagens(p, f, ed, &c.id);
    let uf = c.estado.clone().unwrap_or("—".into());
    stepper(p, f, tr!("UF"), uf, |d| edit(Op::Uf(d)));
    for (primaria, rotulo, cor) in [
        (true, tr!("Cor 1"), &c.cores.primaria),
        (false, tr!("Cor 2"), &c.cores.secundaria),
    ] {
        p.spawn(row(8)).with_children(|p| {
            stepper(p, f, rotulo, cor.clone(), |d| edit(Op::Cor(primaria, d)));
            swatch(p, cor);
        });
    }
    p.spawn(row(8)).with_children(|p| {
        p.spawn(Node {
            width: px(90),
            ..default()
        })
        .with_children(|p| label(p, f, tr!("Uniformes")));
        for u in &c.uniformes {
            for cor in [&u.camisa, &u.calcao, &u.meiao] {
                swatch(p, cor);
            }
            label(p, f, "·");
        }
    });
    let estadio = ed
        .estadios()
        .into_iter()
        .find(|e| e.0 == c.estadio)
        .map_or(c.estadio.clone(), |e| e.1);
    stepper(p, f, tr!("Estádio"), estadio, |d| edit(Op::Estadio(d)));
    super::kv(p, f, tr!("Técnico"), c.tecnico.nome.clone());
    let mut n = [0usize; 4];
    for j in &c.profissionais {
        if let Some(pos) = natural(j) {
            n[setor(pos)] += 1;
        }
    }
    let minimo = [
        (tr!("GOL"), 3),
        (tr!("DEF"), 8),
        (tr!("MEI"), 7),
        (tr!("ATA"), 5),
    ];
    let falta = |tem: usize, min: usize| if tem < min { tr!(" (falta)") } else { "" };
    let partes: Vec<String> = minimo
        .iter()
        .zip(n)
        .map(|((s, min), tem)| format!("{s} {tem}/{min}{}", falta(tem, *min)))
        .collect();
    let pros = c.profissionais.len();
    let jrs = c.juniores.len();
    super::kv(
        p,
        f,
        tr!("Elenco"),
        trf!(
            "{}/23 profissionais{} · {} · {}/7 juniores{}",
            pros,
            falta(pros, 23),
            partes.join(" "),
            jrs,
            falta(jrs, 7)
        ),
    );
    p.spawn(row(6)).with_children(|p| {
        label(p, f, tr!("Novo jogador:"));
        for pos in [Position::Gol, Position::Zag, Position::Mc, Position::Ca] {
            let t = format!("+ {}", pos_name(pos));
            button(p, f, Kind::Chip, &t, edit(Op::NovoJogador(pos)), None);
        }
    });
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(2),
        ..row(6)
    })
    .with_children(|p| {
        for (j, jr) in c
            .profissionais
            .iter()
            .map(|j| (j, ""))
            .chain(c.juniores.iter().map(|j| (j, tr!(" (jr)"))))
        {
            let pos = natural(j).map_or("—".into(), pos_name);
            let t = format!("{} {}{jr}", pos, j.nome);
            super::browse::small_link(p, f, &t, Action::Ed(Ed::Pick(1, j.id.clone())));
        }
    });
}

/// Story 17.1: escudo, mini-escudo e camisas 1 a 3 do pack, cada um com a
/// prévia, "Trocar…" (um PNG) e "Remover". Sem PNG, o jogo desenha o escudo
/// e a camisa pelas cores.
fn imagens(p: P, f: &Fonts, ed: &PackEditor, clube: &str) {
    use uaifoot_engine::ImagemPack;
    overline(p, f, tr!("Escudo e camisas (PNG)"));
    let itens = [
        (ImagemPack::Escudo, tr!("Escudo").to_owned()),
        (ImagemPack::EscudoMini, tr!("Mini").to_owned()),
        (ImagemPack::Camisa(1), trf!("Camisa {}", 1)),
        (ImagemPack::Camisa(2), trf!("Camisa {}", 2)),
        (ImagemPack::Camisa(3), trf!("Camisa {}", 3)),
    ];
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(10),
        ..row(14)
    })
    .with_children(|p| {
        for (tipo, nome) in itens {
            let png = ed.imagem(clube, tipo);
            p.spawn(Node {
                align_items: AlignItems::Center,
                ..col(4)
            })
            .with_children(|p| {
                let previa = png.and_then(|b| f.imagens.previa(&tipo.caminho(clube), b));
                let caixa = Node {
                    width: px(48),
                    height: px(48),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                };
                match previa {
                    Some(img) => {
                        p.spawn((caixa, ImageNode::new(img)));
                    }
                    // sem PNG: a vaga vazia, tracejada pela borda fina
                    None => {
                        p.spawn((
                            Node {
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(6)),
                                ..caixa
                            },
                            BorderColor::all(ui::BORDER()),
                        ))
                        .with_children(|p| label(p, f, if png.is_some() { "…" } else { "—" }));
                    }
                }
                label(p, f, &nome);
                p.spawn(row(4)).with_children(|p| {
                    let trocar = Action::Ed(Ed::Imagem(clube.to_owned(), tipo, true));
                    button(p, f, Kind::Chip, tr!("Trocar…"), trocar, None);
                    if png.is_some() {
                        let tirar = Action::Ed(Ed::Imagem(clube.to_owned(), tipo, false));
                        button(p, f, Kind::Chip, tr!("Remover"), tirar, None);
                    }
                });
            });
        }
    });
}

fn player_detail(p: P, g: &Game, f: &Fonts, ed: &PackEditor, id: &str) {
    let Some((c, j, junior)) = ed.jogador(id) else {
        return;
    };
    let edit = |op: Op| Action::Ed(Ed::Edit(j.id.clone(), op));
    p.spawn(super::spaced(8)).with_children(|p| {
        overline(p, f, trf!("Jogador · id {} (não muda)", j.id));
        button(p, f, Kind::Warn, tr!("Remover"), edit(Op::Remover), None);
    });
    name_box(p, g, f, &j.id, &j.nome);
    let idade = ed.idade(j).map_or("—".into(), |i| i.to_string());
    stepper(p, f, tr!("Idade"), idade, |d| edit(Op::Idade(d)));
    stepper(p, f, tr!("Clube"), c.nome.clone(), |d| edit(Op::Clube(d)));
    p.spawn(row(8)).with_children(|p| {
        p.spawn(Node {
            width: px(90),
            ..default()
        })
        .with_children(|p| label(p, f, tr!("Categoria")));
        let t = if junior {
            tr!("Júnior")
        } else {
            tr!("Profissional")
        };
        button(p, f, Kind::Chip, t, edit(Op::Junior), None);
    });
    stepper(p, f, tr!("Potencial"), j.potencial.to_string(), |d| {
        edit(Op::Potencial(d))
    });
    label(
        p,
        f,
        tr!("Posições (clique: natural, adaptado, improvisado, nenhuma)"),
    );
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(6)
    })
    .with_children(|p| {
        for pos in Position::ALL {
            let fam = j.posicoes.get(&pos);
            let marca = match fam {
                Some(Familiarity::Natural) => " N",
                Some(Familiarity::Adaptado) => " A",
                Some(Familiarity::Improvisado) => " I",
                None => "",
            };
            let kind = if fam == Some(&Familiarity::Natural) {
                Kind::ChipOn
            } else {
                Kind::Chip
            };
            let t = format!("{}{marca}", pos_name(pos));
            button(p, f, kind, &t, edit(Op::Posicao(pos)), None);
        }
    });
    label(p, f, tr!("Atributos (1 a 99)"));
    let attrs = serde_json::to_value(j.atributos).unwrap_or_default();
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(4),
        ..row(16)
    })
    .with_children(|p| {
        // grupos na ordem da ficha; o JSON vem em ordem alfabetica
        for grupo in ["tecnicos", "fisicos", "mentais", "goleiro"] {
            let grupo = grupo.to_owned();
            for (campo, v) in attrs[&grupo].as_object().into_iter().flatten() {
                let nome = if grupo == "goleiro" && campo == "posicionamento" {
                    tr!("Posic. (goleiro)")
                } else {
                    super::attr_name(campo)
                };
                p.spawn(Node {
                    width: px(250),
                    ..row(4)
                })
                .with_children(|p| {
                    p.spawn(Node {
                        width: px(130),
                        ..default()
                    })
                    .with_children(|p| label(p, f, nome.to_owned()));
                    let a = |d: i8| edit(Op::Atributo(grupo.clone(), campo.clone(), d));
                    button(p, f, Kind::Chip, "−", a(-5), None);
                    p.spawn(Node {
                        width: px(30),
                        justify_content: JustifyContent::Center,
                        ..default()
                    })
                    .with_children(|p| strong(p, f, v.to_string()));
                    button(p, f, Kind::Chip, "+", a(5), None);
                });
            }
        }
    });
    label(p, f, tr!("Características (até 2)"));
    let ts: Vec<(String, String, bool)> = ed
        .caracteristicas()
        .into_iter()
        .map(|t| {
            let on = j.caracteristicas.iter().any(|x| x.0 == t);
            (t.clone(), super::trait_name(&t), on)
        })
        .collect();
    let items: Vec<_> = ts
        .iter()
        .map(|(t, n, on)| (t.clone(), n.as_str(), *on))
        .collect();
    super::chips(p, f, &items, |t, _| edit(Op::Caracteristica(t)));
}

fn competition_detail(p: P, g: &Game, f: &Fonts, ed: &PackEditor, id: &str) {
    let Some(c) = ed.competicao(id) else { return };
    let edit = |op: Op| Action::Ed(Ed::Edit(c.id.clone(), op));
    overline(p, f, trf!("Competição · id {} (não muda)", c.id));
    name_box(p, g, f, &c.id, &c.nome);
    let ate = c
        .valid_until
        .map_or(tr!("sem fim").into(), |a| a.to_string());
    super::kv(p, f, tr!("Vigência"), format!("{} a {ate}", c.valid_from));
    if let Some(r) = &c.renovacao {
        super::kv(p, f, tr!("Renovação"), entrada(r));
    }
    let nome = |id: &str| ed.clube(id).map_or(id.to_owned(), |c| c.nome.clone());
    label(
        p,
        f,
        trf!(
            "Participantes ({}) · clique para tirar",
            c.participantes.len()
        ),
    );
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(2),
        ..row(6)
    })
    .with_children(|p| {
        for id in &c.participantes {
            let t = format!("{} ×", nome(id));
            super::browse::small_link(p, f, &t, edit(Op::SemParticipante(id.clone())));
        }
    });
    let clubes = ed.clubes("", 0, usize::MAX).itens;
    if !clubes.is_empty() {
        let cand = &clubes[g.editor.cand % clubes.len()];
        p.spawn(row(8)).with_children(|p| {
            stepper(p, f, tr!("Adicionar"), cand.nome.clone(), |d| {
                Action::Ed(Ed::Cand(d))
            });
            let add = edit(Op::Participante(cand.id.clone()));
            button(p, f, Kind::Chip, tr!("+ Pôr"), add, None);
        });
    }
    for (i, fase) in c.fases.iter().enumerate() {
        let (tipo, liga) = match fase {
            StageDef::League(l) => (tr!("Pontos corridos"), Some(l)),
            StageDef::Groups(gr) => (tr!("Grupos"), Some(&gr.liga)),
            StageDef::Knockout(_) => (tr!("Mata-mata"), None),
            StageDef::Playoff(_) => (tr!("Playoff"), None),
            StageDef::Final(_) => (tr!("Final"), None),
        };
        overline(
            p,
            f,
            trf!("Fase {} · {} · {} clubes", i + 1, tipo, fase.clubes()),
        );
        match fase.entrada() {
            EntrySource::Fixed(n) => {
                stepper(p, f, tr!("Vagas"), n.to_string(), |d| edit(Op::Vagas(i, d)));
            }
            outra => super::kv(p, f, tr!("Entrada"), entrada(outra)),
        }
        let Some(l) = liga else { continue };
        p.spawn(row(8)).with_children(|p| {
            p.spawn(Node {
                width: px(90),
                ..default()
            })
            .with_children(|p| label(p, f, tr!("Turnos")));
            let t = match l.turnos {
                Turnos::Unico => tr!("Turno único"),
                Turnos::TurnoEReturno => tr!("Turno e returno"),
            };
            button(p, f, Kind::Chip, t, edit(Op::Turnos(i)), None);
        });
        label(p, f, tr!("Desempates (clique sobe um)"));
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(6),
            ..row(6)
        })
        .with_children(|p| {
            for (k, t) in l.desempates.iter().enumerate() {
                let n = format!("{}. {}", k + 1, desempate(*t));
                button(p, f, Kind::Chip, &n, edit(Op::Desempate(i, k)), None);
            }
        });
        for (z, zona) in l.zonas.iter().enumerate() {
            p.spawn(row(8)).with_children(|p| {
                let tipo = match zona.kind {
                    ZoneKind::Promotion => "acesso",
                    ZoneKind::Qualification => "vaga",
                    ZoneKind::Neutral => "neutra",
                    ZoneKind::Relegation => "queda",
                };
                stepper(p, f, tr!("De"), zona.from_pos.to_string(), |d| {
                    edit(Op::Zona(i, z, true, d))
                });
                stepper(p, f, tr!("Até"), zona.to_pos.to_string(), |d| {
                    edit(Op::Zona(i, z, false, d))
                });
                body(p, f, format!("{} ({tipo})", zona.label));
            });
        }
    }
}

fn desempate(t: Tiebreaker) -> &'static str {
    match t {
        Tiebreaker::Points => tr!("Pontos"),
        Tiebreaker::Wins => tr!("Vitórias"),
        Tiebreaker::GoalDiff => tr!("Saldo"),
        Tiebreaker::GoalsFor => tr!("Gols pró"),
        Tiebreaker::HeadToHead => tr!("Confronto direto"),
        Tiebreaker::FewestRedCards => tr!("Menos vermelhos"),
        Tiebreaker::FewestYellowCards => tr!("Menos amarelos"),
        Tiebreaker::DrawLot => tr!("Sorteio"),
    }
}

/// A origem das vagas em uma linha.
fn entrada(e: &EntrySource) -> String {
    match e {
        EntrySource::Fixed(n) => trf!("{} participantes", n),
        EntrySource::FromOutcome {
            comp_id,
            stage_idx,
            from_rank,
            to_rank,
        } => trf!(
            "{}º a {}º de {}, fase {}",
            from_rank,
            to_rank,
            comp_id,
            stage_idx + 1
        ),
        EntrySource::StateQualifiers { state, slots } => trf!("{} do estadual {}", slots, state),
        EntrySource::CbfRanking {
            from_rank, count, ..
        } => {
            trf!("{} do ranking a partir do {}º", count, from_rank)
        }
        EntrySource::Combined(v) => v.iter().map(entrada).collect::<Vec<_>>().join(" + "),
        EntrySource::Participants { from_pos, to_pos } => {
            trf!("participantes {} a {}", from_pos, to_pos)
        }
        EntrySource::ContinentalQualifiers { from_pos, to_pos } => {
            trf!("classificados continentais {} a {}", from_pos, to_pos)
        }
        EntrySource::ForeignDraw { count, .. } => trf!("{} estrangeiros sorteados", count),
        EntrySource::ConfederationQualifiers {
            from_pos,
            to_pos,
            count,
            ..
        } => trf!(
            "{} da confederação ({}º a {}º das ligas ativas)",
            count,
            from_pos,
            to_pos
        ),
    }
}
