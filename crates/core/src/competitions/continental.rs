//! As competicoes continentais: a classificacao anual dos clubes estrangeiros
//! gerados no `new_game`, que nao disputam liga (Story 13.1), e as tabelas das
//! ligas dos paises ativos que dao vagas na confederacao (Story 20.1).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use uaifoot_rules::{Calendario, CompetitionDef, Confederation, TabelaContinental};

use crate::career::confidence::forca_do_clube;
use crate::{ClubId, CompetitionId, CoreError, Date, Sampling, SeedTree, SystemTag, World};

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

/// Story 20.1: as ligas que dao vagas pela confederacao, uma por `id` logico:
/// as de elite (`divisao` 1) do calendario vigentes na `temporada`, fora da
/// liga da [`ContinentalSlotRule`](uaifoot_rules::ContinentalSlotRule) (que
/// apura as vagas Conmebol pelo `calendario.conmebol`), com a confederacao do
/// pais do primeiro participante.
pub fn ligas_continentais(
    world: &World,
    temporada: u16,
) -> Vec<(CompetitionId, &CompetitionDef, Confederation)> {
    let regra = world
        .calendario
        .continental
        .as_ref()
        .map(|r| r.liga.as_str());
    let mut vistas = BTreeSet::new();
    world
        .competicoes
        .iter()
        .map(|(id, c)| (id, &c.def))
        .filter(|(_, d)| {
            d.divisao == Some(1)
                && !d.continental()
                && d.vigente(temporada)
                && world.calendario.competicoes.contains(&d.id)
                && regra.is_none_or(|r| r != d.id && r != d.serie_id())
        })
        .filter_map(|(id, d)| {
            let primeiro = d.participantes.first()?;
            let pais = world
                .clubes
                .iter()
                .find(|(_, c)| c.origem.as_ref().is_some_and(|o| o.as_str() == primeiro))?
                .1
                .pais;
            let confederacao = world.selecoes.get(pais).ok()?.confederacao?;
            vistas.insert(d.serie_id()).then_some((id, d, confederacao))
        })
        .collect()
}

/// Story 20.1: as tabelas do `new_game`: os participantes de cada liga, na
/// ordem do pack (do mais forte ao mais fraco).
pub fn tabelas_iniciais(world: &World) -> BTreeMap<String, TabelaContinental> {
    ligas_continentais(world, world.season)
        .into_iter()
        .map(|(_, d, confederacao)| {
            let tabela = TabelaContinental {
                confederacao,
                clubes: d.participantes.clone(),
            };
            (d.serie_id().to_owned(), tabela)
        })
        .collect()
}

/// Clubes do topo de cada tabela que entram no coeficiente da liga.
const TOPO_COEFICIENTE: usize = 4;

/// Story 20.1 (frente M2): as posicoes `de..=ate` das tabelas da
/// `confederacao`, posicao por posicao, com as ligas na ordem do coeficiente
/// (a mais forte primeiro; empate, o `id` logico). Antes a ordem era a do
/// `id`: com menos vagas que classificados, a liga de nome menor levava a
/// vaga da mais forte.
///
/// O coeficiente e a forca media dos [`TOPO_COEFICIENTE`] primeiros da ultima
/// tabela (os que disputam as vagas).
// ponytail: forca do elenco, nao campanha continental; um coeficiente por
// resultados pede guardar os pontos de cada liga por temporada
pub(crate) fn classificados_por_coeficiente<'a>(
    world: &World,
    calendario: &'a Calendario,
    ids: &BTreeMap<&str, ClubId>,
    confederacao: Confederation,
    de: u16,
    ate: u16,
) -> Vec<&'a str> {
    let mut tabelas: Vec<(Reverse<i64>, &str, &[String])> = calendario
        .tabelas_continentais
        .iter()
        .filter(|(_, t)| t.confederacao == confederacao)
        .map(|(id, t)| {
            let topo: Vec<i64> = t
                .clubes
                .iter()
                .take(TOPO_COEFICIENTE)
                .filter_map(|c| ids.get(c.as_str()))
                .map(|&c| forca_do_clube(world, c))
                .collect();
            let n = i64::try_from(topo.len().max(1)).unwrap_or(1);
            (
                Reverse(topo.iter().sum::<i64>() / n),
                id.as_str(),
                t.clubes.as_slice(),
            )
        })
        .collect();
    tabelas.sort();
    (de.max(1)..=ate)
        .flat_map(|p| {
            let i = usize::from(p) - 1;
            tabelas
                .iter()
                .filter_map(move |(_, _, t)| t.get(i).map(String::as_str))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Slug;

    /// A liga de elenco mais forte vem antes, mesmo com o `id` maior.
    #[test]
    fn ligas_na_ordem_do_coeficiente() -> Result<(), Box<dyn std::error::Error>> {
        let mut w = crate::match_sim::tests::world()?;
        for (n, origem) in [(0, "fraco"), (1, "forte")] {
            w.clubes.get_mut(ClubId(n))?.origem = Some(Slug::try_from(origem.to_owned())?);
        }
        // sem elenco, o clube da liga "a" tem forca 0
        w.clubes.get_mut(ClubId(0))?.profissionais.clear();
        let tabela = |c: &str| TabelaContinental {
            confederacao: Confederation::Uefa,
            clubes: vec![c.to_owned()],
        };
        let cal = Calendario {
            tabelas_continentais: BTreeMap::from([
                ("a".to_owned(), tabela("fraco")),
                ("b".to_owned(), tabela("forte")),
            ]),
            ..Calendario::default()
        };
        let ids = BTreeMap::from([("fraco", ClubId(0)), ("forte", ClubId(1))]);
        let ordem = classificados_por_coeficiente(&w, &cal, &ids, Confederation::Uefa, 1, 1);
        assert_eq!(ordem, ["forte", "fraco"]);
        // a ordem dos `id`s, a de antes
        assert_eq!(
            cal.classificados_de(Confederation::Uefa, 1, 1),
            ["fraco", "forte"]
        );
        Ok(())
    }
}
