//! Épico 11: o mercado de jogadores (FR-27 a FR-30).
//!
//! Tudo fica em [`Mercado`], um único campo do [`World`], como a gestão do
//! épico 10. Os clubes da IA e as respostas às propostas do usuário rodam na
//! etapa `Market` ([`sistema::MercadoDia`]); os pedidos do usuário entram pela
//! etapa `ComandosDoUsuario`.

pub mod ofertas;
pub mod sistema;

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use uaifoot_rules::RegrasMercado;

pub use ofertas::{Etapa, Oferta, TermosJogador, TipoOferta};
pub use sistema::MercadoDia;

use crate::gestao::financas;
use crate::{
    ClubId, CoreError, Date, InboxItem, InboxItemId, InboxKind, InboxOption, InboxOptionId,
    InboxStatus, Money, Player, PlayerId, World,
};

/// O contrato de um atleta com o clube (FR-27). Salário e bônus mensais em
/// centavos.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ContratoJogador {
    pub clube: ClubId,
    pub inicio: Date,
    /// O último dia é a véspera: no `fim` o atleta já está livre.
    pub fim: Date,
    /// Mensal.
    pub salario: Money,
    /// Multa rescisória: paga, o clube não pode recusar.
    pub multa: Money,
    pub bonus_jogo: Money,
    pub bonus_gol: Money,
    pub bonus_titulo: Money,
    /// Cláusula de aumento a cada aniversário do contrato, em pontos-base.
    pub aumento_bps: u16,
    /// Emprestado: o dono, a volta é no `fim`.
    pub emprestimo: Option<ClubId>,
    /// Percentual de revenda devido ao clube anterior, em pontos-base.
    pub revenda: Option<(ClubId, u16)>,
}

impl ContratoJogador {
    /// Dias até o fim (`0` = vence hoje ou já venceu).
    pub fn dias_restantes(&self, hoje: Date) -> i32 {
        self.fim.days_since(hoje).max(0)
    }
}

/// O que o item do mercado na Caixa de entrada trata.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Assunto {
    /// Contrato do elenco a `meses` do fim (story 11.1).
    Alerta { jogador: PlayerId, meses: u8 },
}

/// Eventos do mercado, dentro de `GameEventKind::Mercado`. Variante nova vai
/// no fim (o save grava a posição).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum EventoMercado {
    ContratoVencendo {
        clube: ClubId,
        jogador: PlayerId,
        meses: u8,
    },
    /// O contrato acabou e o atleta saiu livre.
    Liberado { clube: ClubId, jogador: PlayerId },
    Renovado {
        clube: ClubId,
        jogador: PlayerId,
        anos: u8,
    },
}

impl EventoMercado {
    /// O clube e o atleta do evento.
    pub const fn sujeitos(self) -> (ClubId, PlayerId) {
        match self {
            Self::ContratoVencendo { clube, jogador, .. }
            | Self::Liberado { clube, jogador }
            | Self::Renovado { clube, jogador, .. } => (clube, jogador),
        }
    }
}

/// Estado do mercado no mundo.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Mercado {
    /// O contrato de cada atleta de clube. Dono: etapa `Market`.
    #[serde(default)]
    pub contratos: BTreeMap<PlayerId, ContratoJogador>,
    /// Os atletas sem clube, à espera de proposta. Dono: etapa `Market`.
    #[serde(default)]
    pub livres: BTreeSet<PlayerId>,
    /// O assunto de cada item do mercado na Caixa ainda não tratado. Dono:
    /// etapa `Market`.
    #[serde(default)]
    pub itens: BTreeMap<InboxItemId, Assunto>,
    /// Story 11.9: satisfação `0..=100` do elenco do usuário. Dono: etapa
    /// `Market`.
    #[serde(default)]
    pub satisfacao: BTreeMap<PlayerId, u8>,
    /// FR-63: os atletas com status de estrela, revistos na virada. Dono:
    /// etapa `Market`.
    #[serde(default)]
    pub estrelas: BTreeSet<PlayerId>,
    /// Stories 11.3 a 11.5: as negociações em que o usuário compra ou vende,
    /// por número. Dono: etapa `Market` (a criação pelo usuário, na
    /// `ComandosDoUsuario`).
    #[serde(default)]
    pub ofertas: BTreeMap<u32, Oferta>,
    #[serde(default)]
    pub prox_oferta: u32,
    /// Story 11.6: atletas do usuário à venda ou para empréstimo. Dono: etapa
    /// `ComandosDoUsuario`.
    #[serde(default)]
    pub listados: BTreeMap<PlayerId, Listagem>,
}

/// Como o usuário ofereceu o atleta ao mercado.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Listagem {
    AVenda,
    Emprestimo,
}

/// Story 11.9: a satisfação do atleta, se ele é acompanhado.
pub fn satisfacao(world: &World, jogador: PlayerId) -> Option<u8> {
    world.mercado.satisfacao.get(&jogador).copied()
}

/// FR-63: o atleta tem status de estrela?
pub fn estrela(world: &World, jogador: PlayerId) -> bool {
    world.mercado.estrelas.contains(&jogador)
}

/// Escritas do mercado (AD-2), aplicadas só por [`aplicar`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ComandoMercado {
    /// Grava os contratos (novos ou renovados).
    Contratos(Vec<(PlayerId, ContratoJogador)>),
    /// O contrato acabou: o atleta sai do clube e fica livre.
    Liberar { jogador: PlayerId },
    /// Abre o item na Caixa de entrada e guarda o assunto.
    AbrirItem {
        assunto: Assunto,
        opcoes: u8,
        padrao: u8,
        urgente: bool,
    },
    /// O item foi tratado: sai do mapa.
    FecharItem { item: InboxItemId },
}

impl ComandoMercado {
    /// O ID da entidade alvo, para a chave de ordenação.
    pub fn entidade(&self) -> u32 {
        match self {
            Self::Contratos(v) => v.first().map_or(0, |(id, _)| id.0),
            Self::Liberar { jogador } => jogador.0,
            Self::AbrirItem { assunto, .. } => match assunto {
                Assunto::Alerta { jogador, .. } => jogador.0,
            },
            Self::FecharItem { item } => item.0,
        }
    }
}

/// As regras do mercado: as do [`RuleSet`](crate::rules::RuleSet) de menor `id`.
pub fn regras(world: &World) -> RegrasMercado {
    world
        .regras
        .values()
        .next()
        .map(|r| r.mercado.clone())
        .unwrap_or_default()
}

/// O clube do atleta: o do contrato ou, sem ele, o elenco que o lista.
pub fn clube_de(world: &World, jogador: PlayerId) -> Option<ClubId> {
    if let Some(c) = world.mercado.contratos.get(&jogador) {
        return Some(c.clube);
    }
    world
        .clubes
        .iter()
        .find(|(_, c)| {
            c.selecao.is_none()
                && (c.profissionais.contains(&jogador) || c.juniores.contains(&jogador))
        })
        .map(|(id, _)| id)
}

/// O salário de referência de quem tem a força do atleta.
pub fn salario_de_mercado(world: &World, p: &Player) -> Money {
    financas::regras(world).salario(financas::forca(world, p))
}

/// O contrato que o atleta ganha ao chegar ao mundo sem um: o salário de
/// referência (um júnior ganha a fração das finanças), de 1 a 4 temporadas
/// pelo ID, encerrando no fim do ano.
// ponytail: duração pelo ID; vira dado do pack quando o pack real trouxer
// contratos
pub fn contrato_inicial(
    world: &World,
    clube: ClubId,
    id: PlayerId,
    junior: bool,
) -> Option<ContratoJogador> {
    let p = world.jogadores.get(id).ok()?;
    let rf = financas::regras(world);
    let mut salario = salario_de_mercado(world, p);
    if junior {
        salario = Money(salario.0 * i64::from(rf.salario_junior_bps) / 10_000);
    }
    let idade = p.idade_em(world.data);
    let anos = if idade >= 32 {
        1
    } else {
        1 + (id.0 % 4) as i32
    };
    // ao menos uma temporada inteira pela frente
    let fim = Date::new(world.data.year() + 1 + anos, 1, 1).ok()?;
    Some(novo_contrato(world, clube, salario, fim))
}

/// Um contrato padrão de hoje até `fim` com `salario` mensal.
pub fn novo_contrato(world: &World, clube: ClubId, salario: Money, fim: Date) -> ContratoJogador {
    ContratoJogador {
        clube,
        inicio: world.data,
        fim,
        salario,
        multa: Money(salario.0.saturating_mul(60)),
        bonus_jogo: Money(salario.0 / 40),
        bonus_gol: Money(salario.0 / 20),
        bonus_titulo: salario,
        aumento_bps: 0,
        emprestimo: None,
        revenda: None,
    }
}

/// Os contratos de todo atleta de clube na criação do mundo.
pub fn contratos_iniciais(world: &World) -> BTreeMap<PlayerId, ContratoJogador> {
    let mut out = BTreeMap::new();
    for (clube, c) in world.clubes.iter() {
        if c.selecao.is_some() {
            continue;
        }
        let elenco = c
            .profissionais
            .iter()
            .map(|&j| (j, false))
            .chain(c.juniores.iter().map(|&j| (j, true)));
        for (j, junior) in elenco {
            if let Some(k) = contrato_inicial(world, clube, j, junior) {
                out.insert(j, k);
            }
        }
    }
    out
}

/// A folha mensal dos atletas do clube: o salário de cada contrato.
pub fn folha_atletas(world: &World, clube: ClubId) -> Option<Money> {
    let c = world.clubes.get(clube).ok()?;
    let mut total = Money::ZERO;
    for id in c.profissionais.iter().chain(&c.juniores) {
        total = total.saturating_add(world.mercado.contratos.get(id)?.salario);
    }
    Some(total)
}

/// O texto-chave de cada opção de um item do mercado (`accept`, `decline`...).
pub fn rotulo_opcao(world: &World, item: InboxItemId, opcao: InboxOptionId) -> &'static str {
    match (world.mercado.itens.get(&item), opcao.0) {
        (Some(Assunto::Alerta { .. }) | None, _) => "acknowledge",
    }
}

fn item(assunto_opcoes: u8, padrao: u8, urgente: bool, prazo: Date) -> InboxItem {
    InboxItem {
        id: InboxItemId(0),
        tipo: InboxKind::Mercado,
        criado_em: prazo,
        prazo,
        urgente,
        estado: InboxStatus::Pendente,
        opcoes: (0..assunto_opcoes)
            .map(|i| InboxOption {
                id: InboxOptionId(i),
                padrao: i == padrao,
            })
            .collect(),
        proposta: None,
    }
}

/// A única escrita nos campos de [`Mercado`].
pub(crate) fn aplicar(world: &mut World, comando: ComandoMercado) -> Result<(), CoreError> {
    match comando {
        ComandoMercado::Contratos(v) => {
            for (id, k) in v {
                world.jogadores.get(id)?;
                world.mercado.livres.remove(&id);
                world.mercado.contratos.insert(id, k);
            }
        }
        ComandoMercado::Liberar { jogador } => {
            if let Some(k) = world.mercado.contratos.remove(&jogador) {
                sair_do_clube(world, k.clube, jogador)?;
            }
            world.mercado.livres.insert(jogador);
        }
        ComandoMercado::AbrirItem {
            assunto,
            opcoes,
            padrao,
            urgente,
        } => {
            let prazo = world
                .data
                .add_days(i32::from(regras(world).prazo_caixa_dias))?;
            let id = InboxItemId(world.ids.inbox_item);
            crate::apply(
                world,
                crate::Command::Create {
                    tmp: crate::TmpRef(0),
                    entity: crate::NewEntity::Inbox(item(opcoes, padrao, urgente, prazo)),
                },
            )?;
            world.mercado.itens.insert(id, assunto);
        }
        ComandoMercado::FecharItem { item } => {
            world.mercado.itens.remove(&item);
        }
    }
    Ok(())
}

/// Tira o atleta do elenco: numeração e escalação gravada caem.
pub(crate) fn sair_do_clube(
    world: &mut World,
    clube: ClubId,
    jogador: PlayerId,
) -> Result<(), CoreError> {
    let c = world.clubes.get_mut(clube)?;
    let antes = c.profissionais.len() + c.juniores.len();
    c.profissionais.retain(|&p| p != jogador);
    c.juniores.retain(|&p| p != jogador);
    if c.profissionais.len() + c.juniores.len() != antes {
        c.numeracao.remove(&jogador);
        // a escalação gravada não pode citar quem saiu: volta a automática
        c.escalacao = None;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
