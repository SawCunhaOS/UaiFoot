//! Views de tecnicos.

use uaifoot_core::rules::ReputacaoInicialRules;
use uaifoot_core::{
    ClubId, CoachId, Controle, DesempenhoTemporada, FichaError, Money, World, reputacao_inicial,
    validar_ficha,
};

use crate::{EngineError, FichaDto};

/// A ficha de um tecnico (FR-18, story 8-10): quem e, onde trabalha e o
/// historico do ranking.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoachSheetView {
    pub id: CoachId,
    pub nome: String,
    pub pais: String,
    pub usuario: bool,
    /// Pontos-base.
    pub reputacao: u16,
    /// `1..=20`.
    pub tatica: u8,
    pub salario_mercado: Money,
    /// `0` antes do primeiro calculo mensal.
    pub posicao: u32,
    /// O clube que dirige, fora as selecoes.
    pub clube: Option<(ClubId, String)>,
    /// A selecao que dirige.
    pub selecao: Option<(ClubId, String)>,
    /// Em ordem crescente de temporada.
    pub historico: Vec<DesempenhoTemporada>,
    /// Item 27 de 16/12/2026: a conta da pontuacao no ranking, da temporada
    /// mais nova para a mais velha, com o nome de cada titulo.
    pub pontuacao: Vec<PontuacaoTemporadaView>,
    /// A soma de `pontuacao` (milesimos), como o ranking a calcularia hoje.
    pub pontos: i64,
}

/// Item 27: de onde vem a pontuacao de uma temporada (milesimos).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PontuacaoTemporadaView {
    pub temporada: u16,
    pub resultados: i64,
    /// `(competicao, pontos)`.
    pub titulos: Vec<(String, i64)>,
    pub acessos: i64,
    pub superacoes: i64,
    /// Peso do decaimento, pontos-base (`10_000` = a temporada atual).
    pub peso_bps: i64,
    pub total: i64,
}

/// Projeta a ficha do tecnico `id`.
pub fn coach_sheet_view(world: &World, id: CoachId) -> Result<CoachSheetView, EngineError> {
    let c = world.tecnicos.get(id)?;
    let nome = |n| world.nomes.get(n).unwrap_or_default().to_owned();
    let dirige = |selecao: bool| {
        world
            .clubes
            .iter()
            .find(|(_, k)| k.tecnico == id && k.selecao.is_some() == selecao)
            .map(|(cid, k)| (cid, nome(k.nome)))
    };
    let pesos = world
        .regras_carreira()
        .map(|r| r.ranking_tecnicos.clone())
        .unwrap_or_default();
    let pontuacao =
        uaifoot_core::career::ranking::detalhar(world, &c.ranking.historico, world.season, &pesos)
            .into_iter()
            .map(|l| PontuacaoTemporadaView {
                temporada: l.temporada,
                resultados: l.resultados,
                titulos: l
                    .titulos
                    .into_iter()
                    .map(|(comp, v)| {
                        let n = world
                            .competicoes
                            .get(comp)
                            .map_or_else(|_| "Título".to_owned(), |k| k.def.nome.clone());
                        (n, v)
                    })
                    .collect(),
                acessos: l.acessos,
                superacoes: l.superacoes,
                peso_bps: l.peso_bps,
                total: l.total,
            })
            .collect::<Vec<_>>();
    Ok(CoachSheetView {
        id,
        nome: nome(c.nome),
        pais: world
            .selecoes
            .get(c.pais)
            .map(|n| nome(n.nome))
            .unwrap_or_default(),
        usuario: world.tecnico_do_usuario() == Some(id),
        reputacao: c.reputacao,
        tatica: c.tatica,
        salario_mercado: c.salario_mercado,
        posicao: c.ranking.posicao,
        clube: dirige(false),
        selecao: dirige(true),
        historico: c.ranking.historico.clone(),
        pontos: pontuacao.iter().map(|l| l.total).sum(),
        pontuacao,
    })
}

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

    #[test]
    fn coach_sheet_names_the_coach_and_his_club() -> Result<(), Box<dyn std::error::Error>> {
        let s = crate::tests::sample_game()?;
        let w = &s.sim_state().world;
        let (club, k) = w
            .clubes
            .iter()
            .find(|(_, k)| k.selecao.is_none() && w.tecnicos.get(k.tecnico).is_ok())
            .ok_or("sem clube com tecnico")?;
        let v = coach_sheet_view(w, k.tecnico)?;
        assert_eq!(v.nome, w.nomes.get(w.tecnicos.get(k.tecnico)?.nome)?);
        assert_eq!(v.clube.map(|c| c.0), Some(club));
        assert!(v.selecao.is_none());
        assert!(matches!(
            coach_sheet_view(w, CoachId(u32::MAX)),
            Err(crate::EngineError::Core(
                uaifoot_core::CoreError::NotFound {
                    kind: "CoachId",
                    ..
                }
            ))
        ));
        Ok(())
    }
}
