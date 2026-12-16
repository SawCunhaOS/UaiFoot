use std::collections::BTreeMap;

use uaifoot_rules::{
    CbfRankingRules, CbfRankingSetup, DiaDoAno, EntrySource, LeagueDef, LegMode, RankedLeague,
    StageDef,
};

use super::super::season_rollover::tests::{
    R, chave, def, encerrar_chave, encerrar_liga, liga, mundo, participantes, virar,
};
use super::*;
use crate::competitions::AberturaDeLigas;
use crate::{Command, Date, System, apply, run_virada};

fn ranking(from_rank: u16, count: u16) -> EntrySource {
    EntrySource::CbfRanking {
        from_rank,
        count,
        exclude_comp: None,
    }
}

fn nomes(clubes: &[u32]) -> Vec<String> {
    clubes.iter().map(|c| format!("c{c}")).collect()
}

/// Liga de 4 (`c0..c3`), copa de 4 em duas rodadas, e uma competicao renovada
/// pelos 2 piores do ranking. Ano-base: `c3` > `c2` > `c1` > `c0`.
fn cenario() -> Result<World, Box<dyn std::error::Error>> {
    let a = def("liga", 0, 4, vec![StageDef::League(liga(4))]);
    let mut eliminatoria = chave(EntrySource::Fixed(4));
    eliminatoria.jogos = LegMode::Single;
    let copa = def("copa", 0, 4, vec![StageDef::Knockout(eliminatoria)]);
    let mut vagas = def("vagas", 0, 2, vec![StageDef::League(liga(2))]);
    vagas.renovacao = Some(ranking(3, 2));
    let mut w = mundo(vec![a, copa, vagas])?;
    w.calendario.ranking_cbf = nomes(&[3, 2, 1, 0]);
    w.calendario.cbf = Some(CbfRankingSetup {
        regras: "padrao".to_owned(),
        ligas: BTreeMap::from([(
            1,
            RankedLeague {
                comp_id: "liga".to_owned(),
                fase: None,
            },
        )]),
        copa: "copa".to_owned(),
        pontos: (0..4).map(|c| (format!("c{c}"), vec![c * 10])).collect(),
    });
    let regras = w.regras.get_mut("padrao").ok_or("sem regras")?;
    regras.carreira.ranking_cbf = Some(CbfRankingRules {
        window_weights: vec![5, 4, 3, 2, 1],
        division_points: BTreeMap::from([(1, vec![100, 60, 30])]),
        cup_stage_points: BTreeMap::from([(0, 1), (1, 2), (2, 7)]),
    });
    Ok(w)
}

/// A liga termina na `ordem`; na copa `c0` bate `c1` na final.
fn encerrar(w: &mut World, ordem: &[u32]) -> R {
    encerrar_liga(w, "liga", ordem)?;
    encerrar_chave(w, "copa", 0, &[(0, 3), (1, 2)])?;
    let fase = FaseId {
        competicao: CompetitionId(1),
        fase: 0,
    };
    let chave = w.chaves.get_mut(&fase).ok_or("sem chave")?;
    let mut final_ = chave.rodadas[0][0];
    final_.clubes = [ClubId(0), ClubId(1)];
    final_.vencedor = Some(ClubId(0));
    chave.rodadas.push(vec![final_]);
    Ok(())
}

fn janela(w: &World, clube: u32) -> Option<Vec<u32>> {
    let setup = w.calendario.cbf.as_ref()?;
    setup.pontos.get(&format!("c{clube}")).cloned()
}

#[test]
fn o_ano_base_entra_na_janela_e_as_vagas_usam_o_ranking_novo() -> R {
    let mut w = cenario()?;
    encerrar(&mut w, &[0, 1, 2, 3])?;
    virar(&mut w)?;
    // liga 100/60/30/-; copa: campeao 7, vice 2, semifinalistas 1
    assert_eq!(janela(&w, 0), Some(vec![107, 0]));
    assert_eq!(janela(&w, 1), Some(vec![62, 10]));
    assert_eq!(janela(&w, 2), Some(vec![31, 20]));
    assert_eq!(janela(&w, 3), Some(vec![1, 30]));
    // 535, 350, 235, 125
    assert_eq!(w.calendario.ranking_cbf, nomes(&[0, 1, 2, 3]));
    // 3o e 4o do ranking novo (no do ano-base seriam c1 e c0)
    assert_eq!(participantes(&w, "vagas")?, [2, 3]);
    Ok(())
}

#[test]
fn a_janela_avanca_cinco_temporadas_e_descarta_o_ano_base() -> R {
    let mut w = cenario()?;
    for temporada in 2027..2032 {
        assert_eq!(w.season, temporada);
        encerrar(&mut w, &[0, 1, 2, 3])?;
        virar(&mut w)?;
        if temporada == 2030 {
            // a base ainda pesa na ultima posicao
            assert_eq!(janela(&w, 3), Some(vec![1, 1, 1, 1, 30]));
        }
    }
    assert_eq!(janela(&w, 3), Some(vec![1; 5]));
    assert_eq!(janela(&w, 0), Some(vec![107; 5]));
    Ok(())
}

#[test]
fn empate_em_pontos_sai_pelo_menor_club_id() -> R {
    let mut w = cenario()?;
    // ninguem pontua e a base zera: so o ClubId decide
    let regras = w.regras.get_mut("padrao").ok_or("sem regras")?;
    if let Some(formula) = &mut regras.carreira.ranking_cbf {
        formula.division_points = BTreeMap::from([(1, vec![0])]);
        formula.cup_stage_points = BTreeMap::new();
    }
    if let Some(setup) = &mut w.calendario.cbf {
        setup.pontos.clear();
    }
    encerrar(&mut w, &[3, 2, 1, 0])?;
    virar(&mut w)?;
    assert_eq!(w.calendario.ranking_cbf, nomes(&[0, 1, 2, 3]));
    Ok(())
}

#[test]
fn sem_calculo_no_calendario_o_ranking_do_pack_permanece() -> R {
    let mut w = cenario()?;
    w.calendario.cbf = None;
    encerrar(&mut w, &[0, 1, 2, 3])?;
    assert!(
        !run_virada(&w, 7)?
            .iter()
            .any(|c| matches!(c, Command::SetCbfRanking(_)))
    );
    assert!(matches!(
        apply(&mut w, Command::SetCbfRanking(Vec::new())),
        Err(crate::CoreError::InvalidCompetition {
            motivo: "o calendario nao calcula o ranking"
        })
    ));
    virar(&mut w)?;
    assert_eq!(participantes(&w, "vagas")?, [1, 0]);
    Ok(())
}

#[test]
fn competicao_que_pontua_sem_resultado_recusa_a_virada() -> R {
    let w = cenario()?;
    assert!(matches!(
        run_virada(&w, 7),
        Err(crate::RolloverError::UnresolvedEntry { competicao, .. })
            if competicao == "ranking_cbf"
    ));
    Ok(())
}

/// [`cenario`]-like: o ranking de `defs` com `ligas` por divisao (`comp_id`,
/// `fase`), os `pontos` do ano-base na ordem do ranking e a copa `copa`.
fn com_ranking(
    defs: Vec<CompetitionDef>,
    ligas: &[(u8, &str, Option<u8>)],
    pontos: &[(u32, u32)],
) -> Result<World, Box<dyn std::error::Error>> {
    let mut w = mundo(defs)?;
    w.calendario.ranking_cbf = pontos.iter().map(|(c, _)| format!("c{c}")).collect();
    w.calendario.cbf = Some(CbfRankingSetup {
        regras: "padrao".to_owned(),
        ligas: ligas
            .iter()
            .map(|&(divisao, id, fase)| {
                let comp_id = id.to_owned();
                (divisao, RankedLeague { comp_id, fase })
            })
            .collect(),
        copa: "copa".to_owned(),
        pontos: pontos
            .iter()
            .map(|&(c, p)| (format!("c{c}"), vec![p]))
            .collect(),
    });
    let regras = w.regras.get_mut("padrao").ok_or("sem regras")?;
    regras.carreira.ranking_cbf = Some(CbfRankingRules {
        window_weights: vec![5, 4, 3, 2, 1],
        division_points: BTreeMap::from([(1, vec![100, 60, 30]), (2, vec![50, 40, 20, 10])]),
        cup_stage_points: BTreeMap::from([(0, 1), (1, 2), (2, 7)]),
    });
    Ok(w)
}

fn janelas(w: &World, clubes: &[u32]) -> Vec<Option<Vec<u32>>> {
    clubes.iter().map(|&c| janela(w, c)).collect()
}

#[test]
fn duas_divisoes_a_fase_escolhida_ignora_o_playoff_e_o_ranking_so_cresce() -> R {
    let primeira = def("primeira", 0, 4, vec![StageDef::League(liga(4))]);
    let playoff = StageDef::Playoff(chave(EntrySource::Fixed(4)));
    let segunda = def("segunda", 4, 4, vec![StageDef::League(liga(4)), playoff]);
    let mut w = com_ranking(
        vec![primeira, segunda],
        &[(1, "primeira", None), (2, "segunda", Some(0))],
        // c8 nao joga nada; c4..c7 nao estao no ranking
        &[(8, 40), (0, 0), (1, 10), (2, 20), (3, 30)],
    )?;
    encerrar_liga(&mut w, "primeira", &[0, 1, 2, 3])?;
    encerrar_liga(&mut w, "segunda", &[4, 5, 6, 7])?;
    encerrar_chave(&mut w, "segunda", 1, &[(7, 4), (6, 5)])?;
    virar(&mut w)?;
    assert_eq!(
        janelas(&w, &[0, 1, 2, 3]),
        [[100, 0], [60, 10], [30, 20], [0, 30]].map(|j| Some(j.to_vec()))
    );
    assert_eq!(
        janelas(&w, &[4, 5, 6, 7]),
        [50, 40, 20, 10].map(|p| Some(vec![p]))
    );
    assert_eq!(janela(&w, 8), Some(vec![0, 40]));
    // 500, 340, 250, 230, 200, 160 (c8), 120, 100, 50
    assert_eq!(
        w.calendario.ranking_cbf,
        nomes(&[0, 1, 4, 2, 5, 8, 3, 6, 7])
    );
    Ok(())
}

#[test]
fn copa_de_pontos_e_mata_mata_pontua_pelo_degrau() -> R {
    let fases = vec![
        StageDef::League(liga(4)),
        StageDef::Final(chave(EntrySource::Fixed(2))),
    ];
    let copa = def("copa", 0, 4, fases);
    let mut w = com_ranking(vec![copa], &[], &[(0, 0), (1, 10), (2, 20), (3, 30)])?;
    encerrar_liga(&mut w, "copa", &[0, 1, 2, 3])?;
    encerrar_chave(&mut w, "copa", 1, &[(1, 0)])?;
    virar(&mut w)?;
    // finalista, campeao e os dois que cairam na fase de pontos
    assert_eq!(
        janelas(&w, &[0, 1, 2, 3]),
        [[2, 0], [7, 10], [1, 20], [1, 30]].map(|j| Some(j.to_vec()))
    );
    Ok(())
}

#[test]
fn depois_da_virada_a_fase_abre_pelo_ranking_novo_com_exclusao() -> R {
    let primeira = def("primeira", 0, 4, vec![StageDef::League(liga(4))]);
    // o 1o do ranking novo fica de fora
    let fora = def("fora", 0, 1, vec![StageDef::League(liga(1))]);
    let entrada = LeagueDef {
        entrada: EntrySource::CbfRanking {
            from_rank: 1,
            count: 2,
            exclude_comp: Some("fora".to_owned()),
        },
        datas: vec![DiaDoAno { mes: 3, dia: 1 }],
        ..liga(2)
    };
    let alvo = def("alvo", 0, 0, vec![StageDef::League(entrada)]);
    let mut w = com_ranking(
        vec![primeira, fora, alvo],
        &[(1, "primeira", None)],
        &[(3, 3), (2, 2), (1, 1), (0, 0)],
    )?;
    encerrar_liga(&mut w, "primeira", &[0, 1, 2, 3])?;
    virar(&mut w)?;
    assert_eq!(w.calendario.ranking_cbf, nomes(&[0, 1, 2, 3]));
    w.data = Date::new(2028, 1, 1)?;
    let abertos = AberturaDeLigas { seed: 7 }
        .run(&w)
        .into_iter()
        .find_map(|c| match c {
            Command::AbrirFase { fase, clubes, .. } if fase.competicao == CompetitionId(2) => {
                Some(clubes)
            }
            _ => None,
        });
    // no ranking do ano-base seriam c3 e c2
    assert_eq!(abertos, Some(vec![ClubId(1), ClubId(2)]));
    Ok(())
}
