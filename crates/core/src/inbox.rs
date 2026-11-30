//! A politica padrao (AD-16): decide tudo que o usuario nao decidiu. E pura e
//! deterministica, entao pular e assistir dao o mesmo resultado.

use std::cmp::Reverse;

use uaifoot_rules::Position;

use crate::match_sim::laws::{max_trocas, pode_substituir};
use crate::{
    EmCampo, MatchPhase, MatchState, PlayerId, Setor, World, forca_efetiva_posicao, queda_condicao,
};

/// Abaixo desta condicao em campo o atleta e candidato a troca.
const CONDICAO_DE_CANSACO: u8 = 70;
/// Lesao mais longa que isto nao segue no sacrificio.
const DIAS_PARA_SAIR: u16 = 21;
/// Minuto do segundo tempo da ultima janela de trocas por cansaco.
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
    let pode = pode_substituir(time, partida.fase, &partida.leis, partida.limite_trocas);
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
            let ultima = partida.fase == MatchPhase::SegundoTempo
                && partida.minuto_do_tempo >= ULTIMA_JANELA;
            // guarda uma troca para lesao e, antes da ultima janela, uma parada
            let sobra_troca =
                time.trocas_feitas + 1 < max_trocas(&partida.leis, partida.limite_trocas);
            let sobra_parada = ultima
                || (partida.fase == MatchPhase::Intervalo
                    && !partida.leis.substituicoes.intervalo_conta_parada)
                || time.parada_aberta
                || time.paradas_usadas + 1 < partida.leis.substituicoes.paradas_oficiais;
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
            let nota = forca * (7_000 + u32::from(p.estado.condicao) * 30);
            Some((do_oficio, nota, Reverse(r.id)))
        })
        .max()
        .map(|(_, _, Reverse(id))| id)
}

/// Quanto o atleta ainda tem de condicao depois de `minutos` em campo.
pub(crate) fn condicao_apos(condicao: u8, resistencia: u8, minutos: u8) -> u8 {
    condicao.saturating_sub(queda_condicao(minutos, resistencia))
}
