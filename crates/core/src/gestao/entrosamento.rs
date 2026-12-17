//! Item 14 da 4.3 (17/12/2026): o entrosamento do time, `0..=100` por clube
//! (`50` = neutro, o de quem ainda nao jogou).
//!
//! Cresce quando o time repete a escalacao e cai quando ela muda (a troca de
//! elenco aparece como titulares novos). Determinístico e inteiro: depende so
//! dos onze titulares de cada jogo. Pesa na forca em campo
//! ([`fator_bps`], ate 3% para cima ou para baixo) e na moral depois do jogo
//! ([`moral`]).

use serde::{Deserialize, Serialize};

use crate::{ClubId, PlayerId, World};

/// O valor de quem ainda nao jogou.
pub const NEUTRO: u8 = 50;
/// Pontos por jogo com a mesma escalacao do anterior, antes do peso do
/// auxiliar (`EfeitoNoTime::entrosamento_pct`).
pub const GANHO_POR_JOGO: i64 = 3;
/// Pontos perdidos por titular que nao jogou o jogo anterior. Com 1 troca o
/// time ainda ganha (3 - 2), com 2 ja perde: rodar o elenco custa.
pub const PERDA_POR_TROCA: i64 = 2;
/// Alcance do efeito na forca, em pontos-base: `0` tira 3%, `100` soma 3%.
/// Moderado de proposito: a moral vale ate 9,8% e o mando ~5%.
pub const ALCANCE_BPS: u32 = 300;

/// O entrosamento de um clube e os titulares do ultimo jogo, em ordem de ID.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Entrosamento {
    /// `0..=100`.
    pub valor: u8,
    pub onze: Vec<PlayerId>,
}

/// O entrosamento atual do `clube`; [`NEUTRO`] sem registro.
pub fn valor(world: &World, clube: ClubId) -> u8 {
    world
        .gestao
        .entrosamento
        .get(&clube)
        .map_or(NEUTRO, |e| e.valor)
}

/// O peso do entrosamento na forca em campo, em pontos-base: `9_700` em `0`,
/// `10_000` em [`NEUTRO`] e `10_300` em `100`.
pub fn fator_bps(valor: u8) -> u32 {
    10_000 - ALCANCE_BPS + u32::from(valor.min(100)) * 2 * ALCANCE_BPS / 100
}

/// O que o entrosamento soma a moral de cada atleta depois do jogo: `+1` a
/// partir de 70, `-1` ate 30.
pub fn moral(valor: u8) -> i64 {
    match valor {
        70.. => 1,
        0..=30 => -1,
        _ => 0,
    }
}

/// O entrosamento depois de um jogo com os `titulares` (qualquer ordem):
/// `GANHO_POR_JOGO * pct / 100` menos `PERDA_POR_TROCA` por titular novo.
/// O primeiro jogo so grava a escalacao.
pub fn depois_do_jogo(
    atual: Option<&Entrosamento>,
    titulares: &[PlayerId],
    pct: i64,
) -> Entrosamento {
    let mut onze = titulares.to_vec();
    onze.sort_unstable();
    onze.dedup();
    let Some(antes) = atual.filter(|a| !a.onze.is_empty()) else {
        return Entrosamento {
            valor: atual.map_or(NEUTRO, |a| a.valor),
            onze,
        };
    };
    let novos = onze
        .iter()
        .filter(|j| antes.onze.binary_search(j).is_err())
        .count();
    let novos = i64::try_from(novos).unwrap_or(i64::MAX);
    let delta = GANHO_POR_JOGO * pct.max(0) / 100 - PERDA_POR_TROCA.saturating_mul(novos);
    // o clamp garante que cabe em u8
    let valor = (i64::from(antes.valor) + delta).clamp(0, 100) as u8;
    Entrosamento { valor, onze }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(v: &[u32]) -> Vec<PlayerId> {
        v.iter().copied().map(PlayerId).collect()
    }

    #[test]
    fn mesma_escalacao_sobe_e_troca_de_elenco_derruba() {
        let onze: Vec<u32> = (0..11).collect();
        let primeiro = depois_do_jogo(None, &ids(&onze), 100);
        assert_eq!(primeiro.valor, NEUTRO);
        let repetido = depois_do_jogo(Some(&primeiro), &ids(&onze), 100);
        assert_eq!(repetido.valor, NEUTRO + 3);
        // tres titulares novos: 3 - 6
        let trocado: Vec<u32> = (3..14).collect();
        let rodado = depois_do_jogo(Some(&repetido), &ids(&trocado), 100);
        assert_eq!(rodado.valor, NEUTRO);
        // o auxiliar estrategista acelera o ganho
        let rapido = depois_do_jogo(Some(&primeiro), &ids(&onze), 200);
        assert_eq!(rapido.valor, NEUTRO + 6);
    }

    #[test]
    fn elenco_novo_inteiro_nao_passa_de_zero() {
        let antes = Entrosamento {
            valor: 10,
            onze: ids(&(0..11).collect::<Vec<_>>()),
        };
        let depois = depois_do_jogo(Some(&antes), &ids(&(20..31).collect::<Vec<_>>()), 100);
        assert_eq!(depois.valor, 0);
    }

    #[test]
    fn fator_e_moral_sao_simetricos_em_torno_do_neutro() {
        assert_eq!(fator_bps(0), 9_700);
        assert_eq!(fator_bps(NEUTRO), 10_000);
        assert_eq!(fator_bps(100), 10_300);
        assert_eq!((moral(80), moral(50), moral(20)), (1, 0, -1));
    }
}
