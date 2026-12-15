//! Épico 11: o mercado. Textos da Caixa e do feed e a tela Contratações; só
//! lê as Views do motor e manda pedidos.

use uaifoot_core::mercado::{Assunto, Aviso, Etapa, Fase};
use uaifoot_core::{ClubId, InboxItemId, World};

/// O nome do clube.
fn clube(world: &World, id: ClubId) -> String {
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
            "Contrato perto do fim",
            format!(
                "O contrato de {} acaba em {meses} meses. Renove pela Central de contratos ou ele sai livre.",
                nome(world, *jogador)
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
                    "Proposta recusada",
                    format!("{c} recusou a proposta por {j}."),
                ),
                Aviso::RecusaJogador => (
                    "Contrato recusado",
                    format!("{j} recusou o contrato oferecido."),
                ),
                Aviso::Desistencia => (
                    "Negociação encerrada",
                    format!("{c} desistiu de {j}: a contraproposta passou do que pode pagar."),
                ),
                Aviso::Concluida => (
                    "Negócio fechado",
                    format!("Negócio de {j} concluído ({c})."),
                ),
                Aviso::Cancelada => (
                    "Negociação cancelada",
                    format!("A negociação de {j} caiu: a situação do atleta mudou."),
                ),
            }
        }
        Some(Assunto::Oferta { oferta, fase }) => {
            let Some(o) = world.mercado.ofertas.get(oferta) else {
                return ("Mercado", "Negociação encerrada.".into());
            };
            let j = nome(world, o.jogador);
            let money = |v: uaifoot_core::Money| crate::ui::money(v.0);
            match (fase, o.etapa) {
                (Fase::ContrapropostaClube, Etapa::ContrapropostaClube { valor }) => (
                    "Contraproposta do clube",
                    format!(
                        "{} pede {} por {j} (você ofereceu {}).",
                        o.vendedor.map_or_else(String::new, |v| clube(world, v)),
                        money(valor),
                        money(o.valor)
                    ),
                ),
                (Fase::Recebida, _) => (
                    "Proposta por um atleta seu",
                    format!(
                        "{} oferece {} por {j}. Contrapropor pede 25% a mais.",
                        clube(world, o.comprador),
                        money(o.valor)
                    ),
                ),
                (Fase::Pessoal, _) => {
                    let e =
                        uaifoot_core::mercado::ofertas::exigencia(world, o.jogador, o.comprador);
                    (
                        "Acerte com o atleta",
                        format!(
                            "Clube de acordo. {j} pede {}/mês por {} ano(s) e {} de luvas. Aceitar o pedido envia essa proposta; outra oferta pela tela Contratações.",
                            money(e.salario),
                            e.anos,
                            money(e.luvas)
                        ),
                    )
                }
                (Fase::ContrapropostaJogador, Etapa::ContrapropostaJogador { termos }) => (
                    "O atleta quer mais",
                    format!(
                        "{j} topa por {}/mês, {} ano(s) e {} de luvas.",
                        money(termos.salario),
                        termos.anos,
                        money(termos.luvas)
                    ),
                ),
                _ => ("Mercado", format!("Negociação de {j} já avançou.")),
            }
        }
        None => ("Mercado", "Assunto do mercado encerrado.".into()),
    }
}

/// `(etiqueta, texto)` de um evento do mercado da bola no feed; `subjects`
/// traz a chave do subtipo primeiro.
pub fn feed_text(subjects: &[String]) -> Option<(&'static str, String)> {
    let s = |i: usize| subjects.get(i).map_or("", String::as_str);
    let (clube, jogador) = (s(1), s(2));
    Some(match s(0) {
        "contratoVencendo" => (
            "Contratos",
            format!("Contrato de {jogador} ({clube}) acaba em {} meses.", s(3)),
        ),
        "liberado" => (
            "Mercado",
            format!("{jogador} deixa o {clube} ao fim do contrato."),
        ),
        "renovado" => (
            "Mercado",
            format!("{clube} renova com {jogador} por {} ano(s).", s(3)),
        ),
        "transferencia" if s(3) == "livre" => (
            "Mercado",
            format!("{clube} contrata {jogador}, que estava sem clube."),
        ),
        "transferencia" => (
            "Mercado",
            format!("{clube} compra {jogador} do {} por {}.", s(3), s(4)),
        ),
        "emprestimo" => (
            "Mercado",
            format!("{jogador} vai emprestado do {} ao {clube}.", s(3)),
        ),
        "propostaRecusada" => ("Mercado", format!("{clube} recusa {} por {jogador}.", s(3))),
        "recorde" => (
            "Recorde",
            format!(
                "{jogador} é a maior venda da história: {} ao {clube}.",
                s(3)
            ),
        ),
        _ => return None,
    })
}
