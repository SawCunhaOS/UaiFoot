use uaifoot_rules::CoachRankingWeights;

use super::*;
use crate::match_sim::tests::world;
use crate::{
    Arena, BoardCommentCode, BoardPressureState, ClubGoal, Contract, ContractId, Controle,
    CoreError, Fixture, Money, NameId, NationId, SeasonReport, Stage, SystemTag, apply, run_day,
};

type TestResult = Result<(), CoreError>;

fn temp(temporada: u16, vitorias: i64, titulos: u16) -> DesempenhoTemporada {
    DesempenhoTemporada {
        temporada,
        vitorias_ponderadas: vitorias,
        titulos,
        ..Default::default()
    }
}

#[test]
fn temporadas_recentes_pesam_mais_com_decaimento() -> TestResult {
    let mundo = world()?;
    let w = CoachRankingWeights::default();
    let antigo = pontuar(
        &mundo,
        &[temp(2020, 9_000, 1), temp(2021, 0, 0), temp(2022, 0, 0)],
        2022,
        &w,
    );
    let recente = pontuar(
        &mundo,
        &[temp(2020, 0, 0), temp(2021, 0, 0), temp(2022, 9_000, 1)],
        2022,
        &w,
    );
    assert!(recente.0 > antigo.0);
    assert_eq!((antigo.1, recente.1), (0, 1));
    // dois anos de decaimento: 0,6 x 0,6 = 36%
    assert_eq!(antigo.0, (9_000 + w.titulo_pontos) * 3_600 / 10_000);
    Ok(())
}

/// Item 27: uma liga da `divisao` com o clube `0` (origem `a`) e o `1` (`b`).
fn liga(w: &mut World, id: u32, divisao: u8) -> Result<crate::CompetitionId, CoreError> {
    let def = uaifoot_rules::CompetitionDef {
        id: format!("liga-{id}"),
        nome: format!("Liga {id}"),
        regras: "padrao".to_owned(),
        participantes: Vec::new(),
        estado: None,
        serie: None,
        renovacao: None,
        valid_from: 2000,
        valid_until: None,
        var_disponivel: false,
        var_padrao_ativo: false,
        impedimento_semiautomatico: false,
        var_revisa_escanteio: false,
        window: None,
        world_cup_pause: false,
        exclude_continental: false,
        virada: None,
        divisao: Some(divisao),
        fases: Vec::new(),
    };
    let comp = crate::CompetitionId(id);
    w.competicoes
        .insert(comp, crate::Competition { origem: None, def })?;
    Ok(comp)
}

fn campeao(temporada: u16, comp: crate::CompetitionId, resultados: i64) -> DesempenhoTemporada {
    DesempenhoTemporada {
        temporada,
        vitorias_ponderadas: resultados,
        titulos: 1,
        conquistas: vec![crate::TituloTecnico {
            competicao: comp,
            clube: ClubId(0),
        }],
        ..Default::default()
    }
}

#[test]
fn campeao_da_serie_a_fica_a_frente_do_da_serie_d() -> TestResult {
    let mut mundo = world()?;
    let a = liga(&mut mundo, 50, 1)?;
    let d = liga(&mut mundo, 51, 4)?;
    let w = CoachRankingWeights::default();
    // mesmos resultados ponderados; so o nivel do titulo muda
    let serie_a = pontuar(&mundo, &[campeao(2027, a, 50_000)], 2027, &w);
    let serie_d = pontuar(&mundo, &[campeao(2027, d, 50_000)], 2027, &w);
    assert!(serie_a.0 > serie_d.0, "{serie_a:?} x {serie_d:?}");
    let det = detalhar(&mundo, &[campeao(2027, a, 0)], 2027, &w);
    assert_eq!(det[0].titulos, vec![(a, w.titulo_pontos)]);
    let det = detalhar(&mundo, &[campeao(2027, d, 0)], 2027, &w);
    assert_eq!(det[0].titulos, vec![(d, w.titulo_pontos * 35 / 100)]);
    Ok(())
}

#[test]
fn mesmo_aproveitamento_vale_mais_na_divisao_de_cima() -> TestResult {
    let (mut w, id) = mundo(0, 16, true)?;
    let a = liga(&mut w, 50, 1)?;
    let d = liga(&mut w, 51, 4)?;
    let pesos = CoachRankingWeights::default();
    let pontos = |w: &mut World, comp| -> Result<i64, CoreError> {
        for (_, f) in w.partidas.iter_mut() {
            f.fase = Some(crate::FaseId {
                competicao: comp,
                fase: 0,
            });
        }
        vitorias_ponderadas(w, &Base::de(w), id, &pesos).ok_or(CoreError::InvalidRange)
    };
    let na_a = pontos(&mut w, a)?;
    let na_d = pontos(&mut w, d)?;
    assert!(na_a > na_d, "{na_a} x {na_d}");
    assert_eq!(na_d, na_a * 35 / 100);
    Ok(())
}

#[test]
fn desempate_por_titulos_e_vitorias_recentes() {
    // mesmo score total, mas B tem titulos recentes
    let ordem = ordenar(vec![
        (CoachId(1), 100, 0, 5_000),
        (CoachId(2), 100, 1, 0),
        (CoachId(3), 100, 0, 6_000),
        (CoachId(4), 100, 0, 6_000),
    ]);
    let ids: Vec<u32> = ordem.iter().map(|e| e.coach_id.0).collect();
    assert_eq!(ids, [2, 3, 4, 1]);
    assert_eq!(ordem[0].position, 1);
    assert_eq!(ordem[3].position, 4);
}

fn modelo() -> Coach {
    Coach {
        origem: None,
        nome: NameId(0),
        pais: NationId(0),
        tatica: 5,
        controle: Controle::Ia,
        ficha: None,
        reputacao: 0,
        objetivo_selecao: None,
        fidelidade: 10_000,
        salario_mercado: Default::default(),
        ranking: Default::default(),
    }
}

fn coach(reputacao: u16, salario: i64) -> Coach {
    Coach {
        reputacao,
        salario_mercado: Money(salario),
        ..modelo()
    }
}

#[test]
fn deltas_limitados_e_sem_pontuacao_preserva_reputacao() {
    let w = CoachRankingWeights::default();
    let (dr, ds) = deltas(&coach(1_000, 0), Some(10_000), &w);
    assert_eq!(dr, i32::from(w.passo_reputacao_max));
    assert_eq!(
        ds,
        i64::from(1_000 + w.passo_reputacao_max) * w.salario_por_reputacao
    );
    let (dr, _) = deltas(&coach(1_000, 0), None, &w);
    assert_eq!(dr, 0);
    let (dr, _) = deltas(&coach(9_000, 0), Some(1_000), &w);
    assert_eq!(dr, -i32::from(w.passo_reputacao_max));
    // ja no alvo: sem delta
    let alvo = i64::from(1_000 + w.passo_reputacao_max);
    assert_eq!(
        deltas(
            &coach(1_100, alvo * w.salario_por_reputacao),
            Some(1_100),
            &w
        ),
        (0, 0)
    );
}

#[test]
fn o_primeiro_do_ranking_mira_a_reputacao_maxima_e_o_ultimo_a_minima() {
    assert_eq!(alvo_pela_posicao(1, 5), 10_000);
    assert_eq!(alvo_pela_posicao(3, 5), 5_000);
    assert_eq!(alvo_pela_posicao(5, 5), 0);
    assert_eq!(alvo_pela_posicao(1, 1), 10_000);
}

#[test]
fn reputacao_do_pack_cresce_com_a_tatica_na_faixa_dos_gerados() {
    use crate::career::ai_coaches::reputacao_do_pack;
    let ia = uaifoot_rules::IaRules::default();
    assert_eq!(reputacao_do_pack(1, &ia), ia.reputacao_gerada_min);
    assert_eq!(reputacao_do_pack(20, &ia), ia.reputacao_gerada_max);
    assert!(reputacao_do_pack(10, &ia) > reputacao_do_pack(9, &ia));
}

/// Item 13: o titulo guardado no save (`conquistas`) pesa na pontuacao e poe
/// o campeao a frente de quem so teve os mesmos resultados.
#[test]
fn titulo_guardado_no_save_entra_na_pontuacao() -> TestResult {
    let mundo = world()?;
    let w = CoachRankingWeights::default();
    let com_titulo = DesempenhoTemporada {
        temporada: 2022,
        vitorias_ponderadas: 9_000,
        conquistas: vec![crate::TituloTecnico {
            competicao: crate::CompetitionId(u32::MAX - 1),
            clube: ClubId(0),
        }],
        ..Default::default()
    };
    let (com, titulos, _) = pontuar(&mundo, &[com_titulo], 2022, &w);
    let (sem, _, _) = pontuar(&mundo, &[temp(2022, 9_000, 0)], 2022, &w);
    assert_eq!(titulos, 1);
    // competicao fora do mundo vale o nivel padrao (100%)
    assert_eq!(com - sem, w.titulo_pontos);
    Ok(())
}

/// Mundo com um tecnico (reputacao `base`) comandando o clube 0, com uma vitoria
/// 2 x 0 ontem; `dia` e o dia do mes de hoje.
fn mundo(base: u16, dia: u8, vitoria: bool) -> Result<(World, CoachId), CoreError> {
    let mut w = world()?;
    let id = CoachId(0);
    w.tecnicos.insert(
        id,
        Coach {
            reputacao: base,
            ..modelo()
        },
    )?;
    w.data = crate::Date::new(2027, 1, dia)?;
    let hoje = w.data;
    let mut ks = w
        .clubes
        .iter()
        .map(|(k, _)| k)
        .collect::<Vec<_>>()
        .into_iter();
    let (clube, outro) = (
        ks.next().ok_or(CoreError::InvalidRange)?,
        ks.next().ok_or(CoreError::InvalidRange)?,
    );
    w.contratos = Arena::new();
    let c = Contract {
        id: ContractId(0),
        coach_id: id,
        employer: EmployerKind::Clube(clube),
        start_date: hoje.add_days(-100)?,
        end_date: hoje.add_days(100)?,
        salary: Money(1),
        club_buyout: Money(0),
        coach_buyout: Money(0),
        goal_bonus: Money(0),
        transfer_budget: Money(0),
        autonomy: 50,
        exclusive_to_club: false,
        board_confidence: 60,
        fan_confidence: 60,
        pressure: BoardPressureState::Normal,
        severance_due: Money(0),
        exit_clause: false,
        buyout_charged: Money(0),
    };
    w.contratos.insert(ContractId(0), c)?;
    let f = w
        .partidas
        .iter()
        .next()
        .map(|(_, f)| f.clone())
        .ok_or(CoreError::InvalidRange)?;
    w.partidas = Arena::new();
    if vitoria {
        let mut v: Fixture = f;
        v.mandante = clube;
        v.visitante = outro;
        v.data = hoje.add_days(-1)?;
        v.resultado = Some(crate::MatchResult {
            gols_mandante: 2,
            gols_visitante: 0,
            acrescimos: [0, 0],
            penaltis: None,
            vencedor_desempate: None,
        });
        w.partidas.insert(crate::MatchId(0), v)?;
    }
    Ok((w, id))
}

fn aplicar(w: &mut World) -> TestResult {
    let comandos = recompute_monthly_coach_ranking(w);
    for cmd in comandos {
        apply(w, cmd)?;
    }
    Ok(())
}

#[test]
fn vitoria_ponderada_e_deltas_aplicados_no_mundo() -> TestResult {
    let (mut w, id) = mundo(0, 16, true)?;
    aplicar(&mut w)?;
    let t = w.tecnicos.get(id)?;
    assert!(t.ranking.pontos > 0);
    assert_eq!(t.ranking.posicao, 1);
    assert!(
        t.ranking
            .historico
            .iter()
            .any(|d| d.vitorias_ponderadas > 0)
    );
    assert!(t.reputacao > 0);
    assert!(t.salario_mercado.0 > 0);
    Ok(())
}

#[test]
fn recalculo_nunca_baixa_as_vitorias_ja_contadas_da_temporada() -> TestResult {
    let (mut w, id) = mundo(0, 16, true)?;
    let temporada = w.season;
    w.tecnicos
        .get_mut(id)?
        .ranking
        .temporada_mut(temporada)
        .vitorias_ponderadas = 1_000_000;
    aplicar(&mut w)?;
    let linha = w
        .tecnicos
        .get_mut(id)?
        .ranking
        .temporada_mut(temporada)
        .clone();
    assert_eq!(linha.vitorias_ponderadas, 1_000_000);
    Ok(())
}

#[test]
fn temporada_recente_e_pelo_ano_e_nao_pela_posicao() -> TestResult {
    let mundo = world()?;
    let w = CoachRankingWeights::default();
    // so 2018 e 2022 no historico: 2018 nao e recente em 2022
    let (score, titulos, vitorias) =
        pontuar(&mundo, &[temp(2018, 10_000, 1), temp(2022, 0, 0)], 2022, &w);
    assert_eq!((titulos, vitorias), (0, 0));
    // quatro anos de decaimento a 60%: 1_296 pontos-base
    let esperado = (10_000 + w.titulo_pontos) * 1_296 / 10_000;
    assert_eq!(score, esperado);
    Ok(())
}

#[test]
fn forca_max_negativa_nao_entra_em_panico() -> TestResult {
    let (w, id) = mundo(0, 16, true)?;
    let pesos = CoachRankingWeights {
        forca_adversario_max_pct: -5,
        ..Default::default()
    };
    let r = ranking_tecnicos(&w, &pesos);
    assert!(r.iter().any(|(e, _)| e.coach_id == id));
    Ok(())
}

fn relatorio(ano: u16, comments: Vec<BoardCommentCode>) -> SeasonReport {
    SeasonReport {
        season_year: ano,
        club_id: ClubId(0),
        grade_tenths: 90,
        goal_achieved: true,
        comments,
        next_season_goal: ClubGoal { posicao: 1 },
        renewal_willingness: true,
    }
}

#[test]
fn relatorio_conta_titulo_e_superacao_na_temporada_do_relatorio() -> TestResult {
    let (mut w, id) = mundo(0, 16, false)?;
    let r = relatorio(
        2026,
        vec![
            BoardCommentCode::Campeao,
            BoardCommentCode::SuperouExpectativa,
        ],
    );
    apply(
        &mut w,
        Command::RegistrarRelatorioTemporada {
            coach: id,
            relatorio: r,
        },
    )?;
    let linha = w.tecnicos.get_mut(id)?.ranking.temporada_mut(2026).clone();
    assert_eq!((linha.titulos, linha.superacoes), (1, 1));
    let outra = relatorio(2025, vec![BoardCommentCode::MetaCumprida]);
    apply(
        &mut w,
        Command::RegistrarRelatorioTemporada {
            coach: id,
            relatorio: outra,
        },
    )?;
    let linha = w.tecnicos.get_mut(id)?.ranking.temporada_mut(2025).clone();
    assert_eq!((linha.titulos, linha.superacoes), (0, 0));
    Ok(())
}

#[test]
fn registrar_ranking_rotaciona_a_posicao_anterior() -> TestResult {
    let (mut w, id) = mundo(0, 16, false)?;
    for posicao in [5, 3] {
        apply(
            &mut w,
            Command::RegistrarRankingTecnico {
                coach: id,
                temporada: 2027,
                vitorias_ponderadas: None,
                pontos: 1,
                posicao,
            },
        )?;
    }
    let r = &w.tecnicos.get(id)?.ranking;
    assert_eq!((r.posicao_anterior, r.posicao), (5, 3));
    Ok(())
}

#[test]
fn o_sistema_roda_so_no_dia_1_do_mes() -> TestResult {
    // dia comum: nada muda
    let (mut w, id) = mundo(0, 16, true)?;
    run_day(&mut w, &[&CoachRanking])?;
    assert_eq!(w.tecnicos.get(id)?.ranking.posicao, 0);
    // dia 1o: o ranking e recalculado pelo ciclo
    let (mut w, id) = mundo(0, 1, true)?;
    assert_eq!(CoachRanking.stage(), Stage::MonthStart);
    assert_eq!(CoachRanking.tag(), SystemTag::Carreira);
    run_day(&mut w, &[&CoachRanking])?;
    let t = w.tecnicos.get(id)?;
    assert_eq!(t.ranking.posicao, 1);
    assert!(t.ranking.pontos > 0);
    Ok(())
}

#[test]
fn tecnico_sem_jogos_mantem_reputacao_e_pontuacao_zero() -> TestResult {
    let (mut w, id) = mundo(1_234, 1, false)?;
    run_day(&mut w, &[&CoachRanking])?;
    let t = w.tecnicos.get(id)?;
    assert_eq!(
        (t.reputacao, t.ranking.pontos, t.ranking.posicao),
        (1_234, 0, 1)
    );
    assert_eq!(
        t.salario_mercado.0,
        1_234 * CoachRankingWeights::default().salario_por_reputacao
    );
    Ok(())
}
