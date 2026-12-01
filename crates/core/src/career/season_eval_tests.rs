use uaifoot_rules::{AvaliacaoRules, BoardProfile, ConfiancaRules};

use super::*;

fn d(posicao: u16, esperada: u16, meta: u8) -> Desempenho {
    Desempenho {
        posicao,
        clubes: 20,
        esperada,
        meta,
    }
}

fn rel(posicao: u16, esperada: u16, meta: u8) -> SeasonReport {
    avaliar(
        &AvaliacaoRules::default(),
        2026,
        ClubId(1),
        &d(posicao, esperada, meta),
    )
}

#[test]
fn superacao_expressiva_fica_perto_de_dez() {
    let r = rel(1, 15, 8);
    assert!(r.grade_tenths >= 90);
    assert!(r.goal_achieved && r.renewal_willingness);
    assert!(r.comments.contains(&BoardCommentCode::Campeao));
    assert!(r.comments.contains(&BoardCommentCode::SuperouExpectativa));
    assert!(r.comments.contains(&BoardCommentCode::TemporadaExcelente));
    assert_eq!(r.next_season_goal.posicao, 7);
}

#[test]
fn fracasso_tem_nota_baixa_e_afrouxa_a_meta() {
    let r = rel(18, 5, 8);
    assert!(r.grade_tenths < 40, "{}", r.grade_tenths);
    assert!(!r.goal_achieved && !r.renewal_willingness);
    assert!(r.comments.contains(&BoardCommentCode::MetaNaoCumprida));
    assert!(r.comments.contains(&BoardCommentCode::AbaixoDoEsperado));
    assert!(
        r.comments
            .contains(&BoardCommentCode::TemporadaInsatisfatoria)
    );
    assert_eq!(r.next_season_goal.posicao, 9);
}

#[test]
fn nota_cabe_em_zero_a_cem() {
    for pos in 1..=20 {
        for esp in 1..=20 {
            assert!(rel(pos, esp, 8).grade_tenths <= 100);
        }
    }
}

#[test]
fn confianca_inicial_segue_a_nota_e_o_perfil() {
    let r = ConfiancaRules::default();
    let bom = rel(1, 15, 8);
    let ruim = rel(18, 5, 8);
    let c = |p, rel: &SeasonReport| confianca_inicial(&r, p, rel);
    assert!(c(BoardProfile::Politica, &bom) > c(BoardProfile::Politica, &ruim));
    assert!(c(BoardProfile::Exigente, &ruim) < c(BoardProfile::Paciente, &ruim));
    assert!(c(BoardProfile::Politica, &bom) > 50);
}

#[test]
fn proxima_meta_nunca_e_zero() {
    let r = AvaliacaoRules::default();
    for clubes in [0, 1, 4] {
        for meta in [0, 1, 8] {
            let d = Desempenho {
                posicao: 1,
                clubes,
                esperada: 1,
                meta,
            };
            let g = avaliar(&r, 2026, ClubId(1), &d).next_season_goal.posicao;
            assert!(
                (1..=u8::try_from(clubes.max(1)).unwrap_or(1)).contains(&g),
                "{clubes} {meta} {g}"
            );
        }
    }
}
