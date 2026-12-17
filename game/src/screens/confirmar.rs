//! Telas 70 a 73b: as confirmações. Um componente só ([`dialogo`]): selo
//! com o ícone, o contexto, a pergunta, a linha de termos, os blocos de
//! números (ou um miolo próprio, como o − e + da renovação), a tabela do
//! mês (72), o quadro "Depois de ...", a faixa âmbar de uma linha e os
//! botões (Cancelar Esc, a alternativa e a ação). No celular vira folha que
//! sobe de baixo, com a ação principal em largura total (decisão 7).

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
    /// 70: renovar com o atleta, com o salário (centavos) e os anos do
    /// rascunho; o − e o + trocam a confirmação por outra com os termos novos.
    Renovar {
        jogador: u32,
        salario: i64,
        anos: u8,
    },
    /// 70b: vender já ao clube da IA que mais paga.
    VenderAgora { jogador: u32 },
    /// 70c: aposentar o veterano, com o sucessor (`None`: sem sucessor).
    Aposentar { jogador: u32, sucessor: Option<u32> },
    /// 71b: aceitar a proposta de emprego do item da Caixa (`acao` é a
    /// opção "aceitar" do item), trocando de clube.
    AceitarEmprego { item: u32, acao: u8 },
    /// 71d: sair ao título com dias sem salvar.
    SairSemSalvar,
    /// 72b: iniciar a obra.
    Obra {
        tipo: uaifoot_core::gestao::estadio::TipoObra,
    },
    /// 85: o save `slot` não abriu pelo `motivo`; a cópia `.bak` já aberta
    /// espera em `Game::bak`.
    AbrirBak { slot: String, motivo: String },
}

/// O tom da confirmação: a cor do selo, da borda e do botão da ação.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Tom {
    /// Perde algo (recusar, rescindir, demitir-se): vermelho.
    #[default]
    Perigo,
    /// Custa algo mas é o que se quer (renovar): verde, com o selo "?".
    Acao,
    /// Gasta do bolso do técnico (curso de licença, 71c): âmbar.
    Aviso,
}

/// Um bloco de número: rótulo, valor, linha de baixo e a cor do valor.
#[derive(Default)]
pub struct Bloco {
    pub rotulo: String,
    pub valor: String,
    pub sub: String,
    pub cor: Color,
}

/// A tabela de duas colunas da 72 ("Mês corrente com a parcela"): o título,
/// as linhas (rótulo, valor e a cor do valor) e o rodapé com um selo.
pub struct Tabela {
    pub titulo: String,
    pub linhas: Vec<(String, String, Color)>,
    pub rodape: Option<(String, Option<(String, Color)>)>,
}

/// O miolo próprio de uma confirmação (o − e + da renovação), desenhado no
/// lugar dos blocos.
pub type Miolo = Box<dyn Fn(P, &Fonts)>;

/// O conteúdo de uma confirmação.
#[derive(Default)]
pub struct Dialogo {
    pub tom: Tom,
    pub contexto: String,
    pub titulo: String,
    pub termos: String,
    pub blocos: Vec<Bloco>,
    pub miolo: Option<Miolo>,
    pub tabela: Option<Tabela>,
    pub depois_titulo: String,
    pub depois: Vec<String>,
    /// A faixa âmbar de uma linha, com o ponto (70, 72, 72b).
    pub faixa: Option<String>,
    /// A alternativa ao lado da ação ("Contrapropor", "Pôr à venda").
    pub alternativa: Option<(String, Action, Kind)>,
    /// A ação; `None` desabilita o botão (o motivo vai em `bloqueio`).
    pub acao: (String, Option<Action>),
    pub bloqueio: Option<String>,
}

/// Monta a confirmação aberta, se houver.
pub fn confirmacao(p: P, g: &Game, f: &Fonts) {
    // 85: abre sem carreira (ou com a anterior ainda aberta)
    if let Some(Confirmar::AbrirBak { slot, motivo }) = &g.confirmar {
        if let Some(d) = abrir_bak(g, slot, motivo) {
            dialogo(p, f, &d);
        }
        return;
    }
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
        Confirmar::Renovar {
            jogador,
            salario,
            anos,
        } => renovar(c, *jogador, *salario, *anos),
        Confirmar::VenderAgora { jogador } => vender_agora(c, *jogador),
        Confirmar::Aposentar { jogador, sucessor } => aposentar(c, *jogador, *sucessor),
        Confirmar::AceitarEmprego { item, acao } => aceitar_emprego(c, *item, *acao),
        Confirmar::SairSemSalvar => sair_sem_salvar(c),
        Confirmar::Obra { tipo } => obra(c, *tipo),
        Confirmar::AbrirBak { .. } => None,
    };
    if let Some(d) = d {
        dialogo(p, f, &d);
    }
}

fn dd(d: uaifoot_core::Date) -> String {
    format!("{:02}/{:02}", d.day(), d.month())
}

fn dmy(d: uaifoot_core::Date) -> String {
    format!("{:02}/{:02}/{}", d.day(), d.month(), d.year())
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
            Kind::Secondary,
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
        ..Dialogo::default()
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
        ..Dialogo::default()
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
            "Seu patrimônio: {} → {}.",
            ui::money(saldo),
            ui::money(saldo - custo)
        )],
        alternativa: None,
        acao: (
            trf!("Inscrever · {}", ui::money(custo)),
            Some(Action::Um(crate::um::Acao::Curso(CursoTecnico::Licenca))),
        ),
        bloqueio,
        ..Dialogo::default()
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
                valor: format!("{} → {}", rep(v.reputacao), rep(v.reputacao_depois)),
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
            trf!("A carreira continua: o mundo segue sem você no {}.", clube),
            tr!("Não dá para desfazer.").to_owned(),
        ],
        alternativa: None,
        acao: (acao, v.pode_pagar.then_some(Action::Resign)),
        bloqueio,
        ..Dialogo::default()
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
        tabela: Some(Tabela {
            titulo: tr!("Mês corrente com a parcela").to_uppercase(),
            linhas: vec![
                (
                    trf!("Resultado de {}", mes_nome(w.data.month())),
                    mes(v.resultado_mes.0),
                    cor_de(v.resultado_mes.0),
                ),
                (
                    trf!(
                        "Resultado com a parcela ({})",
                        mes_nome(v.primeira_parcela.month())
                    ),
                    mes(v.resultado_com_parcela.0),
                    cor_de(v.resultado_com_parcela.0),
                ),
            ],
            rodape: Some((
                trf!(
                    "Saldo de {} vai a {} hoje",
                    ui::money(v.caixa_atual.0),
                    ui::money(v.caixa_depois.0)
                ),
                (v.resultado_com_parcela.0 < 0)
                    .then(|| (tr!("diretoria vê").to_owned(), ui::WARN())),
            )),
        }),
        faixa: Some(
            tr!("Atrasar parcela derruba a confiança da diretoria. Quitar antes não tem multa.")
                .to_owned(),
        ),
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
        ..Dialogo::default()
    })
}

/// O mês abreviado ("Jan"), o mesmo dos gráficos de Finanças.
fn mes_nome(m: u8) -> &'static str {
    super::gestao::meses()[usize::from(m.clamp(1, 12) - 1)]
}

/// Verde para ganho, vermelho para perda (o vermelho de texto).
fn cor_de(v: i64) -> Color {
    if v < 0 {
        ui::DANGER_TEXT()
    } else {
        ui::ACCENT()
    }
}

/// O atleta na lista do Elenco (`squad_dto`), com o salário e o contrato.
fn do_elenco(c: &crate::career::Career, id: u32) -> Option<uaifoot_engine::dto::SquadPlayerDto> {
    let s = c.squad().ok()?;
    s.professionals
        .into_iter()
        .chain(s.youth)
        .find(|p| p.id == id)
}

/// Os anos de contrato que a renovação oferece (70).
pub const ANOS_RENOVAR: [u8; 3] = [1, 2, 3];

/// 70: renovar o contrato (`renovacao_view`) com o − e + do salário e os
/// anos. Cada clique troca a confirmação por outra com os termos novos.
fn renovar(c: &crate::career::Career, id: u32, salario: i64, anos: u8) -> Option<Dialogo> {
    use uaifoot_core::Money;
    use uaifoot_core::mercado::pedidos::PedidoMercado;
    use uaifoot_engine::views::confirmacoes::RespostaPrevista as R;
    let w = &c.session.sim_state().world;
    let jogador = uaifoot_core::PlayerId(id);
    let base = uaifoot_engine::views::confirmacoes::renovacao_view(w, jogador, None).ok()??;
    let termos = uaifoot_core::mercado::ofertas::TermosJogador {
        salario: Money(salario),
        anos,
        luvas: base.pedido.luvas,
    };
    let v =
        uaifoot_engine::views::confirmacoes::renovacao_view(w, jogador, Some(termos)).ok()??;
    let a = do_elenco(c, id)?;
    let passo = super::proposta::passo(v.pedido.salario);
    let com = move |salario: i64, anos: u8| {
        Action::Confirmar(Some(Confirmar::Renovar {
            jogador: id,
            salario,
            anos,
        }))
    };
    let (chance, pct, cor) = match v.resposta {
        R::Aceita if salario >= v.pedido.salario.0 => {
            (tr!("Alta: é o que ele pediu").to_owned(), 90, ui::ACCENT())
        }
        R::Aceita => (
            tr!("Alta: chega ao que ele aceita").to_owned(),
            80,
            ui::ACCENT(),
        ),
        R::Contraproposta => (
            tr!("Média: ele volta com uma contraproposta").to_owned(),
            50,
            ui::WARN(),
        ),
        R::Recusa => (
            tr!("Baixa: longe do que ele pede").to_owned(),
            10,
            ui::DANGER_TEXT(),
        ),
    };
    let pct_teto = if v.teto_folha.0 > 0 {
        v.folha_nova.0.saturating_mul(100) / v.teto_folha.0
    } else {
        0
    };
    let (pedido, atual, fim, folha_atual, folha_nova, cabe) = (
        v.pedido.salario.0,
        v.salario_atual.0,
        v.fim_novo,
        v.folha_atual.0,
        v.folha_nova.0,
        v.cabe,
    );
    let miolo: Miolo = Box::new(move |p: P, f: &Fonts| {
        p.spawn(Node {
            width: Val::Percent(100.0),
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(10),
            ..row(10)
        })
        .with_children(|p| {
            caixa(p, |p| {
                txt(p, &f.bold, 12.0, ui::MUTED(), tr!("Salário").to_uppercase());
                p.spawn(Node {
                    align_items: AlignItems::Center,
                    ..row(10)
                })
                .with_children(|p| {
                    if salario > passo {
                        button(p, f, Kind::Secondary, "−", com(salario - passo, anos), None);
                    } else {
                        ui::button_off(p, f, Kind::Secondary, "−", None, tr!("Já no mínimo"), "");
                    }
                    txt(
                        p,
                        &f.bold,
                        18.0,
                        ui::TEXT(),
                        trf!("{}/mês", ui::money(salario)),
                    );
                    button(p, f, Kind::Secondary, "+", com(salario + passo, anos), None);
                });
                txt(
                    p,
                    &f.regular,
                    13.0,
                    ui::MUTED(),
                    trf!(
                        "pede {} · ganha hoje {}",
                        ui::money(pedido),
                        ui::money(atual)
                    ),
                );
            });
            caixa(p, |p| {
                txt(p, &f.bold, 12.0, ui::MUTED(), tr!("Duração").to_uppercase());
                p.spawn(row(6)).with_children(|p| {
                    for n in ANOS_RENOVAR {
                        let k = if n == anos { Kind::ChipOn } else { Kind::Chip };
                        let t = if n == 1 {
                            tr!("1 ano").to_owned()
                        } else {
                            trf!("{} anos", n)
                        };
                        button(p, f, k, &t, com(salario, n), None);
                    }
                });
                txt(p, &f.regular, 13.0, ui::MUTED(), trf!("até {}", dmy(fim)));
            });
        });
        caixa(p, |p| {
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                ..row(8)
            })
            .with_children(|p| {
                txt(
                    p,
                    &f.bold,
                    12.0,
                    ui::MUTED(),
                    tr!("Chance de aceitar").to_uppercase(),
                );
                txt(p, &f.bold, 13.0, cor, chance.clone());
            });
            ui::meter(p, pct, cor);
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..row(8)
            })
            .with_children(|p| {
                txt(
                    p,
                    &f.regular,
                    13.0,
                    ui::TEXT(),
                    trf!(
                        "Folha passa de {} para {} ({}% do teto)",
                        ui::money(folha_atual),
                        ui::money(folha_nova),
                        pct_teto
                    ),
                );
                let (t, cor) = if cabe {
                    (tr!("cabe"), ui::ACCENT())
                } else {
                    (tr!("estoura"), ui::DANGER_TEXT())
                };
                super::pill(p, f, t, cor);
            });
        });
    });
    let faixa = match v.liberada_em {
        Some(d) => trf!("Ele recusou há pouco: volta a negociar em {}.", dd(d)),
        None => tr!("Se ele recusar, só volta a negociar daqui a 30 dias.").to_owned(),
    };
    Some(Dialogo {
        tom: Tom::Acao,
        contexto: tr!("Renovar contrato").to_uppercase(),
        titulo: trf!("Renovar com {} ({})", a.name, crate::i18n::td(&a.pos)),
        termos: trf!(
            "{} anos · força {} · contrato atual acaba em {}",
            a.age,
            a.overall,
            dmy(v.fim_atual)
        ),
        miolo: Some(miolo),
        faixa: Some(faixa),
        acao: (
            trf!("Renovar · {}/mês", ui::money(salario)),
            Some(super::mercado::mercado(PedidoMercado::Renovar {
                jogador,
                termos,
            })),
        ),
        bloqueio: v.bloqueio.map(|b| crate::i18n::td(b).to_owned()),
        ..Dialogo::default()
    })
}

/// Um quadro elevado com borda (os blocos do miolo da 70).
fn caixa(p: P, corpo: impl FnOnce(P)) {
    p.spawn((
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(220),
            padding: UiRect::all(px(14)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..col(8)
        },
        BackgroundColor(ui::ELEVATED()),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(corpo);
}

/// 70b: vender já ao clube da IA que mais paga (`comprador_imediato`).
fn vender_agora(c: &crate::career::Career, id: u32) -> Option<Dialogo> {
    use uaifoot_core::mercado::pedidos::{self, PedidoMercado};
    let w = &c.session.sim_state().world;
    let jogador = uaifoot_core::PlayerId(id);
    let a = do_elenco(c, id)?;
    let (_, valor) = pedidos::comprador_imediato(w, jogador)?;
    let mercado = uaifoot_core::mercado::ofertas::valor_de_mercado(w, jogador);
    let pct = if mercado.0 > 0 {
        valor.0.saturating_mul(100) / mercado.0
    } else {
        0
    };
    // quem fica na posição: o mais forte do elenco na mesma posição
    let fica = c.squad().ok().and_then(|s| {
        s.professionals
            .into_iter()
            .filter(|p| p.id != id && p.pos == a.pos)
            .max_by_key(|p| p.overall)
    });
    let pedido = PedidoMercado::VenderAgora { jogador };
    let bloqueio = pedidos::validar(w, &pedido)
        .err()
        .map(crate::erros::mensagem);
    let mut depois = vec![match fica {
        Some(x) => trf!(
            "Ele sai do elenco hoje; quem fica na posição é {} ({}).",
            x.name,
            x.overall
        ),
        None => tr!("Ele sai do elenco hoje; ninguém fica na posição dele.").to_owned(),
    }];
    depois.push(tr!("Pôr à venda espera propostas pelo valor cheio.").to_owned());
    depois.push(tr!("Não dá para desfazer.").to_owned());
    let listar = PedidoMercado::Listar {
        jogador,
        listagem: Some(uaifoot_core::mercado::Listagem::AVenda),
    };
    Some(Dialogo {
        tom: Tom::Perigo,
        contexto: tr!("Mercado").to_uppercase(),
        titulo: trf!("Vender {} ({}) agora?", a.name, crate::i18n::td(&a.pos)),
        termos: trf!(
            "Ao clube da IA que mais paga · {}% do valor de mercado",
            pct
        ),
        blocos: vec![
            Bloco {
                rotulo: tr!("Entra no saldo").to_uppercase(),
                valor: ui::money(valor.0),
                sub: tr!("hoje, de uma vez").to_owned(),
                cor: ui::ACCENT(),
            },
            Bloco {
                rotulo: tr!("Abaixo do valor").to_uppercase(),
                valor: ui::money((mercado.0 - valor.0).max(0)),
                sub: trf!("valor de mercado {}", ui::money(mercado.0)),
                cor: ui::DANGER_TEXT(),
            },
            Bloco {
                rotulo: tr!("Folha").to_uppercase(),
                valor: format!("− {}", ui::money(a.salary.map_or(0, |s| s.0))),
                sub: tr!("por mês").to_owned(),
                cor: ui::TEXT(),
            },
        ],
        depois_titulo: tr!("O que acontece").to_owned(),
        depois,
        alternativa: Some((
            tr!("Pôr à venda").to_owned(),
            super::mercado::mercado(listar),
            Kind::Secondary,
        )),
        acao: (
            trf!("Vender por {}", ui::money(valor.0)),
            Some(super::mercado::mercado(pedido)),
        ),
        bloqueio,
        ..Dialogo::default()
    })
}

/// Os jovens do elenco que podem suceder `id` (70c): mesmo setor, até
/// [`IDADE_SUCESSOR`](uaifoot_core::mercado::pedidos::IDADE_SUCESSOR), do
/// mais jovem ao mais velho.
pub fn sucessores(c: &crate::career::Career, id: u32) -> Vec<uaifoot_engine::dto::SquadPlayerDto> {
    let Some(s) = c.squad().ok() else {
        return Vec::new();
    };
    let Some(sector) = s
        .professionals
        .iter()
        .chain(&s.youth)
        .find(|p| p.id == id)
        .map(|p| p.sector)
    else {
        return Vec::new();
    };
    let mut v: Vec<_> = s
        .professionals
        .into_iter()
        .chain(s.youth)
        .filter(|p| {
            p.id != id
                && p.sector == sector
                && p.age <= uaifoot_core::mercado::pedidos::IDADE_SUCESSOR
        })
        .collect();
    v.sort_by_key(|p| (p.age, p.id));
    v
}

/// 70c: encerrar a carreira do veterano, com o sucessor escolhido; "Trocar
/// sucessor" passa ao próximo da lista (e, no fim, a nenhum).
fn aposentar(c: &crate::career::Career, id: u32, sucessor: Option<u32>) -> Option<Dialogo> {
    use uaifoot_core::mercado::pedidos::{self, PedidoMercado};
    let w = &c.session.sim_state().world;
    let jogador = uaifoot_core::PlayerId(id);
    let a = do_elenco(c, id)?;
    let lista = sucessores(c, id);
    let atual = sucessor.and_then(|s| lista.iter().find(|p| p.id == s));
    let proximo = match atual {
        None => lista.first().map(|p| p.id),
        Some(x) => lista
            .iter()
            .skip_while(|p| p.id != x.id)
            .nth(1)
            .map(|p| p.id),
    };
    let pedido = PedidoMercado::Aposentar {
        jogador,
        sucessor: sucessor.map(uaifoot_core::PlayerId),
    };
    let bloqueio = pedidos::validar(w, &pedido)
        .err()
        .map(crate::erros::mensagem);
    let fim = w.mercado.contratos.get(&jogador).map(|k| k.fim.year());
    let sucessor_bloco = match atual {
        Some(x) => Bloco {
            rotulo: tr!("Sucessor").to_uppercase(),
            valor: x.name.clone(),
            sub: trf!("{}, {} anos · +20 de moral", crate::i18n::td(&x.pos), x.age),
            cor: ui::TEXT(),
        },
        None => Bloco {
            rotulo: tr!("Sucessor").to_uppercase(),
            valor: tr!("Nenhum").to_owned(),
            sub: tr!("ninguém ganha a moral").to_owned(),
            cor: ui::MUTED(),
        },
    };
    Some(Dialogo {
        tom: Tom::Perigo,
        contexto: tr!("Elenco").to_uppercase(),
        titulo: trf!(
            "Encerrar a carreira de {} ({})?",
            a.name,
            crate::i18n::td(&a.pos)
        ),
        termos: trf!(
            "{} anos · força {} · contrato até {} · pode se aposentar a partir dos {}",
            a.age,
            a.overall,
            fim.map_or_else(|| "—".to_owned(), |y| y.to_string()),
            pedidos::IDADE_APOSENTAR
        ),
        blocos: vec![
            Bloco {
                rotulo: tr!("Folha").to_uppercase(),
                valor: format!("− {}", ui::money(a.salary.map_or(0, |s| s.0))),
                sub: tr!("por mês, a partir de hoje").to_owned(),
                cor: ui::ACCENT(),
            },
            sucessor_bloco,
            Bloco {
                rotulo: tr!("Depois").to_uppercase(),
                valor: tr!("vira técnico").to_owned(),
                sub: tr!("técnico da IA no mundo").to_owned(),
                cor: ui::TEXT(),
            },
        ],
        depois_titulo: tr!("Não dá para desfazer").to_owned(),
        depois: vec![
            tr!("Ele sai do elenco e não volta a jogar.").to_owned(),
            trf!(
                "O sucessor precisa ter até {} anos; troque na lista do Elenco.",
                pedidos::IDADE_SUCESSOR
            ),
        ],
        alternativa: (!lista.is_empty()).then(|| {
            (
                tr!("Trocar sucessor").to_owned(),
                Action::Confirmar(Some(Confirmar::Aposentar {
                    jogador: id,
                    sucessor: proximo,
                })),
                Kind::Secondary,
            )
        }),
        acao: (
            trf!("Aposentar {}", a.name.split(' ').next().unwrap_or(&a.name)),
            Some(super::mercado::mercado(pedido)),
        ),
        bloqueio,
        ..Dialogo::default()
    })
}

/// 71b: trocar de clube pela proposta do item da Caixa (técnico empregado).
fn aceitar_emprego(c: &crate::career::Career, item: u32, acao: u8) -> Option<Dialogo> {
    let w = &c.session.sim_state().world;
    let i = w.inbox.get(uaifoot_core::InboxItemId(item)).ok()?;
    let o = i.proposta?;
    let novo = super::mercado::clube(w, o.clube);
    let atual_id = c.my_club()?;
    let atual = super::mercado::clube(w, atual_id);
    let contrato = c.career_view().contrato;
    let hoje = contrato.map_or(0, |k| k.salary.0);
    let salario = o.termos.salario.0;
    let pct = if hoje > 0 {
        (salario - hoje).saturating_mul(100) / hoje
    } else {
        0
    };
    let divisao = super::ofertas::division_of(o.divisao, &c.club_country(o.clube.0));
    let anos = o.termos.duracao_anos;
    let multa = o.multa_troca.unwrap_or_default();
    let negociar = c
        .inbox()
        .iter()
        .find(|x| x.item_id == item)
        .and_then(|x| {
            x.actions
                .iter()
                .find(|a| a.direct && a.label_key == "negotiate")
        })
        .map(|a| a.action_id);
    Some(Dialogo {
        tom: Tom::Aviso,
        contexto: tr!("Proposta de emprego").to_uppercase(),
        titulo: trf!("Trocar o {} pelo {}?", atual, novo),
        termos: trf!(
            "{} · meta: terminar até {}º · contrato de {} ano(s)",
            divisao,
            o.meta_posicao,
            anos
        ),
        blocos: vec![
            Bloco {
                rotulo: tr!("Salário").to_uppercase(),
                valor: ui::money(salario),
                sub: if hoje > 0 {
                    trf!(
                        "hoje {} · {}{}%",
                        ui::money(hoje),
                        if pct >= 0 { "+" } else { "" },
                        pct
                    )
                } else {
                    String::new()
                },
                cor: if salario >= hoje {
                    ui::ACCENT()
                } else {
                    ui::DANGER_TEXT()
                },
            },
            Bloco {
                rotulo: trf!("Multa ao {}", atual).to_uppercase(),
                valor: ui::money(multa.0),
                sub: trf!("o {} paga", novo),
                cor: ui::TEXT(),
            },
            Bloco {
                rotulo: tr!("Meta").to_uppercase(),
                valor: trf!("até {}º", o.meta_posicao),
                sub: divisao,
                cor: ui::TEXT(),
            },
        ],
        depois_titulo: tr!("O que acontece").to_owned(),
        depois: vec![
            trf!("Você sai do {} hoje e assume o {} amanhã.", atual, novo),
            trf!(
                "O {} fica com o auxiliar até contratar outro técnico.",
                atual
            ),
            tr!("Não dá para voltar atrás.").to_owned(),
        ],
        alternativa: negociar.map(|n| {
            (
                tr!("Contrapropor").to_owned(),
                Action::Respond(item, n),
                Kind::Secondary,
            )
        }),
        acao: (
            trf!("Aceitar o {}", novo),
            Some(Action::Respond(item, acao)),
        ),
        ..Dialogo::default()
    })
}

/// 71d: sair ao título com dias jogados desde o último save.
/// 85: o save que não abriu, o motivo e a cópia `.bak` íntegra com a data
/// dela; "Abrir a cópia .bak" (Enter) abre, "Abrir pasta" mostra os arquivos.
fn abrir_bak(g: &Game, slot: &str, motivo: &str) -> Option<Dialogo> {
    let bak = g.bak.as_ref()?;
    let meta = crate::career::list_saves()
        .into_iter()
        .find(|s| s.slot == slot)
        .unwrap_or_default();
    let data = dd(bak.today());
    let ano = bak.today().year();
    let clube = bak.home().club;
    let cores = clube
        .as_ref()
        .map(|c| bak.club_colors(c.id))
        .or(meta.colors.clone())
        .unwrap_or_else(|| {
            let (a, b) = ui::CLUB_FALLBACK;
            (a.into(), b.into())
        });
    let (nome, id) = clube.map_or((String::new(), None), |c| (c.name, Some(c.id)));
    let (sub, perde) = (
        trf!("{}/{} · confere", data, ano),
        trf!("Abrir a cópia perde só o que aconteceu depois de {}.", data),
    );
    let miolo: Miolo = Box::new(move |p: P, f: &Fonts| {
        super::sized_card(
            p,
            Node {
                width: Val::Percent(100.0),
                ..super::card_node()
            },
        )
        .with_children(|p| {
            p.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                width: Val::Percent(100.0),
                ..row(10)
            })
            .with_children(|p| {
                p.spawn(row(10)).with_children(|p| {
                    ui::crest(p, f, &nome, id, &cores, 36.0);
                    p.spawn(col(2)).with_children(|p| {
                        txt(p, &f.bold, 15.0, ui::TEXT(), tr!("Cópia .bak"));
                        txt(p, &f.regular, 13.0, ui::MUTED(), sub.clone());
                    });
                });
                super::pill(p, f, tr!("íntegra"), ui::ACCENT());
            });
            txt(p, &f.regular, 13.0, ui::MUTED(), perde.clone());
        });
    });
    let termos = [meta.club.as_str(), meta.date.as_str()]
        .iter()
        .filter(|s| !s.is_empty() && **s != "—")
        .copied()
        .collect::<Vec<_>>()
        .join(" · ");
    Some(Dialogo {
        tom: Tom::Perigo,
        contexto: tr!("Saves").to_uppercase(),
        titulo: tr!("Não deu para abrir o save").to_owned(),
        termos,
        tabela: Some(Tabela {
            titulo: String::new(),
            linhas: vec![(tr!("Motivo").to_owned(), motivo.to_owned(), ui::TEXT())],
            rodape: None,
        }),
        miolo: Some(miolo),
        // a pasta só existe no desktop
        alternativa: (!cfg!(target_arch = "wasm32")).then(|| {
            (
                tr!("Abrir pasta").to_owned(),
                Action::OpenSavesFolder,
                Kind::Ghost,
            )
        }),
        acao: (tr!("Abrir a cópia .bak").to_owned(), Some(Action::AbrirBak)),
        ..Dialogo::default()
    })
}

fn sair_sem_salvar(c: &crate::career::Career) -> Option<Dialogo> {
    let hoje = c.today();
    let (termos, perde, sub) = match c.salvo_em {
        Some(s) => {
            let dias = hoje.days().saturating_sub(s.days());
            (
                trf!(
                    "O último save é de {} · {} dia(s) de jogo atrás",
                    dd(s),
                    dias
                ),
                trf!("{} dia(s) de jogo", dias),
                trf!("o que aconteceu desde {}", dd(s)),
            )
        }
        None => (
            tr!("Esta carreira ainda não foi salva.").to_owned(),
            tr!("a carreira inteira").to_owned(),
            tr!("desde o começo").to_owned(),
        ),
    };
    let autosave = match c.autosave_days() {
        0 => tr!("desligado").to_owned(),
        1 => tr!("todo dia").to_owned(),
        7 => tr!("toda semana").to_owned(),
        n => trf!("a cada {} dias", n),
    };
    Some(Dialogo {
        tom: Tom::Aviso,
        contexto: tr!("Sair ao título").to_uppercase(),
        titulo: tr!("Sair sem salvar?").to_owned(),
        termos,
        blocos: vec![
            Bloco {
                rotulo: tr!("Perde").to_uppercase(),
                valor: perde,
                sub,
                cor: ui::DANGER_TEXT(),
            },
            Bloco {
                rotulo: tr!("Autosave").to_uppercase(),
                valor: autosave,
                sub: tr!("muda em Configurações").to_owned(),
                cor: ui::TEXT(),
            },
        ],
        alternativa: Some((
            tr!("Sair sem salvar").to_owned(),
            Action::ExitNoSave,
            Kind::Danger,
        )),
        acao: (tr!("Salvar e sair").to_owned(), Some(Action::SaveAndExit)),
        ..Dialogo::default()
    })
}

/// O que a obra entrega ao terminar (72b).
fn ganho_da_obra(
    t: uaifoot_core::gestao::estadio::TipoObra,
    v: &uaifoot_engine::views::MeuClubeView,
) -> (String, String) {
    use uaifoot_core::gestao::estadio::TipoObra as T;
    match t {
        T::Ct => (
            trf!("CT {}/{}", v.ct + 1, v.nivel_max),
            tr!("treinos rendem mais").to_owned(),
        ),
        T::Base => (
            trf!("Base {}/{}", v.base + 1, v.nivel_max),
            tr!("a base revela mais").to_owned(),
        ),
        T::AmpliacaoArquibancada | T::AmpliacaoCadeiras | T::Camarotes => (
            tr!("mais lugares").to_owned(),
            tr!("mais renda por jogo").to_owned(),
        ),
        T::Cobertura => (
            tr!("cobertura").to_owned(),
            tr!("público fiel na chuva").to_owned(),
        ),
        T::Gramado => (
            tr!("gramado novo").to_owned(),
            tr!("menos lesões").to_owned(),
        ),
        T::Iluminacao => (
            tr!("iluminação").to_owned(),
            tr!("jogos à noite").to_owned(),
        ),
    }
}

/// 72b: iniciar uma obra (o custo sai do caixa e não se cancela).
fn obra(
    c: &crate::career::Career,
    tipo: uaifoot_core::gestao::estadio::TipoObra,
) -> Option<Dialogo> {
    let w = &c.session.sim_state().world;
    let seed = c.session.sim_state().opcoes_fixas.seed;
    let v = uaifoot_engine::views::meu_clube_view(w, seed)?;
    let o = v.obras.iter().find(|o| o.tipo == tipo)?;
    let caixa = uaifoot_engine::views::financas_view(w).map_or(0, |f| f.caixa.0);
    let depois = caixa - o.custo.0;
    let fim = w.data.add_days(i32::from(o.dias)).unwrap_or(w.data);
    let (ganho, ganho_sub) = ganho_da_obra(tipo, &v);
    Some(Dialogo {
        tom: Tom::Aviso,
        contexto: tr!("Obras").to_uppercase(),
        titulo: trf!("Iniciar {}?", super::gestao::nome_obra(tipo)),
        termos: trf!("{} dias de obra · termina em {}", o.dias, dmy(fim)),
        blocos: vec![
            Bloco {
                rotulo: tr!("Custo").to_uppercase(),
                valor: ui::money(o.custo.0),
                sub: tr!("sai do caixa hoje").to_owned(),
                cor: ui::WARN(),
            },
            Bloco {
                rotulo: tr!("Saldo depois").to_uppercase(),
                valor: ui::money(depois),
                sub: trf!("hoje {}", ui::money(caixa)),
                cor: if depois < 0 {
                    ui::DANGER_TEXT()
                } else {
                    ui::WARN()
                },
            },
            Bloco {
                rotulo: tr!("Ao terminar").to_uppercase(),
                valor: ganho,
                sub: ganho_sub,
                cor: ui::ACCENT(),
            },
        ],
        faixa: Some(if depois < caixa / 4 {
            tr!("Saldo baixo deixa a diretoria em alerta. A obra não pode ser cancelada depois de começar.").to_owned()
        } else {
            tr!("A obra não pode ser cancelada depois de começar.").to_owned()
        }),
        acao: (
            trf!("Iniciar · {}", ui::money(o.custo.0)),
            o.bloqueio
                .is_none()
                .then_some(Action::Clube(PedidoClube::IniciarObra {
                    clube: v.clube,
                    tipo,
                })),
        ),
        bloqueio: o.bloqueio.map(|b| crate::i18n::td(b).to_owned()),
        ..Dialogo::default()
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
        .with_children(|p| {
            let icone = if d.tom == Tom::Acao { "?" } else { "!" };
            txt(p, &f.bold, 20.0, cor, icone)
        });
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
    if let Some(m) = &d.miolo {
        m(p, f);
    }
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
    if let Some(t) = &d.tabela {
        tabela(p, f, t);
    }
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
    if let Some(t) = &d.faixa {
        faixa(p, f, t);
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
                if let Some((t, a, k)) = &d.alternativa {
                    button(p, f, *k, t, a.clone(), None);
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
            if let Some((t, a, k)) = &d.alternativa {
                button(p, f, *k, t, a.clone(), None);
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

/// A tabela de duas colunas da 72: rótulo à esquerda, valor à direita.
fn tabela(p: P, f: &Fonts, t: &Tabela) {
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::all(px(14)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..col(8)
        },
        BackgroundColor(ui::ELEVATED()),
        BorderColor::all(ui::BORDER()),
    ))
    .with_children(|p| {
        txt(p, &f.bold, 12.0, ui::MUTED(), t.titulo.clone());
        let linha = |p: P, esq: P2, dir: P2| {
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..row(8)
            })
            .with_children(|p| {
                esq(p);
                dir(p);
            });
        };
        for (r, v, cor) in &t.linhas {
            linha(
                p,
                Box::new(|p| txt(p, &f.regular, 13.0, ui::TEXT(), r.clone())),
                Box::new(|p| txt(p, &f.bold, 13.0, *cor, v.clone())),
            );
        }
        if let Some((r, selo)) = &t.rodape {
            linha(
                p,
                Box::new(|p| txt(p, &f.regular, 13.0, ui::TEXT(), r.clone())),
                Box::new(|p| {
                    if let Some((s, cor)) = selo {
                        super::pill(p, f, s.clone(), *cor);
                    }
                }),
            );
        }
    });
}

/// Um pedaço de linha da [`tabela`].
type P2<'a> = Box<dyn FnOnce(P) + 'a>;

/// A faixa âmbar de uma linha, com o ponto à esquerda.
fn faixa(p: P, f: &Fonts, t: &str) {
    p.spawn((
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(px(12), px(10)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            align_items: AlignItems::Center,
            ..row(8)
        },
        BackgroundColor(ui::WARN().with_alpha(0.1)),
        BorderColor::all(ui::WARN().with_alpha(0.5)),
    ))
    .with_children(|p| {
        p.spawn((
            Node {
                width: px(6),
                height: px(6),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px(3)),
                ..default()
            },
            BackgroundColor(ui::WARN()),
        ));
        txt(p, &f.regular, 13.0, ui::TEXT(), t.to_owned());
    });
}

/// Tela 84: o aviso do autosave que falhou, no canto de baixo, sem travar o
/// jogo: o motivo, o último save bom e "Tentar de novo" (F5).
pub fn autosave_falhou(p: P, g: &Game, f: &Fonts) {
    let (Some(c), Some(motivo)) = (&g.career, &g.autosave_falhou) else {
        return;
    };
    let celular = phone();
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: px(if celular { 8 } else { 24 }),
            left: if celular { px(8) } else { Val::Auto },
            bottom: px(if celular { 72 } else { 24 }),
            width: if celular { Val::Auto } else { px(420) },
            padding: UiRect::all(px(16)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(12)),
            ..col(12)
        },
        BackgroundColor(ui::SURFACE()),
        BorderColor::all(ui::DANGER().with_alpha(0.7)),
        modal_shadow(),
        GlobalZIndex(40),
    ))
    .with_children(|p| {
        p.spawn(Node {
            align_items: AlignItems::Start,
            ..row(10)
        })
        .with_children(|p| {
            p.spawn((
                Node {
                    width: px(24),
                    height: px(24),
                    flex_shrink: 0.0,
                    border: UiRect::all(px(1.5)),
                    border_radius: BorderRadius::all(px(12)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(ui::DANGER().with_alpha(0.15)),
                BorderColor::all(ui::DANGER()),
            ))
            .with_children(|p| txt(p, &f.bold, 13.0, ui::DANGER_TEXT(), "!"));
            p.spawn(col(2)).with_children(|p| {
                txt(p, &f.bold, 15.0, ui::TEXT(), tr!("O autosave falhou"));
                txt(p, &f.regular, 13.0, ui::MUTED(), motivo.clone());
            });
        });
        let (bom, depois) = match c.salvo_em {
            Some(s) => {
                let dias = c.today().days().saturating_sub(s.days());
                (
                    trf!("{} · {} dia(s) de jogo atrás", dd(s), dias),
                    dd(s),
                )
            }
            None => (tr!("nenhum").to_owned(), tr!("o começo").to_owned()),
        };
        p.spawn((
            Node {
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::axes(px(10), px(8)),
                border_radius: BorderRadius::all(px(6)),
                width: Val::Percent(100.0),
                ..row(8)
            },
            BackgroundColor(ui::ELEVATED()),
        ))
        .with_children(|p| {
            txt(p, &f.regular, 13.0, ui::MUTED(), tr!("Último save bom"));
            txt(p, &f.bold, 13.0, ui::TEXT(), bom);
        });
        txt(
            p,
            &f.regular,
            13.0,
            ui::MUTED(),
            trf!(
                "Avançar continua, mas o que aconteceu depois de {} só fica na memória até um save dar certo.",
                depois
            ),
        );
        p.spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            width: Val::Percent(100.0),
            ..row(8)
        })
        .with_children(|p| {
            button(p, f, Kind::Ghost, tr!("Fechar"), Action::FecharAutosave, None);
            // o F5 já é o "Salvar" da barra; aqui só o clique
            button(p, f, Kind::Primary, tr!("Tentar de novo"), Action::Save, None);
        });
    });
}

/// Tela 85b: "Abrindo {clube}", com a barra e as etapas (✓ nas feitas, anel
/// na atual); Esc volta sem abrir.
pub fn abrindo(p: P, g: &Game, f: &Fonts) {
    let Some(ab) = &g.abrindo else {
        return;
    };
    let i = &ab.info;
    let mb = ab.bytes.as_ref().map(|b| {
        format!(
            "{},{} MB",
            b.len() / 1_000_000,
            b.len() % 1_000_000 / 100_000
        )
    });
    let etapas = [
        (tr!("Lendo o save"), mb.unwrap_or_default()),
        (
            tr!("Montando o mundo"),
            i.pack.split('@').next().unwrap_or_default().to_owned(),
        ),
        (tr!("Abrindo o Início"), String::new()),
    ];
    overlay(p).with_children(|p| {
        p.spawn((
            Node {
                width: px(480),
                max_width: Val::Percent(94.0),
                padding: UiRect::all(px(22)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(14)),
                ..col(14)
            },
            BackgroundColor(ui::SURFACE()),
            BorderColor::all(ui::BORDER()),
            modal_shadow(),
        ))
        .with_children(|p| {
            p.spawn(row(12)).with_children(|p| {
                super::titulo::save_crest(p, f, i, 44.0);
                p.spawn(col(2)).with_children(|p| {
                    let t = trf!("Abrindo {}", i.club);
                    txt(p, &f.bold, 17.0, ui::TEXT(), t);
                    let sub = format!("{} · {}", i.date, i.coach);
                    txt(p, &f.regular, 13.0, ui::MUTED(), sub);
                });
            });
            ui::meter(
                p,
                ab.etapa.saturating_mul(33).saturating_add(10),
                ui::ACCENT(),
            );
            for (n, (nome, extra)) in etapas.iter().enumerate() {
                let feita = usize::from(ab.etapa) > n + 1 || (ab.etapa == 2 && n == 0);
                let atual = !feita && (n == 0 && ab.etapa < 2 || n == 1 && ab.etapa == 2);
                p.spawn(Node {
                    align_items: AlignItems::Center,
                    ..row(10)
                })
                .with_children(|p| {
                    let (marca, cor) = if feita {
                        ("✓", ui::ACCENT())
                    } else if atual {
                        ("○", ui::ACCENT())
                    } else {
                        ("○", ui::MUTED())
                    };
                    txt(p, &f.bold, 14.0, cor, marca);
                    let tinta = if feita || atual {
                        ui::TEXT()
                    } else {
                        ui::MUTED()
                    };
                    let fonte = if feita || atual { &f.bold } else { &f.regular };
                    txt(p, fonte, 14.0, tinta, *nome);
                    if !extra.is_empty() && (feita || atual) {
                        txt(p, &f.regular, 13.0, ui::MUTED(), extra.clone());
                    }
                });
            }
            p.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                width: Val::Percent(100.0),
                ..row(10)
            })
            .with_children(|p| {
                txt(
                    p,
                    &f.regular,
                    13.0,
                    ui::MUTED(),
                    tr!("Esc volta sem abrir."),
                );
                let esc = Some((KeyCode::Escape, "Esc"));
                button(
                    p,
                    f,
                    Kind::Ghost,
                    tr!("Cancelar"),
                    Action::CancelarAbrir,
                    esc,
                );
            });
        });
    });
}
