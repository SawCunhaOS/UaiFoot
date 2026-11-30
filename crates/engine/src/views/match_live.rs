//! Projecao pos-jogo de notas em meias estrelas e extrato detalhado de itens.
//! A conversao para exibicao (`f32`) acontece somente aqui na camada de View (AD-3).

use uaifoot_core::{
    ClubId, CoreError, MatchId, PlayerId, PlayerMatchRating, RatingBreakdownItem, RatingItemKind,
    World,
};

use crate::EngineError;

/// Linha do extrato de nota de um atleta, com pontos inteiros e de exibicao.
#[derive(Clone, Debug, PartialEq)]
pub struct RatingItemView {
    pub kind: RatingItemKind,
    pub count: u8,
    /// Pontos em centesimos inteiros, exatamente como calculados no core.
    pub points_centesimos: i16,
    /// Pontos convertidos para exibicao (ex.: `+1.5`, `-0.5`, `+0.1`).
    pub points: f32,
}

/// Nota pos-jogo de um atleta com seu extrato item a item.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerRatingView {
    pub player_id: PlayerId,
    pub nome: String,
    /// `None` => `"s/n"`; `Some(1..=20)` => meias estrelas.
    pub half_stars: Option<u8>,
    /// `None` => `"s/n"`; `Some(0.5..=10.0)` em passos de `0.5`.
    pub stars: Option<f32>,
    pub items: Vec<RatingItemView>,
    pub is_man_of_the_match: bool,
}

/// Extrato completo das notas de uma partida encerrada.
#[derive(Clone, Debug, PartialEq)]
pub struct MatchRatingsView {
    pub partida: MatchId,
    pub mandante: ClubId,
    pub visitante: ClubId,
    pub craque: Option<PlayerId>,
    pub notas: Vec<PlayerRatingView>,
}

/// Projeta as notas gravadas em uma partida encerrada do [`World`].
/// Recusa com [`CoreError::MatchNotFinished`] se a partida ainda nao terminou.
pub fn match_ratings_view(
    world: &World,
    partida: MatchId,
) -> Result<MatchRatingsView, EngineError> {
    let fixture = world.partidas.get(partida)?;
    if fixture.resultado.is_none() {
        return Err(CoreError::MatchNotFinished.into());
    }
    project_match_ratings(
        world,
        partida,
        fixture.mandante,
        fixture.visitante,
        &fixture.notas,
    )
}

/// Projeta uma lista de [`PlayerMatchRating`] (por exemplo de uma partida avulsa)
/// para exibicao na UI ou CLI.
pub fn project_match_ratings(
    world: &World,
    partida: MatchId,
    mandante: ClubId,
    visitante: ClubId,
    ratings: &[PlayerMatchRating],
) -> Result<MatchRatingsView, EngineError> {
    let mut craque = None;
    let mut notas = Vec::with_capacity(ratings.len());
    for rating in ratings {
        if rating.is_man_of_the_match {
            craque = Some(rating.player_id);
        }
        let player = world.jogadores.get(rating.player_id)?;
        let nome = world.nomes.get(player.nome)?.to_owned();
        notas.push(PlayerRatingView {
            player_id: rating.player_id,
            nome,
            half_stars: rating.half_stars,
            stars: rating.half_stars.map(|h| f32::from(h) * 0.5),
            items: rating.items.iter().copied().map(item_view).collect(),
            is_man_of_the_match: rating.is_man_of_the_match,
        });
    }
    Ok(MatchRatingsView {
        partida,
        mandante,
        visitante,
        craque,
        notas,
    })
}

fn item_view(item: RatingBreakdownItem) -> RatingItemView {
    RatingItemView {
        kind: item.kind,
        count: item.count,
        points_centesimos: item.points,
        points: f32::from(item.points) / 100.0,
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use uaifoot_core::{CoreError, MatchId, PlayerId, TiebreakMode};

    use super::*;
    use crate::tests::sample_game;
    use crate::{EngineError, player_view};

    type TestResult = Result<(), Box<dyn Error>>;

    #[test]
    fn match_ratings_view_refuses_unfinished_and_projects_finished_match() -> TestResult {
        let session = sample_game()?;
        let world = &session.sim_state().world;

        // Partida marcada ainda nao foi jogada
        assert!(matches!(
            match_ratings_view(world, MatchId(0)),
            Err(EngineError::Core(CoreError::MatchNotFinished))
        ));

        // Avanca ate uma partida encerrada no calendario e projeta via `match_ratings_view`
        let mut live = sample_game()?;
        let target_date = live.sim_state().world.partidas.get(MatchId(0))?.data;
        while live.sim_state().world.data <= target_date {
            live.advance()?;
        }
        let finished_view = match_ratings_view(&live.sim_state().world, MatchId(0))?;
        assert_eq!(finished_view.partida, MatchId(0));
        assert!(finished_view.craque.is_some());
        assert!(!finished_view.notas.is_empty());

        // Partida avulsa entrega notas e extrato projetaveis
        let report = session.simulate_match(
            "jatoba-rubro",
            "atletico-brumavento",
            "padrao",
            TiebreakMode::None,
        )?;
        assert!(!report.notas.is_empty());
        let view = project_match_ratings(
            world,
            report.partida,
            report.mandante,
            report.visitante,
            &report.notas,
        )?;
        assert!(view.craque.is_some());
        assert_eq!(view.notas.len(), report.notas.len());
        for entry in &view.notas {
            if let Some(hs) = entry.half_stars {
                assert!((1..=20).contains(&hs));
                assert_eq!(entry.stars, Some(f32::from(hs) * 0.5));
                assert!(!entry.items.is_empty());
            } else {
                assert_eq!(entry.stars, None);
                assert!(entry.items.is_empty());
            }
        }
        Ok(())
    }

    #[test]
    fn player_view_hides_season_average_under_ten_games_and_shows_at_ten() -> TestResult {
        let session = sample_game()?;
        let mut world = session.sim_state().world.clone();
        let id = PlayerId(0);

        for _ in 0..8 {
            world
                .jogadores
                .get_mut(id)?
                .notas_temporada
                .registrar(Some(16));
        }
        world
            .jogadores
            .get_mut(id)?
            .notas_temporada
            .registrar(Some(15)); // 7.5
        world.jogadores.get_mut(id)?.notas_temporada.registrar(None); // "s/n"
        let before = player_view(&world, id)?;
        assert_eq!(before.jogos_avaliados, 9);
        assert_eq!(before.media_temporada, None);
        assert_eq!(before.historico_notas.last(), Some(&None));
        assert_eq!(
            before.historico_notas[before.historico_notas.len() - 2],
            Some(7.5)
        );

        world
            .jogadores
            .get_mut(id)?
            .notas_temporada
            .registrar(Some(14));
        let at_ten = player_view(&world, id)?;
        assert_eq!(at_ten.jogos_avaliados, 10);
        // (8*16 + 15 + 14) * 50 / 10 = 157 * 50 / 10 = 785 -> 7.85
        assert_eq!(at_ten.media_temporada, Some(7.85));
        assert_eq!(at_ten.historico_notas.last(), Some(&Some(7.0)));
        Ok(())
    }
}
