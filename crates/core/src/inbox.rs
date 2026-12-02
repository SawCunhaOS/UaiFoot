//! A politica padrao (AD-16): decide tudo que o usuario nao decidiu. E pura e
//! deterministica, entao pular e assistir dao o mesmo resultado.

use std::cmp::Reverse;

use serde::{Deserialize, Serialize};
use uaifoot_rules::Position;

use crate::match_sim::laws::pode_substituir;
use crate::match_sim::state::fator_condicao;
use crate::{
    Date, EmCampo, InboxItemId, MatchPhase, MatchState, PlayerId, Proposta, Setor, World,
    forca_efetiva_posicao, queda_condicao,
};

/// Abaixo desta condicao em campo o atleta e candidato a troca.
const CONDICAO_DE_CANSACO: u8 = 70;
/// Lesao mais longa que isto nao segue no sacrificio.
const DIAS_PARA_SAIR: u16 = 21;
/// Minuto do segundo tempo da ultima janela de trocas por cansaco regulamentar.
pub(crate) const ULTIMA_JANELA: u8 = 30;

/// Uma decisao de partida em aberto.
#[derive(Clone, Copy, Debug)]
pub struct Decisao<'a> {
    pub partida: &'a MatchState,
    /// `0` mandante, `1` visitante.
    pub lado: usize,
    pub motivo: Motivo,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Motivo {
    /// Lesao incapacitante de quem esta em campo.
    Lesao { jogador: PlayerId, dias: u16 },
    /// O time ficou sem goleiro.
    SemGoleiro,
    /// Janela de trocas (intervalo ou segundo tempo).
    Cansaco,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Resposta {
    Manter,
    Substituir { sai: PlayerId, entra: PlayerId },
    Sacrificio,
    AtuarComMenosUm,
}

pub fn politica_padrao(world: &World, decisao: Decisao) -> Resposta {
    let Decisao {
        partida,
        lado,
        motivo,
    } = decisao;
    let Some(time) = partida.times.get(lado) else {
        return Resposta::Manter;
    };
    let pode = pode_substituir(partida, time);
    match motivo {
        Motivo::Lesao { jogador, dias } => {
            let troca = time
                .jogadores
                .iter()
                .find(|j| j.id == jogador)
                .filter(|_| pode)
                .and_then(|sai| melhor_reserva(world, partida, lado, sai.posicao));
            match troca {
                Some(entra) => Resposta::Substituir {
                    sai: jogador,
                    entra,
                },
                None if dias > DIAS_PARA_SAIR => Resposta::AtuarComMenosUm,
                None => Resposta::Sacrificio,
            }
        }
        Motivo::SemGoleiro => {
            let entra = melhor_reserva(world, partida, lado, Position::Gol)
                .filter(|&id| goleiro(world, id));
            // sai quem menos rende
            let sai = time.jogadores.iter().min_by_key(|j| (j.forca, j.id));
            match (pode, sai, entra) {
                (true, Some(sai), Some(entra)) => Resposta::Substituir { sai: sai.id, entra },
                _ => Resposta::Manter,
            }
        }
        Motivo::Cansaco => {
            let ultima = match partida.fase {
                MatchPhase::SegundoTempo => partida.minuto_do_tempo >= ULTIMA_JANELA,
                // a janela com a bola rolando no segundo tempo extra
                MatchPhase::ExtraSecondHalf => true,
                _ => false,
            };
            // guarda uma troca para lesao e, antes da ultima janela, uma parada
            let sobra_troca = time.trocas_feitas + 1 < partida.max_trocas();
            let sobra_parada = ultima
                || partida.parada_livre()
                || time.parada_aberta
                || time.paradas_usadas + 1 < partida.max_paradas();
            if !(pode && sobra_troca && sobra_parada) {
                return Resposta::Manter;
            }
            let condicao = |j: &EmCampo| partida.condicao_em_jogo(world, j.id);
            let Some(sai) = time
                .jogadores
                .iter()
                .filter(|j| j.posicao != Position::Gol && !j.no_sacrificio)
                .filter(|j| condicao(j) < CONDICAO_DE_CANSACO)
                .min_by_key(|j| (condicao(j), j.id))
            else {
                return Resposta::Manter;
            };
            match melhor_reserva(world, partida, lado, sai.posicao)
                .filter(|&id| partida.condicao_em_jogo(world, id) > condicao(sai))
            {
                Some(entra) => Resposta::Substituir { sai: sai.id, entra },
                None => Resposta::Manter,
            }
        }
    }
}

fn goleiro(world: &World, id: PlayerId) -> bool {
    world
        .jogadores
        .get(id)
        .is_ok_and(|p| p.setor() == Some(Setor::Goleiro))
}

/// O reserva que mais rende na posicao: goleiro so no gol, enquanto houver
/// outro; empate, o menor ID.
fn melhor_reserva(
    world: &World,
    partida: &MatchState,
    lado: usize,
    posicao: Position,
) -> Option<PlayerId> {
    let banco = &partida.times.get(lado)?.banco;
    banco
        .iter()
        .filter_map(|r| {
            let p = world.jogadores.get(r.id).ok()?;
            let do_oficio = goleiro(world, r.id) == (posicao == Position::Gol);
            let forca = u32::from(forca_efetiva_posicao(p, posicao, &world.regras_jogadores));
            let nota = forca * fator_condicao(p.estado.condicao);
            Some((do_oficio, nota, Reverse(r.id)))
        })
        .max()
        .map(|(_, _, Reverse(id))| id)
}

/// Quanto o atleta ainda tem de condicao depois de `minutos` em campo.
pub(crate) fn condicao_apos(condicao: u8, resistencia: u8, minutos: u8) -> u8 {
    condicao.saturating_sub(queda_condicao(minutos, resistencia))
}

/// Numero de uma opcao dentro do [`InboxItem`]; nao e chave de arena.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct InboxOptionId(pub u8);

/// Uma resposta possivel; `padrao` marca a que a [`politica_padrao_item`]
/// escolhe.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct InboxOption {
    pub id: InboxOptionId,
    pub padrao: bool,
}

/// Que decisao o item pede. Variante nova vai no fim (o save grava a posicao).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum InboxKind {
    Proposta,
    Contrato,
    Diretoria,
    Delegacao,
    /// Convite de uma selecao vaga; leva a `Proposta` com `clube` = a selecao.
    ConviteSelecao,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum InboxStatus {
    Pendente,
    Respondido(InboxOptionId),
    /// Resolvido pela [`politica_padrao_item`] com a opcao indicada.
    Expirado(InboxOptionId),
}

/// Decisao pendente do usuario. So `apply` a cria e a muda.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct InboxItem {
    pub id: InboxItemId,
    pub tipo: InboxKind,
    pub criado_em: Date,
    pub prazo: Date,
    pub urgente: bool,
    pub estado: InboxStatus,
    pub opcoes: Vec<InboxOption>,
    /// A oferta, nos itens `Proposta`.
    pub proposta: Option<Proposta>,
}

impl InboxItem {
    pub fn tem_opcao(&self, opcao: InboxOptionId) -> bool {
        self.opcoes.iter().any(|o| o.id == opcao)
    }
}

/// A regra unica de fallback dos itens da caixa: a opcao marcada como padrao;
/// sem marca, a de menor ID. Pura, sem RNG.
// ponytail: fixa, nao olha o mundo; desempates configurados entram com o
// `SystemTag::Inbox` quando um tipo de item precisar
pub fn politica_padrao_item(_world: &World, item: &InboxItem) -> InboxOptionId {
    item.opcoes
        .iter()
        .find(|o| o.padrao)
        .or_else(|| item.opcoes.iter().min_by_key(|o| o.id))
        .map_or(InboxOptionId(0), |o| o.id)
}
