//! Carreira, frente UM: os atributos com "+", Desfazer e Aplicar (G12, tela
//! 21), os cursos do técnico, o auxiliar e o entrosamento do time (itens 9 a
//! 12 e 14 da 4.3; desenho novo `21b`/`221b`, feito no figcraft em
//! 17/12/2026 a partir da tela 21).
//!
//! Resposta visual (item 9): cada curso mostra o estado de hoje antes do
//! clique (inscrito, em andamento, ou o botão desabilitado com o motivo:
//! quanto falta, requisito, já feito) e o clique termina num aviso.

use uaifoot_core::{AtributoTecnico, CursoTecnico, PerfilAuxiliar};

use super::*;
use super::{P, card_node, pill, sized_card};
use crate::career::Career;
use crate::ui::{self, Fonts, Kind, button, col, crest, label, overline, row, strong, txt};
use crate::um::{self, Acao, EstadoCurso};
use crate::{Action, Game};

/// G12: os sete atributos com o "+" de cada um, o saldo de pontos e o
/// Aplicar/Desfazer do rascunho.
pub fn atributos(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let Some(attrs) = c.atributos7() else { return };
    let v = c.career_view();
    let fila = c.pontos_na_fila();
    let na_fila: u16 = fila.iter().map(|&x| u16::from(x)).sum();
    let rascunho: u16 = g.pontos.iter().map(|&x| u16::from(x)).sum();
    // os livres de hoje menos o que já está na fila e o rascunho
    let livres = v.pontos_livres.saturating_sub(na_fila);
    let restam = livres.saturating_sub(rascunho);
    sized_card(p, card_node()).with_children(|p| {
        p.spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(6),
            ..row(10)
        })
        .with_children(|p| {
            strong(p, f, tr!("Atributos do técnico"));
            if livres > 0 {
                pill(
                    p,
                    f,
                    trf!("{} de {} pontos restantes", restam, livres),
                    ui::ACCENT(),
                );
            }
        });
        p.spawn(Node {
            width: Val::Percent(100.0),
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(8),
            column_gap: px(28),
            ..default()
        })
        .with_children(|p| {
            for (i, (_, valor)) in attrs.iter().enumerate() {
                let extra = g.pontos[i];
                let total = valor.saturating_add(fila[i]).saturating_add(extra);
                let mais = if restam == 0 {
                    Err(tr!("Sem pontos livres"))
                } else if total >= v.teto_atributo {
                    Err(tr!("Atributo no teto"))
                } else {
                    Ok(())
                };
                linha_atributo(p, f, g.phone, (i, *valor, fila[i], extra), v.teto_atributo, mais);
            }
        });
        p.spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(8),
            ..row(10)
        })
        .with_children(|p| {
            let dica = if na_fila > 0 {
                trf!("{} ponto(s) na fila: valem amanhã.", na_fila)
            } else {
                tr!("Jogos e títulos da temporada viram pontos na virada; cursos de licença somam mais.")
                    .to_owned()
            };
            label(p, f, dica);
            p.spawn(row(8)).with_children(|p| {
                if rascunho > 0 {
                    let d = Action::Um(Acao::PontosDesfazer);
                    button(p, f, Kind::Secondary, tr!("Desfazer"), d, None);
                    let t = if rascunho == 1 {
                        tr!("Aplicar 1 ponto").to_owned()
                    } else {
                        trf!("Aplicar {} pontos", rascunho)
                    };
                    button(p, f, Kind::Primary, &t, Action::Um(Acao::PontosAplicar), None);
                } else if livres > 0 {
                    ui::button_off(
                        p,
                        f,
                        Kind::Primary,
                        tr!("Aplicar"),
                        None,
                        tr!("Use o + de um atributo primeiro"),
                        "",
                    );
                }
            });
        });
    });
}

/// Uma linha da tela 21: nome, barra, "v/20", o "+k" do rascunho e o "+".
/// `(i, valor, fila, extra)`: o índice, o valor de hoje, o que já está na
/// fila e o rascunho.
fn linha_atributo(
    p: P,
    f: &Fonts,
    cel: bool,
    (i, valor, fila, extra): (usize, u8, u8, u8),
    teto: u8,
    mais: Result<(), &str>,
) {
    p.spawn(Node {
        width: if cel {
            Val::Percent(100.0)
        } else {
            Val::Percent(46.0)
        },
        align_items: AlignItems::Center,
        ..row(10)
    })
    .with_children(|p| {
        p.spawn(Node {
            width: px(if cel { 112.0 } else { 140.0 }),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|p| label(p, f, um::nome_atributo(i)));
        p.spawn(Node {
            flex_grow: 1.0,
            min_width: px(60),
            ..default()
        })
        .with_children(|p| {
            let pct = u16::from(valor) * 100 / u16::from(teto.max(1));
            ui::meter(p, pct.min(100) as u8, ui::ACCENT());
        });
        let novo = valor.saturating_add(fila).saturating_add(extra);
        let cor = if extra > 0 { ui::ACCENT() } else { ui::TEXT() };
        p.spawn(Node {
            width: px(46),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|p| txt(p, &f.mono, 13.0, cor, format!("{novo}/{teto}")));
        p.spawn(Node {
            width: px(30),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|p| {
            if extra > 0 {
                txt(p, &f.bold, 13.0, ui::ACCENT(), format!("+{extra}"));
            } else if fila > 0 {
                txt(p, &f.regular, 12.0, ui::MUTED(), format!("+{fila}"));
            }
        });
        match mais {
            Ok(()) => button(p, f, Kind::Primary, "+", Action::Um(Acao::Ponto(i)), None),
            Err(why) => ui::button_off(p, f, Kind::Primary, "+", None, why, ""),
        }
    });
}

/// Itens 9, 10, 12 e 14: a lista de cursos ao lado do auxiliar e do
/// entrosamento (no celular, um embaixo do outro).
pub fn cursos(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    // sem ficha (modo livre) não há curso nem auxiliar
    if c.atributos7().is_none() {
        return;
    }
    let v = c.cursos();
    p.spawn(Node {
        width: Val::Percent(100.0),
        align_items: AlignItems::Start,
        flex_direction: if g.phone {
            FlexDirection::Column
        } else {
            FlexDirection::Row
        },
        flex_wrap: FlexWrap::NoWrap,
        ..row(16)
    })
    .with_children(|p| {
        let lado = |w: Val| Node {
            width: w,
            flex_grow: if matches!(w, Val::Auto) { 1.0 } else { 0.0 },
            flex_shrink: 1.0,
            min_width: px(0),
            ..card_node()
        };
        let largo = if g.phone {
            Val::Percent(100.0)
        } else {
            Val::Auto
        };
        sized_card(p, lado(largo)).with_children(|p| lista_cursos(p, g, f, &v));
        let estreito = if g.phone {
            Val::Percent(100.0)
        } else {
            px(520)
        };
        sized_card(p, lado(estreito)).with_children(|p| auxiliar(p, g, f, &v));
    });
}

fn lista_cursos(p: P, g: &Game, f: &Fonts, v: &uaifoot_engine::views::CursosView) {
    let Some(c) = &g.career else { return };
    p.spawn(Node {
        width: Val::Percent(100.0),
        justify_content: JustifyContent::SpaceBetween,
        flex_wrap: FlexWrap::Wrap,
        ..row(10)
    })
    .with_children(|p| {
        strong(p, f, tr!("Cursos do técnico"));
        label(p, f, trf!("Patrimônio {}", ui::money(v.saldo.0)));
    });
    label(
        p,
        f,
        tr!("Pagos do seu patrimônio, nunca do caixa do clube. Pode fazer vários ao mesmo tempo."),
    );
    if let Some((l, curso, suspensa)) = c.license() {
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            row_gap: px(4),
            ..row(8)
        })
        .with_children(|p| {
            label(p, f, trf!("Licença atual: {}", ui::licenca_nome(l)));
            if suspensa {
                pill(p, f, tr!("Suspensa: taxa anual em atraso"), ui::WARN());
                label(
                    p,
                    f,
                    tr!("Até pagar, as propostas consideram o nível abaixo."),
                );
            }
            if curso.is_some() {
                label(
                    p,
                    f,
                    tr!("Em dia de aula, o auxiliar comanda o jogo do clube."),
                );
            }
        });
    }
    for k in &v.cursos {
        // a licença no topo já passou do Pro: some da lista
        if k.curso == CursoTecnico::Licenca
            && c.license().is_some_and(|(l, _, _)| l.proxima().is_none())
        {
            continue;
        }
        let estado = c.estado_curso(k.curso);
        let mut sub = trf!("{} · {} dias", ui::money(k.custo.0), k.dias);
        if let Some(o) = objetivo(k.curso) {
            sub = format!("{sub} · {o}");
        }
        if k.concluido > 0 && matches!(k.curso, CursoTecnico::Atributo(_)) {
            sub = format!("{sub} · {}", trf!("concluído {}×", k.concluido));
        }
        p.spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: if g.phone {
                AlignItems::Start
            } else {
                AlignItems::Center
            },
            flex_direction: if g.phone {
                FlexDirection::Column
            } else {
                FlexDirection::Row
            },
            padding: UiRect::vertical(px(6)),
            border: UiRect::top(px(1)),
            // o `row` do celular quebra a linha: em coluna, a quebra joga o
            // estado para o lado (fora da tela)
            flex_wrap: FlexWrap::NoWrap,
            ..row(10)
        })
        .insert(BorderColor::all(ui::BORDER()))
        .with_children(|p| {
            p.spawn(Node {
                flex_shrink: 1.0,
                min_width: px(0),
                ..col(2)
            })
            .with_children(|p| {
                txt(p, &f.bold, 14.0, ui::TEXT(), um::nome_curso(c, k.curso));
                txt(p, &f.regular, 12.0, ui::MUTED(), sub);
            });
            p.spawn(Node {
                align_items: if g.phone {
                    AlignItems::Start
                } else {
                    AlignItems::End
                },
                flex_shrink: 0.0,
                ..col(4)
            })
            .with_children(|p| estado_do_curso(p, f, k, &estado));
        });
    }
}

/// O que o curso habilita, em poucas palavras.
fn objetivo(c: CursoTecnico) -> Option<&'static str> {
    Some(match c {
        CursoTecnico::Licenca => tr!("abre propostas de divisões maiores"),
        CursoTecnico::Selecoes => tr!("convites de seleção"),
        CursoTecnico::Exterior => tr!("treinar clubes de outro país"),
        CursoTecnico::Atributo(AtributoTecnico::Lideranca) => {
            tr!("amortece a moral nas derrotas")
        }
        CursoTecnico::Atributo(_) => tr!("repetível"),
        CursoTecnico::Auxiliar => return None,
    })
}

/// O lado direito da linha: o botão ou o selo do estado (item 9).
fn estado_do_curso(p: P, f: &Fonts, k: &uaifoot_engine::views::CursoView, estado: &EstadoCurso) {
    match estado {
        EstadoCurso::NaFila => pill(p, f, tr!("✓ Inscrito · começa amanhã"), ui::ACCENT()),
        EstadoCurso::EmAndamento(d) => pill(
            p,
            f,
            trf!(
                "Em andamento até {}",
                format!("{:02}/{:02}", d.day(), d.month())
            ),
            ui::INFO(),
        ),
        EstadoCurso::Livre => {
            // a licença passa pela confirmação 71c; os outros vão direto
            let a = if k.curso == CursoTecnico::Licenca {
                Action::Confirmar(Some(super::Confirmar::CursoLicenca))
            } else {
                Action::Um(Acao::Curso(k.curso))
            };
            let t = trf!("Inscrever · {}", ui::money(k.custo.0));
            button(p, f, Kind::Primary, &t, a, None);
        }
        EstadoCurso::Recusado(r) => {
            let why = crate::erros::recusa_curso(r);
            ui::button_off(p, f, Kind::Secondary, tr!("Inscrever"), None, &why, "");
            let cor = match r {
                uaifoot_core::RecusaCurso::SemDinheiro { .. } => ui::DANGER_TEXT(),
                uaifoot_core::RecusaCurso::RequisitoFaltando(_) => ui::WARN(),
                _ => ui::MUTED(),
            };
            txt(p, &f.regular, 12.0, cor, primeira_maiuscula(&why));
        }
    }
}

fn primeira_maiuscula(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|x| x.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// Item 12: os três perfis com o ponto forte e o fraco; item 14: o
/// entrosamento do time.
fn auxiliar(p: P, g: &Game, f: &Fonts, v: &uaifoot_engine::views::CursosView) {
    let Some(c) = &g.career else { return };
    strong(p, f, tr!("Auxiliar técnico"));
    label(
        p,
        f,
        tr!("Três perfis, cada um com um ponto forte e um fraco no controle do time."),
    );
    let na_fila = c.auxiliar_na_fila();
    for o in &v.opcoes_auxiliar {
        let atual = v.auxiliar.filter(|a| a.perfil == o.perfil);
        let cor = if atual.is_some() {
            ui::ACCENT()
        } else {
            ui::BORDER()
        };
        p.spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(px(12)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(10)),
                // o botão e o selo no tamanho do texto, não da caixa
                align_items: AlignItems::Start,
                ..col(4)
            },
            BackgroundColor(ui::ELEVATED()),
            BorderColor::all(cor),
        ))
        .with_children(|p| {
            strong(p, f, um::nome_perfil(o.perfil));
            let (forte, fraco) = forte_fraco(o.perfil);
            txt(p, &f.regular, 12.0, ui::ACCENT(), forte);
            txt(p, &f.regular, 12.0, ui::DANGER_TEXT(), fraco);
            if let Some(a) = atual {
                pill(
                    p,
                    f,
                    trf!("✓ Seu auxiliar · nível {}", a.nivel),
                    ui::ACCENT(),
                );
            } else if na_fila == Some(o.perfil) {
                pill(p, f, tr!("✓ Contratado · começa amanhã"), ui::ACCENT());
            } else {
                let t = if v.auxiliar.is_some() {
                    trf!("Trocar · {}", ui::money(o.custo.0))
                } else {
                    trf!("Contratar · {}", ui::money(o.custo.0))
                };
                let kind = if v.auxiliar.is_some() {
                    Kind::Secondary
                } else {
                    Kind::Primary
                };
                match (na_fila, c.recusa_auxiliar(o.perfil)) {
                    (Some(_), _) => ui::button_off(
                        p,
                        f,
                        kind,
                        &t,
                        None,
                        tr!("Já há um auxiliar escolhido na fila"),
                        "",
                    ),
                    (None, Some(r)) => {
                        let why = crate::erros::recusa_curso(&r);
                        ui::button_off(p, f, kind, &t, None, &why, "");
                        txt(
                            p,
                            &f.regular,
                            12.0,
                            ui::DANGER_TEXT(),
                            primeira_maiuscula(&why),
                        );
                    }
                    (None, None) => {
                        let a = Action::Um(Acao::Auxiliar(o.perfil));
                        button(p, f, kind, &t, a, None);
                    }
                }
            }
        });
    }
    entrosamento(p, f, v.entrosamento);
}

/// O ponto forte e o fraco de cada perfil, como `efeito_do_auxiliar` os
/// calcula (core `career/cursos.rs`).
fn forte_fraco(p: PerfilAuxiliar) -> (&'static str, &'static str) {
    match p {
        PerfilAuxiliar::Motivador => (
            tr!("Forte: +1 de moral na vitória (do nível 3, também na derrota)"),
            tr!("Fraco: entrosamento cresce 20% mais devagar"),
        ),
        PerfilAuxiliar::Estrategista => (
            tr!("Forte: entrosamento cresce 15% mais rápido (+5% por nível)"),
            tr!("Fraco: a derrota pesa 1 ponto a mais na moral"),
        ),
        PerfilAuxiliar::Disciplinador => (
            tr!("Forte: a derrota pesa 1 ponto a menos; entrosamento +3% por nível"),
            tr!("Fraco: a vitória anima 1 ponto a menos"),
        ),
    }
}

/// Item 14: o indicador de entrosamento (`0..=100`, `50` neutro).
pub fn entrosamento(p: P, f: &Fonts, valor: Option<u8>) {
    let Some(e) = valor else { return };
    p.spawn(Node {
        width: Val::Percent(100.0),
        padding: UiRect::top(px(8)),
        ..col(6)
    })
    .with_children(|p| {
        overline(p, f, tr!("Entrosamento do time"));
        let (cor, nivel) = match e {
            0..=39 => (ui::DANGER_TEXT(), tr!("abaixo do neutro (50)")),
            40..=59 => (ui::WARN(), tr!("perto do neutro (50)")),
            _ => (ui::ACCENT(), tr!("acima do neutro (50)")),
        };
        p.spawn(Node {
            align_items: AlignItems::End,
            ..row(8)
        })
        .with_children(|p| {
            txt(p, &f.mono, 32.0, cor, e.to_string());
            label(p, f, trf!("de 100 · {}", nivel));
        });
        ui::meter(p, e, cor);
        label(
            p,
            f,
            tr!("+3 por jogo com a mesma escalação, −2 por titular novo. Vale até ±3% na força em campo e ±1 de moral."),
        );
    });
}

pub(super) fn career(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let (name, rep) = c.coach().unwrap_or_default();
    let v = c.career_view();
    let home = c.home();
    title_mono(p, f, trf!("Carreira — {}", name));
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(18)
    })
    .with_children(|p| {
        sized_card(
            p,
            Node {
                width: px(420),
                max_width: Val::Percent(100.0),
                ..card_node()
            },
        )
        .with_children(|p| {
            overline(p, f, tr!("Reputação"));
            p.spawn(row(10)).with_children(|p| {
                let r = ui::decimal(rep, 3, 1);
                txt(p, &f.mono, 40.0, ui::TEXT(), r);
                label(p, f, tr!("de 10"));
            });
            ui::meter(p, (rep / 100).min(100) as u8, ui::ACCENT());
            label(
                p,
                f,
                tr!("Resultados acima do esperado, títulos e acessos sobem a reputação e trazem propostas melhores."),
            );
        });
        sized_card(p, grow()).with_children(|p| {
            overline(p, f, tr!("Contrato"));
            let (Some(k), Some(club)) = (&v.contrato, &home.club) else {
                label(p, f, tr!("Sem contrato. As propostas chegam na Caixa de entrada."));
                return;
            };
            p.spawn(row(12)).with_children(|p| {
                crest(p, f, &club.name, Some(club.id), &c.club_colors(club.id), 40.0);
                strong(p, f, club.name.clone());
            });
            kv(p, f, tr!("Salário"), ui::money(k.salary.0));
            let d = k.end_date;
            kv(p, f, tr!("Até"), format!("{:02}/{:02}/{}", d.day(), d.month(), d.year()));
            if let Some(m) = v.multa_saida {
                kv(p, f, tr!("Multa para sair"), ui::money(m.0));
            }
            if v.exclusividade_ativa {
                pill(p, f, tr!("Exclusividade"), ui::WARN());
                label(p, f, exclusivity_hint());
                if v.exclusividade_pode_pedir {
                    let a = Action::AskExclusivityRelease;
                    button(p, f, Kind::Chip, tr!("Pedir liberação"), a, None);
                } else if let Some(d) = v.exclusividade_proximo_pedido {
                    let d = format!("{:02}/{:02}/{}", d.day(), d.month(), d.year());
                    label(p, f, trf!("Novo pedido a partir de {}.", d));
                }
            }
            if let Some(r) = v.exclusividade_resposta {
                let t = match r.recusa {
                    None => tr!("A diretoria retirou a exclusividade.").to_owned(),
                    Some(m) => trf!("Liberação recusada: {}", exclusivity_reason(&m)),
                };
                label(p, f, t);
            }
            // story 8.6: renovar, pedir aumento ou sair
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(6),
                ..row(8)
            })
            .with_children(|p| {
                if v.pode_pedir_renovacao {
                    let (a, b) = (Action::AskRaise(10), Action::AskRaise(25));
                    button(p, f, Kind::Chip, tr!("Renovar com +10%"), a, None);
                    button(p, f, Kind::Chip, tr!("Renovar com +25%"), b, None);
                } else {
                    label(p, f, tr!("Renovação já pedida ou a diretoria não quer conversar agora."));
                }
                if v.pode_pedir_demissao {
                    let a = Action::Confirmar(Some(confirmar::Confirmar::Demissao));
                    button(p, f, Kind::Warn, tr!("Pedir demissão"), a, None);
                }
            });
        });
    });
    carreira::atributos(p, g, f);
    carreira::cursos(p, g, f);
    vacancies_card(p, c, f);
    awards_card(p, c, f);
    history_card(p, c, f);
    wealth_card(p, c, f);
}

/// Item 6 de 16/12/2026: o que a exclusividade faz, em uma linha.
pub(super) fn exclusivity_hint() -> &'static str {
    tr!("Exclusividade: o contrato impede assumir uma seleção ao mesmo tempo.")
}

/// Item 6: o motivo da diretoria para manter a exclusividade.
pub(super) fn exclusivity_reason(m: &uaifoot_engine::MotivoExclusividade) -> String {
    use uaifoot_engine::MotivoExclusividade as M;
    match *m {
        M::ConfiancaBaixa { confianca, minima } => {
            trf!(
                "a confiança dela em você é {}, e ela exige {}.",
                confianca,
                minima
            )
        }
        M::ReputacaoBaixa { reputacao, minima } => trf!(
            "sua reputação é {}, e ela exige {}.",
            ui::decimal(u32::from(reputacao), 3, 1),
            ui::decimal(u32::from(minima), 3, 1)
        ),
    }
}

/// Story 14.4: a carreira por decadas, temporada a temporada, e os recordes.
fn history_card(p: P, c: &Career, f: &Fonts) {
    let h = c.career_history();
    sized_card(p, grow()).with_children(|p| {
        overline(p, f, tr!("Histórico de carreira"));
        if h.decadas.is_empty() {
            label(
                p,
                f,
                tr!("Cada temporada encerrada entra aqui: clubes, campanha, títulos e prêmios."),
            );
            return;
        }
        for (k, v) in &h.recordes {
            let nome = match *k {
                "melhorAproveitamento" => tr!("Melhor aproveitamento"),
                "melhorRanking" => tr!("Melhor posição no ranking"),
                "maisTitulosNumAno" => tr!("Mais títulos num ano"),
                "jogos" => tr!("Jogos na carreira"),
                "titulos" => tr!("Títulos na carreira"),
                _ => tr!("Prêmios na carreira"),
            };
            kv(p, f, nome, v.clone());
        }
        for d in &h.decadas {
            overline(
                p,
                f,
                trf!(
                    "Década de {} · {} jogos · {}% · {} título(s)",
                    d.inicio,
                    d.jogos,
                    d.aproveitamento_bps / 100,
                    d.titulos
                ),
            );
            for t in d.temporadas.iter().take(10) {
                let mut linha = format!(
                    "{} · {}V {}E {}D · {}%",
                    if t.vinculos.is_empty() {
                        tr!("Sem clube").to_owned()
                    } else {
                        t.vinculos.join(" / ")
                    },
                    t.vitorias,
                    t.empates,
                    t.derrotas,
                    t.aproveitamento_bps / 100
                );
                if t.nota_media > 0 {
                    linha += &trf!(" · nota {}", ui::decimal(t.nota_media, 2, 2));
                }
                if t.posicao_ranking > 0 {
                    linha += &trf!(" · {}º no ranking", t.posicao_ranking);
                }
                kv(p, f, &t.temporada.to_string(), linha);
                if !t.titulos.is_empty() {
                    label(p, f, trf!("Títulos: {}", t.titulos.join(", ")));
                }
                if !t.premios.is_empty() {
                    let nomes: Vec<String> = t.premios.iter().map(award_line).collect();
                    label(p, f, trf!("Prêmios: {}", nomes.join(", ")));
                }
            }
        }
    });
}

/// FR-53: os cargos vagos e a candidatura.
fn vacancies_card(p: P, c: &Career, f: &Fonts) {
    let vagas = c.vacancies();
    sized_card(p, grow()).with_children(|p| {
        overline(p, f, tr!("Vagas abertas"));
        if vagas.is_empty() {
            label(
                p,
                f,
                tr!("Nenhum cargo vago agora. Demissões abrem vagas ao longo da temporada."),
            );
            return;
        }
        label(
            p,
            f,
            tr!("A resposta depende da sua reputação, da licença e do histórico de títulos e prêmios."),
        );
        for (id, nome, selecao, desde) in vagas.iter().take(10) {
            p.spawn(row(10)).with_children(|p| {
                if *selecao {
                    pill(p, f, tr!("Seleção"), ui::WARN());
                }
                browse::club_link(p, f, *id, nome);
                label(p, f, trf!("vaga desde {}", desde));
                button(
                    p,
                    f,
                    Kind::Chip,
                    tr!("Candidatar-se"),
                    Action::ApplyVacancy(*id),
                    None,
                );
            });
        }
    });
}

/// O texto de um premio: tipo, posicao ou competicao e mes.
fn award_line(a: &uaifoot_engine::views::PremioView) -> String {
    let mut t = premio_nome(a.tipo).to_owned();
    if let Some(pos) = a.posicao {
        t = trf!("Melhor {}", format!("{:?}", pos));
    }
    if let Some(c) = &a.competicao {
        t = format!("{t} · {c}");
    }
    if a.mes > 0 {
        t = format!("{t} ({:02}/{})", a.mes, a.temporada);
    } else {
        t = format!("{t} {}", a.temporada);
    }
    t
}

/// Story 14.3: galeria de trofeus do usuario e os premios do mundo.
fn awards_card(p: P, c: &Career, f: &Fonts) {
    let meus = c.awards(true);
    let todos = c.awards(false);
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(18)
    })
    .with_children(|p| {
        sized_card(p, grow()).with_children(|p| {
            overline(p, f, tr!("Galeria de troféus"));
            if meus.is_empty() {
                label(
                    p,
                    f,
                    tr!(
                        "Nenhum prêmio ainda. Técnico do mês sai todo dia 1; os anuais, na virada."
                    ),
                );
            }
            // os titulos da carreira antes dos premios; C1: os da sala de
            // trofeus, gravados no dia em que a competicao acaba
            let sala = c.my_coach().and_then(|k| c.coach_trophies(k));
            let mut titulos: Vec<(u16, String, String)> = sala
                .iter()
                .flat_map(|s| &s.clubs)
                .flat_map(|k| {
                    k.titles
                        .iter()
                        .map(|(a, n)| (*a, n.clone(), k.name.clone()))
                })
                .collect();
            titulos.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            for (ano, nome, clube) in titulos {
                p.spawn(row(8)).with_children(|p| {
                    pill(p, f, tr!("Título"), ui::ACCENT());
                    strong(p, f, format!("{nome} {ano}"));
                    label(p, f, clube);
                });
            }
            for a in meus.iter().take(12) {
                p.spawn(row(8)).with_children(|p| {
                    pill(p, f, tr!("Troféu"), ui::WARN());
                    strong(p, f, award_line(a));
                });
            }
        });
        sized_card(p, grow()).with_children(|p| {
            overline(p, f, tr!("Prêmios do futebol"));
            if todos.is_empty() {
                label(
                    p,
                    f,
                    tr!("O histórico de premiações começa no fim do primeiro mês."),
                );
            }
            for a in todos.iter().take(14) {
                let quem = match &a.vinculo {
                    Some(v) => format!("{} ({v})", a.vencedor),
                    None => a.vencedor.clone(),
                };
                kv(p, f, &award_line(a), quem);
            }
        });
    });
}

/// FR-57: saldo pessoal e extrato por temporada (o caixa do clube fica fora).
fn wealth_card(p: P, c: &Career, f: &Fonts) {
    let w = c.wealth();
    sized_card(p, grow()).with_children(|p| {
        overline(p, f, tr!("Patrimônio"));
        txt(p, &f.mono, 28.0, ui::TEXT(), ui::money(w.balance.0));
        if w.seasons.is_empty() {
            label(
                p,
                f,
                tr!("Salário e bônus entram todo mês; cursos e multas saem daqui."),
            );
        }
        for (i, t) in w.seasons.iter().take(5).enumerate() {
            kv(
                p,
                f,
                &trf!("Temporada {}", t.season),
                format!("+{} / {}", ui::money(t.credits.0), ui::money(t.debits.0)),
            );
            // o extrato completo so da temporada corrente
            if i == 0 {
                for e in t.entries.iter().rev().take(8) {
                    kv(
                        p,
                        f,
                        wealth_kind(&e.kind),
                        format!("{} · {}", e.date, ui::money(e.amount.0)),
                    );
                }
            }
        }
    });
}

fn wealth_kind(kind: &str) -> &'static str {
    match kind {
        "salarioClube" => tr!("Salário do clube"),
        "salarioSelecao" => tr!("Salário da seleção"),
        "bonusMeta" => tr!("Bônus por meta"),
        "multaRescisoria" => tr!("Multa rescisória"),
        "cursoLicenca" => tr!("Curso de licença"),
        "taxaLicenca" => tr!("Taxa anual da licença"),
        _ => tr!("Lançamento"),
    }
}
