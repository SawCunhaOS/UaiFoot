//! Épico 11: as projeções do mercado (Central de contratos, Contratações e o
//! texto dos eventos do mercado da bola).

use uaifoot_core::gestao::{clube_do_usuario, financas};
use uaifoot_core::mercado::{self, EventoMercado};
use uaifoot_core::{ContratoJogador, PlayerId, World};

use super::competitions::nome_clube;
use super::match_live::nome_jogador;

/// Uma linha da Central de contratos.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContratoLinha {
    pub jogador: PlayerId,
    pub nome: String,
    pub idade: u8,
    pub forca: u8,
    pub contrato: ContratoJogador,
    /// Meses (de 30 dias) até o fim.
    pub meses_restantes: u16,
    /// Abaixo do primeiro alerta (12 meses).
    pub alerta: bool,
}

/// Story 11.1: a Central de contratos do clube do usuário, do fim mais
/// próximo para o mais distante.
pub fn contratos_view(world: &World) -> Option<Vec<ContratoLinha>> {
    let clube = clube_do_usuario(world)?;
    let r = mercado::regras(world);
    let alerta = i32::from(r.alertas_meses[0]) * 365 / 12;
    let mut linhas: Vec<ContratoLinha> = world
        .mercado
        .contratos
        .iter()
        .filter(|(_, k)| k.clube == clube)
        .filter_map(|(&id, k)| {
            let p = world.jogadores.get(id).ok()?;
            let dias = k.dias_restantes(world.data);
            Some(ContratoLinha {
                jogador: id,
                nome: nome_jogador(world, id),
                idade: p.idade_em(world.data),
                forca: financas::forca(world, p),
                contrato: *k,
                meses_restantes: u16::try_from(dias / 30).unwrap_or(u16::MAX),
                alerta: dias <= alerta,
            })
        })
        .collect();
    linhas.sort_by_key(|l| (l.contrato.fim, l.jogador));
    Some(linhas)
}

/// Os sujeitos de um evento do mercado para o feed: a chave do subtipo
/// primeiro, depois clube, atleta e os extras do subtipo.
pub fn sujeitos_evento(world: &World, e: EventoMercado) -> Vec<String> {
    let (clube, jogador) = e.sujeitos();
    let base = |chave: &str| {
        vec![
            chave.to_owned(),
            nome_clube(world, clube),
            nome_jogador(world, jogador),
        ]
    };
    match e {
        EventoMercado::ContratoVencendo { meses, .. } => {
            let mut v = base("contratoVencendo");
            v.push(meses.to_string());
            v
        }
        EventoMercado::Liberado { .. } => base("liberado"),
        EventoMercado::Renovado { anos, .. } => {
            let mut v = base("renovado");
            v.push(anos.to_string());
            v
        }
    }
}
