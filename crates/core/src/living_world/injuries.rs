//! Lesoes de partida e desgaste fisico, so com inteiros.

use crate::{ChaCha8Rng, CoreError, Sampling};

/// Como o atleta se machucou (ou poderia).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Entrada {
    /// Lesao muscular, sem adversario: sorteada uma vez por minuto.
    SemContato,
    /// Sofreu uma falta.
    Falta,
    /// Sofreu uma falta de cartao.
    FaltaDura,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Lesao {
    /// Dias fora; `0` = leve: so o atendimento em campo.
    pub dias: u16,
}

// Pesos em pontos-base; a calibragem fina e da Story 2.10.
const CHANCE_SEM_CONTATO: u32 = 30;
const CHANCE_FALTA: u32 = 500;
const CHANCE_FALTA_DURA: u32 = 1_200;
/// Parte das lesoes que tira do jogo, com condicao cheia.
const INCAPACITANTE: u32 = 3_500;
const INCAPACITANTE_DURA: u32 = 5_000;
/// `(chance acumulada, menor, maior)` das duracoes em dias.
const DURACOES: [(u32, i32, i32); 3] = [(7_000, 3, 14), (9_500, 15, 45), (10_000, 46, 180)];

/// Sorteia se o atleta se machuca e a gravidade. Quanto pior a `condicao`
/// (`0..=100`), mais provavel e mais grave; `acrescimo_bps` (story 10.3, a
/// sequência de jogos) soma pontos-base sobre a chance base.
pub fn sortear_lesao(
    rng: &mut ChaCha8Rng,
    condicao: u8,
    entrada: Entrada,
    acrescimo_bps: u32,
) -> Result<Option<Lesao>, CoreError> {
    let cansaco = u32::from(100u8.saturating_sub(condicao));
    let (chance, incapacitante) = match entrada {
        Entrada::SemContato => (CHANCE_SEM_CONTATO, INCAPACITANTE),
        Entrada::Falta => (CHANCE_FALTA, INCAPACITANTE),
        Entrada::FaltaDura => (CHANCE_FALTA_DURA, INCAPACITANTE_DURA),
    };
    // condicao 100: a base; condicao 0: o dobro
    let chance = (chance * (100 + cansaco) / 100 * (10_000 + acrescimo_bps.min(100_000)) / 10_000)
        .min(10_000);
    if !rng.chance_bps(chance as u16)? {
        return Ok(None);
    }
    if !rng.chance_bps((incapacitante + cansaco * 30).min(10_000) as u16)? {
        return Ok(Some(Lesao { dias: 0 }));
    }
    let faixa = rng.below(10_000)?;
    for (ate, menor, maior) in DURACOES {
        if faixa < ate {
            let dias = rng.range_inclusive(menor, maior)?.unsigned_abs() as u16;
            return Ok(Some(Lesao { dias }));
        }
    }
    Err(CoreError::InvalidRange)
}

/// Pontos de condicao perdidos em `minutos` em campo: em 90 minutos, de 40
/// (resistencia minima) a 20 (resistencia 99).
pub fn queda_condicao(minutos: u8, resistencia: u8) -> u8 {
    let por_jogo = 40 - u32::from(resistencia.min(99)) * 20 / 99;
    // no maximo 255 * 40 / 90: cabe em u8
    ((u32::from(minutos) * por_jogo + 45) / 90) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Date, SeedTree, SystemTag};

    #[test]
    fn injuries_are_deterministic_and_worse_when_tired() -> Result<(), CoreError> {
        let data = Date::new(2027, 1, 1)?;
        let draw = |condicao, entrada| -> Result<Vec<Lesao>, CoreError> {
            let mut rng = SeedTree::stream(7, SystemTag::Partida, 0, data, 0, None);
            let draws: Result<Vec<_>, _> = (0..100_000)
                .map(|_| sortear_lesao(&mut rng, condicao, entrada, 0))
                .collect();
            Ok(draws?.into_iter().flatten().collect())
        };
        let fresh = draw(100, Entrada::Falta)?;
        assert_eq!(fresh, draw(100, Entrada::Falta)?);
        assert!(
            fresh
                .iter()
                .all(|l| l.dias == 0 || (3..=180).contains(&l.dias))
        );
        assert!(fresh.iter().any(|l| l.dias == 0) && fresh.iter().any(|l| l.dias > 45));
        assert!(draw(20, Entrada::Falta)?.len() > fresh.len());
        assert!(draw(100, Entrada::FaltaDura)?.len() > fresh.len());
        assert!(draw(100, Entrada::SemContato)?.len() < fresh.len());
        // story 10.3: a sequência de jogos soma risco
        let mut rng = SeedTree::stream(7, SystemTag::Partida, 0, data, 0, None);
        let cansado: usize = (0..100_000)
            .map(|_| sortear_lesao(&mut rng, 100, Entrada::Falta, 10_000))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flatten()
            .count();
        assert!(cansado > fresh.len() * 3 / 2, "{cansado} {}", fresh.len());
        Ok(())
    }
}
