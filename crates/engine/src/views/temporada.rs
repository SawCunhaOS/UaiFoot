//! Frente UP (17/12/2026): o que as telas de fim de temporada e de premios
//! pedem alem das views que ja existiam. Tudo e projecao pura do mundo, sem
//! RNG nem mutacao, e nada monta a lista de todas as competicoes do mundo de
//! uma vez (item 20 da 4.3): a tela escolhe o pais, depois a competicao.

use std::collections::{BTreeMap, BTreeSet};

use uaifoot_core::{ClubId, CompetitionId, NationId, SeasonSummary, World};

use super::match_live::nome_jogador;

/// Item 19 da 4.3: as temporadas com algum premio, da mais recente.
pub fn temporadas_premiadas(world: &World) -> Vec<u16> {
    let anos: BTreeSet<u16> = world
        .premiacoes
        .historico
        .iter()
        .map(|p| p.temporada)
        .collect();
    anos.into_iter().rev().collect()
}

/// Item 20: os paises com premio de alguma competicao nacional na
/// `temporada`, em ordem de id. O pais de cada competicao e o do primeiro
/// inscrito (como [`super::pais_da_competicao`]), lido de um indice montado
/// uma vez por chamada, nao uma varredura dos clubes por competicao.
pub fn paises_premiados_view(world: &World, temporada: u16) -> Vec<NationId> {
    let por_origem: BTreeMap<&str, NationId> = world
        .clubes
        .iter()
        .filter(|(_, c)| c.selecao.is_none())
        .filter_map(|(_, c)| Some((c.origem.as_ref()?.as_str(), c.pais)))
        .collect();
    let comps: BTreeSet<CompetitionId> = world
        .premiacoes
        .do_ano(temporada)
        .filter_map(|p| p.tipo.competicao())
        .collect();
    let paises: BTreeSet<NationId> = comps
        .into_iter()
        .filter_map(|c| {
            let def = &world.competicoes.get(c).ok()?.def;
            if def.continental() {
                return None;
            }
            por_origem.get(def.participantes.first()?.as_str()).copied()
        })
        .collect();
    paises.into_iter().collect()
}

/// Item 18: a campanha de um clube numa competicao da temporada encerrada.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CampanhaView {
    pub competicao: CompetitionId,
    pub nome: String,
    /// A colocacao final (`1` = campeao); `None` se a classificacao nao fechou.
    pub posicao: Option<u16>,
    /// Quantos clubes a classificacao final tem.
    pub total: u16,
    pub campeao: bool,
}

/// Item 18: a temporada `ano` de um clube, para a faixa e os destaques da
/// tela de fim de temporada (tela 29).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TemporadaDoClubeView {
    pub ano: u16,
    /// Uma por competicao disputada, a de mais jogos primeiro.
    pub campanhas: Vec<CampanhaView>,
    /// O artilheiro do clube somadas as competicoes: `(nome, gols)`.
    pub artilheiro: Option<(String, u32)>,
}

/// O resumo arquivado da temporada `ano`, recente ou compactado.
fn resumo(world: &World, ano: u16) -> Option<&SeasonSummary> {
    world
        .historico
        .recent_seasons
        .get(&ano)
        .map(|h| &h.summary)
        .or_else(|| world.historico.archived_seasons.get(&ano))
}

/// Item 18: a temporada `ano` de `clube`; `None` se ela nao esta no arquivo.
pub fn temporada_do_clube_view(
    world: &World,
    clube: ClubId,
    ano: u16,
) -> Option<TemporadaDoClubeView> {
    let s = resumo(world, ano)?;
    let mut campanhas: Vec<(u16, CampanhaView)> = s
        .competitions
        .iter()
        .filter_map(|(&id, c)| {
            let jogos = c.clubes.get(&clube)?.jogos;
            let posicao = c
                .classificacao
                .iter()
                .position(|&k| k == clube)
                .and_then(|i| u16::try_from(i + 1).ok());
            let nome = world
                .competicoes
                .get(id)
                .map_or_else(|_| format!("#{}", id.0), |k| k.def.nome.clone());
            Some((
                jogos,
                CampanhaView {
                    competicao: id,
                    nome,
                    posicao,
                    total: u16::try_from(c.classificacao.len()).unwrap_or(u16::MAX),
                    campeao: c.campeao == Some(clube),
                },
            ))
        })
        .collect();
    // a liga (mais jogos) primeiro; no empate, a ordem de id
    campanhas.sort_by_key(|(jogos, c)| (std::cmp::Reverse(*jogos), c.competicao));
    let mut gols: BTreeMap<uaifoot_core::PlayerId, u32> = BTreeMap::new();
    for a in s
        .competitions
        .values()
        .flat_map(|c| &c.artilharia)
        .filter(|a| a.clube == clube)
    {
        *gols.entry(a.jogador).or_default() += a.gols;
    }
    // mais gols; no empate, o de menor id
    let artilheiro = gols
        .into_iter()
        .max_by_key(|&(j, g)| (g, std::cmp::Reverse(j)))
        .map(|(j, g)| (nome_jogador(world, j), g));
    Some(TemporadaDoClubeView {
        ano,
        campanhas: campanhas.into_iter().map(|(_, c)| c).collect(),
        artilheiro,
    })
}

/// Frente UP: uma linha dos rankings internacionais.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LinhaRankingView {
    pub posicao: u32,
    /// O clube (ranking de clubes); `None` numa liga.
    pub clube: Option<ClubId>,
    pub nome: String,
    /// O pais do clube ou a confederacao da liga.
    pub detalhe: String,
    /// Pontos de clube; nas ligas, milesimos (o coeficiente e uma media).
    pub pontos: u64,
}

fn nome_pais(world: &World, pais: NationId) -> String {
    world
        .selecoes
        .get(pais)
        .ok()
        .and_then(|n| world.nomes.get(n.nome).ok())
        .map(str::to_owned)
        .unwrap_or_default()
}

/// Frente UP: o ranking internacional de clubes que vale para a proxima
/// temporada (`coeficiente_de_clubes`, com a temporada em curso na janela):
/// `(temporada, linhas)`. So entra quem pontuou nos torneios internacionais.
pub fn ranking_clubes_mundo(world: &World) -> (u16, Vec<LinhaRankingView>) {
    let alvo = world.season.saturating_add(1);
    let linhas = (1..)
        .zip(uaifoot_core::competitions::coeficiente_de_clubes(
            world, alvo,
        ))
        .map(|(posicao, (clube, pontos))| {
            let c = world.clubes.get(clube).ok();
            LinhaRankingView {
                posicao,
                clube: Some(clube),
                nome: super::competitions::nome_clube(world, clube),
                detalhe: c.map(|c| nome_pais(world, c.pais)).unwrap_or_default(),
                pontos,
            }
        })
        .collect();
    (alvo, linhas)
}

/// Frente UP: o ranking internacional de ligas (o coeficiente que ordena as
/// vagas continentais), com a temporada em curso na janela: `(temporada,
/// linhas)`. O nome e o da competicao do pack de mesmo `id` logico.
pub fn ranking_ligas_mundo(world: &World) -> (u16, Vec<LinhaRankingView>) {
    let alvo = world.season.saturating_add(1);
    let linhas = (1..)
        .zip(uaifoot_core::competitions::coeficiente_das_ligas(
            world, alvo,
        ))
        .map(|(posicao, (id, confederacao, pontos))| {
            let nome = world
                .competicoes
                .iter()
                .find(|(_, c)| c.def.id == id || c.def.serie_id() == id)
                .map_or(id, |(_, c)| c.def.nome.clone());
            LinhaRankingView {
                posicao,
                clube: None,
                nome,
                detalhe: format!("{confederacao:?}"),
                pontos,
            }
        })
        .collect();
    (alvo, linhas)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jogo_novo_nao_tem_premio_nem_temporada_arquivada() -> Result<(), Box<dyn std::error::Error>>
    {
        let s = crate::tests::sample_game()?;
        let w = &s.sim_state().world;
        assert!(temporadas_premiadas(w).is_empty());
        assert!(paises_premiados_view(w, w.season).is_empty());
        let clube = w
            .clubes
            .iter()
            .next()
            .map(|(id, _)| id)
            .ok_or("sem clube")?;
        assert!(temporada_do_clube_view(w, clube, w.season).is_none());
        // sem historico internacional ninguem pontuou; as ligas aparecem com 0
        assert!(ranking_clubes_mundo(w).1.is_empty());
        let (_, ligas) = ranking_ligas_mundo(w);
        assert_eq!(ligas.len(), w.calendario.tabelas_continentais.len());
        assert!(ligas.iter().all(|l| l.pontos == 0));
        Ok(())
    }

    /// A campanha sai do resumo arquivado: posicao, campeao e o artilheiro do
    /// clube somado entre as competicoes.
    #[test]
    fn campanha_vem_do_resumo_arquivado() -> Result<(), Box<dyn std::error::Error>> {
        let s = crate::tests::sample_game()?;
        let mut w = s.sim_state().world.clone();
        let mut ids = w.competicoes.iter().map(|(id, _)| id);
        let (liga, copa) = (ids.next().ok_or("liga")?, ids.next().ok_or("copa")?);
        let jogador = w
            .jogadores
            .iter()
            .next()
            .map(|(id, _)| id)
            .ok_or("jogador")?;
        let (a, b) = (ClubId(0), ClubId(1));
        let stats = |jogos| uaifoot_core::ClubStats {
            jogos,
            ..Default::default()
        };
        let comp = |jogos, campeao, gols| uaifoot_core::CompetitionSummary {
            campeao: Some(campeao),
            classificacao: vec![campeao, if campeao == a { b } else { a }],
            artilharia: vec![uaifoot_core::Artilheiro {
                jogador,
                clube: a,
                gols,
            }],
            clubes: [(a, stats(jogos)), (b, stats(jogos))].into(),
            ..Default::default()
        };
        let resumo = SeasonSummary {
            year: 2026,
            competitions: [(liga, comp(38, b, 10)), (copa, comp(4, a, 3))].into(),
        };
        w.historico.archived_seasons.insert(2026, resumo);
        let v = temporada_do_clube_view(&w, a, 2026).ok_or("sem temporada")?;
        let resumo: Vec<_> = v
            .campanhas
            .iter()
            .map(|c| (c.competicao, c.posicao, c.campeao))
            .collect();
        assert_eq!(resumo, vec![(liga, Some(2), false), (copa, Some(1), true)]);
        assert_eq!(v.artilheiro.map(|(_, g)| g), Some(13));
        Ok(())
    }
}
