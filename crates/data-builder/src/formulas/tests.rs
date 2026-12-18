//! Cada formula conhecida gera o formato esperado; a desconhecida avisa.
//! Sem arquivos do Brasfoot: as configuracoes sao escritas a mao.

use super::*;
use crate::competitions::{janela_estadual, janela_nacional};

fn div(formula: i32) -> BfStateDivision {
    BfStateDivision {
        divisao: 1,
        formula,
        desempate: 0,
        n_rebaixados: 2,
        finais_ida_volta: vec![2, 2, 2],
    }
}

fn cfg(n: i32) -> BfLeagueConfig {
    BfLeagueConfig {
        n_times: n,
        rebaixados_direto: 4,
        jogos_dentro_grupo: true,
        ..BfLeagueConfig::default()
    }
}

/// Resumo legivel das fases: `L12u` (liga de 12, turno unico), `L8r`
/// (returno), `G4x4c` (4 grupos de 4, cruzados), `K4v` (chave de 4, ida e
/// volta), `P8u` (uma rodada de 8, jogo unico), `F2v` (final).
fn forma(fases: &[StageDef]) -> String {
    let t = |t: Turnos| if t == Turnos::Unico { "u" } else { "r" };
    let j = |j: LegMode| if j == LegMode::Single { "u" } else { "v" };
    fases
        .iter()
        .map(|f| match f {
            StageDef::League(l) => format!("L{}{}", l.clubes(), t(l.turnos)),
            StageDef::Groups(g) => format!(
                "G{}x{}{}{}",
                g.grupos,
                g.tamanho(),
                match g.pareamento {
                    Pairing::CrossGroup => "c",
                    Pairing::OtherGroups => "o",
                    Pairing::IntraGroup => "i",
                },
                t(g.liga.turnos)
            ),
            StageDef::Knockout(e) => format!("K{}{}", e.clubes(), j(e.jogos)),
            StageDef::Playoff(e) => format!("P{}{}", e.clubes(), j(e.jogos)),
            StageDef::Final(e) => format!("F{}{}", e.clubes(), j(e.jogos)),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn estadual_de(formula: i32) -> (String, Simplified) {
    let mut out = Simplified::new();
    let n = u16::try_from(clubes_do_estadual(formula)).unwrap_or(0);
    let d = estadual("e", n, formula, &div(formula), &mut out);
    assert!(
        d.fases.iter().all(|f| f.validate().is_ok()),
        "{:?}",
        d.fases
    );
    (forma(&d.fases), out)
}

#[test]
fn cada_formula_do_estadual_gera_o_formato_do_brasfoot() {
    let esperado = [
        (0, "L6r F2v"),
        (1, "L8r K4v"),
        (2, "L10u K4v"),
        (3, "L11u K4v"),
        (4, "L12u K4v"),
        (5, "L12u K8v"),
        (6, "L14u K8v"),
        (7, "G4x4ou K8v"),
        (8, "L16u K4v"),
        (9, "L16u K8v"),
        (10, "G4x5ou K8v"),
    ];
    for (formula, forma_) in esperado {
        assert_eq!(estadual_de(formula).0, forma_, "formula {formula}");
    }
}

#[test]
fn finais_com_modos_diferentes_viram_fases_separadas() {
    // quartas em jogo unico, semi e final em ida e volta
    let mut out = Simplified::new();
    let mut d = div(9);
    d.finais_ida_volta = vec![1, 2, 2];
    let dv = estadual("e", 16, 9, &d, &mut out);
    assert_eq!(forma(&dv.fases), "L16u P8u K4v");
    assert!(dv.fases.iter().all(|f| f.validate().is_ok()));
    // e a semi de ida e volta com final unica: a ultima vira a final
    d.finais_ida_volta = vec![2, 1, 2];
    let dv = estadual("e", 12, 4, &d, &mut out);
    assert_eq!(forma(&dv.fases), "L12u P4v F2u");
}

#[test]
fn rebaixamento_do_estadual_vem_da_formula() {
    let mut out = Simplified::new();
    let d = estadual("e", 12, 4, &div(4), &mut out);
    let zonas = &d.fases[0]
        .liga()
        .map(|l| l.zonas.clone())
        .unwrap_or_default();
    assert!(
        zonas
            .iter()
            .any(|z| z.kind == ZoneKind::Relegation && (z.from_pos, z.to_pos) == (11, 12)),
        "{zonas:?}"
    );
}

#[test]
fn formula_desconhecida_avisa_e_usa_o_generico() {
    let mut out = Simplified::new();
    let d = estadual("x", 12, 42, &div(42), &mut out);
    assert_eq!(forma(&d.fases), "L12u K4v");
    assert!(
        out.keys()
            .any(|k| k.contains("formula 42") && k.contains("desconhecida")),
        "{out:?}"
    );
}

#[test]
fn estado_sem_clubes_para_a_formula_cai_no_formato_de_6() {
    let mut out = Simplified::new();
    let d = estadual("e", 7, 7, &div(7), &mut out);
    assert_eq!(forma(&d.fases), "L7r F2v");
    assert!(d.fases.iter().all(|f| f.validate().is_ok()));
    assert_eq!(out.len(), 1, "{out:?}");
}

#[test]
fn paulista_segue_o_formato_real() {
    let sp = formula_real("SP", &div(9));
    assert_eq!(sp.formula, 7);
    let mut out = Simplified::new();
    let d = estadual("sp", 16, sp.formula, &sp, &mut out);
    // quartas e semi em jogo unico, final em ida e volta
    assert_eq!(forma(&d.fases), "G4x4ou P8u P4u F2v");
    assert!(out.is_empty(), "{out:?}");
    assert!(d.fases.iter().all(|f| f.validate().is_ok()));
    let sp2 = BfStateDivision {
        divisao: 2,
        ..div(9)
    };
    assert_eq!(formula_real("SP", &sp2).formula, 9);
    assert_eq!(formula_real("MG", &div(4)).formula, FORMULA_MINEIRO);
    assert_eq!(formula_real("RJ", &div(4)).formula, 4);
}

#[test]
fn mineiro_segue_o_formato_real() {
    let mg = formula_real("mg", &div(4));
    let mut out = Simplified::new();
    let d = estadual("mg", 12, mg.formula, &mg, &mut out);
    // 3 grupos de 4 contra os outros grupos (8 jogos); os 3 lideres e o
    // melhor 2o na semifinal; semi e final em ida e volta
    assert_eq!(forma(&d.fases), "G3x4ou K4v");
    assert!(d.fases.iter().all(|f| f.validate().is_ok()));
    assert!(out.is_empty(), "{out:?}");
    assert!(matches!(&d.fases[0], StageDef::Groups(g) if g.rodadas() == 8));
    assert_eq!(
        d.fases[1].entrada(),
        &de("mg", 0, 1, 4),
        "lideres e o melhor 2o"
    );
}

#[test]
fn liga_nacional_sem_jogos_no_grupo_enfrenta_os_outros_grupos() {
    let mut out = Simplified::new();
    let c = BfLeagueConfig {
        n_grupos: 3,
        jogos_dentro_grupo: false,
        rebaixado_pelo_grupo: true,
        ..cfg(18)
    };
    let d = national("x-2", 18, &c, 0, 3, &mut out);
    assert_eq!(forma(&d.fases), "G3x6or");
    assert!(d.fases.iter().all(|f| f.validate().is_ok()));
    assert!(out.is_empty(), "{out:?}");
}

/// Frente PQ: os grupos das ligas nacionais saem por potes, como no `f.s.j`
/// do Brasfoot, e nao sorteados.
#[test]
fn liga_nacional_com_grupos_usa_potes() {
    let mut out = Simplified::new();
    let c = BfLeagueConfig {
        n_grupos: 2,
        ..cfg(16)
    };
    let d = national("x-1", 16, &c, 0, 2, &mut out);
    assert!(matches!(&d.fases[0], StageDef::Groups(g) if g.restricao.potes));
}

#[test]
fn nomes_reais_dos_estaduais() {
    assert_eq!(nome_estadual("MG", 1), "Campeonato Mineiro");
    assert_eq!(nome_estadual("SP", 1), "Campeonato Paulista");
    assert_eq!(nome_estadual("RJ", 1), "Campeonato Carioca");
    assert_eq!(nome_estadual("RS", 1), "Campeonato Gaúcho");
    assert_eq!(nome_estadual("rn", 1), "Campeonato Potiguar");
    assert_eq!(nome_estadual("PR", 2), "Campeonato Paranaense - 2ª Divisão");
    assert_eq!(nome_estadual("XX", 1), "Campeonato Estadual XX");
}

#[test]
fn turnos_das_ligas_nacionais_seguem_o_brasfoot() {
    assert_eq!(turnos_nacionais(20, 0), 2);
    assert_eq!(turnos_nacionais(30, 0), 1);
    assert_eq!(turnos_nacionais(8, 4), 4);
    assert_eq!(turnos_nacionais(10, 2), 2);
    assert_eq!(turnos_nacionais(10, 3), 3);
    assert_eq!(turnos_nacionais(10, 4), 4);
    assert_eq!(turnos_nacionais(12, 3), 3);
    assert_eq!(turnos_nacionais(14, 2), 2);
}

#[test]
fn tres_turnos_sao_uma_segunda_fase_que_soma_os_pontos() {
    let mut out = Simplified::new();
    let c = BfLeagueConfig {
        formula: 3,
        ..cfg(12)
    };
    let d = national("esc", 12, &c, 0, 2, &mut out);
    assert_eq!(forma(&d.fases), "L12r L12u");
    assert!(matches!(&d.fases[1], StageDef::League(segunda)
        if !segunda.zera_pontos
            && segunda.zonas.iter().any(|z| z.kind == ZoneKind::Relegation)));
    assert_eq!(
        d.ordem,
        vec![Peca {
            fase: 1,
            de: 1,
            ate: 12
        }]
    );
    assert!(d.fases.iter().all(|f| f.validate().is_ok()));
    assert!(out.is_empty(), "{out:?}");
}

#[test]
fn mata_mata_com_grupos_conta_os_classificados_por_grupo() {
    let mut out = Simplified::new();
    let c = BfLeagueConfig {
        n_grupos: 2,
        times_mata_mata: 2,
        ida_volta_mata_mata: vec![true; 7],
        ..cfg(40)
    };
    let d = national("ita-c", 40, &c, 0, 4, &mut out);
    assert_eq!(forma(&d.fases), "G2x20ir K4v");
    // 12 grupos de 4, 2 por grupo e os 8 melhores terceiros: 32
    let c = BfLeagueConfig {
        n_grupos: 12,
        times_mata_mata: 2,
        melhores_terceiros: true,
        ida_volta_mata_mata: vec![true, false, false, false, false],
        ..cfg(48)
    };
    let d = national("ing-4", 48, &c, 0, 0, &mut out);
    assert_eq!(forma(&d.fases), "G12x4ir P32v K16u");
    assert!(d.fases.iter().all(|f| f.validate().is_ok()));
}

/// Frente FC: o playoff de acesso do Championship (`vagasSobemPeloMataMata`
/// 1): 2 sobem direto, do 3o ao 6o jogam semifinal em ida e volta e final
/// unica, e o campeao do playoff e o 3o a subir.
#[test]
fn playoff_de_acesso_decide_a_ultima_vaga() {
    let mut out = Simplified::new();
    let c = BfLeagueConfig {
        vagas_sobem_mata_mata: 1,
        ida_volta_mata_mata_sobe: vec![true, false, false],
        ..cfg(24)
    };
    let d = national("ing-2", 24, &c, 3, 3, &mut out);
    assert_eq!(forma(&d.fases), "L24r P4v F2u");
    assert!(d.fases.iter().all(|f| f.validate().is_ok()));
    assert!(out.is_empty(), "{out:?}");
    assert_eq!(d.fases[1].entrada(), &de("ing-2", 0, 3, 6));
    // sobem os 2 primeiros e o campeao do playoff; o vice e os semifinalistas
    // eliminados ficam
    assert_eq!(
        fatia("ing-2", &d.ordem, 1, 3),
        vec![de("ing-2", 0, 1, 2), de("ing-2", 2, 1, 1)]
    );
    assert_eq!(
        fatia("ing-2", &d.ordem, 4, 6),
        vec![de("ing-2", 2, 2, 2), de("ing-2", 1, 3, 4)]
    );
    assert_eq!(fatia("ing-2", &d.ordem, 7, 24), vec![de("ing-2", 0, 7, 24)]);
    let zonas = d.fases[0]
        .liga()
        .map(|l| l.zonas.clone())
        .unwrap_or_default();
    assert!(
        zonas
            .iter()
            .any(|z| z.kind == ZoneKind::Promotion && (z.from_pos, z.to_pos) == (1, 2))
    );
    assert!(
        zonas
            .iter()
            .any(|z| z.label == "Playoff de acesso" && (z.from_pos, z.to_pos) == (3, 6))
    );
}

/// Com 2 vagas (Tweede Divisie), so a semifinal: os 2 vencedores sobem.
#[test]
fn playoff_de_acesso_com_duas_vagas_e_so_a_semifinal() {
    let mut out = Simplified::new();
    let c = BfLeagueConfig {
        vagas_sobem_mata_mata: 2,
        ..cfg(18)
    };
    let d = national("hol-3", 18, &c, 3, 1, &mut out);
    assert_eq!(forma(&d.fases), "L18r P4u");
    assert_eq!(d.fases[1].entrada(), &de("hol-3", 0, 2, 5));
    assert_eq!(
        fatia("hol-3", &d.ordem, 1, 3),
        vec![de("hol-3", 0, 1, 1), de("hol-3", 1, 1, 2)]
    );
    // vagas fora de 0 a 2 o Brasfoot zera; sem acesso (elite), nada muda
    for (vagas, sobem) in [(3, 3), (1, 0)] {
        let c = BfLeagueConfig {
            vagas_sobem_mata_mata: vagas,
            ..cfg(18)
        };
        assert_eq!(
            forma(&national("x", 18, &c, sobem, 1, &mut out).fases),
            "L18r"
        );
    }
    assert!(out.is_empty(), "{out:?}");
}

/// Frente S7: com grupos, o playoff de acesso, o acesso direto e o
/// rebaixamento saem da tabela geral (como no Brasfoot), sem faixa por grupo.
#[test]
fn playoff_de_acesso_com_grupos_usa_a_tabela_geral() {
    let mut out = Simplified::new();
    let c = BfLeagueConfig {
        n_grupos: 2,
        vagas_sobem_mata_mata: 1,
        rebaixado_pelo_grupo: true,
        ..cfg(20)
    };
    let d = national("esp-4", 20, &c, 2, 2, &mut out);
    let sem_faixa = |z: &uaifoot_pack::rules::ZoneDef| {
        !matches!(z.kind, ZoneKind::Promotion | ZoneKind::Relegation)
    };
    assert!(
        matches!(&d.fases[0], StageDef::Groups(g)
            if g.classificacao_geral && g.liga.zonas.iter().all(sem_faixa)),
        "{:?}",
        d.fases[0]
    );
    assert_eq!(d.fases[1].entrada(), &de("esp-4", 0, 2, 5));
    assert!(format!("{out:?}").contains("tabela geral"), "{out:?}");
}

/// Frente S7: os grupos do estadual seguem a ordem dos participantes (potes,
/// `f.s.j`), e a ordem do Paulista padrao poe cada bloco de 4 num grupo.
#[test]
fn estadual_tem_grupos_por_potes_e_o_paulista_padrao_em_blocos() {
    let mut out = Simplified::new();
    let sp = formula_real("SP", &div(9));
    let d = estadual("sp", 16, sp.formula, &sp, &mut out);
    assert!(matches!(&d.fases[0], StageDef::Groups(g) if g.restricao.potes));
    let ordem = intercalar(&PAULISTA_GRUPOS, 4);
    // o k-esimo vai ao grupo k mod 4: o grupo A e o 1o bloco do Brasfoot
    let grupo_a: Vec<&str> = ordem.iter().step_by(4).copied().collect();
    assert_eq!(grupo_a, PAULISTA_GRUPOS[..4]);
    let grupo_d: Vec<&str> = ordem.iter().skip(3).step_by(4).copied().collect();
    assert_eq!(grupo_d, PAULISTA_GRUPOS[12..]);
}

#[test]
fn serie_c_tem_quadrangulares_e_final() {
    let mut out = Simplified::new();
    let c = BfLeagueConfig {
        times_mata_mata: SERIE_C,
        pais: PAIS_BRASIL,
        ..cfg(20)
    };
    let d = national("bra-3", 20, &c, 4, 4, &mut out);
    assert_eq!(forma(&d.fases), "L20u G2x4ir F2v");
    assert!(d.fases.iter().all(|f| f.validate().is_ok()));
    // sobem os 4 do quadrangular (lideres e segundos); caem os 4 ultimos
    assert_eq!(fatia("c", &d.ordem, 1, 4), vec![de("c", 1, 1, 4)]);
    assert_eq!(fatia("c", &d.ordem, 17, 20), vec![de("c", 0, 17, 20)]);
    assert_eq!(
        fatia("c", &d.ordem, 5, 16),
        vec![de("c", 1, 5, 8), de("c", 0, 9, 16)]
    );
}

#[test]
fn serie_d_segue_o_real_com_previa() {
    let mut out = Simplified::new();
    let c = BfLeagueConfig {
        n_grupos: 8,
        times_mata_mata: 4,
        pais: PAIS_BRASIL,
        ..cfg(68)
    };
    let d = national("bra-4", 68, &c, 4, 0, &mut out);
    assert_eq!(forma(&d.fases), "P8v G16x4ir K32v");
    assert!(d.fases.iter().all(|f| f.validate().is_ok()));
    // sobem os 4 semifinalistas
    assert_eq!(fatia("d", &d.ordem, 1, 4), vec![de("d", 2, 1, 4)]);
    let total: u16 = d.ordem.iter().map(|p| p.ate + 1 - p.de).sum();
    assert_eq!(total, 68);
    // fora do Brasil: o formato 1068 do Brasfoot (8 grupos de 8, 4 por grupo)
    let d = national("x-4", 68, &BfLeagueConfig { pais: 1, ..c }, 0, 0, &mut out);
    assert_eq!(forma(&d.fases), "P8v G8x8ir K32u");
}

#[test]
fn renovacao_fecha_as_contas_com_pecas() {
    let tabela = |n| {
        vec![Peca {
            fase: 0,
            de: 1,
            ate: n,
        }]
    };
    let divs = [
        ("a".to_owned(), 20, 4, tabela(20)),
        (
            "c".to_owned(),
            20,
            4,
            vec![
                Peca {
                    fase: 1,
                    de: 1,
                    ate: 8,
                },
                Peca {
                    fase: 0,
                    de: 9,
                    ate: 20,
                },
            ],
        ),
        ("d".to_owned(), 10, 0, tabela(10)),
    ];
    let r = renovacoes(&divs).unwrap_or_default();
    assert_eq!(r.len(), 3);
    assert_eq!(r[0].vagas(), 20);
    assert_eq!(r[1].vagas(), 20);
    assert_eq!(r[2].vagas(), 10);
    // a primeira sobe 4 da c: os 4 do quadrangular
    assert!(r[0].fontes().contains(&de("c", 1, 1, 4)));
    assert!(
        renovacoes(&[
            ("a".to_owned(), 4, 3, tabela(4)),
            ("b".to_owned(), 2, 0, tabela(2))
        ])
        .is_none()
    );
}

#[test]
fn estaduais_terminam_antes_da_primeira_serie_nacional() {
    let nacional =
        janela_nacional(&national("a", 20, &cfg(20), 0, 4, &mut Simplified::new()).fases);
    for formula in 0..=10 {
        let n = u16::try_from(clubes_do_estadual(formula)).unwrap_or(0);
        let fases = estadual("e", n, formula, &div(formula), &mut Simplified::new()).fases;
        let j = janela_estadual(&fases);
        assert!(
            (j.end.mes, j.end.dia) < (nacional.start.mes, nacional.start.dia),
            "formula {formula}: {j:?} x {nacional:?}"
        );
        // as datas cabem na janela com o intervalo dela
        let dias = (u32::from(j.end.mes) - u32::from(j.start.mes)) * 30 + u32::from(j.end.dia)
            - u32::from(j.start.dia);
        let pedidas = u32::try_from(datas(&fases)).unwrap_or(u32::MAX);
        assert!(
            pedidas.saturating_sub(1) * u32::from(j.min_gap_days) <= dias,
            "formula {formula}: {pedidas} datas em {dias} dias"
        );
    }
}

/// Frente SB: 4 rebaixados em 8 grupos (a 3ª da Argentina no Brasfoot) nao
/// tem faixa por grupo; o aviso diz isso, sem o "nao cabe", e a ordem da
/// divisao segue com as 64 posicoes para a de baixo pegar as 4 ultimas.
#[test]
fn menos_rebaixados_que_grupos_ficam_sem_faixa() {
    let mut out = Simplified::new();
    let c = BfLeagueConfig {
        n_grupos: 8,
        times_mata_mata: 4,
        ida_volta_mata_mata: vec![true; 7],
        ..cfg(64)
    };
    let d = national("arg-div-3", 64, &c, 2, 4, &mut out);
    assert!(d.fases.iter().all(|f| f.validate().is_ok()));
    assert!(matches!(&d.fases[0], StageDef::Groups(g)
        if g.liga.zonas.iter().all(|z| z.kind != ZoneKind::Relegation)));
    let notas: Vec<&String> = out.keys().collect();
    assert!(notas.iter().all(|n| !n.contains("nao cabe")), "{notas:?}");
    assert!(
        notas
            .iter()
            .any(|n| n.contains("rebaixamento de 4 pela ordem geral dos 8 grupos")),
        "{notas:?}"
    );
    assert_eq!(d.ordem.iter().map(|p| p.ate - p.de + 1).sum::<u16>(), 64);
}
