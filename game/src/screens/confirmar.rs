//! Telas 70 a 73b: as confirmações. Um componente só ([`dialogo`]): selo
//! com o ícone, o contexto, a pergunta, a linha de termos, dois blocos de
//! números, o quadro "Depois de ..." e os botões (Cancelar Esc, a
//! alternativa e a ação). No celular vira folha que sobe de baixo, com a
//! ação principal em largura total (decisão 7).

use bevy::prelude::*;
use uaifoot_core::PedidoClube;
use uaifoot_core::gestao::patrocinio::{Cota, RespostaPatrocinio};

use super::{P, modal_shadow, overlay, phone};
use crate::ui::{self, Fonts, Kind, button, col, row, txt};
use crate::{Action, Game};

/// A confirmação aberta (`Game::confirmar`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Confirmar {
    /// 73: recusar a oferta da `marca` na `cota`.
    RecusarPatrocinio { cota: Cota, marca: u16 },
    /// 73b: rescindir o contrato da `cota` (paga a multa).
    RescindirPatrocinio { cota: Cota },
    /// 71c: inscrever no curso da próxima licença (sai do patrimônio).
    CursoLicenca,
    /// 71: pedir demissão do clube (a multa sai do patrimônio).
    Demissao,
    /// 72: pegar `valor` emprestado no banco (centavos).
    Emprestimo { valor: i64 },
}

/// O tom da confirmação: a cor do selo, da borda e do botão da ação.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tom {
    /// Perde algo (recusar, rescindir, demitir-se): vermelho.
    Perigo,
    /// Custa algo mas é o que se quer (renovar, empréstimo): verde.
    #[allow(dead_code)]
    Acao,
    /// Gasta do bolso do técnico (curso de licença, 71c): âmbar.
    Aviso,
}

/// Um bloco de número: rótulo, valor, linha de baixo e a cor do valor.
pub struct Bloco {
    pub rotulo: String,
    pub valor: String,
    pub sub: String,
    pub cor: Color,
}

/// O conteúdo de uma confirmação.
pub struct Dialogo {
    pub tom: Tom,
    pub contexto: String,
    pub titulo: String,
    pub termos: String,
    pub blocos: Vec<Bloco>,
    pub depois_titulo: String,
    pub depois: Vec<String>,
    /// A alternativa ao lado da ação ("Contrapropor").
    pub alternativa: Option<(String, Action)>,
    /// A ação; `None` desabilita o botão (o motivo vai em `bloqueio`).
    pub acao: (String, Option<Action>),
    pub bloqueio: Option<String>,
}

/// Monta a confirmação aberta, se houver.
pub fn confirmacao(p: P, g: &Game, f: &Fonts) {
    let (Some(c), Some(k)) = (&g.career, &g.confirmar) else {
        return;
    };
    let w = &c.session.sim_state().world;
    let d = match k {
        Confirmar::RecusarPatrocinio { cota, marca } => recusar(w, *cota, *marca),
        Confirmar::RescindirPatrocinio { cota } => {
            rescindir(w, c.session.sim_state().opcoes_fixas.seed, *cota)
        }
        Confirmar::CursoLicenca => curso_licenca(c),
        Confirmar::Demissao => demissao(c),
        Confirmar::Emprestimo { valor } => emprestimo(w, *valor),
    };
    if let Some(d) = d {
        dialogo(p, f, &d);
    }
}

fn dd(d: uaifoot_core::Date) -> String {
    format!("{:02}/{:02}", d.day(), d.month())
}

/// 73: recusar uma oferta de patrocínio (`recusa_patrocinio_view`).
fn recusar(w: &uaifoot_core::World, cota: Cota, marca: u16) -> Option<Dialogo> {
    let v = uaifoot_engine::views::confirmacoes::recusa_patrocinio_view(w, cota, marca)?;
    let clube = uaifoot_core::gestao::clube_do_usuario(w)?;
    let o = &v.proposta;
    let total = 1 + v.ficam.len();
    let maior = v.ficam.iter().all(|x| x.mensal <= o.mensal);
    let posicao = if maior {
        trf!("a maior das {} ofertas", total)
    } else {
        trf!("uma das {} ofertas", total)
    };
    let ficam = match (v.ficam.first(), v.proxima_proposta) {
        (Some(m), _) => Bloco {
            rotulo: tr!("Ofertas que ficam").to_uppercase(),
            valor: v.ficam.len().to_string(),
            sub: trf!("melhor: {}/mês", ui::money(m.mensal.0)),
            cor: ui::TEXT(),
        },
        (None, Some(d)) => Bloco {
            rotulo: tr!("Ofertas que ficam").to_uppercase(),
            valor: "0".into(),
            sub: trf!("nova leva em {}", dd(d)),
            cor: ui::WARN(),
        },
        (None, None) => Bloco {
            rotulo: tr!("Ofertas que ficam").to_uppercase(),
            valor: "0".into(),
            sub: String::new(),
            cor: ui::WARN(),
        },
    };
    let regra = if v.ficam.is_empty() {
        trf!(
            "Sem {} até {}, a cota fica vaga até a próxima leva.",
            super::gestao::nome_cota(cota).to_lowercase(),
            dd(v.prazo)
        )
    } else {
        trf!(
            "Sem resposta até {}, vale a política padrão: a diretoria aceita a melhor.",
            dd(v.prazo)
        )
    };
    let termos = uaifoot_core::gestao::patrocinio::do_clube(w, clube)
        .oferta_da_marca(cota, marca)
        .map(|x| x.termos);
    let alternativa = termos.map(|t| {
        (
            tr!("Contrapropor").to_owned(),
            Action::Clube(PedidoClube::ResponderPatrocinio {
                clube,
                cota,
                marca,
                resposta: RespostaPatrocinio::Negociar {
                    mensal: uaifoot_core::Money(t.mensal.0 * 11 / 10),
                    meses: t.meses,
                },
            }),
        )
    });
    Some(Dialogo {
        tom: Tom::Perigo,
        contexto: trf!("Patrocínio {}", super::gestao::nome_cota(cota)).to_uppercase(),
        titulo: trf!("Recusar a {}?", o.marca),
        termos: trf!(
            "{}/mês por {} meses · {}",
            ui::money(o.mensal.0),
            o.meses,
            posicao
        ),
        blocos: vec![
            Bloco {
                rotulo: tr!("Você deixa de ganhar").to_uppercase(),
                valor: ui::money(v.deixa_de_ganhar.0),
                sub: tr!("no contrato inteiro").to_owned(),
                cor: ui::DANGER(),
            },
            ficam,
        ],
        depois_titulo: tr!("Depois de recusar").to_owned(),
        depois: vec![
            tr!("A oferta sai da Caixa e a marca não volta nesta temporada.").to_owned(),
            regra,
        ],
        alternativa,
        acao: (
            tr!("Recusar").to_owned(),
            Some(Action::Clube(PedidoClube::ResponderPatrocinio {
                clube,
                cota,
                marca,
                resposta: RespostaPatrocinio::Recusar,
            })),
        ),
        bloqueio: None,
    })
}

/// 73b: rescindir um patrocínio em vigor (a multa sai do caixa).
fn rescindir(w: &uaifoot_core::World, seed: u64, cota: Cota) -> Option<Dialogo> {
    let clube = uaifoot_core::gestao::clube_do_usuario(w)?;
    let v = uaifoot_engine::views::meu_clube_view(w, seed)?;
    let k = v.cotas.iter().find(|k| k.cota == cota)?;
    let (meses, _pago, falta) = k.contrato?;
    let t = &k.termos;
    let caixa = uaifoot_engine::views::financas_view(w).map(|f| f.caixa.0);
    let mut blocos = vec![
        Bloco {
            rotulo: tr!("Multa").to_uppercase(),
            valor: ui::money(t.multa.0),
            sub: tr!("sai do caixa agora").to_owned(),
            cor: ui::DANGER(),
        },
        Bloco {
            rotulo: tr!("Deixa de receber").to_uppercase(),
            valor: ui::money(falta.0),
            sub: trf!("{} meses restantes", meses),
            cor: ui::TEXT(),
        },
    ];
    if let Some(cx) = caixa {
        blocos.push(Bloco {
            rotulo: tr!("Saldo depois").to_uppercase(),
            valor: ui::money(cx - t.multa.0),
            sub: trf!("hoje {}", ui::money(cx)),
            cor: if cx < t.multa.0 {
                ui::DANGER()
            } else {
                ui::TEXT()
            },
        });
    }
    Some(Dialogo {
        tom: Tom::Perigo,
        contexto: trf!("Patrocínio {}", super::gestao::nome_cota(cota)).to_uppercase(),
        titulo: trf!("Rescindir com a {}?", k.marca),
        termos: trf!(
            "{}/mês · multa de {}",
            ui::money(t.mensal.0),
            ui::money(t.multa.0)
        ),
        blocos,
        depois_titulo: tr!("Depois de rescindir").to_owned(),
        depois: vec![
            tr!("A cota fica vaga e as marcas voltam a propor no dia 1.").to_owned(),
            tr!("A multa e o fim do contrato valem no próximo dia.").to_owned(),
        ],
        alternativa: None,
        acao: (
            tr!("Rescindir").to_owned(),
            Some(Action::Clube(PedidoClube::RescindirPatrocinio {
                clube,
                cota,
            })),
        ),
        bloqueio: None,
    })
}

/// 71c: o curso da próxima licença, com o custo, o ganho ao concluir e as
/// ausências (os dias de aula, em que o auxiliar comanda o jogo).
fn curso_licenca(c: &crate::career::Career) -> Option<Dialogo> {
    use uaifoot_core::CursoTecnico;
    let w = &c.session.sim_state().world;
    let (atual, _, _) = c.license()?;
    let destino = atual.proxima()?;
    let regras = w.regras_carreira().ok()?;
    let l = &regras.licenca;
    let custo = l.curso_custo.do_nivel(destino.nivel());
    let meses = l.curso_meses.do_nivel(destino.nivel());
    let saldo = c.patrimonio().0;
    let nome = ui::licenca_nome(destino);
    let bloqueio = match c.estado_curso(CursoTecnico::Licenca) {
        crate::um::EstadoCurso::Livre => None,
        crate::um::EstadoCurso::NaFila => Some(tr!("Já inscrito: começa amanhã").to_owned()),
        crate::um::EstadoCurso::EmAndamento(_) => Some(tr!("Curso já em andamento").to_owned()),
        crate::um::EstadoCurso::Recusado(r) => Some(crate::erros::recusa_curso(&r)),
    };
    let ausencia = if l.curso_ausencia_dias == 30 {
        tr!("1 jogo por mês").to_owned()
    } else {
        trf!("1 jogo a cada {} dias", l.curso_ausencia_dias)
    };
    Some(Dialogo {
        tom: Tom::Aviso,
        contexto: tr!("Licença de técnico").to_uppercase(),
        titulo: trf!("Inscrever no curso da Licença {}?", nome),
        termos: trf!(
            "Do nível {} para o {} · {} meses · taxa anual passa a {}",
            ui::licenca_nome(atual),
            nome,
            meses,
            ui::money(l.taxa_anual.do_nivel(destino.nivel()))
        ),
        blocos: vec![
            Bloco {
                rotulo: tr!("Custo").to_uppercase(),
                valor: ui::money(custo),
                sub: tr!("sai do seu patrimônio hoje").to_owned(),
                cor: ui::WARN(),
            },
            Bloco {
                rotulo: tr!("Ao concluir").to_uppercase(),
                valor: trf!("+{} em tudo", l.curso_pontos_atributo),
                sub: tr!("cada atributo do técnico").to_owned(),
                cor: ui::ACCENT(),
            },
            Bloco {
                rotulo: tr!("Ausências").to_uppercase(),
                valor: ausencia,
                sub: tr!("o auxiliar comanda").to_owned(),
                cor: ui::WARN(),
            },
        ],
        depois_titulo: tr!("Depois de inscrever").to_owned(),
        depois: vec![trf!(
            "Seu patrimônio passa de {} para {}.",
            ui::money(saldo),
            ui::money(saldo - custo)
        )],
        alternativa: None,
        acao: (
            trf!("Inscrever · {}", ui::money(custo)),
            Some(Action::Um(crate::um::Acao::Curso(CursoTecnico::Licenca))),
        ),
        bloqueio,
    })
}

/// 71: pedir demissão (`demissao_pedida_view`). Sem saldo para a multa, o
/// botão vem desabilitado com quanto falta.
fn demissao(c: &crate::career::Career) -> Option<Dialogo> {
    let w = &c.session.sim_state().world;
    let v = uaifoot_engine::views::confirmacoes::demissao_pedida_view(w).ok()??;
    let clube = super::mercado::clube(w, v.clube);
    let rep = |r: u16| ui::decimal(u32::from(r), 3, 1);
    let multa = if v.clausula_de_saida || v.multa.0 == 0 {
        Bloco {
            rotulo: tr!("Multa").to_uppercase(),
            valor: tr!("Sem multa").to_owned(),
            sub: tr!("cláusula de saída").to_owned(),
            cor: ui::ACCENT(),
        }
    } else {
        Bloco {
            rotulo: tr!("Multa").to_uppercase(),
            valor: ui::money(v.multa.0),
            sub: tr!("sai do seu bolso").to_owned(),
            cor: ui::DANGER(),
        }
    };
    let bloqueio = (!v.pode_pagar).then(|| {
        trf!(
            "Faltam {} para pagar a multa.",
            ui::money(v.multa.0 - v.saldo.0)
        )
    });
    let acao = if v.multa.0 > 0 && !v.clausula_de_saida {
        trf!("Pedir demissão · pagar {}", ui::money(v.multa.0))
    } else {
        tr!("Pedir demissão").to_owned()
    };
    Some(Dialogo {
        tom: Tom::Perigo,
        contexto: tr!("Carreira").to_uppercase(),
        titulo: trf!("Pedir demissão do {}?", clube),
        termos: tr!("Você sai hoje e fica sem clube.").to_owned(),
        blocos: vec![
            multa,
            Bloco {
                rotulo: tr!("Reputação").to_uppercase(),
                valor: trf!("{} para {}", rep(v.reputacao), rep(v.reputacao_depois)),
                sub: tr!("saída no meio do contrato").to_owned(),
                cor: ui::DANGER(),
            },
            Bloco {
                rotulo: tr!("Salário").to_uppercase(),
                valor: ui::money(0),
                sub: tr!("até achar outro clube").to_owned(),
                cor: ui::TEXT(),
            },
        ],
        depois_titulo: tr!("O que acontece depois").to_owned(),
        depois: vec![
            tr!("Novas propostas chegam pela Caixa conforme a sua reputação.").to_owned(),
            trf!("O save continua: o mundo segue sem você no {}.", clube),
            tr!("Não dá para desfazer.").to_owned(),
        ],
        alternativa: None,
        acao: (acao, v.pode_pagar.then_some(Action::Resign)),
        bloqueio,
    })
}

/// 72: pegar empréstimo no banco (`emprestimo_view`).
fn emprestimo(w: &uaifoot_core::World, valor: i64) -> Option<Dialogo> {
    let v = uaifoot_engine::views::confirmacoes::emprestimo_view(w, uaifoot_core::Money(valor))
        .ok()??;
    let pct = ui::decimal(u32::from(v.juros_bps), 2, 0);
    let mes = |m: i64| {
        let sinal = if m < 0 { "- " } else { "+ " };
        format!("{sinal}{}", ui::money(m.abs()))
    };
    Some(Dialogo {
        tom: Tom::Aviso,
        contexto: tr!("Empréstimo bancário").to_uppercase(),
        titulo: trf!("Pegar {} emprestados?", ui::money(v.valor.0)),
        termos: trf!(
            "Juros de {}% · {} parcelas · teto do banco {}",
            pct,
            v.parcelas,
            ui::money(v.teto.0)
        ),
        blocos: vec![
            Bloco {
                rotulo: tr!("Entra no saldo").to_uppercase(),
                valor: ui::money(v.valor.0),
                sub: tr!("hoje").to_owned(),
                cor: ui::ACCENT(),
            },
            Bloco {
                rotulo: tr!("Parcela").to_uppercase(),
                valor: ui::money(v.divida.parcela.0),
                sub: trf!("por mês, a partir de {}", dd(v.primeira_parcela)),
                cor: ui::WARN(),
            },
            Bloco {
                rotulo: tr!("Total a pagar").to_uppercase(),
                valor: ui::money(v.divida.saldo.0),
                sub: trf!("{} de juros", ui::money(v.custo_juros.0)),
                cor: ui::TEXT(),
            },
        ],
        depois_titulo: tr!("Mês corrente com a parcela").to_owned(),
        depois: vec![
            trf!("Resultado do mês: {}", mes(v.resultado_mes.0)),
            trf!(
                "Resultado com a parcela: {}",
                mes(v.resultado_com_parcela.0)
            ),
            trf!(
                "Saldo passa de {} para {} hoje.",
                ui::money(v.caixa_atual.0),
                ui::money(v.caixa_depois.0)
            ),
            tr!("Atrasar parcela derruba a confiança da diretoria. Quitar antes não tem multa.")
                .to_owned(),
        ],
        alternativa: None,
        acao: (
            trf!("Pegar {}", ui::money(v.valor.0)),
            v.bloqueio
                .is_none()
                .then_some(Action::Clube(PedidoClube::PedirEmprestimo {
                    clube: v.clube,
                    valor: v.valor,
                })),
        ),
        bloqueio: v.bloqueio.map(|b| crate::i18n::td(b).to_owned()),
    })
}

/// O componente das telas 70 a 73b.
pub fn dialogo(p: P, f: &Fonts, d: &Dialogo) {
    let cor = match d.tom {
        Tom::Perigo => ui::DANGER(),
        Tom::Acao => ui::ACCENT(),
        Tom::Aviso => ui::WARN(),
    };
    let sheet = phone();
    let mut fundo = overlay(p);
    if sheet {
        // celular: folha presa embaixo
        fundo.insert(Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::End,
            align_items: AlignItems::Stretch,
            flex_direction: FlexDirection::Column,
            ..default()
        });
    }
    fundo.with_children(|p| {
        p.spawn((
            Node {
                width: if sheet { Val::Percent(100.0) } else { px(600) },
                max_width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(if sheet { 18.0 } else { 24.0 })),
                row_gap: px(16),
                border: UiRect::all(px(1)),
                border_radius: if sheet {
                    BorderRadius::top(px(16))
                } else {
                    BorderRadius::all(px(14))
                },
                ..default()
            },
            BackgroundColor(ui::SURFACE()),
            BorderColor::all(cor.with_alpha(0.7)),
            modal_shadow(),
            // o clique no painel não fecha o fundo
            Action::Noop,
        ))
        .with_children(|p| corpo(p, f, d, cor, sheet));
    });
}

fn corpo(p: P, f: &Fonts, d: &Dialogo, cor: Color, sheet: bool) {
    p.spawn(Node {
        align_items: AlignItems::Start,
        ..row(14)
    })
    .with_children(|p| {
        p.spawn((
            Node {
                width: px(46),
                height: px(46),
                flex_shrink: 0.0,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(23)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(cor.with_alpha(0.15)),
            BorderColor::all(cor.with_alpha(0.6)),
        ))
        .with_children(|p| txt(p, &f.bold, 20.0, cor, "!"));
        p.spawn(Node {
            flex_shrink: 1.0,
            min_width: px(0),
            ..col(4)
        })
        .with_children(|p| {
            txt(p, &f.bold, 12.0, cor, d.contexto.clone());
            txt(p, &f.bold, 20.0, ui::TEXT(), d.titulo.clone());
            txt(p, &f.regular, 14.0, ui::MUTED(), d.termos.clone());
        });
    });
    p.spawn(Node {
        width: Val::Percent(100.0),
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(10),
        ..row(10)
    })
    .with_children(|p| {
        for b in &d.blocos {
            p.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_width: px(140),
                    padding: UiRect::all(px(14)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(10)),
                    ..col(4)
                },
                BackgroundColor(ui::ELEVATED()),
                BorderColor::all(ui::BORDER()),
            ))
            .with_children(|p| {
                txt(p, &f.bold, 12.0, ui::MUTED(), b.rotulo.clone());
                txt(p, &f.bold, 18.0, b.cor, b.valor.clone());
                if !b.sub.is_empty() {
                    txt(p, &f.regular, 13.0, ui::MUTED(), b.sub.clone());
                }
            });
        }
    });
    if !d.depois.is_empty() {
        p.spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(px(12)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(10)),
                ..col(4)
            },
            BackgroundColor(cor.with_alpha(0.08)),
            BorderColor::all(cor.with_alpha(0.4)),
        ))
        .with_children(|p| {
            txt(p, &f.bold, 14.0, ui::TEXT(), d.depois_titulo.clone());
            for l in &d.depois {
                txt(p, &f.regular, 13.0, ui::TEXT(), format!("· {l}"));
            }
        });
    }
    let kind = match d.tom {
        Tom::Perigo => Kind::Danger,
        Tom::Acao => Kind::Primary,
        Tom::Aviso => Kind::Warn,
    };
    let enter = Some((KeyCode::Enter, tr!("Enter")));
    let esc = Some((KeyCode::Escape, tr!("Esc")));
    if sheet {
        // decisão 7: a ação em largura total, a alternativa e o Cancelar embaixo
        p.spawn(Node {
            width: Val::Percent(100.0),
            ..col(8)
        })
        .with_children(|p| {
            acao(p, f, d, kind, enter);
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                ..row(8)
            })
            .with_children(|p| {
                button(
                    p,
                    f,
                    Kind::Ghost,
                    tr!("Cancelar"),
                    Action::Confirmar(None),
                    esc,
                );
                if let Some((t, a)) = &d.alternativa {
                    button(p, f, Kind::Secondary, t, a.clone(), None);
                }
            });
        });
        return;
    }
    p.spawn(Node {
        width: Val::Percent(100.0),
        justify_content: JustifyContent::SpaceBetween,
        ..row(10)
    })
    .with_children(|p| {
        button(
            p,
            f,
            Kind::Ghost,
            tr!("Cancelar"),
            Action::Confirmar(None),
            esc,
        );
        p.spawn(row(10)).with_children(|p| {
            if let Some((t, a)) = &d.alternativa {
                button(p, f, Kind::Secondary, t, a.clone(), None);
            }
            acao(p, f, d, kind, enter);
        });
    });
}

fn acao(p: P, f: &Fonts, d: &Dialogo, kind: Kind, key: Option<(KeyCode, &str)>) {
    match (&d.acao.1, &d.bloqueio) {
        (Some(a), None) => button(p, f, kind, &d.acao.0, a.clone(), key),
        (_, why) => ui::button_off(
            p,
            f,
            kind,
            &d.acao.0,
            None,
            why.as_deref().unwrap_or_default(),
            "",
        ),
    }
}
