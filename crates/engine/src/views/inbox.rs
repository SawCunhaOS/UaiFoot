//! A caixa de entrada: as decisoes do usuario, em ordem de ID.

use uaifoot_core::{
    Date, InboxItem, InboxItemId, InboxKind, InboxOption, InboxStatus, World, politica_padrao_item,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InboxItemView {
    pub id: InboxItemId,
    pub tipo: InboxKind,
    pub criado_em: Date,
    pub prazo: Date,
    pub urgente: bool,
    pub estado: InboxStatus,
    pub opcoes: Vec<InboxOption>,
    /// A opcao que a politica padrao escolheria no prazo.
    pub padrao: uaifoot_core::InboxOptionId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InboxView {
    pub itens: Vec<InboxItemView>,
    /// Itens que hoje barram o avanco.
    pub bloqueantes: Vec<InboxItemId>,
}

/// Projecao pura do `World`; sem RNG nem mutacao.
pub fn inbox_view(world: &World) -> InboxView {
    let itens = world
        .inbox
        .iter()
        .map(|(id, i): (InboxItemId, &InboxItem)| InboxItemView {
            id,
            tipo: i.tipo,
            criado_em: i.criado_em,
            prazo: i.prazo,
            urgente: i.urgente,
            estado: i.estado,
            opcoes: i.opcoes.clone(),
            padrao: politica_padrao_item(world, i),
        })
        .collect();
    InboxView {
        itens,
        bloqueantes: world.inbox_bloqueante(),
    }
}
