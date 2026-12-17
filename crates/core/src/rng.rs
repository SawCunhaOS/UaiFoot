//! RNG sem estado: cada sorteio deriva um ChaCha8 novo do caminho
//! `(seed, SystemTag, proposito, data, id, minuto)`. Nada aqui e salvo.
//!
//! Mudar a derivacao ou a amostragem quebra saves e replays; o vetor dourado
//! dos testes do crate trava os valores.

pub use rand_chacha::ChaCha8Rng;
pub use rand_chacha::rand_core::Rng;
use rand_chacha::rand_core::SeedableRng;
use serde::{Deserialize, Serialize};

use crate::{CoreError, Date};

/// Dono de um conjunto de streams.
// INVARIANTE: nunca renumerar ou reutilizar discriminantes; quebra determinismo de saves e replays.
// Tambem nunca reordenar: o serde grava a posicao da declaracao, nao o
// discriminante. Variante nova vai no fim.
#[repr(u16)]
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum SystemTag {
    GeracaoInicial = 1,
    CicloDiario = 2,
    /// `proposito`s 1 e 2 reservados por
    /// [`escalar_arbitro`](crate::entities::escalar_arbitro) e 3 a 16 pelo
    /// [`match_sim`](crate::match_sim).
    Partida = 3,
    Mercado = 4,
    Clube = 5,
    Carreira = 6,
    /// Sistemas e sorteios de competicao (mandos, desempate final).
    Sorteio = 7,
    /// Caixa de entrada: expiracao diaria e desempates configurados.
    Inbox = 8,
    /// Danca das cadeiras: tecnicos gerados para repor o mercado.
    CarreiraIa = 9,
    /// Story 10.4: o treino do dia (lesões em treino).
    Treino = 10,
    /// Story 10.7: as finanças dos clubes (sem sorteio hoje).
    Financas = 11,
    /// Story 19.2 (AD-22): a peneira anual da base (id = `ClubId`).
    Peneira = 12,
}

/// Incremento do SplitMix64.
const GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

/// Primeira saida do SplitMix64 com estado `x`.
pub(crate) fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(GAMMA);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Arvore de seeds: o mesmo caminho sempre da o mesmo stream.
pub struct SeedTree;

impl SeedTree {
    /// `proposito` separa os usos dentro de um `SystemTag`; `minuto` e `None`
    /// fora de partidas (e difere de `Some(0)`).
    ///
    /// `id` nao carrega o tipo da entidade: cada par `(tag, proposito)` deve
    /// ficar preso a um unico tipo de ID, senao entidades diferentes com o
    /// mesmo numero repetem o stream.
    pub fn stream(
        seed: u64,
        tag: SystemTag,
        proposito: u32,
        data: Date,
        id: u32,
        minuto: Option<u16>,
    ) -> ChaCha8Rng {
        let path = [
            u64::from(tag as u16),
            u64::from(proposito),
            u64::from(data.days().cast_unsigned()),
            u64::from(id),
            minuto.map_or(0, |m| u64::from(m) + 1),
        ];
        // cada passo e bijetivo: mudar um unico argumento muda a seed
        let state = path
            .iter()
            .fold(splitmix64(seed), |h, &word| splitmix64(h ^ word));
        let mut key = [0u8; 32];
        let mut next = state;
        for chunk in key.as_chunks_mut::<8>().0 {
            *chunk = splitmix64(next).to_le_bytes();
            next = next.wrapping_add(GAMMA);
        }
        ChaCha8Rng::from_seed(key)
    }
}

/// Amostragem inteira propria, independente das distribuicoes do `rand`.
pub trait Sampling: Rng {
    /// Inteiro uniforme em `0..n`; `n == 0` e erro.
    fn below(&mut self, n: u32) -> Result<u32, CoreError> {
        if n == 0 {
            return Err(CoreError::InvalidRange);
        }
        // rejeita os `2^32 mod n` menores valores para nao enviesar o modulo
        let reject = n.wrapping_neg() % n;
        loop {
            let x = self.next_u32();
            if x >= reject {
                return Ok(x % n);
            }
        }
    }

    /// Inteiro uniforme em `min..=max`.
    fn range_inclusive(&mut self, min: i32, max: i32) -> Result<i32, CoreError> {
        if min > max {
            return Err(CoreError::InvalidRange);
        }
        let offset = match max.abs_diff(min).checked_add(1) {
            Some(n) => self.below(n)?,
            None => self.next_u32(), // a faixa inteira de i32
        };
        Ok(min.wrapping_add_unsigned(offset))
    }

    /// Sorteio com probabilidade em pontos-base (`0..=10_000`). Sempre consome
    /// o stream, inclusive em 0 e 10_000.
    fn chance_bps(&mut self, bps: u16) -> Result<bool, CoreError> {
        if bps > 10_000 {
            return Err(CoreError::InvalidRange);
        }
        Ok(self.below(10_000)? < u32::from(bps))
    }
}

impl<R: Rng> Sampling for R {}
