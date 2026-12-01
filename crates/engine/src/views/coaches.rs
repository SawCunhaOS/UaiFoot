//! Views de tecnicos.

use uaifoot_core::rules::ReputacaoInicialRules;
use uaifoot_core::{CoachId, Controle, FichaError, Money, World, reputacao_inicial, validar_ficha};

use crate::FichaDto;

/// Reputacao inicial que o `new_game` daria a `ficha`, em pontos-base. Pura:
/// nao cria o mundo nem usa RNG; ficha invalida devolve o mesmo erro.
pub fn previsao_reputacao(
    ficha: &FichaDto,
    regras: &ReputacaoInicialRules,
) -> Result<u16, FichaError> {
    validar_ficha(ficha, regras)?;
    Ok(reputacao_inicial(ficha, regras))
}

/// `ViewRequest::RankingTecnicos`: filtro opcional de controle; `limit` zero
/// devolve a pagina vazia.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RankingTecnicosRequest {
    pub filtro_controle: Option<Controle>,
    pub offset: usize,
    pub limit: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoachRankingRowView {
    pub coach_id: CoachId,
    /// `1`-based; `0` antes do primeiro calculo mensal.
    pub posicao: u32,
    /// Posicoes ganhas no ultimo mes (positivo = subiu); `0` sem calculo previo.
    pub variacao: i32,
    /// Milesimos.
    pub pontos: i64,
    /// Pontos-base.
    pub reputacao: u16,
    pub salario_mercado: Money,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RankingTecnicosView {
    pub linhas: Vec<CoachRankingRowView>,
    /// Quantos tecnicos passam no filtro, antes da paginacao.
    pub total: usize,
}

/// Ranking nacional de tecnicos como o ultimo `MonthStart` o gravou, por
/// posicao e `CoachId`. Projecao pura do `World`.
pub fn ranking_tecnicos_view(world: &World, req: &RankingTecnicosRequest) -> RankingTecnicosView {
    let mut linhas: Vec<CoachRankingRowView> = world
        .tecnicos
        .iter()
        .filter(|(_, c)| req.filtro_controle.is_none_or(|k| c.controle == k))
        .map(|(id, c)| {
            let r = &c.ranking;
            let variacao = if r.posicao_anterior == 0 || r.posicao == 0 {
                0
            } else {
                i32::try_from(i64::from(r.posicao_anterior) - i64::from(r.posicao)).unwrap_or(0)
            };
            CoachRankingRowView {
                coach_id: id,
                posicao: r.posicao,
                variacao,
                pontos: r.pontos,
                reputacao: c.reputacao,
                salario_mercado: c.salario_mercado,
            }
        })
        .collect();
    // sem calculo (posicao 0) vai para o fim
    linhas.sort_by_key(|l| (l.posicao == 0, l.posicao, l.coach_id));
    RankingTecnicosView {
        total: linhas.len(),
        linhas: linhas
            .into_iter()
            .skip(req.offset)
            .take(req.limit)
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use uaifoot_core::{Coach, Controle, NameId, NationId};

    use super::*;

    #[test]
    fn ranking_ordena_por_posicao_e_calcula_variacao() -> Result<(), uaifoot_core::CoreError> {
        let mut w = crate::tests::sample_game()
            .map_err(|_| uaifoot_core::CoreError::InvalidRange)?
            .sim_state()
            .world
            .clone();
        w.tecnicos = uaifoot_core::Arena::new();
        let base = Coach {
            origem: None,
            nome: NameId(0),
            pais: NationId(0),
            tatica: 5,
            controle: Controle::Ia,
            ficha: None,
            reputacao: 100,
            objetivo_selecao: None,
            fidelidade: 10_000,
            salario_mercado: Money(7),
            ranking: Default::default(),
        };
        for (i, (pos, ant)) in [(0, 0), (2, 5), (1, 1)].into_iter().enumerate() {
            let mut c = base.clone();
            c.ranking.posicao = pos;
            c.ranking.posicao_anterior = ant;
            w.tecnicos.insert(CoachId(i as u32), c)?;
        }
        let v = ranking_tecnicos_view(
            &w,
            &RankingTecnicosRequest {
                limit: 10,
                ..Default::default()
            },
        );
        let ids: Vec<u32> = v.linhas.iter().map(|l| l.coach_id.0).collect();
        assert_eq!(ids, [2, 1, 0]);
        assert_eq!(v.linhas[1].variacao, 3);
        assert_eq!(v.total, 3);
        Ok(())
    }
}
