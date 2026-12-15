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
fn temporadas(world: &World) -> impl Iterator<Item = &SeasonSummary> {
    let h = &world.historico;
    h.recent_seasons
        .values()
        .map(|s| &s.summary)
        .chain(h.archived_seasons.values())
}

pub fn club_records_view(world: &World, clube: ClubId) -> ClubRecordsView {
    let titles = temporadas(world)
        .flat_map(|s| s.competitions.values())
        .filter(|c| c.campeao == Some(clube))
        .count();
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
