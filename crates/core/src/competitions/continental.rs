//! As competicoes continentais: a classificacao anual dos clubes estrangeiros
//! gerados no `new_game`, que nao disputam liga (Story 13.1).

use std::cmp::Reverse;

use uaifoot_rules::Confederation;

use crate::career::confidence::forca_do_clube;
use crate::{ClubId, CoreError, Date, Sampling, SeedTree, SystemTag, World};

/// `proposito` da sorte de cada clube estrangeiro; o `id` e sempre um [`ClubId`].
const PROP_ESTRANGEIROS: u32 = 7;
/// Faixa, em porcento, da sorte que multiplica a forca do elenco.
const SORTE: (i32, i32) = (80, 120);

/// Os clubes gerados da `confederacao`, do melhor para o pior na `temporada`: a
/// forca do elenco vezes uma sorte do clube no 1o de janeiro. A mesma seed e a
/// mesma temporada dao sempre a mesma ordem; empate, o menor `ClubId`.
pub fn classificacao_estrangeira(
    world: &World,
    seed: u64,
    confederacao: Confederation,
    temporada: u16,
) -> Result<Vec<ClubId>, CoreError> {
    let data = Date::new(i32::from(temporada), 1, 1)?;
    let mut ordem = Vec::new();
    for &id in &world.clubes_estrangeiros {
        let clube = world.clubes.get(id)?;
        if world.selecoes.get(clube.pais)?.confederacao != Some(confederacao) {
            continue;
        }
        let sorte = SeedTree::stream(
            seed,
            SystemTag::Sorteio,
            PROP_ESTRANGEIROS,
            data,
            id.0,
            None,
        )
        .range_inclusive(SORTE.0, SORTE.1)?;
        ordem.push((Reverse(forca_do_clube(world, id) * i64::from(sorte)), id));
    }
    ordem.sort();
    Ok(ordem.into_iter().map(|(_, id)| id).collect())
}
