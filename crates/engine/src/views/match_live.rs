//! O dia de jogo: o pre-jogo e a projecao pos-jogo de notas em meias estrelas e
//! extrato detalhado de itens. A conversao para exibicao (`f32`) acontece
//! somente aqui na camada de View (AD-3).

use uaifoot_core::rules::{Position, RuleSet};
use uaifoot_core::tactics::posicao_na_grade;
use uaifoot_core::{
    ClubId, CoreError, DiaAberto, Escalacao, MatchId, PlayerId, PlayerMatchRating,
    RatingBreakdownItem, RatingItemKind, SimState, World, autoescalar, elegivel,
    forca_efetiva_posicao, numeracao_prevista,
};

use crate::dto::{
    ClubFormSummaryDto, FormOutcomeDto, FormResultDto, GridCellDto, PreMatchClubDto, PreMatchDto,
    PreMatchPlayerDto, TacticsPlayerDto, TacticsSlotDto, format_date,
};
use crate::views::competitions::nome_clube;
use crate::views::home::{club_dto, contrato_de_clube};
use crate::views::squad::posicao_principal;
use crate::views::tactics::{bloqueio, codigo, familiaridade_dto, percentual};
use crate::{EngineError, GameSession};

/// Jogos na sequencia recente.
const SEQUENCIA: usize = 5;

/// O lado do usuario no dia aberto: `0` mandante, `1` visitante.
fn lado_do_usuario(dia: &DiaAberto) -> Option<usize> {
    Some(dia.do_usuario()?.usuario.as_ref()?.lado)
}

/// A escalacao definida que impede o apito: a do clube do usuario com titular
/// que nao pode jogar, havendo gente apta para corrigi-la. Sem como corrigir (ou
/// numa selecao, que a tela de tatica nao edita), vale a troca automatica
/// (AD-16) e o jogo segue.
pub(crate) fn escalacao_bloqueada<'a>(
    world: &'a World,
    dia: &DiaAberto,
) -> Result<Option<&'a Escalacao>, EngineError> {
    let Some(clube) = lado_do_usuario(dia).and_then(|l| Some(dia.inscritos.get(l)?.clube)) else {
        return Ok(None);
    };
    if contrato_de_clube(world).map(|(c, _)| c) != Some(clube) {
        return Ok(None);
    }
    let Some(definida) = &world.clubes.get(clube)?.escalacao else {
        return Ok(None);
    };
    let mut impedido = false;
    for slot in &definida.starters {
        impedido |= !elegivel(world, clube, slot.jogador)?;
    }
    if !impedido {
        return Ok(None);
    }
    let regras = world.conjunto(&world.partidas.get(dia.partida)?.regras)?;
    let corrigivel = autoescalar(world, clube, regras, Some(&definida.formation))?
        .is_some_and(|(e, _)| e.starters.len() == usize::from(regras.leis.jogadores_em_campo));
    Ok(corrigivel.then_some(definida))
}

/// O confronto da partida aberta do usuario; `None` sem sessao ou sem dia de
/// jogo em curso. So le o estado.
pub fn pre_match_dto(session: Option<&GameSession>) -> Result<Option<PreMatchDto>, EngineError> {
    let Some(session) = session else {
        return Ok(None);
    };
    let Some(dia) = session.dia_aberto() else {
        return Ok(None);
    };
    let Some(lado) = lado_do_usuario(dia) else {
        return Ok(None);
    };
    let state = session.sim_state();
    let world = &state.world;
    let fixture = world.partidas.get(dia.partida)?;
    let regras = world.conjunto(&fixture.regras)?;
    let bloqueada = escalacao_bloqueada(world, dia)?;
    let [casa, fora] = &dia.inscritos;
    let clube = |l: usize| -> Result<PreMatchClubDto, EngineError> {
        let inscritos = if l == 0 { casa } else { fora };
        let usuario = l == lado;
        // barrado o apito, a tela mostra a definida, com quem esta impedido
        let escalacao = bloqueada.filter(|_| usuario).or(inscritos.tatica.as_ref());
        projetar_clube(state, inscritos.clube, usuario, regras, escalacao)
    };
    let competicao = fixture
        .fase
        .and_then(|fase| world.competicoes.get(fase.competicao).ok())
        .map(|c| c.def.nome.clone());
    let can_adjust =
        contrato_de_clube(world).map(|(c, _)| c) == dia.inscritos.get(lado).map(|l| l.clube);
    Ok(Some(PreMatchDto {
        match_id: dia.partida.0,
        date: format_date(fixture.data),
        competition_name: competicao.unwrap_or_default(),
        grid: regras
            .tatica
            .grade
            .iter()
            .map(|row| row.iter().map(|&p| codigo(p)).collect())
            .collect(),
        home: clube(0)?,
        away: clube(1)?,
        started: session.pre_jogo().is_none(),
        can_adjust,
        can_start: session.pre_jogo().is_some() && bloqueada.is_none(),
        lineup_block_reason: bloqueada.map(|_| "ineligibleStarter".to_owned()),
    }))
}

fn projetar_clube(
    state: &SimState,
    id: ClubId,
    usuario: bool,
    regras: &RuleSet,
    escalacao: Option<&Escalacao>,
) -> Result<PreMatchClubDto, EngineError> {
    let world = &state.world;
    let numeracao = numeracao_prevista(world, id)?;
    let mut slots: Vec<_> = escalacao.map_or_else(Vec::new, |e| e.starters.iter().collect());
    slots.sort_by_key(|s| s.celula.map(|c| (c.row, c.col)));
    let mut lineup = Vec::with_capacity(slots.len());
    let mut soma = 0u32;
    for slot in slots {
        let player = world.jogadores.get(slot.jogador)?;
        let na_grade: Option<Position> = posicao_na_grade(&regras.tatica, slot.celula);
        let posicao = na_grade.unwrap_or_else(|| posicao_principal(world, player));
        let forca = forca_efetiva_posicao(player, posicao, &world.regras_jogadores);
        soma += u32::from(forca);
        let familiaridade = player.familiaridade(posicao);
        let perda = world
            .regras_jogadores
            .perda_familiaridade_bps(familiaridade);
        lineup.push(PreMatchPlayerDto {
            overall: percentual(forca),
            player: TacticsPlayerDto {
                id: slot.jogador.0,
                name: world.nomes.get(player.nome)?.to_owned(),
                shirt_number: numeracao.get(&slot.jogador).copied(),
                pos: codigo(posicao_principal(world, player)),
                condition: player.estado.condicao,
                // do adversario so sai o provavel XI, nunca o departamento medico
                block: if usuario {
                    bloqueio(world, id, slot.jogador)?
                } else {
                    None
                },
                slot: na_grade.map(|p| TacticsSlotDto {
                    cell: slot.celula.map(|c| GridCellDto {
                        col: c.col,
                        row: c.row,
                    }),
                    pos: codigo(p),
                    familiarity: familiaridade_dto(familiaridade),
                    loss_percent: percentual(perda),
                }),
            },
        });
    }
    let n = u32::try_from(lineup.len().max(1)).unwrap_or(1);
    Ok(PreMatchClubDto {
        club: club_dto(state, id),
        is_user: usuario,
        formation_id: escalacao.map_or_else(String::new, |e| e.formation.0.clone()),
        average_strength: percentual(u16::try_from(soma / n).unwrap_or(u16::MAX)),
        form: sequencia(world, id),
        lineup,
    })
}

/// Os ultimos [`SEQUENCIA`] jogos do clube na temporada, do mais recente.
fn sequencia(world: &World, clube: ClubId) -> ClubFormSummaryDto {
    let mut jogos: Vec<_> = world
        .partidas
        .iter()
        .filter(|(_, f)| {
            f.data.year() == world.data.year()
                && f.data <= world.data
                && (f.mandante == clube || f.visitante == clube)
        })
        .filter_map(|(id, f)| Some((id, f, f.resultado?)))
        .collect();
    jogos.sort_by_key(|(id, f, _)| std::cmp::Reverse((f.data, id.0)));
    let results = jogos
        .into_iter()
        .take(SEQUENCIA)
        .map(|(id, f, r)| {
            let home = f.mandante == clube;
            let (goals_for, goals_against, adversario) = if home {
                (r.gols_mandante, r.gols_visitante, f.visitante)
            } else {
                (r.gols_visitante, r.gols_mandante, f.mandante)
            };
            FormResultDto {
                match_id: id.0,
                date: format_date(f.data),
                opponent: nome_clube(world, adversario),
                home,
                goals_for,
                goals_against,
                outcome: match goals_for.cmp(&goals_against) {
                    std::cmp::Ordering::Greater => FormOutcomeDto::Win,
                    std::cmp::Ordering::Equal => FormOutcomeDto::Draw,
                    std::cmp::Ordering::Less => FormOutcomeDto::Loss,
                },
            }
        })
        .collect();
    ClubFormSummaryDto { results }
}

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
