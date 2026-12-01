//! Propostas ativas e contrato do tecnico do usuario.

use uaifoot_core::{ClubId, Contract, Date, InboxItemId, InboxStatus, Termos, World};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PropostaView {
    pub item: InboxItemId,
    pub clube: ClubId,
    pub divisao: u8,
    pub meta_posicao: u8,
    pub termos: Termos,
    /// `0` na oferta original; cada contraproposta soma um.
    pub rodada: u8,
    pub prazo: Date,
    /// A diretoria ainda aceita um pedido de ajuste.
    pub negociavel: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CarreiraView {
    /// Propostas pendentes, em ordem de ID.
    pub propostas: Vec<PropostaView>,
    /// O contrato do tecnico do usuario, firmado ou aguardando a posse.
    pub contrato: Option<Contract>,
}

/// Projecao pura do `World`; sem RNG nem mutacao.
pub fn carreira_view(world: &World) -> CarreiraView {
    let coach = world.tecnico_do_usuario();
    let propostas = world
        .inbox
        .iter()
        .filter(|(_, i)| i.estado == InboxStatus::Pendente)
        .filter_map(|(id, i)| {
            let p = i.proposta?;
            Some(PropostaView {
                item: id,
                clube: p.clube,
                divisao: p.divisao,
                meta_posicao: p.meta_posicao,
                termos: p.termos,
                rodada: p.rodada,
                prazo: i.prazo,
                negociavel: i
                    .opcoes
                    .iter()
                    .any(|o| o.id == uaifoot_core::OPCAO_NEGOCIAR),
            })
        })
        .collect();
    let contrato = world
        .contratos
        .iter()
        .find(|(_, c)| Some(c.coach_id) == coach)
        .map(|(_, c)| *c);
    CarreiraView {
        propostas,
        contrato,
    }
}
