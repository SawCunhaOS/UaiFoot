//! Apuracao de notas pos-jogo em meias estrelas (`0,5..=10,0`), extrato item a
//! item e eleicao do craque do jogo. Tudo em centesimos inteiros (AD-3).

use std::cmp::Reverse;

use serde::{Deserialize, Serialize};
use uaifoot_rules::{Position, RatingTableDef};

use super::{Atuacao, MatchPhase, MatchResult, MatchState};
use crate::{ClubId, CoreError, Fixture, PlayerId, World};

/// Resultado coletivo do clube do atleta na partida.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TeamOutcome {
    Vitoria,
    Empate,
    Derrota,
}

/// Origem de cada linha do extrato de nota pos-jogo.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum RatingItemKind {
    Base,
    Gol,
    Assistencia,
    PenaltiSofrido,
    FinalizacaoNoAlvo,
    Desarme,
    Corte,
    PasseChave,
    Cruzamento,
    FaltaSofrida,
    DefesaGoleiro,
    GolSofridoGoleiro,
    GolSofridoDefensor,
    PenaltiPerdido,
    FaltaCometida,
    CartaoAmarelo,
    Expulsao,
    GolContra,
    Vitoria,
    Derrota,
    CondicaoBaixa,
}

/// Uma linha do extrato de pontuacao da nota, em centesimos inteiros.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RatingBreakdownItem {
    pub kind: RatingItemKind,
    /// Quantidade de ocorrencias do item.
    pub count: u8,
    /// Contribuicao total em centesimos (`150` = `+1,50`, `-50` = `-0,50`).
    pub points: i16,
}

/// Nota final de um atleta numa partida, com extrato e flag de craque.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PlayerMatchRating {
    pub player_id: PlayerId,
    /// `None` => `"s/n"`; `Some(1..=20)` => `0,5..=10,0` em meias estrelas.
    pub half_stars: Option<u8>,
    pub items: Vec<RatingBreakdownItem>,
    pub is_man_of_the_match: bool,
}

/// Posicoes defensivas que sofrem penalidade por gol sofrido em campo.
fn is_defender(pos: Position) -> bool {
    matches!(
        pos,
        Position::Zag | Position::Ld | Position::Le | Position::Ala
    )
}

/// Resultado do `clube` no placar final.
pub fn team_outcome(
    clube: ClubId,
    mandante: ClubId,
    visitante: ClubId,
    resultado: MatchResult,
) -> TeamOutcome {
    let (pro, contra) = if clube == mandante {
        (resultado.gols_mandante, resultado.gols_visitante)
    } else if clube == visitante {
        (resultado.gols_visitante, resultado.gols_mandante)
    } else {
        return TeamOutcome::Empate;
    };
    match pro.cmp(&contra) {
        std::cmp::Ordering::Greater => TeamOutcome::Vitoria,
        std::cmp::Ordering::Less => TeamOutcome::Derrota,
        std::cmp::Ordering::Equal => TeamOutcome::Empate,
    }
}

/// Calcula a nota de um unico atleta em meias estrelas e seu extrato item a item.
pub fn compute_player_rating(
    atuacao: &Atuacao,
    outcome: TeamOutcome,
    condicao_final: u8,
    table: &RatingTableDef,
) -> PlayerMatchRating {
    if atuacao.minutos < table.min_minutos_avaliacao && !atuacao.tem_lance() {
        return PlayerMatchRating {
            player_id: atuacao.jogador,
            half_stars: None,
            items: Vec::new(),
            is_man_of_the_match: false,
        };
    }

    let mut items = Vec::new();
    let passo = i32::from(table.passo_forca.max(1));
    let diff = i32::from(atuacao.forca) - i32::from(table.forca_referencia);
    let base_raw = i32::from(table.base) + (diff / passo) * i32::from(table.ajuste_por_passo_forca);
    let base_points = base_raw.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
    items.push(RatingBreakdownItem {
        kind: RatingItemKind::Base,
        count: 1,
        points: base_points,
    });

    let mut add = |kind: RatingItemKind, count: u8, unit: i16| {
        if count > 0 && unit != 0 {
            let total = i32::from(count)
                .saturating_mul(i32::from(unit))
                .clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
            items.push(RatingBreakdownItem {
                kind,
                count,
                points: total,
            });
        }
    };

    add(RatingItemKind::Gol, atuacao.gols, table.gol);
    add(
        RatingItemKind::Assistencia,
        atuacao.assistencias,
        table.assistencia,
    );
    add(
        RatingItemKind::PenaltiSofrido,
        atuacao.penaltis_sofridos,
        table.penalti_sofrido,
    );
    add(
        RatingItemKind::FinalizacaoNoAlvo,
        atuacao.finalizacoes_no_alvo,
        table.finalizacao_no_alvo,
    );
    add(RatingItemKind::Desarme, atuacao.desarmes, table.desarme);
    add(RatingItemKind::Corte, atuacao.cortes, table.corte);
    add(
        RatingItemKind::PasseChave,
        atuacao.passes_chave,
        table.passe_chave,
    );
    add(
        RatingItemKind::Cruzamento,
        atuacao.cruzamentos,
        table.cruzamento,
    );
    add(
        RatingItemKind::FaltaSofrida,
        atuacao.faltas_sofridas,
        table.falta_sofrida,
    );
    add(
        RatingItemKind::DefesaGoleiro,
        atuacao.defesas_goleiro,
        table.defesa_goleiro,
    );

    if atuacao.gols_sofridos > 0 {
        if atuacao.posicao == Position::Gol {
            add(
                RatingItemKind::GolSofridoGoleiro,
                atuacao.gols_sofridos,
                table.gol_sofrido_goleiro,
            );
        } else if is_defender(atuacao.posicao) {
            add(
                RatingItemKind::GolSofridoDefensor,
                atuacao.gols_sofridos,
                table.gol_sofrido_defensor,
            );
        }
    }

    add(
        RatingItemKind::PenaltiPerdido,
        atuacao.penaltis_perdidos,
        table.penalti_perdido,
    );
    add(
        RatingItemKind::FaltaCometida,
        atuacao.faltas_cometidas,
        table.falta_cometida,
    );
    add(
        RatingItemKind::CartaoAmarelo,
        atuacao.amarelos,
        table.cartao_amarelo,
    );
    if atuacao.vermelho {
        add(RatingItemKind::Expulsao, 1, table.expulsao);
    }
    add(
        RatingItemKind::GolContra,
        atuacao.gols_contra,
        table.gol_contra,
    );

    match outcome {
        TeamOutcome::Vitoria => add(RatingItemKind::Vitoria, 1, table.vitoria),
        TeamOutcome::Derrota => add(RatingItemKind::Derrota, 1, table.derrota),
        TeamOutcome::Empate => {}
    }

    if condicao_final < table.limiar_condicao_baixa {
        add(RatingItemKind::CondicaoBaixa, 1, table.condicao_baixa);
    }

    let soma: i32 = items.iter().map(|i| i32::from(i.points)).sum();
    let min_pts = i32::from(table.nota_minima).clamp(50, 1_000);
    let max_pts = i32::from(table.nota_maxima).clamp(min_pts, 1_000);
    let clamped = soma.clamp(min_pts, max_pts);
    // quantizacao ao multiplo de 50 (0,5 estrela) mais proximo, em 1..=20
    let half_stars = ((clamped + 25) / 50).clamp(1, 20) as u8;

    PlayerMatchRating {
        player_id: atuacao.jogador,
        half_stars: Some(half_stars),
        items,
        is_man_of_the_match: false,
    }
}

/// Marca o craque do jogo na lista de notas: maior nota vence; empate resolve
/// deterministicamente pelo menor [`PlayerId`].
pub fn assign_man_of_the_match(ratings: &mut [PlayerMatchRating]) -> Option<PlayerId> {
    for r in ratings.iter_mut() {
        r.is_man_of_the_match = false;
    }
    let best_idx = ratings
        .iter()
        .enumerate()
        .filter_map(|(idx, r)| r.half_stars.map(|hs| (idx, hs, r.player_id)))
        .max_by_key(|&(_, hs, id)| (hs, Reverse(id)))
        .map(|(idx, _, _)| idx)?;

    if let Some(best) = ratings.get_mut(best_idx) {
        best.is_man_of_the_match = true;
        return Some(best.player_id);
    }
    None
}

/// Apura as notas de um [`MatchState`] ja encerrado. Recusa antes do apito final
/// com [`CoreError::MatchNotFinished`].
pub fn compute_match_ratings_from_state(
    world: &World,
    state: &MatchState,
    table: &RatingTableDef,
) -> Result<Vec<PlayerMatchRating>, CoreError> {
    if state.fase != MatchPhase::Encerrada {
        return Err(CoreError::MatchNotFinished);
    }
    let atuacoes: Vec<Atuacao> = state.atuacoes.values().copied().collect();
    compute_match_ratings_for_result(
        world,
        state.times[0].clube,
        state.times[1].clube,
        state.resultado(),
        &atuacoes,
        table,
    )
}

/// Apura as notas de uma [`Fixture`] ja encerrada. Recusa sem placar final com
/// [`CoreError::MatchNotFinished`].
pub fn compute_match_ratings(
    world: &World,
    fixture: &Fixture,
    atuacoes: &[Atuacao],
    table: &RatingTableDef,
) -> Result<Vec<PlayerMatchRating>, CoreError> {
    let Some(resultado) = fixture.resultado else {
        return Err(CoreError::MatchNotFinished);
    };
    compute_match_ratings_for_result(
        world,
        fixture.mandante,
        fixture.visitante,
        resultado,
        atuacoes,
        table,
    )
}

/// Apura as notas a partir do placar final e da lista de atuacoes.
pub fn compute_match_ratings_for_result(
    world: &World,
    mandante: ClubId,
    visitante: ClubId,
    resultado: MatchResult,
    atuacoes: &[Atuacao],
    table: &RatingTableDef,
) -> Result<Vec<PlayerMatchRating>, CoreError> {
    let mut ratings = Vec::with_capacity(atuacoes.len());
    for atuacao in atuacoes {
        let outcome = team_outcome(atuacao.clube, mandante, visitante, resultado);
        let condicao_final = match world.jogadores.get(atuacao.jogador) {
            Ok(player) => {
                let queda =
                    world.queda_condicao(atuacao.minutos, player.atributos.fisicos.resistencia);
                if queda > 0 {
                    player.estado.condicao.saturating_sub(queda).min(100)
                } else {
                    player.estado.condicao
                }
            }
            Err(_) => 100,
        };
        ratings.push(compute_player_rating(
            atuacao,
            outcome,
            condicao_final,
            table,
        ));
    }
    ratings.sort_by_key(|r| r.player_id);
    assign_man_of_the_match(&mut ratings);
    Ok(ratings)
}

#[cfg(test)]
mod tests {
    use uaifoot_rules::{Position, RatingTableDef};

    use super::*;
    use crate::match_sim::tests::{input, world};
    use crate::{
        ClubId, CoreError, GameEventKind, MatchId, MatchPhase, MatchResult, MatchState, PlayerId,
        PostMatch, SeasonRatingStats, Sumula, run_day,
    };

    type TestResult = Result<(), CoreError>;

    fn base_atuacao(id: u32, clube: u32, posicao: Position, forca: u8, minutos: u8) -> Atuacao {
        Atuacao {
            minutos,
            ..Atuacao::em_partida(PlayerId(id), ClubId(clube), posicao, forca)
        }
    }

    #[test]
    fn ratings_base_goal_victory_spec_example() {
        let table = RatingTableDef::default();
        let mut a = base_atuacao(1, 0, Position::Ca, 77, 90);
        a.gols = 1;
        let r = compute_player_rating(&a, TeamOutcome::Vitoria, 80, &table);
        assert_eq!(r.half_stars, Some(16)); // 8.0
        assert_eq!(
            r.items,
            vec![
                RatingBreakdownItem {
                    kind: RatingItemKind::Base,
                    count: 1,
                    points: 600,
                },
                RatingBreakdownItem {
                    kind: RatingItemKind::Gol,
                    count: 1,
                    points: 150,
                },
                RatingBreakdownItem {
                    kind: RatingItemKind::Vitoria,
                    count: 1,
                    points: 50,
                },
            ]
        );
    }

    #[test]
    fn ratings_every_table_item_matches_spec() {
        let table = RatingTableDef::default();

        // Base por forca ante 72 (+-50 a cada 5 pontos)
        for (forca, esperado_base) in [(72, 550), (77, 600), (82, 650), (67, 500), (62, 450)] {
            let a = base_atuacao(0, 0, Position::Mc, forca, 90);
            let r = compute_player_rating(&a, TeamOutcome::Empate, 80, &table);
            assert_eq!(r.items[0].points, esperado_base, "forca={forca}");
        }

        // Todos os itens positivos individuais
        let mut pos = base_atuacao(1, 0, Position::Gol, 72, 90);
        pos.gols = 1; // +150
        pos.assistencias = 1; // +100
        pos.penaltis_sofridos = 1; // +50
        pos.finalizacoes_no_alvo = 1; // +25
        pos.desarmes = 1; // +25
        pos.cortes = 1; // +25
        pos.passes_chave = 1; // +10
        pos.cruzamentos = 1; // +10
        pos.faltas_sofridas = 1; // +10
        pos.defesas_goleiro = 1; // +50
        let r = compute_player_rating(&pos, TeamOutcome::Vitoria, 80, &table);
        // 550 + 150 + 100 + 50 + 25 + 25 + 25 + 10 + 10 + 10 + 50 + 50 = 1055 -> clamp 1000 -> 20
        let soma: i32 = r.items.iter().map(|i| i32::from(i.points)).sum();
        assert_eq!(soma, 1055);
        assert_eq!(r.half_stars, Some(20));

        // Todos os itens negativos individuais (goleiro)
        let mut neg_gol = base_atuacao(2, 0, Position::Gol, 72, 90);
        neg_gol.gols_sofridos = 1; // -50
        neg_gol.penaltis_perdidos = 1; // -100
        neg_gol.faltas_cometidas = 1; // -10
        neg_gol.amarelos = 1; // -50
        neg_gol.vermelho = true; // -200
        neg_gol.gols_contra = 1; // -150
        let r_gol = compute_player_rating(&neg_gol, TeamOutcome::Derrota, 35, &table);
        // 550 - 50 - 100 - 10 - 50 - 200 - 150 - 50 (derrota) - 50 (<40%) = -110 -> clamp 50 -> 1
        let soma_gol: i32 = r_gol.items.iter().map(|i| i32::from(i.points)).sum();
        assert_eq!(soma_gol, -110);
        assert_eq!(r_gol.half_stars, Some(1));

        // Gol sofrido: defensor perde -25, meio-campo nao perde
        let mut def = base_atuacao(3, 0, Position::Zag, 72, 90);
        def.gols_sofridos = 2; // -50
        let r_def = compute_player_rating(&def, TeamOutcome::Empate, 80, &table);
        assert!(r_def.items.contains(&RatingBreakdownItem {
            kind: RatingItemKind::GolSofridoDefensor,
            count: 2,
            points: -50,
        }));
        assert_eq!(r_def.half_stars, Some(10)); // 5.0

        let mut mid = base_atuacao(4, 0, Position::Mc, 72, 90);
        mid.gols_sofridos = 2;
        let r_mid = compute_player_rating(&mid, TeamOutcome::Empate, 80, &table);
        assert_eq!(r_mid.items.len(), 1); // so Base
        assert_eq!(r_mid.half_stars, Some(11)); // 5.5
    }

    #[test]
    fn ratings_sem_nota_under_15_min_without_play_and_rated_with_play() {
        let table = RatingTableDef::default();
        let sem_lance = base_atuacao(1, 0, Position::Mc, 72, 14);
        let r = compute_player_rating(&sem_lance, TeamOutcome::Vitoria, 95, &table);
        assert_eq!(r.half_stars, None);
        assert!(r.items.is_empty());

        // Com 15 minutos exatos recebe nota
        let quinze = base_atuacao(2, 0, Position::Mc, 72, 15);
        assert_eq!(
            compute_player_rating(&quinze, TeamOutcome::Empate, 90, &table).half_stars,
            Some(11)
        );

        // Com menos de 15 min mas com lance decisivo (gol) recebe nota
        let mut com_lance = base_atuacao(3, 0, Position::Ca, 72, 5);
        com_lance.gols = 1;
        let r_lance = compute_player_rating(&com_lance, TeamOutcome::Empate, 95, &table);
        assert_eq!(r_lance.half_stars, Some(14)); // 5.5 + 1.5 = 7.0
    }

    #[test]
    fn ratings_quantization_and_clamping_edges() {
        let table = RatingTableDef::default();
        // 550 + 10 (passe-chave) = 560 -> arredonda para 550 (11 = 5.5)
        let mut a = base_atuacao(1, 0, Position::Mc, 72, 90);
        a.passes_chave = 1;
        assert_eq!(
            compute_player_rating(&a, TeamOutcome::Empate, 80, &table).half_stars,
            Some(11)
        );
        // 550 + 25 (desarme) = 575 -> arredonda para 600 (12 = 6.0)
        let mut b = base_atuacao(2, 0, Position::Mc, 72, 90);
        b.desarmes = 1;
        assert_eq!(
            compute_player_rating(&b, TeamOutcome::Empate, 80, &table).half_stars,
            Some(12)
        );
    }

    #[test]
    fn ratings_man_of_the_match_breaks_ties_deterministically_by_player_id() {
        let mut ratings = vec![
            PlayerMatchRating {
                player_id: PlayerId(9),
                half_stars: Some(16),
                items: Vec::new(),
                is_man_of_the_match: false,
            },
            PlayerMatchRating {
                player_id: PlayerId(3),
                half_stars: Some(16),
                items: Vec::new(),
                is_man_of_the_match: false,
            },
            PlayerMatchRating {
                player_id: PlayerId(1),
                half_stars: None,
                items: Vec::new(),
                is_man_of_the_match: false,
            },
        ];
        let craque = assign_man_of_the_match(&mut ratings);
        assert_eq!(craque, Some(PlayerId(3)));
        assert!(!ratings[0].is_man_of_the_match);
        assert!(ratings[1].is_man_of_the_match);
        assert!(!ratings[2].is_man_of_the_match);
    }

    #[test]
    fn ratings_refuses_unfinished_match_state_and_fixture() -> TestResult {
        let world = world()?;
        let input = input(&world)?;
        let state = MatchState::new(&world, &input, 42)?;
        assert_ne!(state.fase, MatchPhase::Encerrada);
        let table = &world.conjunto("padrao")?.notas;
        assert_eq!(
            compute_match_ratings_from_state(&world, &state, table),
            Err(CoreError::MatchNotFinished)
        );

        let fixture = world.partidas.get(MatchId(0))?;
        assert!(fixture.resultado.is_none());
        assert_eq!(
            compute_match_ratings(&world, fixture, &[], table),
            Err(CoreError::MatchNotFinished)
        );
        Ok(())
    }

    #[test]
    fn ratings_post_match_applies_morale_craque_selection_and_season_average() -> TestResult {
        let mut world = world()?;
        // Fixture 0: ClubId(0) vs ClubId(1), mandante vence 2x0
        world.partidas.get_mut(MatchId(0))?.resultado = Some(MatchResult {
            gols_mandante: 2,
            gols_visitante: 0,
            acrescimos: [2, 3],
            penaltis: None,
            vencedor_desempate: None,
        });

        // Player 0: forca 77, 1 gol, vitoria -> 8.0 (16), moral +1, selecao da rodada
        // Player 1: forca 77, 2 gols, vitoria -> 9.5 (19), craque (+1) + nota alta (+1) = +2, flag craque_bicho_dobrado
        // Player 2: < 15 min sem lance -> "s/n", sem alterar moral nem media
        // Player 11 (visitante): derrota (-50), condicao baixa (<40%, -50), expulsao (-200) -> <= 4.0, moral -1
        world.jogadores.get_mut(PlayerId(0))?.estado.moral = 50;
        world.jogadores.get_mut(PlayerId(1))?.estado.moral = 50;
        world.jogadores.get_mut(PlayerId(2))?.estado.moral = 50;
        world.jogadores.get_mut(PlayerId(11))?.estado.moral = 50;
        world.jogadores.get_mut(PlayerId(11))?.estado.condicao = 35;

        let mut a0 = base_atuacao(0, 0, Position::Ca, 77, 90);
        a0.gols = 1;
        let mut a1 = base_atuacao(1, 0, Position::Ca, 77, 90);
        a1.gols = 2;
        let a2 = base_atuacao(2, 0, Position::Mc, 72, 10);
        let mut a11 = base_atuacao(11, 1, Position::Zag, 67, 90);
        a11.vermelho = true;

        world.pos_jogo = vec![Sumula {
            partida: MatchId(0),
            atuacoes: vec![a0, a1, a2, a11],
        }];

        let mut clone = world.clone();
        let events = run_day(&mut world, &[&PostMatch { seed: 0 }])?;
        let events_clone = run_day(&mut clone, &[&PostMatch { seed: 0 }])?;
        assert_eq!(world, clone);
        assert_eq!(events, events_clone);

        let fixture = world.partidas.get(MatchId(0))?;
        assert_eq!(fixture.notas.len(), 4);

        let p0 = world.jogadores.get(PlayerId(0))?;
        assert_eq!(p0.estado.moral, 51);
        assert!(!p0.estado.craque_bicho_dobrado);
        assert_eq!(p0.notas_temporada.jogos_avaliados, 1);
        assert_eq!(p0.notas_temporada.media_centesimos(10), None);

        let p1 = world.jogadores.get(PlayerId(1))?;
        assert_eq!(p1.estado.moral, 52); // +1 nota >= 8 + 1 craque
        assert!(p1.estado.craque_bicho_dobrado);
        assert_eq!(p1.notas_temporada.jogos_avaliados, 1);

        let p2 = world.jogadores.get(PlayerId(2))?;
        assert_eq!(p2.estado.moral, 50);
        assert_eq!(p2.notas_temporada.jogos_avaliados, 0);
        assert_eq!(p2.notas_temporada.historico_recente, vec![None]);

        let p11 = world.jogadores.get(PlayerId(11))?;
        assert_eq!(p11.estado.moral, 49);
        assert!(!p11.estado.craque_bicho_dobrado);
        assert!(
            fixture
                .notas
                .iter()
                .find(|r| r.player_id == PlayerId(11))
                .is_some_and(|r| r.half_stars.is_some_and(|hs| hs <= 8))
        );

        assert!(events.iter().any(|e| matches!(
            e.kind,
            GameEventKind::CraqueDoJogoEleito {
                partida: MatchId(0),
                jogador: PlayerId(1),
                half_stars: 19,
            }
        )));
        assert!(events.iter().any(|e| matches!(
            e.kind,
            GameEventKind::SelecaoDaRodadaEleito {
                partida: MatchId(0),
                jogador: PlayerId(0),
                half_stars: 16,
            }
        )));
        assert!(events.iter().any(|e| matches!(
            e.kind,
            GameEventKind::SelecaoDaRodadaEleito {
                partida: MatchId(0),
                jogador: PlayerId(1),
                half_stars: 19,
            }
        )));
        Ok(())
    }

    #[test]
    fn ratings_season_average_requires_ten_evaluated_matches() {
        let mut stats = SeasonRatingStats::default();
        for _ in 0..9 {
            stats.registrar(Some(16)); // 8.0
        }
        // "s/n" nao conta para atingir 10 jogos
        stats.registrar(None);
        stats.registrar(None);
        assert_eq!(stats.jogos_avaliados, 9);
        assert_eq!(stats.media_centesimos(10), None);

        // Decimo jogo avaliado (7.0 = 14 meias estrelas)
        stats.registrar(Some(14));
        assert_eq!(stats.jogos_avaliados, 10);
        // (9*16 + 14) * 50 / 10 = 158 * 50 / 10 = 790 (7.90)
        assert_eq!(stats.media_centesimos(10), Some(790));
        assert_eq!(stats.historico_recente.len(), crate::MAX_HISTORICO_NOTAS);
    }

    #[test]
    fn ratings_end_to_end_match_day_and_post_match_populate_stats_and_items() -> TestResult {
        let mut world = world()?;
        let match_day = crate::MatchDay { seed: 42 };
        run_day(&mut world, &[&match_day, &PostMatch { seed: 0 }])?;

        let fixture = world.partidas.get(MatchId(0))?;
        assert!(fixture.resultado.is_some());
        assert!(!fixture.notas.is_empty());
        assert_eq!(
            fixture
                .notas
                .iter()
                .filter(|r| r.is_man_of_the_match)
                .count(),
            1
        );
        // Ao menos um atleta recebeu item alem da Base (lances/resultado/cartoes)
        assert!(
            fixture
                .notas
                .iter()
                .any(|r| r.items.iter().any(|i| i.kind != RatingItemKind::Base))
        );
        Ok(())
    }

    #[test]
    fn ratings_compute_from_finished_state_succeeds() -> TestResult {
        let world = world()?;
        let input = input(&world)?;
        let mut state = MatchState::new(&world, &input, 7)?;
        while state.fase != MatchPhase::Encerrada {
            crate::step_minute(&world, &mut state, 7)?;
        }
        let table = &world.conjunto("padrao")?.notas;
        let ratings = compute_match_ratings_from_state(&world, &state, table)?;
        assert_eq!(ratings.len(), state.atuacoes.len());
        assert_eq!(ratings.iter().filter(|r| r.is_man_of_the_match).count(), 1);
        Ok(())
    }

    #[test]
    fn ratings_apply_registrar_notas_refuses_unfinished_fixture() -> TestResult {
        let mut world = world()?;
        let res = crate::apply(
            &mut world,
            crate::Command::RegistrarNotasPartida {
                partida: MatchId(0),
                notas: Vec::new(),
            },
        );
        assert_eq!(res, Err(CoreError::MatchNotFinished));
        Ok(())
    }
}
