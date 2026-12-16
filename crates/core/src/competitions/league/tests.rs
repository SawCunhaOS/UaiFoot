use proptest::prelude::*;
use uaifoot_rules::{
    DiaDoAno, EntrySource, LeagueDef, PointsDef, PrizeRule, Tiebreaker, Turnos, ZoneDef, ZoneKind,
};

use super::*;

type R = Result<(), Box<dyn std::error::Error>>;

const FASE: FaseId = FaseId {
    competicao: CompetitionId(1),
    fase: 0,
};

const TODOS: [Tiebreaker; 8] = [
    Tiebreaker::Points,
    Tiebreaker::Wins,
    Tiebreaker::GoalDiff,
    Tiebreaker::GoalsFor,
    Tiebreaker::HeadToHead,
    Tiebreaker::FewestRedCards,
    Tiebreaker::FewestYellowCards,
    Tiebreaker::DrawLot,
];

fn def(n: u16, turnos: Turnos) -> LeagueDef {
    let mut def = LeagueDef {
        entrada: EntrySource::Fixed(n),
        turnos,
        datas: Vec::new(),
        pontos: PointsDef::default(),
        desempates: TODOS.to_vec(),
        zonas: Vec::new(),
        premios: Vec::new(),
        folga_prevista: n % 2 == 1,
        zera_pontos: true,
    };
    def.datas = (0u16..)
        .map(|i| DiaDoAno {
            // 28 dias por mes; so os testes de `validate` passam de dezembro
            mes: u8::try_from(1 + i / 28).unwrap_or(u8::MAX),
            dia: u8::try_from(1 + i % 28).unwrap_or(1),
        })
        .take(def.rodadas())
        .collect();
    def
}

fn clubs(n: u32) -> Vec<ClubId> {
    (1..=n).map(ClubId).collect()
}

fn dates(def: &LeagueDef) -> Result<Vec<Date>, CoreError> {
    def.datas
        .iter()
        .map(|d| Date::new(2027, d.mes, d.dia))
        .collect()
}

fn jogo(m: u32, v: u32, gm: u8, gv: u8) -> PartidaLiga {
    PartidaLiga {
        mandante: ClubId(m),
        visitante: ClubId(v),
        gols_mandante: gm,
        gols_visitante: gv,
        vermelhos: [0; 2],
        amarelos: [0; 2],
    }
}

fn ordem(
    def: &LeagueDef,
    partidas: Vec<PartidaLiga>,
    seed: u64,
    temporada: u16,
) -> Result<Vec<u32>, CoreError> {
    let rec = LeagueRecord {
        partidas,
        ..Default::default()
    };
    let ids = clubs(u32::from(def.clubes()));
    Ok(classificar(def, &ids, &rec, seed, FASE, temporada)?
        .iter()
        .map(|l| l.clube.0)
        .collect())
}

/// Com so `criterio` entre os pontos e o sorteio, os clubes saem em `esperado`
/// (relativo entre si) com qualquer seed.
fn decide(criterio: Tiebreaker, n: u16, partidas: &[PartidaLiga], esperado: &[u32]) -> R {
    let mut d = def(n, Turnos::TurnoEReturno);
    d.desempates = vec![Tiebreaker::Points, criterio, Tiebreaker::DrawLot];
    for seed in 0..20 {
        let mut o = ordem(&d, partidas.to_vec(), seed, 2027)?;
        o.retain(|c| esperado.contains(c));
        assert_eq!(o, esperado, "{criterio:?} seed {seed}");
    }
    Ok(())
}

#[test]
fn vitorias_decidem() -> R {
    // 1: tres empates; 2: uma vitoria; ambos com 3 pontos
    let jogos = [
        jogo(1, 3, 0, 0),
        jogo(1, 4, 0, 0),
        jogo(3, 1, 0, 0),
        jogo(2, 4, 1, 0),
    ];
    decide(Tiebreaker::Wins, 4, &jogos, &[2, 1])
}

#[test]
fn saldo_e_gols_pro_decidem() -> R {
    decide(
        Tiebreaker::GoalDiff,
        4,
        &[jogo(1, 3, 1, 0), jogo(2, 4, 5, 0)],
        &[2, 1],
    )?;
    decide(
        Tiebreaker::GoalsFor,
        4,
        &[jogo(1, 3, 1, 0), jogo(2, 4, 3, 2)],
        &[2, 1],
    )
}

#[test]
fn confronto_direto_considera_pontos_saldo_e_gols_do_subgrupo() -> R {
    // pontos: 2 venceu 1; a goleada de 1 fora do subgrupo nao conta
    decide(
        Tiebreaker::HeadToHead,
        4,
        &[jogo(2, 1, 1, 0), jogo(1, 3, 9, 0)],
        &[2, 1],
    )?;
    // saldo: uma vitoria para cada lado, a de 2 por mais
    decide(
        Tiebreaker::HeadToHead,
        2,
        &[jogo(1, 2, 1, 0), jogo(2, 1, 3, 0)],
        &[2, 1],
    )?;
    // gols: ciclo a tres, saldo zero para todos; 4, 3 e 5 gols
    decide(
        Tiebreaker::HeadToHead,
        4,
        &[jogo(1, 2, 1, 0), jogo(2, 3, 3, 2), jogo(3, 1, 2, 1)],
        &[3, 2, 1],
    )
}

#[test]
fn menos_cartoes_decidem() -> R {
    let mut vermelho = jogo(1, 2, 1, 1);
    vermelho.vermelhos = [1, 0];
    vermelho.amarelos = [0, 5];
    decide(Tiebreaker::FewestRedCards, 2, &[vermelho], &[2, 1])?;
    let mut amarelo = jogo(1, 2, 1, 1);
    amarelo.amarelos = [2, 1];
    decide(Tiebreaker::FewestYellowCards, 2, &[amarelo], &[2, 1])
}

#[test]
fn a_ordem_dos_desempates_vem_do_pack() -> R {
    // 2 venceu o confronto; 1 tem o melhor saldo
    let jogos = vec![jogo(2, 1, 1, 0), jogo(1, 3, 9, 0)];
    let mut d = def(3, Turnos::TurnoEReturno);
    let primeiro = |d: &LeagueDef| ordem(d, jogos.clone(), 1, 2027).map(|o| o.first().copied());
    d.desempates = vec![
        Tiebreaker::Points,
        Tiebreaker::GoalDiff,
        Tiebreaker::DrawLot,
    ];
    assert_eq!(primeiro(&d)?, Some(1));
    d.desempates = vec![
        Tiebreaker::Points,
        Tiebreaker::HeadToHead,
        Tiebreaker::DrawLot,
    ];
    assert_eq!(primeiro(&d)?, Some(2));
    Ok(())
}

#[test]
fn sorteio_depende_so_da_seed_e_da_fase() -> R {
    let d = def(6, Turnos::Unico);
    let base = ordem(&d, Vec::new(), 5, 2027)?;
    assert_eq!(base, ordem(&d, Vec::new(), 5, 2027)?);
    // a ordem de entrada dos clubes nao muda o resultado
    let mut invertidos = clubs(6);
    invertidos.reverse();
    let t = classificar(&d, &invertidos, &LeagueRecord::default(), 5, FASE, 2027)?;
    assert_eq!(base, t.iter().map(|l| l.clube.0).collect::<Vec<_>>());
    let mut por_seed = BTreeSet::new();
    let mut por_temporada = BTreeSet::new();
    for i in 0..20u16 {
        por_seed.insert(ordem(&d, Vec::new(), u64::from(i), 2027)?);
        por_temporada.insert(ordem(&d, Vec::new(), 5, 2027 + i)?);
    }
    assert!(por_seed.len() > 1 && por_temporada.len() > 1);
    Ok(())
}

#[test]
fn pontos_vem_do_pack() -> R {
    let mut d = def(3, Turnos::Unico);
    d.pontos = PointsDef {
        vitoria: 2,
        empate: 2,
        derrota: 1,
    };
    let rec = LeagueRecord {
        partidas: vec![jogo(1, 2, 1, 0), jogo(1, 3, 0, 0)],
        ..Default::default()
    };
    let t = classificar(&d, &clubs(3), &rec, 1, FASE, 2027)?;
    let pontos: BTreeMap<u32, u32> = t.iter().map(|l| (l.clube.0, l.pontos)).collect();
    assert_eq!(pontos, [(1, 4), (2, 1), (3, 2)].into());
    Ok(())
}

#[test]
fn turno_e_returno_de_20_clubes_tem_38_rodadas() -> R {
    let d = def(20, Turnos::TurnoEReturno);
    let r = gerar_rodadas(&d, &clubs(20), &dates(&d)?, 7, FASE)?;
    assert_eq!(r.len(), 38);
    let mut pares = BTreeSet::new();
    for rodada in &r {
        assert_eq!(rodada.jogos.len(), 10);
        let mut vistos = BTreeSet::new();
        for &(h, a) in &rodada.jogos {
            assert!(vistos.insert(h) && vistos.insert(a), "clube repete");
            assert!(pares.insert((h, a)), "mando repetido");
        }
    }
    assert_eq!(pares.len(), 380);
    let comandos = comandos_de_calendario(&r, "padrao", FASE)?;
    let tmps: BTreeSet<u32> = comandos.iter().map(Command::entity_raw_id).collect();
    assert_eq!(tmps.len(), 380);
    assert_eq!(tmps.first(), Some(&(1 << 20)));
    Ok(())
}

#[test]
fn mandos_do_turno_sao_equilibrados_e_ha_folga_no_impar() -> R {
    for n in 2..=21u16 {
        let d = def(n, Turnos::Unico);
        for seed in 0..5 {
            let r = gerar_rodadas(&d, &clubs(n.into()), &dates(&d)?, seed, FASE)?;
            let mut saldo: BTreeMap<ClubId, i32> = BTreeMap::new();
            let mut pares = BTreeSet::new();
            for rodada in &r {
                assert_eq!(rodada.jogos.len(), usize::from(n / 2));
                for &(h, a) in &rodada.jogos {
                    assert!(pares.insert((h.min(a), h.max(a))));
                    *saldo.entry(h).or_default() += 1;
                    *saldo.entry(a).or_default() -= 1;
                }
            }
            assert_eq!(pares.len(), usize::from(n) * usize::from(n - 1) / 2);
            assert!(saldo.values().all(|s| s.abs() <= 1), "n={n} {saldo:?}");
        }
    }
    Ok(())
}

#[test]
fn mandos_alternam_na_temporada_inteira() -> R {
    for n in 4..=21u16 {
        let d = def(n, Turnos::TurnoEReturno);
        for seed in 0..50 {
            let r = gerar_rodadas(&d, &clubs(n.into()), &dates(&d)?, seed, FASE)?;
            // clube -> (ultimo lado, sequencia atual)
            let mut lados: BTreeMap<ClubId, (bool, u32)> = BTreeMap::new();
            for rodada in &r {
                for &(h, a) in &rodada.jogos {
                    for (clube, casa) in [(h, true), (a, false)] {
                        let atual = lados.entry(clube).or_insert((casa, 0));
                        atual.1 = if atual.0 == casa { atual.1 + 1 } else { 1 };
                        atual.0 = casa;
                        assert!(atual.1 <= 4, "n={n} seed={seed} {clube:?}");
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn datas_curtas_longas_ou_trocadas_sao_recusadas() -> R {
    let d = def(4, Turnos::Unico);
    let certas = dates(&d)?;
    let gerar = |datas: &[Date]| gerar_rodadas(&d, &clubs(4), datas, 1, FASE);
    assert!(gerar(&certas).is_ok());
    let curtas = certas.get(..2).ok_or("curtas")?.to_vec();
    let mut longas = certas.clone();
    longas.push(Date::new(2027, 12, 1)?);
    let mut trocadas = certas.clone();
    trocadas.swap(0, 1);
    for datas in [curtas, longas, trocadas] {
        assert_eq!(
            gerar(&datas),
            Err(CoreError::InvalidCompetition {
                motivo: "datas insuficientes ou fora de ordem"
            })
        );
    }
    Ok(())
}

#[test]
fn mais_de_256_clubes_sao_recusados() {
    assert_eq!(def(256, Turnos::Unico).validate(), Ok(()));
    for n in [257, u16::MAX] {
        let mut d = def(4, Turnos::Unico);
        d.entrada = EntrySource::Fixed(n);
        assert_eq!(d.validate(), Err("a liga precisa de 2 a 256 clubes"));
    }
}

#[test]
fn calendario_e_deterministico_e_os_mandos_dependem_da_seed() -> R {
    let d = def(6, Turnos::Unico);
    let rodadas = |seed| gerar_rodadas(&d, &clubs(6), &dates(&d)?, seed, FASE);
    assert_eq!(rodadas(1)?, rodadas(1)?);
    let base = rodadas(0)?;
    let mut mudou = false;
    for seed in 1..10 {
        mudou |= rodadas(seed)? != base;
    }
    assert!(mudou);
    Ok(())
}

#[test]
fn definicoes_invalidas_sao_recusadas() {
    let recusa = |muda: fn(&mut LeagueDef), motivo: &'static str| {
        let mut d = def(4, Turnos::Unico);
        assert_eq!(d.validate(), Ok(()));
        muda(&mut d);
        assert_eq!(d.validate(), Err(motivo), "{d:?}");
    };
    fn zona(from_pos: u16, to_pos: u16) -> ZoneDef {
        ZoneDef {
            from_pos,
            to_pos,
            label: "Z".to_owned(),
            kind: ZoneKind::Neutral,
        }
    }
    recusa(|d| d.desempates.clear(), "lista de desempates vazia");
    recusa(
        |d| d.desempates = vec![Tiebreaker::Points],
        "o ultimo desempate deve ser o sorteio",
    );
    recusa(
        |d| d.desempates = vec![Tiebreaker::DrawLot],
        "os desempates precisam incluir Points",
    );
    recusa(
        |d| d.desempates.insert(0, Tiebreaker::Points),
        "desempate repetido",
    );
    recusa(
        |d| d.entrada = EntrySource::Fixed(1),
        "a liga precisa de 2 a 256 clubes",
    );
    recusa(
        |d| d.entrada = EntrySource::Fixed(3),
        "numero impar de clubes sem folga prevista",
    );
    recusa(
        |d| d.datas.swap(0, 1),
        "datas das rodadas fora de ordem ou repetidas",
    );
    recusa(
        |d| d.datas.truncate(2),
        "a liga precisa de exatamente uma data por rodada",
    );
    recusa(
        |d| d.pontos.empate = 4,
        "a vitoria nao pode valer menos que o empate",
    );
    recusa(|d| d.zonas = vec![zona(1, 5)], "zona fora da tabela");
    recusa(|d| d.zonas = vec![zona(0, 1)], "zona fora da tabela");
    recusa(
        |d| d.zonas = vec![zona(1, 2), zona(2, 3)],
        "zonas sobrepostas",
    );
    recusa(
        |d| {
            d.premios = vec![PrizeRule {
                posicao: 0,
                valor: 1,
            }];
        },
        "premio para posicao fora da tabela",
    );
    recusa(
        |d| {
            d.premios = vec![PrizeRule {
                posicao: 5,
                valor: 1,
            }];
        },
        "premio para posicao fora da tabela",
    );
}

#[test]
fn entradas_incoerentes_sao_erro() -> R {
    let d = def(4, Turnos::Unico);
    let rec = LeagueRecord::default();
    let invalida = |motivo| Err(CoreError::InvalidCompetition { motivo });
    let vagas = "numero de clubes difere das vagas da entrada";
    for (ids, motivo) in [
        (clubs(3), vagas),
        (clubs(5), vagas),
        (
            vec![ClubId(1), ClubId(1), ClubId(2), ClubId(3)],
            "clube repetido",
        ),
    ] {
        assert_eq!(
            classificar(&d, &ids, &rec, 1, FASE, 2027).map(|_| ()),
            invalida(motivo)
        );
        assert_eq!(
            gerar_rodadas(&d, &ids, &dates(&d)?, 1, FASE).map(|_| ()),
            invalida(motivo)
        );
    }
    for (partidas, motivo) in [
        (vec![jogo(1, 9, 1, 0)], "partida com clube fora da fase"),
        // contra si mesmo cai no mesmo ramo (e motivo) de clube fora da fase
        (vec![jogo(1, 1, 1, 0)], "partida com clube fora da fase"),
        (
            vec![jogo(1, 2, 1, 0), jogo(1, 2, 0, 0)],
            "partida ja registrada",
        ),
    ] {
        assert_eq!(ordem(&d, partidas, 1, 2027).map(|_| ()), invalida(motivo));
    }
    Ok(())
}

#[test]
fn tmp_ref_que_nao_cabe_e_erro() -> R {
    assert!(matches!(
        tmp_ref(
            FaseId {
                competicao: CompetitionId(1 << 12),
                fase: 0
            },
            0
        ),
        Err(crate::CoreError::InvalidCompetition {
            motivo: "(competicao, fase, chave) nao cabe no TmpRef"
        })
    ));
    assert!(matches!(
        tmp_ref(
            FaseId {
                competicao: CompetitionId(0),
                fase: 16
            },
            0
        ),
        Err(crate::CoreError::InvalidCompetition {
            motivo: "(competicao, fase, chave) nao cabe no TmpRef"
        })
    ));
    assert!(matches!(
        tmp_ref(FASE, 1 << 16),
        Err(crate::CoreError::InvalidCompetition {
            motivo: "(competicao, fase, chave) nao cabe no TmpRef"
        })
    ));
    assert_eq!(tmp_ref(FASE, 65_535)?, TmpRef(0x0010_FFFF));
    Ok(())
}

#[test]
fn registrar_acumula_disciplina_e_gols_ou_nada_muda() -> R {
    let d = def(2, Turnos::TurnoEReturno);
    let resultado = MatchResult {
        gols_mandante: 2,
        gols_visitante: 0,
        acrescimos: [0; 2],
        penaltis: None,
        vencedor_desempate: None,
    };
    let atuacao = |jogador, clube, gols, amarelos, vermelho| Atuacao {
        clube: ClubId(clube),
        gols,
        amarelos,
        vermelho,
        ..Atuacao::nova(PlayerId(jogador))
    };
    let sumula = [atuacao(10, 1, 2, 1, false), atuacao(20, 2, 0, 2, true)];
    let mut rec = LeagueRecord::default();
    let mandos = (ClubId(1), ClubId(2));
    rec.registrar(&d, &clubs(2), mandos, &resultado, &sumula)?;
    assert_eq!(
        rec.partidas,
        [PartidaLiga {
            vermelhos: [0, 1],
            amarelos: [1, 2],
            ..jogo(1, 2, 2, 0)
        }]
    );
    rec.registrar(&d, &clubs(2), (ClubId(2), ClubId(1)), &resultado, &sumula)?;
    assert_eq!(rec.gols, [(PlayerId(10), (ClubId(1), 4))].into());

    let antes = rec.clone();
    // repetida, contra si mesmo, fora da fase, lista errada, atuacao estranha
    let fora = [atuacao(30, 3, 1, 0, false)];
    for (ids, mandos, sumula, motivo) in [
        (clubs(2), mandos, &sumula[..], "partida ja registrada"),
        (
            clubs(2),
            (ClubId(1), ClubId(1)),
            &sumula[..],
            // contra si mesmo divide o ramo (e o motivo) de clube fora da fase
            "partida com clube fora da fase",
        ),
        (
            clubs(2),
            (ClubId(1), ClubId(3)),
            &sumula[..],
            "partida com clube fora da fase",
        ),
        (
            clubs(3),
            mandos,
            &sumula[..],
            "numero de clubes difere das vagas da entrada",
        ),
        (
            vec![ClubId(1), ClubId(1)],
            mandos,
            &sumula[..],
            "clube repetido",
        ),
        (
            clubs(2),
            mandos,
            &fora[..],
            "atuacao de clube fora da partida",
        ),
    ] {
        assert_eq!(
            rec.registrar(&d, &ids, mandos, &resultado, sumula),
            Err(CoreError::InvalidCompetition { motivo })
        );
    }
    assert_eq!(rec, antes);
    Ok(())
}

#[test]
fn artilharia_ordena_por_gols_e_depois_por_id() {
    let mut rec = LeagueRecord::default();
    rec.gols.insert(PlayerId(1), (ClubId(1), 3));
    rec.gols.insert(PlayerId(2), (ClubId(2), 5));
    rec.gols.insert(PlayerId(3), (ClubId(1), 3));
    let a = artilharia(&rec);
    assert_eq!(a.iter().map(|x| x.jogador.0).collect::<Vec<_>>(), [2, 1, 3]);
}

proptest! {
    #[test]
    fn invariantes_da_tabela(
        n in 2u32..8,
        (derrota, empate, vitoria) in (0u8..3, 0u8..3, 0u8..3)
            .prop_map(|(d, e, v)| (d, e, e + v)),
        jogos in proptest::collection::btree_map(
            (0u32..8, 0u32..8),
            (0u8..6, 0u8..6, 0u16..3, 0u16..3),
            0..40,
        ),
        seed in any::<u64>(),
    ) {
        let mut d = def(u16::try_from(n)?, Turnos::TurnoEReturno);
        d.pontos = PointsDef { vitoria, empate, derrota };
        let ids = clubs(n);
        let mut rec = LeagueRecord::default();
        for (&(m, v), &(gm, gv, vm, vv)) in &jogos {
            if m == v || m >= n || v >= n { continue; }
            let mut p = jogo(m + 1, v + 1, gm, gv);
            p.vermelhos = [vm, vv];
            rec.partidas.push(p);
        }
        let t = classificar(&d, &ids, &rec, seed, FASE, 2027)
            .map_err(|e| TestCaseError::fail(e.to_string()))?;
        let again = classificar(&d, &ids, &rec, seed, FASE, 2027)
            .map_err(|e| TestCaseError::fail(e.to_string()))?;
        prop_assert_eq!(&t, &again);
        prop_assert_eq!(t.len(), ids.len());
        let total = rec.partidas.len();
        let decididos = rec.partidas.iter().filter(|p| p.gols_mandante != p.gols_visitante).count();
        let empatados = total - decididos;
        let esperado = decididos * (usize::from(vitoria) + usize::from(derrota))
            + empatados * 2 * usize::from(empate);
        prop_assert_eq!(t.iter().map(|l| l.pontos as usize).sum::<usize>(), esperado);
        prop_assert_eq!(t.iter().map(|l| usize::from(l.vitorias)).sum::<usize>(), decididos);
        prop_assert_eq!(t.iter().map(|l| usize::from(l.derrotas)).sum::<usize>(), decididos);
        prop_assert_eq!(t.iter().map(Linha::saldo).sum::<i64>(), 0);
        for (i, l) in t.iter().enumerate() {
            prop_assert_eq!(usize::from(l.posicao), i + 1);
        }
        prop_assert!(t.windows(2).all(|w| w[0].pontos >= w[1].pontos));
    }
}
