//! Épico 11: o mercado. Textos da Caixa e do feed e a tela Contratações; só
//! lê as Views do motor e manda pedidos.

use bevy::prelude::*;
use uaifoot_core::mercado::pedidos::{self, PedidoMercado};
use uaifoot_core::mercado::{Assunto, Aviso, Etapa, Fase, Listagem, TipoOferta, ofertas};
use uaifoot_core::{ClubId, Date, InboxItemId, Money, PlayerId, World};
use uaifoot_engine::views::{self as v, BuscaFiltro, MercadoLinha};

use super::{
    P, badge, card_node, cell, num, pill, player_link, sized_card, sort_head, text, title_mono,
};
use crate::career::Career;
use crate::ui::{self, Fonts, Kind, button, label, row, txt};
use crate::{Action, Game};

/// O nome do clube.
pub(super) fn clube(world: &World, id: ClubId) -> String {
    world
        .clubes
        .get(id)
        .ok()
        .and_then(|c| world.nomes.get(c.nome).ok())
        .unwrap_or("?")
        .to_owned()
}

/// O nome do atleta.
fn nome(world: &World, id: uaifoot_core::PlayerId) -> String {
    world
        .jogadores
        .get(id)
        .ok()
        .and_then(|p| world.nomes.get(p.nome).ok())
        .unwrap_or("?")
        .to_owned()
}

/// Título e texto de um item do mercado na Caixa de entrada.
pub fn inbox_text(world: &World, item: u32) -> (&'static str, String) {
    match world.mercado.itens.get(&InboxItemId(item)) {
        Some(Assunto::Alerta { jogador, meses }) => (
            tr!("Contrato perto do fim"),
            trf!(
                "O contrato de {} acaba em {} meses. Renove pela Central de contratos ou ele sai livre.",
                nome(world, *jogador),
                meses
            ),
        ),
        Some(Assunto::Aviso {
            jogador,
            clube: c,
            aviso,
        }) => {
            let (j, c) = (nome(world, *jogador), clube(world, *c));
            match aviso {
                Aviso::RecusaClube => (
                    tr!("Proposta recusada"),
                    trf!("{} recusou a proposta por {}.", c, j),
                ),
                Aviso::RecusaJogador => (
                    tr!("Contrato recusado"),
                    trf!("{} recusou o contrato oferecido.", j),
                ),
                Aviso::Desistencia => (
                    tr!("Negociação encerrada"),
                    trf!(
                        "{} desistiu de {}: a contraproposta passou do que pode pagar.",
                        c,
                        j
                    ),
                ),
                Aviso::Concluida => (
                    tr!("Negócio fechado"),
                    trf!("Negócio de {} concluído ({}).", j, c),
                ),
                Aviso::Cancelada => (
                    tr!("Negociação cancelada"),
                    trf!("A negociação de {} caiu: a situação do atleta mudou.", j),
                ),
                Aviso::LeilaoVencido => (
                    tr!("Leilão vencido"),
                    trf!("Seu lance venceu o leilão: {} chega do {}.", j, c),
                ),
            }
        }
        Some(Assunto::Pedido { jogador, pedido }) => {
            use uaifoot_core::mercado::TipoPedido as T;
            let j = nome(world, *jogador);
            let s = uaifoot_core::mercado::satisfacao::atual(world, *jogador);
            let (t, o) = match pedido {
                T::Aumento => (tr!("Pedido de aumento"), tr!("quer ganhar mais")),
                T::Renovacao => (tr!("Pedido de renovação"), tr!("quer renovar o contrato")),
                T::Saida => (tr!("Pedido de saída"), tr!("quer ser negociado")),
                T::Rescisao => (tr!("Pedido de rescisão"), tr!("quer rescindir o contrato")),
            };
            (
                t,
                format!(
                    "{}\n{}",
                    trf!("{} {} (satisfação {}%).", j, o, s),
                    consequencias(*pedido)
                ),
            )
        }
        Some(Assunto::Oferta { oferta, fase }) => {
            let Some(o) = world.mercado.ofertas.get(oferta) else {
                return (tr!("Mercado"), tr!("Negociação encerrada.").into());
            };
            let j = nome(world, o.jogador);
            let money = |v: uaifoot_core::Money| crate::ui::money(v.0);
            match (fase, o.etapa) {
                (Fase::ContrapropostaClube, Etapa::ContrapropostaClube { valor }) => (
                    tr!("Contraproposta do clube"),
                    trf!(
                        "{} pede {} por {} (você ofereceu {}).",
                        o.vendedor.map_or_else(String::new, |v| clube(world, v)),
                        money(valor),
                        j,
                        money(o.valor)
                    ),
                ),
                (Fase::Recebida, _) => (
                    tr!("Proposta por um atleta seu"),
                    trf!(
                        "{} oferece {} por {}. Contrapropor pede 25% a mais.",
                        clube(world, o.comprador),
                        money(o.valor),
                        j
                    ),
                ),
                (Fase::Pessoal, _) => {
                    let e =
                        uaifoot_core::mercado::ofertas::exigencia(world, o.jogador, o.comprador);
                    (
                        tr!("Acerte com o atleta"),
                        trf!(
                            "Clube de acordo. {} pede {}/mês por {} ano(s) e {} de luvas. Aceitar o pedido envia essa proposta; outra oferta pela tela Contratações.",
                            j,
                            money(e.salario),
                            e.anos,
                            money(e.luvas)
                        ),
                    )
                }
                (Fase::ContrapropostaJogador, Etapa::ContrapropostaJogador { termos }) => (
                    tr!("O atleta quer mais"),
                    trf!(
                        "{} topa por {}/mês, {} ano(s) e {} de luvas.",
                        j,
                        money(termos.salario),
                        termos.anos,
                        money(termos.luvas)
                    ),
                ),
                _ => (tr!("Mercado"), trf!("Negociação de {} já avançou.", j)),
            }
        }
        Some(Assunto::Peneira) => {
            let n = world
                .mercado
                .peneira
                .as_ref()
                .map_or(0, |p| p.candidatos.len());
            (
                tr!("Peneira da base"),
                trf!(
                    "{} jovem(ns) esperam avaliação. Escolha quem entra nos juniores em Treinos & Base; sem decisão, aprovam-se os de maior potencial que couberem.",
                    n
                ),
            )
        }
        None => (tr!("Mercado"), tr!("Assunto do mercado encerrado.").into()),
    }
}

/// Item 13 (16/12/2026): o que cada resposta ao pedido faz, antes da
/// escolha, com os números do motor (`satisfacao::consequencias`).
fn consequencias(pedido: uaifoot_core::mercado::TipoPedido) -> String {
    use uaifoot_core::mercado::{TipoPedido as T, TipoPromessa, satisfacao};
    let q = satisfacao::consequencias(pedido);
    let sinal = |v: i32| format!("{v:+}");
    let atender = match pedido {
        T::Aumento | T::Renovacao => trf!(
            "Atender: renova com aumento; satisfação {}.",
            sinal(q.atender_satisfacao)
        ),
        T::Saida => trf!(
            "Atender: vai para a lista de venda; satisfação {}.",
            sinal(q.atender_satisfacao)
        ),
        T::Rescisao => tr!("Atender: ele sai de graça hoje e o salário deixa a folha.").into(),
    };
    let promessa = match q.promessa {
        TipoPromessa::Contrato => trf!("melhorar o contrato em {} dias", q.promessa_dias),
        TipoPromessa::Jogar { jogos } => {
            trf!("escalá-lo em {} jogos em {} dias", jogos, q.promessa_dias)
        }
    };
    let prometer = trf!(
        "Prometer: {}; satisfação {} agora, {} se cumprir, {} se quebrar ({} nos amigos).",
        promessa,
        sinal(q.prometer_satisfacao),
        sinal(q.promessa_cumprida),
        sinal(q.promessa_quebrada),
        sinal(q.promessa_quebrada_amigos)
    );
    let mut recusar = trf!(
        "Recusar (ou não responder no prazo): satisfação {}.",
        sinal(q.recusar_satisfacao)
    );
    if pedido == T::Rescisao {
        recusar.push(' ');
        recusar.push_str(&trf!(
            "A moral cai {} (rende menos em campo), os amigos perdem {} de satisfação e ele volta a pedir se seguir insatisfeito.",
            sinal(q.recusar_moral as i32),
            sinal(q.recusar_amigos)
        ));
    }
    format!("{atender}\n{prometer}\n{recusar}")
}

/// `(etiqueta, texto)` de um evento do mercado da bola no feed; `subjects`
/// traz a chave do subtipo primeiro.
pub fn feed_text(subjects: &[String]) -> Option<(&'static str, String)> {
    let s = |i: usize| subjects.get(i).map_or("", String::as_str);
    let (clube, jogador) = (s(1), s(2));
    // os valores chegam em centavos (`sujeitos_evento` no motor)
    let rs = |i: usize| {
        s(i).parse()
            .map_or_else(|_| s(i).to_owned(), crate::ui::money_feed)
    };
    Some(match s(0) {
        "contratoVencendo" => (
            tr!("Contratos"),
            trf!(
                "Contrato de {} ({}) acaba em {} meses.",
                jogador,
                clube,
                s(3)
            ),
        ),
        "liberado" => (
            tr!("Mercado"),
            trf!("{} deixa o {} ao fim do contrato.", jogador, clube),
        ),
        "renovado" => (
            tr!("Mercado"),
            trf!("{} renova com {} por {} ano(s).", clube, jogador, s(3)),
        ),
        "transferencia" if s(3) == "livre" => (
            tr!("Mercado"),
            trf!("{} contrata {}, que estava sem clube.", clube, jogador),
        ),
        "transferencia" => (
            tr!("Mercado"),
            trf!("{} compra {} do {} por {}.", clube, jogador, s(3), rs(4)),
        ),
        "emprestimo" => (
            tr!("Mercado"),
            trf!("{} vai emprestado do {} ao {}.", jogador, s(3), clube),
        ),
        "propostaRecusada" => (
            tr!("Mercado"),
            trf!("{} recusa {} por {}.", clube, rs(3), jogador),
        ),
        "recorde" => (
            tr!("Recorde"),
            trf!(
                "{} é a maior venda da história: {} ao {}.",
                jogador,
                rs(3),
                clube
            ),
        ),
        "rumor" => (
            tr!("Rumor"),
            trf!("Rumor: {} estaria de olho em {}.", clube, jogador),
        ),
        "pedido" => (
            tr!("Elenco"),
            trf!("{} pediu uma conversa com o técnico.", jogador),
        ),
        "promessaQuebrada" => (
            tr!("Elenco"),
            trf!("{} ({}) cobra a promessa não cumprida.", jogador, clube),
        ),
        "estrela" => (
            tr!("Estrela"),
            trf!("{} ({}) virou estrela.", jogador, clube),
        ),
        "leilao" => (
            tr!("Leilão"),
            trf!(
                "{} põe {} em leilão. Lances em Contratações.",
                clube,
                jogador
            ),
        ),
        "rumorDesmentido" => (
            tr!("Rumor"),
            trf!("Desmentido: {} não fecha com {}.", clube, jogador),
        ),
        _ => return None,
    })
}

// ================================================================ Contratações (story 11.6)

/// Quantas negociações esperam uma decisão do usuário (o número na barra).
pub fn decisoes(c: &Career) -> usize {
    let w = &c.session.sim_state().world;
    v::propostas_view(w)
        .iter()
        .filter(|p| p.item.is_some() && p.resposta_na_fila.is_none())
        .count()
}

fn dm(d: Date) -> String {
    format!("{:02}/{:02}", d.day(), d.month())
}

fn mercado(p: PedidoMercado) -> Action {
    Action::Mercado(p)
}

fn propor(jogador: PlayerId, tipo: TipoOferta, valor: Money) -> Action {
    mercado(PedidoMercado::Propor {
        jogador,
        tipo,
        valor,
        parcelas: 1,
        revenda_bps: 0,
        bonus: Money::ZERO,
    })
}

/// O pedido já está na fila do dia?
fn na_fila(w: &World, f: impl Fn(&PedidoMercado) -> bool) -> bool {
    pedidos::na_fila(w).any(f)
}

/// Algum pedido na fila mexe na negociação `oferta` (desistir, contrato)?
fn oferta_na_fila(w: &World, oferta: u32) -> bool {
    na_fila(
        w,
        |q| matches!(q, PedidoMercado::Desistir { oferta: o } | PedidoMercado::OferecerContrato { oferta: o, .. } if *o == oferta),
    )
}

fn do_pedido(p: &PedidoMercado) -> Option<PlayerId> {
    match p {
        PedidoMercado::Observar { jogador, .. }
        | PedidoMercado::Propor { jogador, .. }
        | PedidoMercado::ProporComTermos { jogador, .. }
        | PedidoMercado::Renovar { jogador, .. }
        | PedidoMercado::Listar { jogador, .. }
        | PedidoMercado::VenderAgora { jogador }
        | PedidoMercado::ExercerOpcao { jogador } => Some(*jogador),
        PedidoMercado::Multar { jogador, .. } | PedidoMercado::Aposentar { jogador, .. } => {
            Some(*jogador)
        }
        PedidoMercado::OferecerContrato { .. }
        | PedidoMercado::Desistir { .. }
        | PedidoMercado::RenovacaoAutomatica { .. }
        | PedidoMercado::Lance { .. }
        | PedidoMercado::Peneira { .. } => None,
    }
}

/// FR-62: aposentar o veterano do elenco, escolhendo o sucessor entre os
/// jovens do mesmo setor. O primeiro clique só abre a escolha (confirmação).
pub fn aposentar(p: P, g: &Game, c: &Career, f: &Fonts, id: u32) {
    let w = &c.session.sim_state().world;
    let jogador = PlayerId(id);
    let Some(meu) = c.my_club() else { return };
    let Ok(atleta) = w.jogadores.get(jogador) else {
        return;
    };
    let do_elenco = w.mercado.contratos.get(&jogador).map(|k| k.clube) == Some(meu);
    if !do_elenco
        || atleta.idade_em(w.data) < pedidos::IDADE_APOSENTAR
        || na_fila(w, |q| do_pedido(q) == Some(jogador))
    {
        return;
    }
    if g.retire_ask != Some(id) {
        let act = Action::AskRetire(Some(id));
        button(p, f, Kind::Ghost, tr!("Aposentar…"), act, None);
        return;
    }
    let Ok(clube) = w.clubes.get(meu) else { return };
    let mut jovens: Vec<(PlayerId, u8)> = clube
        .profissionais
        .iter()
        .chain(&clube.juniores)
        .filter_map(|&j| Some((j, w.jogadores.get(j).ok()?)))
        .filter(|(j, x)| {
            *j != jogador
                && x.setor() == atleta.setor()
                && x.idade_em(w.data) <= pedidos::IDADE_SUCESSOR
        })
        .map(|(j, x)| (j, x.idade_em(w.data)))
        .collect();
    jovens.sort_by_key(|&(j, idade)| (idade, j));
    label(
        p,
        f,
        tr!(
            "Encerrar a carreira? O sucessor ganha moral e evolui mais nesta temporada; o veterano pode virar técnico."
        ),
    );
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        ..row(6)
    })
    .with_children(|p| {
        for &(s, idade) in jovens.iter().take(3) {
            let nome = w
                .jogadores
                .get(s)
                .ok()
                .and_then(|x| w.nomes.get(x.nome).ok())
                .unwrap_or_default();
            let t = trf!("Sucessor: {} ({})", nome, idade);
            let act = mercado(PedidoMercado::Aposentar {
                jogador,
                sucessor: Some(s),
            });
            button(p, f, Kind::Warn, &t, act, None);
        }
        let act = mercado(PedidoMercado::Aposentar {
            jogador,
            sucessor: None,
        });
        button(p, f, Kind::Warn, tr!("Sem sucessor"), act, None);
        button(
            p,
            f,
            Kind::Ghost,
            tr!("Cancelar"),
            Action::AskRetire(None),
            None,
        );
    });
}

/// Renovar na linha do Elenco (2 cliques do Início): o chip com o salário
/// que o atleta pede; some quando o pedido já está na fila.
pub fn renovar_chip(p: P, c: &Career, f: &Fonts, id: u32) {
    let w = &c.session.sim_state().world;
    let jogador = PlayerId(id);
    let Some(meu) = c.my_club() else { return };
    let do_clube = w
        .mercado
        .contratos
        .get(&jogador)
        .is_some_and(|k| k.clube == meu);
    if !do_clube || na_fila(w, |q| do_pedido(q) == Some(jogador)) {
        return;
    }
    let termos = ofertas::exigencia(w, jogador, meu);
    let act = mercado(PedidoMercado::Renovar { jogador, termos });
    button(p, f, Kind::Chip, tr!("Renovar"), act, None);
}

/// O menu de ações de mercado de um atleta: os botões que cabem à situação
/// dele (do elenco, de outro clube ou livre). Usado na Contratações, no
/// Elenco e na ficha do jogador. `compacto` (linha de tabela): só chips e,
/// para atleta de outro clube, só a proposta pelo pedido (o resto na ficha).
pub fn acoes(p: P, c: &Career, f: &Fonts, id: u32, compacto: bool) {
    let kd = |kind: Kind| if compacto { Kind::Chip } else { kind };
    let w = &c.session.sim_state().world;
    let jogador = PlayerId(id);
    let meu = c.my_club();
    let Some(meu) = meu else { return };
    let contrato = w.mercado.contratos.get(&jogador).copied();
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        align_items: AlignItems::Center,
        ..row(6)
    })
    .with_children(|p| {
        if na_fila(w, |q| do_pedido(q) == Some(jogador)) {
            txt(
                p,
                &f.bold,
                13.0,
                ui::ACCENT(),
                tr!("pedido enviado: vale no próximo dia"),
            );
            return;
        }
        if let Some((oferta, _)) = w.mercado.ofertas.iter().find(|(_, o)| o.jogador == jogador) {
            // a resposta (aceitar a venda, por exemplo) ja esta na fila do dia
            let respondida = w.mercado.itens.iter().any(|(&i, a)| {
                matches!(a, Assunto::Oferta { oferta: o, .. } if o == oferta)
                    && v::resposta_na_fila(w, i).is_some()
            });
            if respondida || oferta_na_fila(w, *oferta) {
                let t = tr!("pedido enviado: vale no próximo dia");
                txt(p, &f.bold, 13.0, ui::ACCENT(), t);
                return;
            }
            txt(p, &f.bold, 13.0, ui::WARN(), tr!("em negociação"));
            let act = mercado(PedidoMercado::Desistir { oferta: *oferta });
            button(p, f, kd(Kind::Ghost), tr!("Desistir"), act, None);
            return;
        }
        match contrato {
            Some(k) if k.clube == meu => {
                let termos = ofertas::exigencia(w, jogador, meu);
                let t = trf!("Renovar ({}/mês)", ui::money(termos.salario.0));
                let act = mercado(PedidoMercado::Renovar { jogador, termos });
                button(p, f, kd(Kind::Secondary), &t, act, None);
                let listado = w.mercado.listados.get(&jogador).copied();
                for (l, nome) in [
                    (Listagem::AVenda, tr!("À venda")),
                    (Listagem::Emprestimo, tr!("Emprestar")),
                ] {
                    let on = listado == Some(l);
                    let kind = if on { Kind::ChipOn } else { Kind::Chip };
                    let listagem = (!on).then_some(l);
                    let act = mercado(PedidoMercado::Listar { jogador, listagem });
                    button(p, f, kind, nome, act, None);
                }
                if let Some((_, valor)) = pedidos::comprador_imediato(w, jogador)
                    && ofertas::janela_aberta(w, w.data)
                {
                    let t = trf!("Vender já ({})", ui::money(valor.0));
                    let act = mercado(PedidoMercado::VenderAgora { jogador });
                    button(p, f, kd(Kind::Warn), &t, act, None);
                }
                if let Some(v) = pedidos::multa_possivel(w, jogador) {
                    let t = trf!("Multar ({})", ui::money(v.0));
                    let act = mercado(PedidoMercado::Multar { jogador, valor: v });
                    button(p, f, kd(Kind::Warn), &t, act, None);
                }
                if let Some(o) = k.emprestimo.and_then(|e| e.opcao) {
                    let t = trf!("Exercer opção ({})", ui::money(o.0));
                    let act = mercado(PedidoMercado::ExercerOpcao { jogador });
                    button(p, f, kd(Kind::Secondary), &t, act, None);
                }
            }
            Some(k) => {
                if k.emprestimo.is_some() {
                    label(p, f, tr!("Emprestado: negocie com o dono ao fim."));
                    return;
                }
                let pedido = ofertas::pedido_do_clube(w, jogador);
                let t = trf!("Propor {}", ui::money(pedido.0));
                // G11: a proposta abre no modal da tela 41
                let act = Action::Um(crate::um::Acao::PropostaAbrir(jogador.0));
                button(p, f, kd(Kind::Primary), &t, act, None);
                if compacto {
                    return;
                }
                let baixa = Money(pedido.0.saturating_mul(8) / 10);
                let t = trf!("Oferta {}", ui::money(baixa.0));
                button(
                    p,
                    f,
                    Kind::Chip,
                    &t,
                    propor(jogador, TipoOferta::Compra, baixa),
                    None,
                );
                let emp = TipoOferta::Emprestimo { opcao: None };
                let taxa = Money(pedido.0 / 10);
                button(
                    p,
                    f,
                    Kind::Chip,
                    tr!("Empréstimo"),
                    propor(jogador, emp, taxa),
                    None,
                );
                let r = uaifoot_core::mercado::regras(w);
                if k.dias_restantes(w.data) <= i32::from(r.pre_contrato_meses) * 365 / 12 {
                    let act = propor(jogador, TipoOferta::PreContrato, Money::ZERO);
                    button(p, f, Kind::Chip, tr!("Pré-contrato"), act, None);
                }
            }
            None => {
                let act = propor(jogador, TipoOferta::Compra, Money::ZERO);
                button(p, f, kd(Kind::Primary), tr!("Contratar (livre)"), act, None);
            }
        }
    });
}

/// Uma linha de atleta: a tabela no desktop, cartão no celular.
fn linha(p: P, g: &Game, c: &Career, f: &Fonts, l: &MercadoLinha) {
    p.spawn((
        Node {
            padding: UiRect::axes(px(10), px(6)),
            border: UiRect::top(px(1)),
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(6),
            align_items: AlignItems::Center,
            ..row(10)
        },
        BorderColor::all(ui::BORDER().with_alpha(0.6)),
    ))
    .with_children(|p| {
        p.spawn(cell(52.0))
            .with_children(|p| pill(p, f, crate::i18n::td(&l.pos), ui::MUTED()));
        p.spawn(Node {
            flex_grow: 1.0,
            width: if g.phone {
                Val::Percent(100.0)
            } else {
                Val::Auto
            },
            ..row(6)
        })
        .with_children(|p| {
            player_link(p, f, l.jogador.0, &l.nome);
            match l.listagem {
                Some(Listagem::AVenda) => pill(p, f, tr!("à venda"), ui::WARN()),
                Some(Listagem::Emprestimo) => pill(p, f, tr!("empréstimo"), ui::INFO()),
                None => {}
            }
            if l.pre_contrato {
                pill(p, f, tr!("fim de contrato"), ui::INFO());
            }
        });
        let mono = |p: P, w: f32, s: String| {
            p.spawn(cell(w))
                .with_children(|p| txt(p, &f.mono, 13.0, ui::TEXT(), s));
        };
        mono(p, 46.0, l.idade.to_string());
        p.spawn(cell(54.0)).with_children(|p| badge(p, f, l.forca));
        let clube = l.clube.as_ref().map_or("livre".to_owned(), |c| c.1.clone());
        mono(p, 130.0, clube);
        mono(p, 80.0, l.pais.clone());
        let pedido = if l.clube.is_some() {
            ui::money(l.pedido.0)
        } else {
            "livre".into()
        };
        mono(p, 90.0, pedido);
        p.spawn(Node {
            width: if g.phone {
                Val::Percent(100.0)
            } else {
                px(230)
            },
            ..default()
        })
        .with_children(|p| {
            p.spawn(row(6)).with_children(|p| {
                if l.clube.as_ref().map(|x| x.0) != c.my_club() {
                    super::browse::watch_button(p, c, f, l.jogador.0, false);
                }
                acoes(p, c, f, l.jogador.0, true);
            });
        });
    });
}

fn tabela(p: P, g: &Game, c: &Career, f: &Fonts, mut linhas: Vec<MercadoLinha>) {
    super::sort_rows(g, &mut linhas, |l, col| match col {
        0 => text(&l.pos),
        1 => text(&l.nome),
        2 => num(l.idade),
        3 => num(l.forca),
        4 => text(l.clube.as_ref().map_or("", |c| c.1.as_str())),
        5 => text(&l.pais),
        _ => num(l.pedido.0),
    });
    let node = Node {
        padding: UiRect::all(px(8)),
        row_gap: px(2),
        ..card_node()
    };
    sized_card(p, node).with_children(|p| {
        let head = Node {
            padding: UiRect::axes(px(10), px(6)),
            ..row(10)
        };
        sort_head(
            p,
            g,
            f,
            head,
            &[
                (tr!("POS"), 52.0, true),
                (tr!("JOGADOR"), 0.0, true),
                (tr!("IDADE"), 46.0, true),
                (tr!("FORÇA"), 54.0, true),
                (tr!("CLUBE"), 130.0, true),
                (tr!("PAÍS"), 80.0, true),
                (tr!("PEDIDO"), 90.0, true),
                (tr!("AÇÕES"), 230.0, false),
            ],
        );
        if linhas.is_empty() {
            label(p, f, tr!("Ninguém com esses filtros."));
        }
        for l in &linhas {
            linha(p, g, c, f, l);
        }
    });
}

/// Uma fila de chips de filtro: `(rotulo, filtro novo, ligado)`. No celular
/// vira um chip só, que passa para a próxima opção a cada toque.
fn chips(p: P, g: &Game, f: &Fonts, titulo: &str, itens: Vec<(String, BuscaFiltro, bool)>) {
    if g.phone {
        let i = itens.iter().position(|x| x.2).unwrap_or(0);
        let atual = &itens[i].0;
        let (_, prox, _) = &itens[(i + 1) % itens.len()];
        let kind = if i == 0 { Kind::Chip } else { Kind::ChipOn };
        let t = format!("{} {atual} »", titulo.to_lowercase());
        return button(p, f, kind, &t, Action::MktFiltro(prox.clone()), None);
    }
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        align_items: AlignItems::Center,
        ..row(6)
    })
    .with_children(|p| {
        p.spawn(cell(64.0))
            .with_children(|p| txt(p, &f.bold, 12.0, ui::MUTED(), titulo));
        for (t, filtro, on) in itens {
            let kind = if on { Kind::ChipOn } else { Kind::Chip };
            button(p, f, kind, &t, Action::MktFiltro(filtro), None);
        }
    });
}

fn busca(p: P, g: &Game, c: &Career, f: &Fonts) {
    let w = &c.session.sim_state().world;
    let m = &g.mkt;
    let com = |ajuste: &dyn Fn(&mut BuscaFiltro)| {
        let mut x = m.clone();
        ajuste(&mut x);
        x
    };
    let node = if g.phone {
        Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(6),
            row_gap: px(6),
            padding: UiRect::all(px(10)),
            ..card_node()
        }
    } else {
        card_node()
    };
    sized_card(p, node).with_children(|p| {
        let setores = [None, Some(0), Some(1), Some(2), Some(3)];
        let nomes = [tr!("Todas"), tr!("GOL"), tr!("DEF"), tr!("MEI"), tr!("ATA")];
        let itens = setores
            .iter()
            .zip(nomes)
            .map(|(&s, n)| (n.to_owned(), com(&|x| x.setor = s), m.setor == s))
            .collect();
        chips(p, g, f, tr!("POSIÇÃO"), itens);
        let itens = [None, Some(21), Some(25), Some(29), Some(33)]
            .into_iter()
            .map(|i| {
                let t = i.map_or(tr!("Todas").to_owned(), |i| trf!("até {}", i));
                (t, com(&|x| x.idade_max = i), m.idade_max == i)
            })
            .collect();
        chips(p, g, f, tr!("IDADE"), itens);
        let itens = [0, 50, 60, 70, 80]
            .into_iter()
            .map(|i| {
                let t = if i == 0 {
                    tr!("Todas").to_owned()
                } else {
                    format!("{i}+")
                };
                (t, com(&|x| x.forca_min = i), m.forca_min == i)
            })
            .collect();
        chips(p, g, f, tr!("FORÇA"), itens);
        let itens = [
            None,
            Some(50_000_000),
            Some(200_000_000),
            Some(1_000_000_000),
        ]
        .into_iter()
        .map(|v| {
            let v = v.map(Money);
            let t = v.map_or(tr!("Todos").to_owned(), |v| trf!("até {}", ui::money(v.0)));
            (t, com(&|x| x.valor_max = v), m.valor_max == v)
        })
        .collect();
        chips(p, g, f, tr!("VALOR"), itens);
        // ponytail: os 5 países com mais atletas e o "outro" em ciclo; um
        // seletor com busca se o mercado internacional (épico 18) entrar
        let paises = v::paises_view(w);
        let mut itens: Vec<_> = paises
            .iter()
            .take(5)
            .map(|(id, n)| (n.clone(), com(&|x| x.pais = Some(*id)), m.pais == Some(*id)))
            .collect();
        itens.insert(
            0,
            (
                tr!("Todos").into(),
                com(&|x| x.pais = None),
                m.pais.is_none(),
            ),
        );
        if paises.len() > 5 {
            let i = paises.iter().position(|(id, _)| Some(*id) == m.pais);
            let prox = match i {
                Some(i) if i >= 5 => (i + 1) % paises.len(),
                _ => 5,
            };
            let atual = i.filter(|&i| i >= 5).map(|i| paises[i].1.clone());
            let t = atual
                .clone()
                .map_or(tr!("Outro »").into(), |n| format!("{n} »"));
            let prox = paises[prox.max(5).min(paises.len() - 1)].0;
            itens.push((t, com(&|x| x.pais = Some(prox)), atual.is_some()));
        }
        chips(p, g, f, tr!("PAÍS"), itens);
        p.spawn(row(10)).with_children(|p| {
            let kind = if m.so_livres {
                Kind::ChipOn
            } else {
                Kind::Chip
            };
            let act = Action::MktFiltro(com(&|x| x.so_livres = !m.so_livres));
            button(p, f, kind, tr!("Só sem clube"), act, None);
            super::filter_box(p, g, f, tr!("Filtrar por nome ou clube"));
        });
    });
    let (todas, total) = v::busca_view(w, m, 400);
    let linhas: Vec<_> = todas
        .into_iter()
        .filter(|l| {
            let clube = l.clube.as_ref().map_or("", |c| c.1.as_str());
            super::passes(g, &[&l.nome, clube])
        })
        .take(60)
        .collect();
    label(
        p,
        f,
        tr!("Os mais fortes primeiro. Clique no nome para a ficha."),
    );
    let shown = linhas.len();
    tabela(p, g, c, f, linhas);
    // D2: a lista e cortada nos mais fortes; o rodape diz quanto falta
    ui::showing(p, f, shown, total);
}

fn etapa(e: Etapa) -> String {
    match e {
        Etapa::Clube { ate } | Etapa::ClubeComTermos { ate, .. } => {
            trf!("o clube responde até {}", dm(ate))
        }
        Etapa::ContrapropostaClube { valor } => trf!("o clube pede {}", ui::money(valor.0)),
        Etapa::Recebida => tr!("espera a sua resposta").into(),
        Etapa::ContrapropostaUsuario { valor, ate } => {
            trf!(
                "você pediu {}; resposta até {}",
                ui::money(valor.0),
                dm(ate)
            )
        }
        Etapa::Pessoal => tr!("clube de acordo: acerte com o atleta").into(),
        Etapa::Jogador { ate, .. } => trf!("o atleta responde até {}", dm(ate)),
        Etapa::ContrapropostaJogador { termos } => {
            trf!("o atleta pede {}/mês", ui::money(termos.salario.0))
        }
        Etapa::Fechada { em, .. } => trf!("fechada: muda em {}", dm(em)),
    }
}

fn tipo(t: TipoOferta) -> &'static str {
    match t {
        TipoOferta::Compra => tr!("Compra"),
        TipoOferta::Emprestimo { .. } => tr!("Empréstimo"),
        TipoOferta::Troca { .. } => tr!("Troca"),
        TipoOferta::PreContrato => tr!("Pré-contrato"),
    }
}

fn rotulo(chave: &str) -> &'static str {
    match chave {
        "accept" => tr!("Aceitar"),
        "decline" => tr!("Recusar"),
        "counter" => tr!("Contrapor +25%"),
        "offerDemand" => tr!("Oferecer o pedido"),
        "withdraw" => tr!("Desistir"),
        "grant" => tr!("Atender"),
        "promise" => tr!("Prometer"),
        _ => tr!("Ok"),
    }
}

fn propostas(p: P, g: &Game, c: &Career, f: &Fonts) {
    let w = &c.session.sim_state().world;
    let todas = v::propostas_view(w);
    // as propostas enviadas hoje so abrem a negociacao quando o dia virar
    let fila: Vec<String> = pedidos::na_fila(w)
        .filter_map(|q| match q {
            PedidoMercado::Propor { jogador, valor, .. }
            | PedidoMercado::ProporComTermos { jogador, valor, .. } => Some(trf!(
                "Na fila: proposta por {} ({}), sai no próximo dia",
                nome(w, *jogador),
                ui::money(valor.0)
            )),
            _ => None,
        })
        .collect();
    for (recebidas, titulo) in [(false, tr!("Enviadas")), (true, tr!("Recebidas"))] {
        let lista: Vec<_> = todas.iter().filter(|x| x.recebida == recebidas).collect();
        let fila: &[String] = if recebidas { &[] } else { &fila };
        sized_card(p, card_node()).with_children(|p| {
            ui::overline(p, f, format!("{titulo} ({})", lista.len() + fila.len()));
            for t in fila {
                txt(p, &f.bold, 13.0, ui::ACCENT(), t.clone());
            }
            if lista.is_empty() && fila.is_empty() {
                ui::empty_state(
                    p,
                    f,
                    "contratacoes",
                    tr!("Nenhuma negociação aberta"),
                    tr!("Faça uma proposta pela Busca ou pela ficha do jogador."),
                    Some((tr!("Ir para a Busca"), Action::MktTab(0), None)),
                );
            }
            for x in lista {
                p.spawn((
                    Node {
                        padding: UiRect::axes(px(6), px(6)),
                        border: UiRect::top(px(1)),
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: px(6),
                        align_items: AlignItems::Center,
                        ..row(10)
                    },
                    BorderColor::all(ui::BORDER().with_alpha(0.6)),
                ))
                .with_children(|p| {
                    p.spawn(Node {
                        flex_grow: 1.0,
                        width: if g.phone {
                            Val::Percent(100.0)
                        } else {
                            Val::Auto
                        },
                        ..row(6)
                    })
                    .with_children(|p| {
                        player_link(p, f, x.jogador.0, &x.nome);
                        let t = if x.renovacao {
                            tr!("Renovação")
                        } else {
                            tipo(x.tipo)
                        };
                        pill(p, f, t, ui::INFO());
                    });
                    let outro = x.outro.clone().unwrap_or_else(|| "—".into());
                    p.spawn(cell(160.0)).with_children(|p| label(p, f, outro));
                    let valor = if x.valor.0 > 0 {
                        ui::money(x.valor.0)
                    } else {
                        "—".into()
                    };
                    p.spawn(cell(96.0))
                        .with_children(|p| txt(p, &f.mono, 13.0, ui::TEXT(), valor));
                    let cor = if x.item.is_some() {
                        ui::WARN()
                    } else {
                        ui::MUTED()
                    };
                    p.spawn(cell(260.0))
                        .with_children(|p| txt(p, &f.bold, 13.0, cor, etapa(x.etapa)));
                    p.spawn(row(6)).with_children(|p| match x.item {
                        // bug 16/12: a resposta vale quando o dia virar; sem
                        // isto a linha parecia nao ter mudado
                        Some((item, _)) if let Some(o) = x.resposta_na_fila => {
                            let chave = uaifoot_core::mercado::rotulo_opcao(w, item, o);
                            let t = trf!("Na fila: {}, vale no próximo dia", rotulo(chave));
                            txt(p, &f.bold, 13.0, ui::ACCENT(), t);
                        }
                        None if oferta_na_fila(w, x.oferta) => {
                            let t = tr!("pedido enviado: vale no próximo dia");
                            txt(p, &f.bold, 13.0, ui::ACCENT(), t);
                        }
                        Some((item, _)) => {
                            let a = Assunto::Oferta {
                                oferta: x.oferta,
                                fase: Fase::Recebida,
                            };
                            let n = w.mercado.itens.get(&item).copied().unwrap_or(a).opcoes().0;
                            for o in 0..n {
                                let id = uaifoot_core::InboxOptionId(o);
                                let chave = uaifoot_core::mercado::rotulo_opcao(w, item, id);
                                let kind = if o == 0 { Kind::Primary } else { Kind::Chip };
                                let act = Action::Respond(item.0, o);
                                button(p, f, kind, rotulo(chave), act, None);
                            }
                        }
                        None if !matches!(x.etapa, Etapa::Fechada { .. }) => {
                            let act = mercado(PedidoMercado::Desistir { oferta: x.oferta });
                            button(p, f, Kind::Ghost, tr!("Desistir"), act, None);
                        }
                        None => {}
                    });
                });
            }
        });
    }
}

fn contratos(p: P, g: &Game, c: &Career, f: &Fonts) {
    let w = &c.session.sim_state().world;
    let linhas = v::contratos_view(w).unwrap_or_default();
    let alerta = linhas.iter().filter(|l| l.alerta).count();
    label(
        p,
        f,
        trf!(
            "{} contrato(s), {} vencendo em até 12 meses. Do fim mais próximo ao mais distante.",
            linhas.len(),
            alerta
        ),
    );
    // FR-56: a renovação automática, com o teto do salário mensal
    let pendente = pedidos::na_fila(w).find_map(|q| match q {
        PedidoMercado::RenovacaoAutomatica { teto } => Some(*teto),
        _ => None,
    });
    let atual = pendente.unwrap_or(w.mercado.renovacao_automatica);
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(6),
        align_items: AlignItems::Center,
        ..row(6)
    })
    .with_children(|p| {
        txt(p, &f.bold, 12.0, ui::MUTED(), tr!("RENOVAÇÃO AUTOMÁTICA"));
        for teto in [None, Some(2_000_000), Some(5_000_000), Some(10_000_000)] {
            let teto = teto.map(Money);
            let t = teto.map_or(tr!("Desligada").to_owned(), |v| {
                trf!("até {}/mês", ui::money(v.0))
            });
            let kind = if atual == teto {
                Kind::ChipOn
            } else {
                Kind::Chip
            };
            let act = mercado(PedidoMercado::RenovacaoAutomatica { teto });
            button(p, f, kind, &t, act, None);
        }
    });
    sized_card(p, card_node()).with_children(|p| {
        for l in linhas.iter().filter(|l| super::passes(g, &[&l.nome])) {
            p.spawn((
                Node {
                    padding: UiRect::axes(px(6), px(6)),
                    border: UiRect::top(px(1)),
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: px(6),
                    align_items: AlignItems::Center,
                    ..row(10)
                },
                BorderColor::all(ui::BORDER().with_alpha(0.6)),
            ))
            .with_children(|p| {
                p.spawn(Node {
                    flex_grow: 1.0,
                    width: if g.phone {
                        Val::Percent(100.0)
                    } else {
                        Val::Auto
                    },
                    ..row(6)
                })
                .with_children(|p| {
                    player_link(p, f, l.jogador.0, &l.nome);
                    if l.contrato.emprestimo.is_some() {
                        pill(p, f, "emprestado", ui::INFO());
                    }
                    if uaifoot_core::mercado::estrela(w, l.jogador) {
                        pill(p, f, "estrela", ui::WARN());
                    }
                    let sat = uaifoot_core::mercado::satisfacao::atual(w, l.jogador);
                    let cor = super::tone(sat);
                    let t = trf!("satisfação {}% ({})", sat, super::tone_word(sat));
                    txt(p, &f.bold, 12.0, cor, t);
                });
                p.spawn(cell(54.0)).with_children(|p| badge(p, f, l.forca));
                p.spawn(cell(60.0))
                    .with_children(|p| label(p, f, trf!("{} anos", l.idade)));
                let sal = trf!("{}/mês", ui::money(l.contrato.salario.0));
                p.spawn(cell(120.0))
                    .with_children(|p| txt(p, &f.mono, 13.0, ui::TEXT(), sal));
                let cor = if l.alerta { ui::WARN() } else { ui::MUTED() };
                let fim = trf!("{} mes(es)", l.meses_restantes);
                p.spawn(cell(90.0))
                    .with_children(|p| txt(p, &f.bold, 13.0, cor, fim));
                p.spawn(Node {
                    width: if g.phone {
                        Val::Percent(100.0)
                    } else {
                        px(430)
                    },
                    ..default()
                })
                .with_children(|p| acoes(p, c, f, l.jogador.0, true));
            });
        }
    });
}

/// Story 19.1: os leilões abertos, com o líder, o prazo em dias e o lance a um
/// clique (o mínimo aceito ou +10%/+25% sobre ele).
fn leiloes(p: P, g: &Game, c: &Career, f: &Fonts) {
    let w = &c.session.sim_state().world;
    let meu = c.my_club();
    let verba = c
        .my_club()
        .map_or(Money::ZERO, |m| ofertas::orcamento(w, m));
    if !uaifoot_core::mercado::regras(w).leiloes {
        label(p, f, tr!("Leilões desligados nas regras deste save."));
        return;
    }
    label(
        p,
        f,
        tr!(
            "Clubes da IA leiloam atletas na janela. O maior lance no prazo leva; o lance sai da verba só se vencer."
        ),
    );
    sized_card(p, card_node()).with_children(|p| {
        if w.mercado.leiloes.is_empty() {
            ui::empty_state(
                p,
                f,
                "contratacoes",
                tr!("Nenhum leilão aberto"),
                tr!("Os leilões abertos pelos clubes aparecem aqui."),
                None,
            );
        }
        for l in &w.mercado.leiloes {
            let forca = w
                .jogadores
                .get(l.jogador)
                .map_or(0, |x| uaifoot_core::gestao::financas::forca(w, x));
            let na_fila = na_fila(
                w,
                |q| matches!(q, PedidoMercado::Lance { leilao, .. } if *leilao == l.id),
            );
            p.spawn((
                Node {
                    padding: UiRect::axes(px(6), px(6)),
                    border: UiRect::top(px(1)),
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: px(6),
                    align_items: AlignItems::Center,
                    ..row(10)
                },
                BorderColor::all(ui::BORDER().with_alpha(0.6)),
            ))
            .with_children(|p| {
                p.spawn(Node {
                    flex_grow: 1.0,
                    width: if g.phone {
                        Val::Percent(100.0)
                    } else {
                        Val::Auto
                    },
                    ..row(6)
                })
                .with_children(|p| {
                    player_link(p, f, l.jogador.0, &nome(w, l.jogador));
                    let dias = l.dias_restantes(w.data);
                    let prazo = if dias == 0 {
                        tr!("fecha hoje").to_owned()
                    } else {
                        trf!("{} dia(s)", dias)
                    };
                    pill(p, f, &prazo, ui::WARN());
                });
                p.spawn(cell(54.0)).with_children(|p| badge(p, f, forca));
                p.spawn(cell(130.0))
                    .with_children(|p| label(p, f, clube(w, l.vendedor)));
                let (lider, cor) = match l.lider {
                    Some((x, v)) if Some(x) == meu => {
                        (trf!("Você, {}", ui::money(v.0)), ui::ACCENT())
                    }
                    Some((x, v)) => (format!("{}, {}", clube(w, x), ui::money(v.0)), ui::TEXT()),
                    None => (trf!("mínimo {}", ui::money(l.lance_minimo.0)), ui::MUTED()),
                };
                p.spawn(cell(220.0))
                    .with_children(|p| txt(p, &f.bold, 13.0, cor, lider));
                p.spawn(row(6)).with_children(|p| {
                    if na_fila {
                        label(p, f, tr!("Lance enviado"));
                        return;
                    }
                    if l.lider.is_some_and(|(x, _)| Some(x) == meu) {
                        return;
                    }
                    let base = l.proximo_lance(w);
                    for (pct, rot) in [(100, ""), (110, "+10% "), (125, "+25% ")] {
                        let valor = Money(base.0 * pct / 100);
                        if valor > verba {
                            continue;
                        }
                        let t = format!("{rot}{}", ui::money(valor.0));
                        let kind = if pct == 100 {
                            Kind::Primary
                        } else {
                            Kind::Chip
                        };
                        let act = mercado(PedidoMercado::Lance {
                            leilao: l.id,
                            valor,
                        });
                        button(p, f, kind, &t, act, None);
                    }
                    if base > verba {
                        label(p, f, tr!("acima da verba"));
                    }
                });
            });
        }
    });
}

/// Story 11.6: Contratações em quatro abas, tudo a um ou dois cliques.
pub fn contratacoes(p: P, g: &Game, f: &Fonts) {
    let Some(c) = &g.career else { return };
    let w = &c.session.sim_state().world;
    let Some(meu) = c.my_club() else {
        label(p, f, tr!("Sem clube no momento."));
        return;
    };
    title_mono(p, f, tr!("Contratações"));
    let janela = if ofertas::janela_aberta(w, w.data) {
        tr!("Janela aberta: negócios fecham na hora.").to_owned()
    } else {
        let d = ofertas::proxima_janela(w, w.data);
        trf!("Janela fechada: o acertado agora muda em {}.", dm(d))
    };
    let verba = ofertas::orcamento(w, meu);
    label(
        p,
        f,
        trf!("{} Verba para reforços: {}.", janela, ui::money(verba.0)),
    );
    let observados = w.gestao.observados.len();
    let props = v::propostas_view(w).len();
    let leiloes_n = w.mercado.leiloes.len();
    // D5: Busca, Observados... sao vistas: abas sublinhadas
    let nomes = [
        tr!("Busca").to_owned(),
        trf!("Observados {}", observados),
        trf!("Propostas {}", props),
        tr!("Central de contratos").to_owned(),
        trf!("Leilão {}", leiloes_n),
    ];
    let items: Vec<_> = (0u8..)
        .zip(&nomes)
        .map(|(i, t)| (t.as_str(), Action::MktTab(i), g.mkt_tab == i))
        .collect();
    ui::tabs(p, f, &items);
    match g.mkt_tab {
        1 => {
            let linhas = v::observados_view(w);
            if linhas.is_empty() {
                ui::empty_state(
                    p,
                    f,
                    "buscar",
                    tr!("Você ainda não observa ninguém"),
                    tr!(
                        "Observe jogadores na Busca para acompanhar força, pedido e contrato sem procurar de novo."
                    ),
                    Some((tr!("Ir para a Busca"), Action::MktTab(0), None)),
                );
            } else {
                tabela(p, g, c, f, linhas);
            }
        }
        2 => propostas(p, g, c, f),
        3 => contratos(p, g, c, f),
        4 => leiloes(p, g, c, f),
        _ => busca(p, g, c, f),
    }
}
