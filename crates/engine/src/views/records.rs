//! Recordes historicos do clube e da competicao (FR-46): o `World.recordes`
//! mais os titulos e artilharias do arquivo de temporadas.

use std::collections::BTreeMap;

use uaifoot_core::{ClubId, CompetitionId, Placar, SeasonSummary, World};

use crate::dto::format_date;
use crate::views::competitions::nome_clube;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ClubRecordsView {
    /// `"Fulano 7 x 0 Beltrano · AAAA-MM-DD"`.
    pub biggest_win: Option<String>,
    /// Nome e gols pelo clube.
    pub top_scorer: Option<(String, u32)>,
    pub unbeaten_run: u16,
    pub titles: u16,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CompetitionRecordsView {
    pub biggest_win: Option<String>,
    /// O clube com mais titulos e quantos.
    pub most_titles: Option<(String, u16)>,
    /// O artilheiro de uma so temporada com mais gols: nome, gols e ano.
    pub best_season_scorer: Option<(String, u32, u16)>,
}

fn placar(world: &World, p: &Placar) -> String {
    format!(
        "{} {} x {} {} · {}",
        nome_clube(world, p.mandante),
        p.gols_mandante,
        p.gols_visitante,
        nome_clube(world, p.visitante),
        format_date(p.data)
    )
}

fn nome_jogador(world: &World, id: uaifoot_core::PlayerId) -> String {
    world
        .jogadores
        .get(id)
        .ok()
        .and_then(|p| world.nomes.get(p.nome).ok())
        .unwrap_or_default()
        .to_owned()
}

/// Os resumos de todas as temporadas encerradas, completas ou compactadas.
fn arquivadas(world: &World) -> impl Iterator<Item = &SeasonSummary> {
    let h = &world.historico;
    h.recent_seasons
        .values()
        .map(|s| &s.summary)
        .chain(h.archived_seasons.values())
}

/// [`arquivadas`] e, da temporada em curso, as competicoes que ja acabaram
/// (frente C1): o titulo conta no dia em que a competicao termina. Uma
/// competicao esta num lugar so (o arquivo a tira de `decidido`).
fn temporadas(world: &World) -> impl Iterator<Item = &SeasonSummary> {
    arquivadas(world).chain(world.historico.decidido.encerradas.values())
}

pub fn club_records_view(world: &World, clube: ClubId) -> ClubRecordsView {
    // K7: os titulos de antes do save contam junto
    let anteriores = world
        .historico
        .anteriores
        .get(&clube)
        .map_or(0, |h| h.titulos.len());
    let titles = temporadas(world)
        .flat_map(|s| s.competitions.values())
        .filter(|c| c.campeao == Some(clube))
        .count()
        + anteriores;
    let Some(r) = world.recordes.clubes.get(&clube) else {
        return ClubRecordsView {
            titles: u16::try_from(titles).unwrap_or(u16::MAX),
            ..ClubRecordsView::default()
        };
    };
    ClubRecordsView {
        biggest_win: r.maior_goleada.as_ref().map(|p| placar(world, p)),
        top_scorer: r.artilheiro.map(|(j, g)| (nome_jogador(world, j), g)),
        unbeaten_run: r.maior_invencibilidade(),
        titles: u16::try_from(titles).unwrap_or(u16::MAX),
    }
}

pub fn competition_records_view(world: &World, comp: CompetitionId) -> CompetitionRecordsView {
    let mut titulos: BTreeMap<ClubId, u16> = BTreeMap::new();
    let mut artilheiro: Option<(uaifoot_core::PlayerId, u32, u16)> = None;
    for s in temporadas(world) {
        let Some(c) = s.competitions.get(&comp) else {
            continue;
        };
        if let Some(campeao) = c.campeao {
            *titulos.entry(campeao).or_default() += 1;
        }
        if let Some(a) = c.artilharia.first()
            && artilheiro.is_none_or(|(_, g, _)| a.gols > g)
        {
            artilheiro = Some((a.jogador, a.gols, s.year));
        }
    }
    // mais titulos; no empate, o de menor id
    let most_titles = titulos
        .into_iter()
        .max_by_key(|&(c, n)| (n, std::cmp::Reverse(c)))
        .map(|(c, n)| (nome_clube(world, c), n));
    CompetitionRecordsView {
        biggest_win: world
            .recordes
            .competicoes
            .get(&comp)
            .and_then(|r| r.maior_goleada.as_ref())
            .map(|p| placar(world, p)),
        most_titles,
        best_season_scorer: artilheiro.map(|(j, g, ano)| (nome_jogador(world, j), g, ano)),
    }
}

/// V10: uma conquista (ou um vice) na linha do tempo da sala de trofeus.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TrophyKind {
    Champion,
    RunnerUp,
}

/// V10: uma linha da linha do tempo, da mais recente para a mais antiga.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrophyTimelineView {
    pub year: u16,
    pub competition: String,
    pub kind: TrophyKind,
    /// Vem do pack (K7), de antes do inicio do save.
    pub before_save: bool,
}

/// V10: a estante de uma competicao.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrophyShelfView {
    pub competition: String,
    /// `None` num torneio que o pack so nomeia (extinto).
    pub competition_id: Option<CompetitionId>,
    /// Do mais recente ao mais antigo.
    pub years: Vec<u16>,
}

/// V10 (tela 45): a sala de trofeus do clube.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClubTrophyRoomView {
    pub club: ClubId,
    pub name: String,
    /// Ano de fundacao (K7).
    pub founded: Option<u16>,
    pub titles: u16,
    /// Vices so desde o inicio do save: o pack nao os conta.
    pub runners_up: u16,
    /// O ano e a competicao do titulo mais recente.
    pub last_title: Option<(u16, String)>,
    /// Da competicao mais ganha para a menos; no empate, pelo nome.
    pub shelves: Vec<TrophyShelfView>,
    pub timeline: Vec<TrophyTimelineView>,
}

/// O `CompetitionId` (e o nome) de um `id` de competicao do pack, ou do id
/// logico da serie; `None` se o pack nao a tem.
fn competicao_do_pack(world: &World, id: &str) -> Option<(CompetitionId, String)> {
    world
        .competicoes
        .iter()
        .find(|(_, c)| c.def.id == id || c.def.serie_id() == id)
        .map(|(k, c)| (k, c.def.nome.clone()))
}

fn nome_competicao(world: &World, c: CompetitionId) -> String {
    world
        .competicoes
        .get(c)
        .map(|k| k.def.nome.clone())
        .unwrap_or_default()
}

/// V10: a sala de trofeus do clube: os titulos do pack (antes do save) e os
/// do arquivo de temporadas, com os vices. As estantes juntam as definicoes
/// da mesma competicao pelo nome.
pub fn club_trophy_room_view(world: &World, clube: ClubId) -> ClubTrophyRoomView {
    let mut timeline: Vec<TrophyTimelineView> = Vec::new();
    let mut ids: BTreeMap<String, CompetitionId> = BTreeMap::new();
    let anteriores = world.historico.anteriores.get(&clube);
    for t in anteriores.iter().flat_map(|h| &h.titulos) {
        let competition = match competicao_do_pack(world, &t.competicao) {
            Some((id, nome)) => {
                ids.insert(nome.clone(), id);
                nome
            }
            None => t.competicao.clone(),
        };
        timeline.push(TrophyTimelineView {
            year: t.temporada,
            competition,
            kind: TrophyKind::Champion,
            before_save: true,
        });
    }
    for s in temporadas(world) {
        for (&id, c) in &s.competitions {
            let kind = if c.campeao == Some(clube) {
                TrophyKind::Champion
            } else if c.campeao.is_some() && c.classificacao.get(1) == Some(&clube) {
                TrophyKind::RunnerUp
            } else {
                continue;
            };
            let competition = nome_competicao(world, id);
            ids.insert(competition.clone(), id);
            timeline.push(TrophyTimelineView {
                year: s.year,
                competition,
                kind,
                before_save: false,
            });
        }
    }
    timeline.sort_by(|a, b| (b.year, &a.competition).cmp(&(a.year, &b.competition)));
    let campeao = |t: &&TrophyTimelineView| t.kind == TrophyKind::Champion;
    let mut estantes: BTreeMap<&str, Vec<u16>> = BTreeMap::new();
    for t in timeline.iter().filter(campeao) {
        estantes.entry(&t.competition).or_default().push(t.year);
    }
    let mut shelves: Vec<TrophyShelfView> = estantes
        .into_iter()
        .map(|(nome, years)| TrophyShelfView {
            competition: nome.to_owned(),
            competition_id: ids.get(nome).copied(),
            years,
        })
        .collect();
    shelves.sort_by(|a, b| (b.years.len(), &a.competition).cmp(&(a.years.len(), &b.competition)));
    let contar = |k: TrophyKind| {
        u16::try_from(timeline.iter().filter(|t| t.kind == k).count()).unwrap_or(u16::MAX)
    };
    ClubTrophyRoomView {
        club: clube,
        name: nome_clube(world, clube),
        founded: anteriores.and_then(|h| h.fundacao),
        titles: contar(TrophyKind::Champion),
        runners_up: contar(TrophyKind::RunnerUp),
        last_title: timeline
            .iter()
            .find(campeao)
            .map(|t| (t.year, t.competition.clone())),
        shelves,
        timeline,
    }
}

/// V10: os titulos do tecnico num clube.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoachClubTitlesView {
    pub club: ClubId,
    pub name: String,
    /// Primeiro e ultimo ano de contrato; `None` no fim = ainda la.
    pub from: Option<u16>,
    pub to: Option<u16>,
    /// `(ano, competicao)`, do mais recente.
    pub titles: Vec<(u16, String)>,
}

/// V10 (tela 46): a sala de trofeus do tecnico, do usuario ou da IA.
#[derive(Clone, Debug, PartialEq)]
pub struct CoachTrophyRoomView {
    pub coach: uaifoot_core::CoachId,
    pub titles: u16,
    pub promotions: u16,
    /// Os clubes com titulo primeiro (mais titulos antes), depois os sem
    /// titulo, pelo inicio do vinculo mais recente.
    pub clubs: Vec<CoachClubTitlesView>,
    /// Os premios individuais, do mais recente.
    pub awards: Vec<crate::views::career::PremioView>,
}

/// V10: a sala de trofeus do tecnico: os titulos de
/// [`DesempenhoTemporada::conquistas`](uaifoot_core::DesempenhoTemporada)
/// (K6) por clube, os clubes dos contratos e os premios.
pub fn coach_trophy_room_view(
    world: &World,
    coach: uaifoot_core::CoachId,
) -> Result<CoachTrophyRoomView, crate::EngineError> {
    use uaifoot_core::EmployerKind;
    let t = world.tecnicos.get(coach)?;
    let mut clubes: BTreeMap<ClubId, CoachClubTitlesView> = BTreeMap::new();
    let entrada = |k: ClubId| CoachClubTitlesView {
        club: k,
        name: nome_clube(world, k),
        from: None,
        to: None,
        titles: Vec::new(),
    };
    // (primeiro ano, ultimo ano, ainda vigente) por clube
    let mut vinculos: BTreeMap<ClubId, (u16, u16, bool)> = BTreeMap::new();
    for (_, c) in world.contratos.iter().filter(|(_, c)| c.coach_id == coach) {
        let EmployerKind::Clube(k) = c.employer else {
            continue;
        };
        let de = u16::try_from(c.start_date.year()).unwrap_or(0);
        let ate = u16::try_from(c.end_date.year()).unwrap_or(0);
        let v = vinculos.entry(k).or_insert((de, ate, false));
        *v = (v.0.min(de), v.1.max(ate), v.2 || c.ativo(world.data));
    }
    for (k, (de, ate, vigente)) in vinculos {
        let v = clubes.entry(k).or_insert_with(|| entrada(k));
        v.from = Some(de);
        v.to = (!vigente).then_some(ate);
    }
    let mut titulos = 0u16;
    for d in &t.ranking.historico {
        for c in &d.conquistas {
            titulos = titulos.saturating_add(1);
            clubes
                .entry(c.clube)
                .or_insert_with(|| entrada(c.clube))
                .titles
                .push((d.temporada, nome_competicao(world, c.competicao)));
        }
    }
    let mut clubs: Vec<CoachClubTitlesView> = clubes.into_values().collect();
    for c in &mut clubs {
        c.titles.sort_by(|a, b| (b.0, &a.1).cmp(&(a.0, &b.1)));
    }
    clubs.sort_by_key(|c| {
        (
            std::cmp::Reverse(c.titles.len()),
            std::cmp::Reverse(c.from),
            c.club,
        )
    });
    Ok(CoachTrophyRoomView {
        coach,
        titles: titulos,
        promotions: t.ranking.historico.iter().map(|d| d.acessos).sum(),
        clubs,
        awards: crate::views::career::premios_view(
            world,
            &crate::views::career::FiltroPremios {
                quem: Some(uaifoot_core::Premiado::Tecnico(coach)),
                temporada: None,
                escopo: crate::views::career::EscopoPremios::Todos,
            },
        ),
    })
}

/// Frente C1 (item 4): o cartao de uma competicao que acabou, mostrado na hora,
/// antes do avanco seguir.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompetitionEndView {
    pub competition: CompetitionId,
    pub name: String,
    pub season: u16,
    pub champion: (ClubId, String),
    pub runner_up: Option<(ClubId, String)>,
    /// Jogador, clube e gols.
    pub top_scorer: Option<(String, String, u32)>,
    /// O melhor tecnico ([`uaifoot_core::melhor_tecnico`]) e o clube dele.
    pub best_coach: Option<(uaifoot_core::CoachId, String, String)>,
    /// O tecnico do campeao no dia.
    pub champion_coach: Option<(uaifoot_core::CoachId, String)>,
    /// O clube do usuario disputou: o cartao para o avanco.
    pub mine: bool,
    pub user_champion: bool,
}

fn nome_tecnico(world: &World, k: uaifoot_core::CoachId) -> String {
    world
        .tecnicos
        .get(k)
        .ok()
        .and_then(|t| world.nomes.get(t.nome).ok())
        .unwrap_or_default()
        .to_owned()
}

/// O resumo da competicao na temporada: o da temporada em curso (C1) ou o do
/// arquivo.
pub(crate) fn resumo_de(
    world: &World,
    temporada: u16,
    comp: CompetitionId,
) -> Option<&uaifoot_core::CompetitionSummary> {
    let h = &world.historico;
    h.decidido
        .encerradas
        .get(&temporada)
        .or_else(|| h.recent_seasons.get(&temporada).map(|s| &s.summary))
        .or_else(|| h.archived_seasons.get(&temporada))
        .and_then(|s| s.competitions.get(&comp))
}

/// Frente C1: as competicoes que acabaram em `data`, pelos eventos do dia (o
/// da virada vai para `eventos_anterior`).
pub fn competition_ends_view(world: &World, data: uaifoot_core::Date) -> Vec<CompetitionEndView> {
    let meu = uaifoot_core::gestao::clube_do_usuario(world);
    world
        .eventos_anterior
        .iter()
        .chain(&world.eventos)
        .filter(|e| e.date == data)
        .filter_map(|e| {
            let uaifoot_core::GameEventKind::CompeticaoEncerrada {
                competicao,
                temporada,
                campeao,
                vice,
                artilheiro,
                gols,
                melhor_tecnico,
            } = e.kind
            else {
                return None;
            };
            let resumo = resumo_de(world, temporada, competicao);
            let com_nome = |k: ClubId| (k, nome_clube(world, k));
            let clube_do_artilheiro = resumo
                .and_then(|r| r.artilharia.first())
                .map(|a| nome_clube(world, a.clube))
                .unwrap_or_default();
            let clube_do_tecnico = |k| {
                world
                    .clubes
                    .iter()
                    .find(|(_, c)| c.tecnico == k && c.selecao.is_none())
                    .map(|(id, _)| nome_clube(world, id))
                    .unwrap_or_default()
            };
            let tecnico_campeao = world
                .clubes
                .get(campeao)
                .ok()
                .map(|c| c.tecnico)
                .filter(|&k| world.tecnicos.get(k).is_ok());
            Some(CompetitionEndView {
                competition: competicao,
                name: nome_competicao(world, competicao),
                season: temporada,
                champion: com_nome(campeao),
                runner_up: vice.map(com_nome),
                top_scorer: artilheiro.map(|j| (nome_jogador(world, j), clube_do_artilheiro, gols)),
                best_coach: melhor_tecnico
                    .map(|k| (k, nome_tecnico(world, k), clube_do_tecnico(k))),
                champion_coach: tecnico_campeao.map(|k| (k, nome_tecnico(world, k))),
                mine: meu.is_some_and(|k| resumo.is_some_and(|r| r.clubes.contains_key(&k))),
                user_champion: meu == Some(campeao),
            })
        })
        .collect()
}

/// V10 (tela 31): uma temporada no historico da ficha do clube: a colocacao
/// na competicao de melhor divisao em que ele terminou classificado.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClubSeasonView {
    pub year: u16,
    pub competition: String,
    /// `1`-based.
    pub position: u16,
}

/// V10: o historico por ano do clube, do mais recente, so desde o inicio do
/// save (o pack nao traz colocacoes).
pub fn club_seasons_view(world: &World, clube: ClubId) -> Vec<ClubSeasonView> {
    let ofertas = world.regras_carreira().ok().map(|r| &r.ofertas);
    let divisao = |id: CompetitionId| {
        let def = &world.competicoes.get(id).ok()?.def;
        let r = ofertas?;
        uaifoot_core::career::offers::divisao_da_competicao(def, r)
            .or_else(|| def.estado.as_ref().map(|_| r.divisao_estadual))
    };
    // so as temporadas inteiras: a em curso ainda nao tem a colocacao final
    let mut out: Vec<ClubSeasonView> = arquivadas(world)
        .filter_map(|s| {
            let (id, pos) = s
                .competitions
                .iter()
                .filter_map(|(&id, c)| {
                    let pos = c.classificacao.iter().position(|&k| k == clube)?;
                    Some((id, pos))
                })
                // melhor divisao; sem divisao (copas) por ultimo
                .min_by_key(|&(id, _)| (divisao(id).unwrap_or(u8::MAX), id))?;
            Some(ClubSeasonView {
                year: s.year,
                competition: nome_competicao(world, id),
                position: u16::try_from(pos + 1).unwrap_or(u16::MAX),
            })
        })
        .collect();
    out.sort_by_key(|s| std::cmp::Reverse(s.year));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use uaifoot_core::{CompetitionSummary, HistoricoAnterior, TituloAnterior, TituloTecnico};

    /// O mundo de exemplo com 2026 encerrada (clube 0 campeao, 1 vice) e o
    /// historico do pack do clube 0.
    fn mundo() -> Result<World, Box<dyn std::error::Error>> {
        let mut w = crate::tests::sample_game()?.sim_state().world.clone();
        let (comp, def) = w.competicoes.iter().next().ok_or("sem competicao")?;
        let pack_id = def.def.id.clone();
        w.historico.archived_seasons.insert(
            2026,
            SeasonSummary {
                year: 2026,
                competitions: [(
                    comp,
                    CompetitionSummary {
                        campeao: Some(ClubId(1)),
                        classificacao: vec![ClubId(1), ClubId(0), ClubId(2)],
                        ..Default::default()
                    },
                )]
                .into(),
            },
        );
        w.historico.archived_seasons.insert(
            2025,
            SeasonSummary {
                year: 2025,
                competitions: [(
                    comp,
                    CompetitionSummary {
                        campeao: Some(ClubId(0)),
                        classificacao: vec![ClubId(0), ClubId(1)],
                        ..Default::default()
                    },
                )]
                .into(),
            },
        );
        w.historico.anteriores.insert(
            ClubId(0),
            HistoricoAnterior {
                fundacao: Some(1921),
                titulos: vec![
                    TituloAnterior {
                        temporada: 1999,
                        competicao: pack_id,
                    },
                    TituloAnterior {
                        temporada: 1998,
                        competicao: "Taça Antiga".to_owned(),
                    },
                ],
            },
        );
        Ok(w)
    }

    #[test]
    fn sala_do_clube_junta_o_pack_e_o_arquivo_com_vices() -> Result<(), Box<dyn std::error::Error>>
    {
        let w = mundo()?;
        let v = club_trophy_room_view(&w, ClubId(0));
        assert_eq!((v.founded, v.titles, v.runners_up), (Some(1921), 3, 1));
        let liga = nome_competicao(&w, CompetitionId(0));
        assert_eq!(v.last_title, Some((2025, liga.clone())));
        // a estante da liga junta o titulo do pack e o do save
        assert_eq!(v.shelves[0].competition, liga);
        assert_eq!(v.shelves[0].years, [2025, 1999]);
        assert_eq!(v.shelves[1].competition_id, None);
        let anos: Vec<(u16, TrophyKind)> = v.timeline.iter().map(|t| (t.year, t.kind)).collect();
        assert_eq!(
            anos,
            [
                (2026, TrophyKind::RunnerUp),
                (2025, TrophyKind::Champion),
                (1999, TrophyKind::Champion),
                (1998, TrophyKind::Champion),
            ]
        );
        assert_eq!(club_records_view(&w, ClubId(0)).titles, 3);
        Ok(())
    }

    #[test]
    fn historico_por_ano_da_a_colocacao_mais_recente_primeiro()
    -> Result<(), Box<dyn std::error::Error>> {
        let w = mundo()?;
        let h: Vec<(u16, u16)> = club_seasons_view(&w, ClubId(0))
            .iter()
            .map(|s| (s.year, s.position))
            .collect();
        assert_eq!(h, [(2026, 2), (2025, 1)]);
        Ok(())
    }

    #[test]
    fn sala_do_tecnico_agrupa_titulos_por_clube() -> Result<(), Box<dyn std::error::Error>> {
        let mut w = mundo()?;
        let coach = w.clubes.get(ClubId(0))?.tecnico;
        let r = &mut w.tecnicos.get_mut(coach)?.ranking;
        for (ano, clube) in [(2025, 0), (2026, 2)] {
            r.temporada_mut(ano).conquistas.push(TituloTecnico {
                competicao: CompetitionId(0),
                clube: ClubId(clube),
            });
        }
        let v = coach_trophy_room_view(&w, coach)?;
        assert_eq!(v.titles, 2);
        let por_clube: Vec<(ClubId, usize)> =
            v.clubs.iter().map(|c| (c.club, c.titles.len())).collect();
        assert!(por_clube.contains(&(ClubId(0), 1)) && por_clube.contains(&(ClubId(2), 1)));
        Ok(())
    }
}
