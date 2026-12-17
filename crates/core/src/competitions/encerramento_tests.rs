use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::{ClubStats, CompetitionSummary, SeasonSummary};

fn linha(clube: u32, pontos: u32) -> Linha {
    Linha {
        clube: ClubId(clube),
        posicao: 0,
        jogos: 0,
        vitorias: 0,
        empates: 0,
        derrotas: 0,
        gols_pro: 0,
        gols_contra: 0,
        pontos,
        vermelhos: 0,
        amarelos: 0,
    }
}

fn faltam(pares: &[(u32, u32)]) -> BTreeMap<ClubId, u32> {
    pares.iter().map(|&(k, n)| (ClubId(k), n)).collect()
}

#[test]
fn lider_garantido_quando_nenhum_perseguidor_alcanca() {
    // 2o com 2 jogos: no maximo 64 < 70
    let tabela = [linha(1, 70), linha(2, 58), linha(3, 50)];
    let r = faltam(&[(1, 2), (2, 2), (3, 2)]);
    assert_eq!(lider_garantido(&tabela, &r, 3), Some(ClubId(1)));
}

#[test]
fn empate_possivel_nao_garante_o_lider() {
    // 64 + 6 = 70: empata nos pontos e os desempates ainda podem virar
    let tabela = [linha(1, 70), linha(2, 64)];
    assert_eq!(lider_garantido(&tabela, &faltam(&[(2, 2)]), 3), None);
}

#[test]
fn pontos_da_vitoria_vem_do_pack() {
    // com 2 pontos por vitoria o 2o fica em 68
    let tabela = [linha(1, 70), linha(2, 64)];
    assert_eq!(
        lider_garantido(&tabela, &faltam(&[(2, 2)]), 2),
        Some(ClubId(1))
    );
}

#[test]
fn tabela_de_um_clube_nao_tem_lider_garantido() {
    assert_eq!(lider_garantido(&[linha(1, 3)], &BTreeMap::new(), 3), None);
}

fn resumo(clubes: &[(u32, u16, u16, u16)]) -> CompetitionSummary {
    CompetitionSummary {
        classificacao: clubes.iter().map(|c| ClubId(c.0)).collect(),
        clubes: clubes
            .iter()
            .map(|&(k, jogos, vitorias, empates)| {
                (
                    ClubId(k),
                    ClubStats {
                        jogos,
                        vitorias,
                        empates,
                        ..ClubStats::default()
                    },
                )
            })
            .collect(),
        ..CompetitionSummary::default()
    }
}

#[test]
fn arquivar_tira_so_as_competicoes_arquivadas() {
    let mut d = DecididoNaTemporada::default();
    let (a, b) = (CompetitionId(1), CompetitionId(2));
    let s = SeasonSummary {
        year: 2027,
        competitions: [(a, resumo(&[])), (b, resumo(&[]))].into(),
    };
    d.encerradas.insert(2026, s.clone());
    d.encerradas.insert(2027, s);
    let fase = FaseId {
        competicao: a,
        fase: 0,
    };
    d.lideres.insert((2027, fase, 0));
    d.arquivar(2027, &BTreeSet::from([a]));
    assert!(!d.encerrada(2026, b), "a temporada anterior sai inteira");
    assert!(!d.encerrada(2027, a));
    assert!(d.encerrada(2027, b), "a virada propria de outra fica");
    assert!(d.lideres.is_empty());
}

/// O tecnico do clube de melhor aproveitamento; quem jogou menos da metade
/// dos jogos de quem mais jogou nao conta.
#[test]
fn melhor_tecnico_e_o_do_melhor_aproveitamento() -> Result<(), CoreError> {
    let mut world = crate::career::experiencia::tests::mundo()?;
    let tecnico = world.clubes.get(ClubId(0))?.tecnico;
    world.clubes.get_mut(ClubId(2))?.tecnico = tecnico;
    // 0: 6 jogos e 2,0 por jogo; 1: 2 jogos e 3,0 (menos da metade); 2: 6 e 2,5
    let r = resumo(&[(0, 6, 4, 0), (1, 2, 2, 0), (2, 6, 5, 0)]);
    assert_eq!(melhor_tecnico(&world, &r), Some((tecnico, ClubId(2))));
    Ok(())
}

#[test]
fn melhor_tecnico_desempata_pela_colocacao() -> Result<(), CoreError> {
    let world = crate::career::experiencia::tests::mundo()?;
    let tecnico = world.clubes.get(ClubId(0))?.tecnico;
    // mesmo aproveitamento; o 0 vem antes na classificacao
    let r = resumo(&[(0, 4, 2, 0), (2, 4, 2, 0)]);
    assert_eq!(melhor_tecnico(&world, &r), Some((tecnico, ClubId(0))));
    Ok(())
}
