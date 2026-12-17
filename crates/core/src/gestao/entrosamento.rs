//! Item 14 da 4.3 (17/12/2026): o entrosamento do time, `0..=100` por clube
//! (`50` = neutro, o de quem ainda nao jogou).
//!
//! Cresce quando o time repete a escalacao e cai quando ela muda (a troca de
//! elenco aparece como titulares novos). Determinístico e inteiro: depende so
//! dos onze titulares de cada jogo. Pesa na forca em campo
//! ([`fator_bps`], ate 3% para cima ou para baixo) e na moral depois do jogo
//! ([`moral`]).

use serde::{Deserialize, Serialize};

use crate::{ClubId, Date, PlayerId, World};

/// O valor de quem ainda nao jogou.
pub const NEUTRO: u8 = 50;
/// Pontos por jogo, antes do peso do auxiliar
/// (`EfeitoNoTime::entrosamento_pct`).
pub const GANHO_POR_JOGO: i64 = 3;
/// Pontos perdidos por titular novo. Item 7 de 17/12/2026: eram 2, e a
/// rotacao normal de uma semana com dois jogos (3 trocas) ja derrubava;
/// com 1, ate 3 trocas o time nao perde.
pub const PERDA_POR_TROCA: i64 = 1;
/// Item 7 de 17/12/2026: enquanto o nucleo se mantem (no maximo
/// [`TROCAS_DO_NUCLEO`] titulares novos, 8 dos 11 iguais), o jogo nao derruba
/// o entrosamento abaixo deste piso.
pub const PISO_DO_NUCLEO: u8 = 40;
/// Trocas que ainda mantem o nucleo do time (11 - 8).
pub const TROCAS_DO_NUCLEO: usize = 3;
/// Dias de jogos com ausencias guardadas: a janela da satisfacao semanal
/// (`mercado::satisfacao::semana`).
pub const JANELA_AUSENCIAS: i32 = 28;
/// Alcance do efeito na forca, em pontos-base: `0` tira 3%, `100` soma 3%.
/// Moderado de proposito: a moral vale ate 9,8% e o mando ~5%.
pub const ALCANCE_BPS: u32 = 300;

/// O entrosamento de um clube, os titulares de referencia e as ausencias
/// recentes do clube do usuario.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Entrosamento {
    /// `0..=100`.
    pub valor: u8,
    /// Os titulares do ultimo jogo mais os do jogo anterior que ficaram de
    /// fora sem poder jogar (lesao, suspensao, convocacao ou cansaco), em
    /// ordem de ID: quem volta de lesao nao conta como titular novo.
    pub onze: Vec<PlayerId>,
    /// Item 7 de 17/12/2026: os jogos dos ultimos [`JANELA_AUSENCIAS`] dias
    /// em que cada atleta ficou de fora sem poder jogar, em ordem. So no clube
    /// do usuario: a satisfacao tira esses jogos do esperado dele.
    #[serde(default)]
    pub ausencias: Vec<(Date, PlayerId)>,
}

/// O entrosamento atual do `clube`; [`NEUTRO`] sem registro.
pub fn valor(world: &World, clube: ClubId) -> u8 {
    world
        .gestao
        .entrosamento
        .get(&clube)
        .map_or(NEUTRO, |e| e.valor)
}

/// Em quantos jogos do `clube` desde `desde` cada atleta ficou de fora sem
/// poder jogar.
pub fn ausencias_desde(
    world: &World,
    clube: ClubId,
    desde: Date,
) -> std::collections::BTreeMap<PlayerId, u32> {
    let mut v = std::collections::BTreeMap::new();
    for &(d, id) in world
        .gestao
        .entrosamento
        .get(&clube)
        .map_or(&[][..], |e| &e.ausencias)
    {
        if d >= desde {
            *v.entry(id).or_default() += 1;
        }
    }
    v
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
/// `GANHO_POR_JOGO * pct / 100` menos `PERDA_POR_TROCA` por troca. Item 7 de
/// 17/12/2026: o titular de referencia que ficou de fora por estar em
/// `ausentes` (ordenado; lesao, suspensao, convocacao ou cansaco) nao conta
/// troca pelo substituto e segue na referencia; com o nucleo mantido, o
/// valor nao cai abaixo de [`PISO_DO_NUCLEO`]. O primeiro jogo so grava a
/// escalacao. As `ausencias` seguem como estavam.
pub fn depois_do_jogo(
    atual: Option<&Entrosamento>,
    titulares: &[PlayerId],
    ausentes: &[PlayerId],
    pct: i64,
) -> Entrosamento {
    let mut onze = titulares.to_vec();
    onze.sort_unstable();
    onze.dedup();
    let ausencias = atual.map(|a| a.ausencias.clone()).unwrap_or_default();
    let Some(antes) = atual.filter(|a| !a.onze.is_empty()) else {
        return Entrosamento {
            valor: atual.map_or(NEUTRO, |a| a.valor),
            onze,
            ausencias,
        };
    };
    let novos = onze
        .iter()
        .filter(|j| antes.onze.binary_search(j).is_err())
        .count();
    // os de referencia que nao jogaram por nao poder: o substituto deles nao
    // e troca, e eles seguem na referencia para a volta tambem nao ser
    let cobertos: Vec<PlayerId> = antes
        .onze
        .iter()
        .copied()
        .filter(|j| onze.binary_search(j).is_err() && ausentes.binary_search(j).is_ok())
        .collect();
    let trocas = novos.saturating_sub(cobertos.len());
    let delta = GANHO_POR_JOGO * pct.max(0) / 100
        - PERDA_POR_TROCA.saturating_mul(i64::try_from(trocas).unwrap_or(i64::MAX));
    // o clamp garante que cabe em u8
    let mut valor = (i64::from(antes.valor) + delta).clamp(0, 100) as u8;
    if trocas <= TROCAS_DO_NUCLEO {
        valor = valor.max(antes.valor.min(PISO_DO_NUCLEO));
    }
    onze.extend(cobertos);
    onze.sort_unstable();
    Entrosamento {
        valor,
        onze,
        ausencias,
    }
}

/// Grava em `e` os `ausentes` do jogo de `data` e esquece os jogos de antes
/// de [`JANELA_AUSENCIAS`] dias.
pub fn registrar_ausencias(e: &mut Entrosamento, data: Date, ausentes: &[PlayerId]) {
    let limite = data.add_days(-JANELA_AUSENCIAS).unwrap_or(data);
    e.ausencias.retain(|&(d, _)| d >= limite);
    e.ausencias.extend(ausentes.iter().map(|&id| (data, id)));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(v: &[u32]) -> Vec<PlayerId> {
        v.iter().copied().map(PlayerId).collect()
    }

    fn com(valor: u8, onze: &[u32]) -> Entrosamento {
        Entrosamento {
            valor,
            onze: ids(onze),
            ausencias: Vec::new(),
        }
    }

    #[test]
    fn mesma_escalacao_sobe_e_cada_troca_custa_um() {
        let onze: Vec<u32> = (0..11).collect();
        let primeiro = depois_do_jogo(None, &ids(&onze), &[], 100);
        assert_eq!(primeiro.valor, NEUTRO);
        let repetido = depois_do_jogo(Some(&primeiro), &ids(&onze), &[], 100);
        assert_eq!(repetido.valor, NEUTRO + 3);
        // a rotacao de uma semana (3 trocas) empata: 3 - 3
        let trocado: Vec<u32> = (3..14).collect();
        let rodado = depois_do_jogo(Some(&repetido), &ids(&trocado), &[], 100);
        assert_eq!(rodado.valor, NEUTRO + 3);
        // 5 trocas: 3 - 5
        let mais: Vec<u32> = (5..16).collect();
        assert_eq!(
            depois_do_jogo(Some(&repetido), &ids(&mais), &[], 100).valor,
            NEUTRO + 1
        );
        // o auxiliar estrategista acelera o ganho
        let rapido = depois_do_jogo(Some(&primeiro), &ids(&onze), &[], 200);
        assert_eq!(rapido.valor, NEUTRO + 6);
    }

    #[test]
    fn titular_lesionado_substituido_nao_conta_troca_nem_na_volta() {
        let onze: Vec<u32> = (0..11).collect();
        let antes = com(60, &onze);
        // o 0 se machucou e o 20 entrou: so o ganho do jogo
        let sem_ele: Vec<u32> = (1..11).chain([20]).collect();
        let depois = depois_do_jogo(Some(&antes), &ids(&sem_ele), &ids(&[0]), 100);
        assert_eq!(depois.valor, 63);
        // o 0 segue na referencia: quando volta, tambem nao e troca
        assert!(depois.onze.contains(&PlayerId(0)));
        let volta = depois_do_jogo(Some(&depois), &ids(&onze), &[], 100);
        assert_eq!(volta.valor, 66);
        // sem a lesao, a mesma troca custaria 1
        let trocado = depois_do_jogo(Some(&antes), &ids(&sem_ele), &[], 100);
        assert_eq!(trocado.valor, 62);
    }

    #[test]
    fn nucleo_mantido_nao_cai_abaixo_do_piso() {
        let onze: Vec<u32> = (0..11).collect();
        let antes = com(PISO_DO_NUCLEO + 1, &onze);
        // o auxiliar que tira o ganho e 3 trocas: o nucleo (8) segue
        let tres: Vec<u32> = (3..14).collect();
        let nucleo = depois_do_jogo(Some(&antes), &ids(&tres), &[], 0);
        assert_eq!(nucleo.valor, PISO_DO_NUCLEO);
        // com 4 trocas o nucleo caiu e o piso nao vale
        let quatro: Vec<u32> = (4..15).collect();
        let sem_nucleo = depois_do_jogo(Some(&antes), &ids(&quatro), &[], 0);
        assert_eq!(sem_nucleo.valor, PISO_DO_NUCLEO - 3);
        // abaixo do piso, o nucleo mantido so nao cai mais
        let baixo = depois_do_jogo(Some(&com(10, &onze)), &ids(&tres), &[], 0);
        assert_eq!(baixo.valor, 10);
    }

    #[test]
    fn elenco_novo_inteiro_nao_passa_de_zero() {
        let antes = com(5, &(0..11).collect::<Vec<_>>());
        let depois = depois_do_jogo(Some(&antes), &ids(&(20..31).collect::<Vec<_>>()), &[], 100);
        assert_eq!(depois.valor, 0);
    }

    #[test]
    fn ausencias_guardam_so_a_janela() -> Result<(), crate::CoreError> {
        let mut e = com(50, &[]);
        let d0 = Date::new(2027, 3, 1)?;
        registrar_ausencias(&mut e, d0, &ids(&[1, 2]));
        let d1 = d0.add_days(JANELA_AUSENCIAS)?;
        registrar_ausencias(&mut e, d1, &ids(&[1]));
        assert_eq!(e.ausencias.len(), 3);
        registrar_ausencias(&mut e, d1.add_days(1)?, &[]);
        assert_eq!(e.ausencias, [(d1, PlayerId(1))]);
        Ok(())
    }

    #[test]
    fn fator_e_moral_sao_simetricos_em_torno_do_neutro() {
        assert_eq!(fator_bps(0), 9_700);
        assert_eq!(fator_bps(NEUTRO), 10_000);
        assert_eq!(fator_bps(100), 10_300);
        assert_eq!((moral(80), moral(50), moral(20)), (1, 0, -1));
    }
}
