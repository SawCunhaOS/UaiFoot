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

/// Clubes do topo de cada tabela que entram no desempate do coeficiente.
const TOPO_COEFICIENTE: usize = 4;

/// Frente CT: temporadas encerradas que contam no coeficiente, como as 5 da
/// Uefa.
pub const JANELA_COEFICIENTE: u16 = 5;

/// Frente CT: pontos de um clube num torneio internacional, como no
/// coeficiente da Uefa: 2 por vitoria e 1 por empate (a decisao por penaltis
/// conta como empate, como no [`ClubStats`](super::ClubStats)), mais
/// [`PONTOS_TITULO`] ao campeao. Quem vai mais longe joga mais e soma mais:
/// a campanha ja entra pelos jogos.
pub const PONTOS_VITORIA: u64 = 2;
/// Frente CT: ver [`PONTOS_VITORIA`].
pub const PONTOS_EMPATE: u64 = 1;
/// Frente CT: o bonus do titulo internacional, guardado no save
/// ([`CompetitionSummary::campeao`](super::CompetitionSummary)) ou anterior a
/// ele ([`HistoricoAnterior`](super::HistoricoAnterior)); o valor de 4
/// vitorias.
pub const PONTOS_TITULO: u64 = 8;
/// O coeficiente de liga em milesimos, como as 3 casas da Uefa.
const MILESIMOS: u64 = 1000;

/// As competicoes encerradas nas [`JANELA_COEFICIENTE`] temporadas antes da
/// `temporada`, cada `(ano, competicao)` uma vez: o arquivo do save (completo
/// e compactado) e as encerradas antes da virada que ainda nao foram
/// arquivadas.
fn resumos_da_janela(
    world: &World,
    temporada: u16,
) -> impl Iterator<Item = (u16, CompetitionId, &super::CompetitionSummary)> {
    let janela = temporada.saturating_sub(JANELA_COEFICIENTE)..temporada;
    let historico = &world.historico;
    let mut vistas = BTreeSet::new();
    historico
        .recent_seasons
        .iter()
        .map(|(&ano, h)| (ano, &h.summary))
        .chain(historico.archived_seasons.iter().map(|(&ano, s)| (ano, s)))
        .chain(
            historico
                .decidido
                .encerradas
                .iter()
                .map(|(&ano, s)| (ano, s)),
        )
        .filter(move |(ano, _)| janela.contains(ano))
        .flat_map(|(ano, s)| s.competitions.iter().map(move |(&id, c)| (ano, id, c)))
        // o arquivo e as encerradas nao repetem uma competicao, mas o `vistas`
        // garante
        .filter(move |&(ano, id, _)| vistas.insert((ano, id)))
}

/// Os pontos de cada clube em cada temporada da janela: a campanha e os
/// titulos dos torneios [`internacional`](super::season_rollover::internacional)
/// encerrados no arquivo do save, e os titulos internacionais do
/// [`HistoricoAnterior`](super::HistoricoAnterior) do pack (o comeco do jogo,
/// sem campanha guardada). So aritmetica inteira.
fn pontos_por_temporada(world: &World, temporada: u16) -> BTreeMap<(u16, ClubId), u64> {
    let janela = temporada.saturating_sub(JANELA_COEFICIENTE)..temporada;
    let mut pontos: BTreeMap<(u16, ClubId), u64> = BTreeMap::new();
    let mut somar = |ano, clube, p: u64| {
        let total = pontos.entry((ano, clube)).or_default();
        *total = total.saturating_add(p);
    };
    let historico = &world.historico;
    for (ano, id, comp) in resumos_da_janela(world, temporada) {
        let Ok(c) = world.competicoes.get(id) else {
            continue;
        };
        if !super::season_rollover::internacional(world, &c.def) {
            continue;
        }
        for (&clube, jogos) in &comp.clubes {
            let p = u64::from(jogos.vitorias)
                .saturating_mul(PONTOS_VITORIA)
                .saturating_add(u64::from(jogos.empates).saturating_mul(PONTOS_EMPATE));
            somar(ano, clube, p);
        }
        if let Some(campeao) = comp.campeao {
            somar(ano, campeao, PONTOS_TITULO);
        }
    }
    // os titulos do pack: o `id` (ou o da serie) de uma competicao internacional
    let internacionais: BTreeSet<&str> = world
        .competicoes
        .iter()
        .filter(|(_, c)| super::season_rollover::internacional(world, &c.def))
        .flat_map(|(_, c)| [c.def.id.as_str(), c.def.serie_id()])
        .collect();
    for (&clube, anterior) in &historico.anteriores {
        for titulo in &anterior.titulos {
            if janela.contains(&titulo.temporada)
                && internacionais.contains(titulo.competicao.as_str())
            {
                somar(titulo.temporada, clube, PONTOS_TITULO);
            }
        }
    }
    pontos
}

/// Frente CT: o ranking internacional de clubes antes da `temporada`: a soma
/// dos pontos das [`JANELA_COEFICIENTE`] temporadas anteriores (campanhas e
/// titulos internacionais, ver [`PONTOS_VITORIA`]), do maior para o menor
/// (empate: menor [`ClubId`]). So entra quem pontuou.
pub fn coeficiente_de_clubes(world: &World, temporada: u16) -> Vec<(ClubId, u64)> {
    let mut soma: BTreeMap<ClubId, u64> = BTreeMap::new();
    for ((_, clube), p) in pontos_por_temporada(world, temporada) {
        let total = soma.entry(clube).or_default();
        *total = total.saturating_add(p);
    }
    let mut ranking: Vec<(ClubId, u64)> = soma.into_iter().filter(|&(_, p)| p > 0).collect();
    ranking.sort_by_key(|&(clube, p)| (Reverse(p), clube));
    ranking
}

/// Frente UP (ranking internacional de ligas): o coeficiente de toda tabela
/// continental antes da `temporada`, em milesimos, pela mesma regra de
/// [`coeficiente_de_ligas`], com a confederacao de cada uma. Do maior para o
/// menor (empate: o `id` logico); as ligas sem pontos entram com 0.
pub fn coeficiente_das_ligas(world: &World, temporada: u16) -> Vec<(String, Confederation, u64)> {
    let calendario = &world.calendario;
    let ids: BTreeMap<&str, ClubId> = world
        .clubes
        .iter()
        .filter_map(|(id, c)| Some((c.origem.as_ref()?.as_str(), id)))
        .collect();
    let confederacoes: BTreeSet<Confederation> = calendario
        .tabelas_continentais
        .values()
        .map(|t| t.confederacao)
        .collect();
    let mut pontos: BTreeMap<String, u64> = BTreeMap::new();
    for k in confederacoes {
        pontos.extend(coeficiente_de_ligas(world, calendario, &ids, k, temporada));
    }
    let mut ligas: Vec<(String, Confederation, u64)> = calendario
        .tabelas_continentais
        .iter()
        .map(|(id, t)| {
            (
                id.clone(),
                t.confederacao,
                pontos.get(id).copied().unwrap_or(0),
            )
        })
        .collect();
    ligas.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
    ligas
}

/// Frente CT: o coeficiente de cada tabela continental da `confederacao`
/// antes da `temporada`, em milesimos: em cada temporada da janela, os pontos
/// dos clubes da liga divididos pelos que pontuaram, somados na janela, como
/// o coeficiente de pais da Uefa. Sem historico, 0.
///
/// Frente SB: a campanha conta para a liga que o clube jogou naquela
/// temporada (os clubes do resumo arquivado da liga, pelo `serie_id`), nao
/// para a de hoje: quem subiu ou caiu nao leva a campanha para a liga nova.
/// Sem a liga no arquivo daquele ano (o titulo do pack, antes do save, ou o
/// clube fora de toda liga de elite), vale a tabela de hoje.
fn coeficiente_de_ligas(
    world: &World,
    calendario: &Calendario,
    ids: &BTreeMap<&str, ClubId>,
    confederacao: Confederation,
    temporada: u16,
) -> BTreeMap<String, u64> {
    let mut liga_do_clube: BTreeMap<ClubId, &str> = BTreeMap::new();
    for (id, t) in &calendario.tabelas_continentais {
        if t.confederacao != confederacao {
            continue;
        }
        for c in t.clubes.iter().filter_map(|c| ids.get(c.as_str())) {
            liga_do_clube.insert(*c, id.as_str());
        }
    }
    // a liga de cada clube em cada ano, pelos clubes do resumo da liga
    let mut liga_no_ano: BTreeMap<(u16, ClubId), &str> = BTreeMap::new();
    for (ano, id, comp) in resumos_da_janela(world, temporada) {
        let Ok(c) = world.competicoes.get(id) else {
            continue;
        };
        let Some((liga, _)) = calendario
            .tabelas_continentais
            .get_key_value(c.def.serie_id())
            .filter(|(_, t)| t.confederacao == confederacao)
        else {
            continue;
        };
        for &clube in comp.clubes.keys() {
            liga_no_ano.insert((ano, clube), liga.as_str());
        }
    }
    // (temporada, liga) -> (pontos, clubes que pontuaram)
    let mut por_ano: BTreeMap<(u16, &str), (u64, u64)> = BTreeMap::new();
    for ((ano, clube), p) in pontos_por_temporada(world, temporada) {
        let liga = liga_no_ano
            .get(&(ano, clube))
            .or_else(|| liga_do_clube.get(&clube));
        if let Some(&liga) = liga {
            let (pontos, clubes) = por_ano.entry((ano, liga)).or_default();
            *pontos = pontos.saturating_add(p);
            *clubes = clubes.saturating_add(1);
        }
    }
    let mut coeficiente: BTreeMap<String, u64> = BTreeMap::new();
    for ((_, liga), (pontos, clubes)) in por_ano {
        let media = pontos.saturating_mul(MILESIMOS) / clubes.max(1);
        let total = coeficiente.entry(liga.to_owned()).or_default();
        *total = total.saturating_add(media);
    }
    coeficiente
}

/// Story 20.1 (frente M2): as posicoes `de..=ate` das tabelas da
/// `confederacao`, posicao por posicao, com as ligas na ordem do coeficiente
/// (a mais forte primeiro). Antes a ordem era a do `id`: com menos vagas que
/// classificados, a liga de nome menor levava a vaga da mais forte.
///
/// Frente CT: o coeficiente conta as campanhas e os titulos internacionais
/// guardados no save ([`coeficiente_de_ligas`], antes da `temporada`). Empate
/// (no comeco do jogo, sem historico, todas com 0), a forca media dos
/// [`TOPO_COEFICIENTE`] primeiros da ultima tabela (os que disputam as
/// vagas); depois o `id` logico.
pub(crate) fn classificados_por_coeficiente<'a>(
    world: &World,
    calendario: &'a Calendario,
    ids: &BTreeMap<&str, ClubId>,
    confederacao: Confederation,
    (de, ate): (u16, u16),
    temporada: u16,
) -> Vec<&'a str> {
    let coeficientes = coeficiente_de_ligas(world, calendario, ids, confederacao, temporada);
    let mut tabelas: Vec<_> = calendario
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
                // o coeficiente; empate, a forca media do topo
                Reverse((
                    coeficientes.get(id).copied().unwrap_or(0),
                    topo.iter().sum::<i64>() / n,
                )),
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
        let ordem =
            classificados_por_coeficiente(&w, &cal, &ids, Confederation::Uefa, (1, 1), 2027);
        assert_eq!(ordem, ["forte", "fraco"]);
        // a ordem dos `id`s, a de antes
        assert_eq!(
            cal.classificados_de(Confederation::Uefa, 1, 1),
            ["fraco", "forte"]
        );
        Ok(())
    }

    use super::super::season_rollover::tests::{chave, def, liga, mundo};
    use crate::{ClubStats, CompetitionSummary, HistoricoAnterior, SeasonSummary, TituloAnterior};
    use uaifoot_rules::{EntrySource, StageDef};

    type R = Result<(), Box<dyn std::error::Error>>;

    /// Uma continental da Uefa (`CompetitionId(0)`) e duas ligas: "a" com
    /// `c0` e `c1`, "b" com `c2` e `c3`, todos com o mesmo elenco (a mesma
    /// forca): sem historico, a ordem e a do `id`.
    fn cenario() -> Result<World, Box<dyn std::error::Error>> {
        let vagas = EntrySource::ConfederationQualifiers {
            confederacao: Confederation::Uefa,
            from_pos: 1,
            to_pos: 1,
            from_rank: 1,
            count: 2,
        };
        let copa = def("copa", 0, 0, vec![StageDef::Knockout(chave(vagas))]);
        let mut w = mundo(vec![copa])?;
        let tabela = |clubes: [&str; 2]| TabelaContinental {
            confederacao: Confederation::Uefa,
            clubes: clubes.map(str::to_owned).to_vec(),
        };
        w.calendario.tabelas_continentais = BTreeMap::from([
            ("a".to_owned(), tabela(["c0", "c1"])),
            ("b".to_owned(), tabela(["c2", "c3"])),
        ]);
        Ok(w)
    }

    /// Os primeiros de cada liga, na ordem do coeficiente antes da `temporada`.
    fn primeiros(w: &World, temporada: u16) -> Vec<String> {
        let ids: BTreeMap<&str, ClubId> = (0..4u32)
            .map(|n| (["c0", "c1", "c2", "c3"][n as usize], ClubId(n)))
            .collect();
        let cal = &w.calendario;
        classificados_por_coeficiente(w, cal, &ids, Confederation::Uefa, (1, 1), temporada)
            .into_iter()
            .map(str::to_owned)
            .collect()
    }

    /// A copa de `ano` com `c2` campeao (3 vitorias) e `c0` com 3 derrotas.
    fn arquivar_copa(w: &mut World, ano: u16) {
        let jogos = |vitorias, derrotas| ClubStats {
            jogos: 3,
            vitorias,
            derrotas,
            ..ClubStats::default()
        };
        let copa = CompetitionSummary {
            campeao: Some(ClubId(2)),
            clubes: BTreeMap::from([(ClubId(2), jogos(3, 0)), (ClubId(0), jogos(0, 3))]),
            ..CompetitionSummary::default()
        };
        w.historico.archived_seasons.insert(
            ano,
            SeasonSummary {
                year: ano,
                competitions: BTreeMap::from([(CompetitionId(0), copa)]),
            },
        );
    }

    /// Frente CT: sem historico (o comeco do jogo), a forca e depois o `id`.
    #[test]
    fn sem_historico_vale_a_forca_e_o_id() -> R {
        let w = cenario()?;
        assert_eq!(primeiros(&w, 2027), ["c0", "c2"]);
        Ok(())
    }

    /// Frente CT: a campanha e o titulo continental guardados no save passam a
    /// liga do campeao a frente, contra a ordem do `id`.
    #[test]
    fn a_campanha_guardada_no_save_ordena_as_ligas() -> R {
        let mut w = cenario()?;
        arquivar_copa(&mut w, 2026);
        assert_eq!(primeiros(&w, 2027), ["c2", "c0"]);
        // "b": (3 vitorias x 2 + titulo 8) / 1 clube; "a": 0 / 1 clube
        let coef = coeficiente_de_ligas(
            &w,
            &w.calendario,
            &BTreeMap::from([("c0", ClubId(0)), ("c2", ClubId(2))]),
            Confederation::Uefa,
            2027,
        );
        assert_eq!(coef.get("b"), Some(&14_000));
        assert_eq!(coef.get("a"), Some(&0));
        Ok(())
    }

    /// Frente SB: `c2` ganhou a copa de 2026 jogando a liga "a" e hoje esta
    /// na "b": a campanha fica com a "a", a liga daquela temporada.
    #[test]
    fn a_campanha_conta_para_a_liga_daquela_temporada() -> R {
        let mut w = cenario()?;
        arquivar_copa(&mut w, 2026);
        let liga_a = def("a", 0, 2, vec![StageDef::League(liga(2))]);
        w.competicoes.insert(
            CompetitionId(1),
            crate::Competition {
                origem: None,
                def: liga_a,
            },
        )?;
        let liga_2026 = CompetitionSummary {
            clubes: BTreeMap::from([
                (ClubId(0), ClubStats::default()),
                (ClubId(2), ClubStats::default()),
            ]),
            ..CompetitionSummary::default()
        };
        w.historico
            .archived_seasons
            .get_mut(&2026)
            .ok_or("sem 2026")?
            .competitions
            .insert(CompetitionId(1), liga_2026);
        let coef = coeficiente_de_ligas(
            &w,
            &w.calendario,
            &BTreeMap::from([("c0", ClubId(0)), ("c2", ClubId(2))]),
            Confederation::Uefa,
            2027,
        );
        // "a": (14 de `c2` + 0 de `c0`) / 2 clubes; "b" sem campanha
        assert_eq!(coef.get("a"), Some(&7_000));
        assert_eq!(coef.get("b"), None);
        assert_eq!(primeiros(&w, 2027), ["c0", "c2"]);
        Ok(())
    }

    /// Frente CT: fora da janela de [`JANELA_COEFICIENTE`] temporadas, a
    /// campanha nao conta mais.
    #[test]
    fn a_campanha_sai_da_janela() -> R {
        let mut w = cenario()?;
        arquivar_copa(&mut w, 2026);
        assert_eq!(primeiros(&w, 2026 + JANELA_COEFICIENTE), ["c2", "c0"]);
        assert_eq!(primeiros(&w, 2027 + JANELA_COEFICIENTE), ["c0", "c2"]);
        Ok(())
    }

    /// Frente CT: no comeco do jogo, o titulo continental do pack
    /// ([`HistoricoAnterior`]) ja conta.
    #[test]
    fn o_titulo_anterior_do_pack_conta() -> R {
        let mut w = cenario()?;
        w.historico.anteriores.insert(
            ClubId(3),
            HistoricoAnterior {
                fundacao: None,
                titulos: vec![
                    TituloAnterior {
                        temporada: 2025,
                        competicao: "copa".to_owned(),
                    },
                    // um titulo que nao e internacional nao conta
                    TituloAnterior {
                        temporada: 2025,
                        competicao: "estadual".to_owned(),
                    },
                ],
            },
        );
        assert_eq!(primeiros(&w, 2027), ["c2", "c0"]);
        assert_eq!(
            coeficiente_de_clubes(&w, 2027),
            [(ClubId(3), PONTOS_TITULO)]
        );
        Ok(())
    }

    /// Frente CT: o ranking de clubes soma a janela, do maior para o menor, e
    /// so com quem pontuou.
    #[test]
    fn ranking_de_clubes_soma_a_janela() -> R {
        let mut w = cenario()?;
        arquivar_copa(&mut w, 2025);
        arquivar_copa(&mut w, 2026);
        assert_eq!(coeficiente_de_clubes(&w, 2027), [(ClubId(2), 28)]);
        Ok(())
    }
}
