use uaifoot_rules::{EntrySource, StageDef};

use super::*;
use crate::competitions::season_rollover::tests::{
    R, chave, def, encerrar_chave, encerrar_liga, id, liga, mundo, origem, virar,
};
use crate::{
    Date, Fixture, MatchId, MatchResult, PlayerMatchRating, RatingBreakdownItem, TipoPartida, apply,
};

const ARTILHEIRO: PlayerId = PlayerId(0);

/// Uma liga com playoff de dois confrontos e uma copa de final unica.
fn cenario() -> Result<World, Box<dyn std::error::Error>> {
    let playoff = StageDef::Playoff(chave(origem("liga", 0, 1, 4)));
    let mut w = mundo(vec![
        def("liga", 0, 4, vec![StageDef::League(liga(4)), playoff]),
        def(
            "copa",
            10,
            2,
            vec![StageDef::Knockout(chave(EntrySource::Fixed(2)))],
        ),
    ])?;
    let ids: Vec<ClubId> = w.clubes.iter().map(|(c, _)| c).collect();
    for c in ids {
        let clube = w.clubes.get_mut(c)?;
        clube.profissionais = if c == ClubId(10) {
            vec![ARTILHEIRO]
        } else {
            Vec::new()
        };
        clube.juniores = Vec::new();
    }
    Ok(w)
}

/// Joga a temporada corrente: a final da copa e uma partida de verdade, 2 x 0
/// com dois gols do [`ARTILHEIRO`].
fn temporada(w: &mut World) -> Result<MatchId, Box<dyn std::error::Error>> {
    encerrar_liga(w, "liga", &[3, 2, 1, 0])?;
    encerrar_chave(w, "liga", 1, &[(0, 1), (2, 3)])?;
    encerrar_chave(w, "copa", 0, &[(10, 11)])?;
    let fase = FaseId {
        competicao: id(w, "copa")?,
        fase: 0,
    };
    let partida = jogo(w, fase, [10, 11], [2, 0], &[(ARTILHEIRO, 2)])?;
    let aberta = w.chaves.get_mut(&fase).ok_or("sem chave")?;
    for c in aberta.rodadas.iter_mut().flatten() {
        c.ida = partida;
    }
    Ok(partida)
}

/// Grava uma partida encerrada da fase, com os `gols` no extrato das notas.
fn jogo(
    w: &mut World,
    fase: FaseId,
    [mandante, visitante]: [u32; 2],
    [gols_mandante, gols_visitante]: [u8; 2],
    gols: &[(PlayerId, u8)],
) -> Result<MatchId, Box<dyn std::error::Error>> {
    let partida = MatchId(w.ids.match_);
    w.ids.match_ += 1;
    let notas = gols
        .iter()
        .map(|&(player_id, count)| PlayerMatchRating {
            player_id,
            half_stars: Some(18),
            items: vec![RatingBreakdownItem {
                kind: RatingItemKind::Gol,
                count,
                points: 100,
            }],
            is_man_of_the_match: false,
        })
        .collect();
    w.partidas.insert(
        partida,
        Fixture {
            data: Date::new(i32::from(w.season), 5, 1)?,
            mandante: ClubId(mandante),
            visitante: ClubId(visitante),
            tipo: TipoPartida::Copa,
            regras: "padrao".to_owned(),
            fase: Some(fase),
            resultado: Some(MatchResult {
                gols_mandante,
                gols_visitante,
                acrescimos: [0; 2],
                penaltis: None,
                vencedor_desempate: None,
            }),
            notas,
            publico: 0,
        },
    )?;
    Ok(partida)
}

#[test]
fn keeps_two_full_seasons_and_summarizes_the_older_ones() -> R {
    let mut w = cenario()?;
    let mut finais = Vec::new();
    for ano in [2027, 2028] {
        finais.push(temporada(&mut w)?);
        virar(&mut w)?;
        assert!(w.historico.archived_seasons.is_empty(), "{ano}");
    }
    assert_eq!(w.partidas.len(), 2);
    let completa_2027 = w.historico.recent_seasons[&2027].clone();

    finais.push(temporada(&mut w)?);
    virar(&mut w)?;
    let historico = &w.historico;
    assert_eq!(
        historico.recent_seasons.keys().collect::<Vec<_>>(),
        [&2028, &2029]
    );
    assert_eq!(
        historico.archived_seasons.keys().collect::<Vec<_>>(),
        [&2027]
    );
    // o resumo e o apurado no encerramento
    assert_eq!(historico.archived_seasons[&2027], completa_2027.summary);
    // so as partidas de 2027 foram podadas, e nada aponta para elas
    assert!(matches!(
        w.partidas.get(finais[0]),
        Err(crate::CoreError::NotFound {
            kind: "MatchId",
            ..
        })
    ));
    assert!(w.partidas.get(finais[1]).is_ok() && w.partidas.get(finais[2]).is_ok());
    assert!(w.chaves.values().all(|c| c.temporada > 2027));

    let resumo = &historico.archived_seasons[&2027];
    let liga = &resumo.competitions[&id(&w, "liga")?];
    // o playoff de dois confrontos nao decide o titulo: vale a liga
    assert_eq!(liga.campeao, Some(ClubId(3)));
    assert_eq!(liga.tabelas[&0][0][0].clube, ClubId(3));
    // o campeao a frente; os demais na ordem em que o playoff os deixa
    assert_eq!(liga.classificacao, [3, 0, 2, 1].map(ClubId));
    let copa = &resumo.competitions[&id(&w, "copa")?];
    assert_eq!(copa.campeao, Some(ClubId(10)));
    assert_eq!(
        copa.artilharia,
        [Artilheiro {
            jogador: ARTILHEIRO,
            clube: ClubId(10),
            gols: 2,
        }]
    );
    let esperado = ClubStats {
        jogos: 1,
        vitorias: 1,
        gols_pro: 2,
        ..ClubStats::default()
    };
    assert_eq!(copa.clubes[&ClubId(10)], esperado);
    Ok(())
}

#[test]
fn a_defunct_format_leaves_no_dangling_bracket() -> R {
    let mut w = cenario()?;
    temporada(&mut w)?;
    virar(&mut w)?;
    // a copa nao reabre nos anos seguintes: a chave de 2027 fica no mundo
    for _ in 0..2 {
        encerrar_liga(&mut w, "liga", &[3, 2, 1, 0])?;
        encerrar_chave(&mut w, "liga", 1, &[(0, 1), (2, 3)])?;
        virar(&mut w)?;
    }
    let copa = id(&w, "copa")?;
    assert!(w.chaves.keys().all(|f| f.competicao != copa));
    assert!(w.partidas.is_empty());
    Ok(())
}

#[test]
fn adds_up_scorers_and_campaigns_across_phases() -> R {
    let mut w = cenario()?;
    let [na_liga_e_chave, so_na_liga] = [PlayerId(1), PlayerId(2)];
    w.clubes.get_mut(ClubId(0))?.profissionais = vec![na_liga_e_chave];
    w.clubes.get_mut(ClubId(2))?.profissionais = vec![so_na_liga];
    temporada(&mut w)?;
    let competicao = id(&w, "liga")?;
    let [pontos, playoff] = [0, 1].map(|fase| FaseId { competicao, fase });
    w.ligas.get_mut(&pontos).ok_or("sem liga")?.registro.gols = [
        (na_liga_e_chave, (ClubId(0), 2)),
        (so_na_liga, (ClubId(2), 4)),
    ]
    .into();
    // as notas da liga ja estao no registro: nao contam de novo
    jogo(&mut w, pontos, [0, 1], [2, 0], &[(na_liga_e_chave, 2)])?;
    jogo(&mut w, pontos, [1, 0], [1, 1], &[])?;
    jogo(&mut w, playoff, [0, 1], [3, 1], &[(na_liga_e_chave, 3)])?;

    let resumo = encerrar_temporada(&w, 7, 2027)?.summary;
    let liga = &resumo.competitions[&competicao];
    let artilheiro = |jogador, clube, gols| Artilheiro {
        jogador,
        clube: ClubId(clube),
        gols,
    };
    assert_eq!(
        liga.artilharia,
        [
            artilheiro(na_liga_e_chave, 0, 5),
            artilheiro(so_na_liga, 2, 4),
        ]
    );
    let campanha = |vitorias, empates, derrotas, gols_pro, gols_contra| ClubStats {
        jogos: 3,
        vitorias,
        empates,
        derrotas,
        gols_pro,
        gols_contra,
        ..ClubStats::default()
    };
    assert_eq!(liga.clubes[&ClubId(0)], campanha(2, 1, 0, 6, 2));
    assert_eq!(liga.clubes[&ClubId(1)], campanha(0, 1, 2, 2, 6));
    Ok(())
}

#[test]
fn a_league_that_stops_reopening_is_pruned() -> R {
    let mut w = cenario()?;
    temporada(&mut w)?;
    virar(&mut w)?;
    let liga = id(&w, "liga")?;
    for _ in 0..2 {
        // so a copa segue; a liga de 2027 fica no mundo ate a compactacao
        assert!(w.ligas.keys().any(|f| f.competicao == liga));
        encerrar_chave(&mut w, "copa", 0, &[(10, 11)])?;
        virar(&mut w)?;
    }
    assert!(w.ligas.is_empty());
    assert!(w.chaves.keys().all(|f| f.competicao != liga));
    Ok(())
}

#[test]
fn apply_refuses_to_compact_or_archive_out_of_turn() -> R {
    let mut w = cenario()?;
    temporada(&mut w)?;
    let em_curso = encerrar_temporada(&w, 7, 2027)?;
    let antes = w.clone();
    assert!(matches!(
        apply(
            &mut w,
            Command::ArquivarTemporada(Box::new(em_curso.clone()))
        ),
        Err(crate::CoreError::InvalidCompetition {
            motivo: "temporada em curso ou ja arquivada"
        })
    ));
    assert_eq!(w, antes);
    virar(&mut w)?;
    let antes = w.clone();
    for (command, motivo) in [
        (
            Command::ArquivarTemporada(Box::new(em_curso)),
            "temporada em curso ou ja arquivada",
        ),
        (
            Command::CompactarTemporada { temporada: 2027 },
            "temporada ainda dentro da retencao",
        ),
    ] {
        assert!(matches!(
            apply(&mut w, command),
            Err(crate::CoreError::InvalidCompetition { motivo: m }) if m == motivo
        ));
    }
    assert_eq!(w, antes);
    assert!(plan_compaction(&w.historico, 2028).is_empty());
    assert_eq!(
        plan_compaction(&w.historico, 2029),
        [Command::CompactarTemporada { temporada: 2027 }]
    );
    Ok(())
}

/// O público gravado em cada jogo vai para a campanha do mandante; o jogo sem
/// público (zero) não entra na média.
#[test]
fn home_attendance_goes_to_the_host_campaign() -> R {
    let mut w = cenario()?;
    temporada(&mut w)?;
    let competicao = id(&w, "liga")?;
    let pontos = FaseId {
        competicao,
        fase: 0,
    };
    for (casa, publico) in [(0, 10_000), (0, 20_000), (0, 0), (1, 7_000)] {
        let fora = 1 - casa;
        let p = jogo(&mut w, pontos, [casa, fora], [1, 0], &[])?;
        w.partidas.get_mut(p)?.publico = publico;
    }
    let resumo = encerrar_temporada(&w, 7, 2027)?.summary;
    let liga = &resumo.competitions[&competicao];
    let s0 = liga.clubes[&ClubId(0)];
    assert_eq!((s0.publico_casa, s0.jogos_com_publico), (30_000, 2));
    assert_eq!(s0.media_publico(), Some(15_000));
    assert_eq!(liga.clubes[&ClubId(1)].media_publico(), Some(7_000));
    assert_eq!(
        liga.clubes
            .get(&ClubId(2))
            .and_then(ClubStats::media_publico),
        None
    );
    Ok(())
}
