//! Épico 11: o mercado. Textos da Caixa e do feed e a tela Contratações; só
//! lê as Views do motor e manda pedidos.

use uaifoot_core::mercado::Assunto;
use uaifoot_core::{InboxItemId, World};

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
        _ => return None,
    })
}
