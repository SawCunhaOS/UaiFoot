use std::collections::{BTreeMap, BTreeSet};

use proptest::prelude::*;
use uaifoot_rules::{
    DiaDoAno, EntrySource, GroupConstraint, GroupsDef, LeagueDef, Pairing, PointsDef, StageDef,
    Tiebreaker, Turnos,
};

use super::*;
use crate::match_sim::tests::world;
use crate::{Chave, Competition, Confronto, Liga, MatchId, PartidaLiga, Slug};

type R = Result<(), Box<dyn std::error::Error>>;

const FASE: FaseId = FaseId {
    competicao: CompetitionId(0),
    fase: 0,
};

fn liga(entrada: EntrySource, turnos: Turnos) -> LeagueDef {
    LeagueDef {
        entrada,
        turnos,
        datas: Vec::new(),
        pontos: PointsDef::default(),
        desempates: vec![Tiebreaker::Points, Tiebreaker::DrawLot],
        zonas: Vec::new(),
        premios: Vec::new(),
        folga_prevista: false,
        zera_pontos: true,
    }
}

fn grupos(
    clubes: u16,
    grupos: u16,
    turnos: Turnos,
    pareamento: Pairing,
    max_per_state: Option<u16>,
) -> GroupsDef {
    let mut def = GroupsDef {
        liga: liga(EntrySource::Fixed(clubes), turnos),
        grupos,
        restricao: GroupConstraint {
            max_per_state,
            regional: true,
            potes: false,
        },
        pareamento,
        classificacao_geral: false,
    };
    def.liga.datas = (1..=30)
        .map(|dia| DiaDoAno { mes: 4, dia })
        .chain((1..=31).map(|dia| DiaDoAno { mes: 5, dia }))
        .take(def.rodadas())
        .collect();
    def
}

fn datas(def: &GroupsDef) -> Result<Vec<Date>, CoreError> {
    def.liga
        .datas
        .iter()
        .map(|d| Date::new(2027, d.mes, d.dia))
        .collect()
}

const UFS: [&str; 40] = [
    "AA", "AB", "AC", "AD", "AE", "AF", "AG", "AH", "AI", "AJ", "AK", "AL", "AM", "AN", "AO", "AP",
    "AQ", "AR", "AS", "AT", "AU", "AV", "AW", "AX", "AY", "AZ", "BA", "BB", "BC", "BD", "BE", "BF",
    "BG", "BH", "BI", "BJ", "BK", "BL", "BM", "BN",
];

/// `por_uf[i]` clubes da UF `i`; as UFs pares sao do norte.
fn candidatos(por_uf: &[usize]) -> Vec<Candidato<'static>> {
    let ufs = por_uf
        .iter()
        .enumerate()
        .flat_map(|(i, &n)| std::iter::repeat_n(i, n));
    (0u32..)
        .zip(ufs)
        .map(|(id, uf)| Candidato {
            clube: ClubId(id),
            regiao: Some(if uf % 2 == 0 { "norte" } else { "sul" }),
            estado: UFS.get(uf).copied(),
            pais: None,
            rank: 1_000 - id,
        })
        .collect()
}

fn maior_da_uf(grupos: &[Vec<ClubId>], c: &[Candidato]) -> usize {
    grupos
        .iter()
        .flat_map(|g| {
            let mut por_uf = BTreeMap::new();
            for id in g {
                let uf = c.iter().find(|c| c.clube == *id).and_then(|c| c.estado);
                *por_uf.entry(uf).or_insert(0usize) += 1;
            }
            por_uf.into_values()
        })
        .max()
        .unwrap_or(0)
}

fn data() -> Result<Date, CoreError> {
    Date::new(2027, 4, 1)
}

#[test]
fn noventa_e_seis_clubes_em_16_grupos_com_teto_de_3_por_uf() -> R {
    let def = grupos(96, 16, Turnos::TurnoEReturno, Pairing::IntraGroup, Some(3));
    // uma UF no limite exato (16 * 3), o que travaria um preenchimento ingenuo
    for por_uf in [
        vec![48, 20, 10, 8, 6, 4],
        vec![4; 24],
        vec![1, 1, 1, 1, 1, 1, 1, 1, 40, 48],
    ] {
        let c = candidatos(&por_uf);
        let formados = formar_grupos(&def, &c, 7, FASE, data()?)?;
        assert_eq!(formados.len(), 16);
        assert!(formados.iter().all(|g| g.len() == 6));
        let todos: BTreeSet<_> = formados.iter().flatten().collect();
        assert_eq!(todos.len(), 96);
        assert!(maior_da_uf(&formados, &c) <= 3, "{por_uf:?}");
        // a ordem dos candidatos nao muda nada
        let invertidos: Vec<_> = c.iter().rev().copied().collect();
        assert_eq!(
            formar_grupos(&def, &invertidos, 7, FASE, data()?)?,
            formados
        );
        let rodadas = gerar_rodadas_de_grupos(&def, &formados, &datas(&def)?, 7, FASE)?;
        assert_eq!(rodadas.len(), 10);
        assert!(rodadas.iter().all(|r| r.jogos.len() == 48));
        assert_eq!(
            rodadas.iter().map(|r| r.jogos.len()).sum::<usize>(),
            def.jogos()
        );
    }
    // 49 clubes de uma UF nao cabem em 16 grupos de ate 3
    let c = candidatos(&[49, 47]);
    assert!(matches!(
        formar_grupos(&def, &c, 7, FASE, data()?),
        Err(crate::CoreError::InvalidCompetition {
            motivo: "clubes demais de uma UF para o teto por grupo"
        })
    ));
    // com teto, todo clube precisa de UF
    let mut c = candidatos(&[4; 24]);
    if let Some(primeiro) = c.first_mut() {
        primeiro.estado = None;
    }
    assert!(matches!(
        formar_grupos(&def, &c, 7, FASE, data()?),
        Err(crate::CoreError::InvalidCompetition {
            motivo: "clube sem UF numa fase com teto por estado"
        })
    ));
    Ok(())
}

/// 32 clubes em 8 grupos: o pais `i` tem `por_pais[i]` clubes.
fn de_paises(por_pais: &[usize]) -> Vec<Candidato<'static>> {
    let paises = por_pais
        .iter()
        .enumerate()
        .flat_map(|(i, &n)| std::iter::repeat_n(i, n));
    (0u32..)
        .zip(paises)
        .map(|(id, p)| Candidato {
            clube: ClubId(id),
            regiao: None,
            estado: None,
            pais: Some(NationId(u32::try_from(p).unwrap_or(u32::MAX))),
            rank: u32::MAX,
        })
        .collect()
}

/// O maior numero de clubes de um mesmo pais num grupo.
fn maior_do_pais(grupos: &[Vec<ClubId>], c: &[Candidato]) -> usize {
    grupos
        .iter()
        .flat_map(|g| {
            let mut por_pais = BTreeMap::new();
            for id in g {
                let p = c.iter().find(|c| c.clube == *id).and_then(|c| c.pais);
                *por_pais.entry(p).or_insert(0usize) += 1;
            }
            por_pais.into_values()
        })
        .max()
        .unwrap_or(0)
}

#[test]
fn continental_nao_poe_dois_do_mesmo_pais_no_grupo() -> R {
    let mut def = grupos(32, 8, Turnos::Unico, Pairing::IntraGroup, None);
    def.restricao.regional = false;
    // Libertadores: 7 brasileiros, 6 argentinos e o resto espalhado
    let c = de_paises(&[7, 6, 4, 4, 3, 3, 2, 2, 1]);
    for seed in 0..50 {
        let g = formar_grupos(&def, &c, seed, FASE, data()?)?;
        assert_eq!(maior_do_pais(&g, &c), 1, "seed {seed}");
    }
    let sorteio = |seed| data().and_then(|d| formar_grupos(&def, &c, seed, FASE, d));
    assert_eq!(sorteio(3)?, sorteio(3)?);
    assert_ne!(sorteio(3)?, sorteio(4)?);
    Ok(())
}

#[test]
fn pais_com_mais_clubes_que_grupos_reparte_o_excedente() -> R {
    let mut def = grupos(32, 8, Turnos::Unico, Pairing::IntraGroup, None);
    def.restricao.regional = false;
    // 12 de um pais em 8 grupos: ate 2 por grupo, nunca 3
    let c = de_paises(&[12, 8, 6, 6]);
    for seed in 0..50 {
        let g = formar_grupos(&def, &c, seed, FASE, data()?)?;
        assert_eq!(maior_do_pais(&g, &c), 2, "seed {seed}");
    }
    Ok(())
}

#[test]
fn regional_agrupa_por_regiao_e_o_sorteio_depende_da_seed() -> R {
    let mut def = grupos(16, 4, Turnos::Unico, Pairing::IntraGroup, None);
    let c = candidatos(&[4, 4, 4, 4]);
    for g in formar_grupos(&def, &c, 1, FASE, data()?)? {
        let regioes: BTreeSet<_> = g
            .iter()
            .filter_map(|id| c.iter().find(|c| c.clube == *id)?.regiao)
            .collect();
        assert_eq!(regioes.len(), 1);
    }
    def.restricao.regional = false;
    let sorteio = |seed| data().and_then(|d| formar_grupos(&def, &c, seed, FASE, d));
    assert_eq!(sorteio(1)?, sorteio(1)?);
    let base = sorteio(0)?;
    let mut mudou = false;
    for seed in 1..10 {
        mudou |= sorteio(seed)? != base;
    }
    assert!(mudou);
    Ok(())
}

#[test]
fn cruzamento_enfrenta_so_o_grupo_vizinho() -> R {
    for (turnos, vezes) in [(Turnos::Unico, 1), (Turnos::TurnoEReturno, 2)] {
        // grupos de 3 e de 4: tambem com tamanho impar ninguem folga
        for n in [3u16, 4] {
            let def = grupos(n * 4, 4, turnos, Pairing::CrossGroup, None);
            let clubes: Vec<ClubId> = (0..u32::from(n) * 4).map(ClubId).collect();
            let g: Vec<Vec<ClubId>> = clubes.chunks(n.into()).map(<[_]>::to_vec).collect();
            for seed in 0..4 {
                let rodadas = gerar_rodadas_de_grupos(&def, &g, &datas(&def)?, seed, FASE)?;
                assert_eq!(rodadas.len(), usize::from(n) * vezes);
                let grupo = |c: ClubId| c.0 / u32::from(n);
                let mut mandos = BTreeSet::new();
                for r in &rodadas {
                    let em_campo: BTreeSet<_> = r.jogos.iter().flat_map(|&(a, b)| [a, b]).collect();
                    assert_eq!(em_campo.len(), clubes.len());
                    for &(m, v) in &r.jogos {
                        // 0 x 1 e 2 x 3
                        assert_eq!(grupo(m) ^ 1, grupo(v));
                        assert!(mandos.insert((m, v)), "mando repetido");
                    }
                }
                assert_eq!(mandos.len(), def.jogos());
                for &c in &clubes {
                    let casa = mandos.iter().filter(|j| j.0 == c).count();
                    let fora = mandos.iter().filter(|j| j.1 == c).count();
                    assert!(casa.abs_diff(fora) <= 1, "{c:?}: {casa} x {fora}");
                }
            }
        }
    }
    let impar = grupos(12, 3, Turnos::Unico, Pairing::CrossGroup, None);
    assert!(matches!(
        impar.validate(),
        Err("o cruzamento precisa de um numero par de grupos")
    ));
    Ok(())
}

/// Frente FC: contra todos os outros grupos. Paulista (4 grupos de 4: 12
/// jogos), Mineiro real (3 de 4: 8 jogos), a formula 10 do Brasfoot (4 de 5:
/// 15 jogos) e 3 grupos de 3 (com folga), em turno unico e com returno.
#[test]
fn contra_os_outros_grupos_cada_um_enfrenta_todos_de_fora_uma_vez() -> R {
    // (grupos, tamanho, jogos por clube no turno, alguem folga)
    for (g, n, jogos, folga) in [
        (4u16, 4u16, 12, false),
        (3, 4, 8, false),
        (4, 5, 15, false),
        (3, 3, 6, true),
    ] {
        for (turnos, vezes) in [(Turnos::Unico, 1), (Turnos::TurnoEReturno, 2)] {
            let mut def = grupos(g * n, g, turnos, Pairing::OtherGroups, None);
            def.liga.folga_prevista = folga;
            def.validate()?;
            let clubes: Vec<ClubId> = (0..u32::from(g * n)).map(ClubId).collect();
            let gr: Vec<Vec<ClubId>> = clubes.chunks(n.into()).map(<[_]>::to_vec).collect();
            let grupo = |c: ClubId| c.0 / u32::from(n);
            for seed in 0..4 {
                let rodadas = gerar_rodadas_de_grupos(&def, &gr, &datas(&def)?, seed, FASE)?;
                assert_eq!(rodadas.len(), def.rodadas());
                let mut mandos = BTreeSet::new();
                for r in &rodadas {
                    let em_campo: Vec<_> = r.jogos.iter().flat_map(|&(a, b)| [a, b]).collect();
                    let unicos: BTreeSet<_> = em_campo.iter().collect();
                    assert_eq!(unicos.len(), em_campo.len(), "clube duas vezes na rodada");
                    if !folga {
                        assert_eq!(em_campo.len(), clubes.len(), "{g}x{n}: alguem folgou");
                    }
                    for &(m, v) in &r.jogos {
                        assert_ne!(grupo(m), grupo(v), "jogo dentro do grupo");
                        assert!(mandos.insert((m, v)), "mando repetido");
                    }
                }
                assert_eq!(mandos.len(), def.jogos());
                for &c in &clubes {
                    let casa = mandos.iter().filter(|j| j.0 == c).count();
                    let fora = mandos.iter().filter(|j| j.1 == c).count();
                    assert_eq!(casa + fora, jogos * vezes, "{g}x{n} {c:?}");
                    // cada adversario de fora uma vez por turno
                    let rivais: BTreeSet<_> = mandos
                        .iter()
                        .filter_map(|&(a, b)| (a == c).then_some(b).or((b == c).then_some(a)))
                        .collect();
                    assert_eq!(rivais.len(), jogos);
                    if n % 2 == 0 {
                        assert!(casa.abs_diff(fora) <= 1, "{g}x{n} {c:?}: {casa} x {fora}");
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn contra_os_outros_grupos_e_deterministico_e_o_sorteio_troca_os_mandos() -> R {
    let def = grupos(16, 4, Turnos::Unico, Pairing::OtherGroups, None);
    let clubes: Vec<ClubId> = (0..16).map(ClubId).collect();
    let gr: Vec<Vec<ClubId>> = clubes.chunks(4).map(<[_]>::to_vec).collect();
    let gerar = |seed| gerar_rodadas_de_grupos(&def, &gr, &datas(&def)?, seed, FASE);
    let base = gerar(7)?;
    assert_eq!(base, gerar(7)?);
    let mut mudou = false;
    for seed in 0..10 {
        mudou |= gerar(seed)? != base;
    }
    assert!(mudou);
    Ok(())
}

#[test]
fn contra_os_outros_grupos_pede_dois_grupos_e_folga_com_tudo_impar() {
    let um = grupos(4, 1, Turnos::Unico, Pairing::OtherGroups, None);
    assert!(matches!(
        um.validate(),
        Err("o jogo contra os outros grupos precisa de 2 grupos ou mais")
    ));
    let impar = grupos(9, 3, Turnos::Unico, Pairing::OtherGroups, None);
    assert!(matches!(
        impar.validate(),
        Err("numero impar de clubes sem folga prevista")
    ));
}

/// Oito clubes `c0..c7` numa competicao de uma liga de 8 (a `base`).
fn mundo() -> Result<World, Box<dyn std::error::Error>> {
    let mut w = world()?;
    for n in 0..8 {
        w.clubes.get_mut(ClubId(n))?.origem = Some(Slug::try_from(format!("c{n}"))?);
    }
    let mut base = liga(EntrySource::Fixed(4), Turnos::Unico);
    base.datas = (1..=3).map(|dia| DiaDoAno { mes: 4, dia }).collect();
    let def = CompetitionDef {
        id: "base".to_owned(),
        nome: "base".to_owned(),
        regras: "padrao".to_owned(),
        participantes: (0..4).map(|n| format!("c{n}")).collect(),
        estado: Some("MG".to_owned()),
        serie: None,
        renovacao: None,
        valid_from: 2027,
        valid_until: None,
        var_disponivel: false,
        var_padrao_ativo: false,
        impedimento_semiautomatico: false,
        var_revisa_escanteio: false,
        window: None,
        world_cup_pause: false,
        exclude_continental: false,
        virada: None,
        divisao: None,
        fases: vec![StageDef::League(base)],
    };
    w.competicoes
        .insert(CompetitionId(0), Competition { origem: None, def })?;
    w.calendario.competicoes = vec!["base".to_owned()];
    w.calendario.ranking_cbf = [1, 7, 0, 6, 5, 4].iter().map(|n| format!("c{n}")).collect();
    Ok(w)
}

/// `m` vence `v` por `gols` a 0.
fn jogo(m: u32, v: u32, gols: u8) -> PartidaLiga {
    PartidaLiga {
        mandante: ClubId(m),
        visitante: ClubId(v),
        gols_mandante: gols,
        gols_visitante: 0,
        vermelhos: [0; 2],
        amarelos: [0; 2],
    }
}

/// A liga `base` encerrada: o de menor `ClubId` vence cada jogo.
fn encerrada() -> Liga {
    let registro = crate::LeagueRecord {
        partidas: (0..4)
            .flat_map(|m| (m + 1..4).map(move |v| jogo(m, v, 1)))
            .collect(),
        gols: BTreeMap::new(),
    };
    Liga {
        temporada: 2027,
        clubes: (0..4).map(ClubId).collect(),
        registro,
        grupos: Vec::new(),
        herdado: Vec::new(),
    }
}

#[test]
fn entradas_por_origem_esperam_o_fim_e_saltam_quem_ja_entrou() -> R {
    let mut w = mundo()?;
    let def = w.competicoes.get(CompetitionId(0))?.def.clone();
    let origem = |from_rank, to_rank| EntrySource::FromOutcome {
        comp_id: "base".to_owned(),
        stage_idx: 0,
        from_rank,
        to_rank,
    };
    let estadual = EntrySource::StateQualifiers {
        state: "MG".to_owned(),
        slots: 2,
    };
    let ranking = |count, exclude: bool| EntrySource::CbfRanking {
        from_rank: 1,
        count,
        exclude_comp: exclude.then(|| "base".to_owned()),
    };
    let resolve = |w: &World, e: &EntrySource| resolver_entrada(w, 1, &def, e, 2027);
    let ids = |v: &[u32]| Some(v.iter().copied().map(ClubId).collect::<Vec<_>>());

    // o ranking sem a `base` nao depende de resultado
    assert_eq!(resolve(&w, &ranking(3, true))?, ids(&[7, 6, 5]));
    assert_eq!(resolve(&w, &origem(1, 2))?, None);
    assert_eq!(resolve(&w, &estadual)?, None);
    // um jogo a menos: ainda nao terminou
    let mut aberta = encerrada();
    aberta.registro.partidas.pop();
    w.ligas.insert(FASE, aberta);
    assert_eq!(resolve(&w, &origem(1, 2))?, None);

    w.ligas.insert(FASE, encerrada());
    assert_eq!(resolve(&w, &origem(2, 3))?, ids(&[1, 2]));
    // as fontes seguem a ordem do pack e o ranking salta quem ja entrou
    let combinada = EntrySource::Combined(vec![estadual.clone(), ranking(3, false)]);
    assert_eq!(resolve(&w, &combinada)?, ids(&[0, 1, 7, 6, 5]));
    // o resultado de outra temporada nao serve
    assert_eq!(resolver_entrada(&w, 1, &def, &estadual, 2028)?, None);
    // ranking curto e origem fora do calendario sao erro, nao clube a menos
    assert!(matches!(
        resolve(&w, &ranking(9, false)),
        Err(crate::CoreError::InvalidCompetition {
            motivo: "a origem nao tem clubes para todas as vagas"
        })
    ));
    w.calendario.competicoes.clear();
    assert!(matches!(
        resolve(&w, &origem(1, 2)),
        Err(crate::CoreError::InvalidCompetition {
            motivo: "entrada sem competicao de origem no calendario"
        })
    ));
    Ok(())
}

fn fase(n: u16) -> FaseId {
    FaseId { fase: n, ..FASE }
}

fn de(comp: &str, stage_idx: u8, from_rank: u16, to_rank: u16) -> EntrySource {
    EntrySource::FromOutcome {
        comp_id: comp.to_owned(),
        stage_idx,
        from_rank,
        to_rank,
    }
}

fn estadual(slots: u16) -> EntrySource {
    EntrySource::StateQualifiers {
        state: "MG".to_owned(),
        slots,
    }
}

fn ids(v: &[u32]) -> Vec<ClubId> {
    v.iter().copied().map(ClubId).collect()
}

/// [`mundo`] com as `fases` dadas na `base`.
fn mundo_com(fases: Vec<StageDef>) -> Result<World, Box<dyn std::error::Error>> {
    let mut w = mundo()?;
    w.competicoes.get_mut(CompetitionId(0))?.def.fases = fases;
    Ok(w)
}

fn resolve(w: &World, entrada: &EntrySource) -> Result<Option<Vec<ClubId>>, CoreError> {
    let def = &w.competicoes.get(CompetitionId(0))?.def;
    resolver_entrada(w, 1, def, entrada, 2027)
}

fn eliminatoria(entrada: EntrySource) -> uaifoot_rules::EliminationDef {
    uaifoot_rules::EliminationDef {
        entrada,
        jogos: uaifoot_rules::LegMode::Single,
        mando: uaifoot_rules::HomeRule::Draw,
        sorteio: uaifoot_rules::DrawConstraint::Open,
        datas: Vec::new(),
    }
}

/// `(clube, clube, vencedor)`.
fn confronto((a, b, vencedor): (u32, u32, Option<u32>)) -> Confronto {
    Confronto {
        clubes: [ClubId(a), ClubId(b)],
        ida: MatchId(0),
        volta: None,
        vencedor: vencedor.map(ClubId),
    }
}

#[test]
fn a_chave_classifica_do_campeao_aos_eliminados_so_quando_termina() -> R {
    let mut w = mundo_com(vec![StageDef::Knockout(eliminatoria(EntrySource::Fixed(
        4,
    )))])?;
    let primeira = vec![confronto((0, 3, Some(3))), confronto((1, 2, Some(2)))];
    let mut chave = Chave {
        temporada: 2027,
        clubes: ids(&[0, 1, 2, 3]),
        rodadas: vec![primeira],
    };
    // so a primeira rodada, e depois a decisao ainda sem vencedor
    for decisao in [None, Some(vec![confronto((3, 2, None))])] {
        chave.rodadas.extend(decisao);
        w.chaves.insert(FASE, chave.clone());
        assert_eq!(resolve(&w, &de("base", 0, 1, 4))?, None);
        assert_eq!(resolve(&w, &estadual(2))?, None);
    }
    if let Some(ultima) = chave.rodadas.last_mut() {
        *ultima = vec![confronto((3, 2, Some(2)))];
    }
    w.chaves.insert(FASE, chave);
    // campeao, vice e os eliminados da primeira rodada por campanha
    assert_eq!(resolve(&w, &de("base", 0, 1, 4))?, Some(ids(&[2, 3, 0, 1])));
    assert_eq!(resolve(&w, &estadual(4))?, Some(ids(&[2, 3, 0, 1])));
    Ok(())
}

#[test]
fn a_vaga_de_quem_ja_entrou_passa_ao_seguinte() -> R {
    let mut w = mundo()?;
    w.ligas.insert(FASE, encerrada());
    let entrada = EntrySource::Combined(vec![estadual(2), de("base", 0, 1, 2)]);
    assert_eq!(resolve(&w, &entrada)?, Some(ids(&[0, 1, 2, 3])));
    // sem clubes para repassar, e erro
    let entrada = EntrySource::Combined(vec![estadual(3), de("base", 0, 1, 2)]);
    assert!(matches!(
        resolve(&w, &entrada),
        Err(crate::CoreError::InvalidCompetition {
            motivo: "a origem nao tem clubes para todas as vagas"
        })
    ));
    Ok(())
}

#[test]
fn o_classificado_continental_cede_a_vaga_por_origem_e_por_estadual() -> R {
    let mut w = mundo()?;
    w.ligas.insert(FASE, encerrada());
    w.calendario.conmebol = vec!["c0".to_owned()];
    // sem a flag a lista nao pesa
    assert_eq!(resolve(&w, &estadual(2))?, Some(ids(&[0, 1])));
    w.competicoes
        .get_mut(CompetitionId(0))?
        .def
        .exclude_continental = true;
    assert_eq!(resolve(&w, &de("base", 0, 1, 2))?, Some(ids(&[1, 2])));
    assert_eq!(resolve(&w, &estadual(2))?, Some(ids(&[1, 2])));
    Ok(())
}

#[test]
fn o_campeao_da_final_lidera_a_competicao_mesmo_vice_da_liga() -> R {
    let base = mundo()?
        .competicoes
        .get(CompetitionId(0))?
        .def
        .fases
        .clone();
    let mut fases = base;
    fases.push(StageDef::Final(eliminatoria(de("base", 0, 1, 2))));
    let mut w = mundo_com(fases)?;
    w.ligas.insert(FASE, encerrada());
    assert_eq!(resolve(&w, &estadual(3))?, None);
    w.chaves.insert(
        fase(1),
        Chave {
            temporada: 2027,
            clubes: ids(&[0, 1]),
            rodadas: vec![vec![confronto((0, 1, Some(1)))]],
        },
    );
    assert_eq!(resolve(&w, &estadual(3))?, Some(ids(&[1, 0, 2])));
    Ok(())
}

#[test]
fn excluir_uma_competicao_em_fases_tira_todos_os_que_entram_de_fora() -> R {
    let mut fases = mundo()?
        .competicoes
        .get(CompetitionId(0))?
        .def
        .fases
        .clone();
    // a final recebe o campeao da liga e um clube de fora (o 2o do ranking, c7)
    fases.push(StageDef::Final(eliminatoria(EntrySource::Combined(vec![
        de("base", 0, 1, 1),
        EntrySource::CbfRanking {
            from_rank: 2,
            count: 1,
            exclude_comp: None,
        },
    ]))));
    let w = mundo_com(fases)?;
    let ranking = EntrySource::CbfRanking {
        from_rank: 1,
        count: 3,
        exclude_comp: Some("base".to_owned()),
    };
    // nenhuma fase terminou; saem c0..c3 (participantes) e c7
    assert!(w.ligas.is_empty() && w.chaves.is_empty());
    assert_eq!(resolve(&w, &ranking)?, Some(ids(&[6, 5, 4])));
    Ok(())
}

#[test]
fn a_mesma_posicao_entre_grupos_ordena_por_campanha() -> R {
    let def = grupos(4, 2, Turnos::Unico, Pairing::IntraGroup, None);
    let mut w = mundo_com(vec![StageDef::Groups(def)])?;
    let mut liga = encerrada();
    liga.grupos = vec![ids(&[0, 1]), ids(&[2, 3])];
    liga.registro.partidas = vec![jogo(0, 1, 1), jogo(2, 3, 5)];
    w.ligas.insert(FASE, liga);
    assert_eq!(resolve(&w, &de("base", 0, 1, 1))?, Some(ids(&[2])));
    assert_eq!(resolve(&w, &de("base", 0, 1, 4))?, Some(ids(&[2, 0, 1, 3])));
    Ok(())
}

/// Frente S7: com `classificacao_geral`, o 2o de um grupo forte passa o 1o
/// de um grupo fraco (a tabela geral do playoff de acesso do Brasfoot).
#[test]
fn classificacao_geral_ordena_todos_por_campanha() -> R {
    let mut def = grupos(6, 2, Turnos::Unico, Pairing::IntraGroup, None);
    let mut liga = encerrada();
    liga.clubes = ids(&[0, 1, 2, 3, 4, 5]);
    liga.grupos = vec![ids(&[0, 1, 2]), ids(&[3, 4, 5])];
    // grupo A: c0 6 pontos, c1 3 (saldo +1); grupo B: os tres com 3 (saldo 0)
    liga.registro.partidas = vec![
        jogo(0, 1, 1),
        jogo(0, 2, 1),
        jogo(1, 2, 2),
        jogo(3, 4, 1),
        jogo(4, 5, 1),
        jogo(5, 3, 1),
    ];
    let mut w = mundo_com(vec![StageDef::Groups(def.clone())])?;
    w.ligas.insert(FASE, liga.clone());
    let por_leva = resolve(&w, &de("base", 0, 1, 2))?.ok_or("sem ordem")?;
    assert_ne!(
        por_leva,
        ids(&[0, 1]),
        "por leva, o 2o e o lider do outro grupo"
    );
    def.classificacao_geral = true;
    let mut w = mundo_com(vec![StageDef::Groups(def)])?;
    w.ligas.insert(FASE, liga);
    assert_eq!(resolve(&w, &de("base", 0, 1, 2))?, Some(ids(&[0, 1])));
    Ok(())
}

#[test]
fn potes_seguem_a_ordem_da_entrada_sem_sorteio() -> R {
    let mut def = grupos(8, 2, Turnos::Unico, Pairing::OtherGroups, None);
    def.restricao.potes = true;
    let grupos = super::grupos_pela_ordem(&def, &ids(&[7, 6, 5, 4, 3, 2, 1, 0]))?;
    assert_eq!(grupos, vec![ids(&[7, 5, 3, 1]), ids(&[6, 4, 2, 0])]);
    assert!(super::grupos_pela_ordem(&def, &ids(&[1, 2])).is_err());
    Ok(())
}

/// Frente PQ: com os clubes da lista do pack, os potes seguem a lista (a 1a
/// temporada e os grupos padrao do Paulista); com outro clube (acesso), saem
/// pela forca do elenco, do mais forte ao mais fraco, e nao pela entrada.
#[test]
fn potes_seguem_o_pack_e_depois_a_forca() -> R {
    let mut w = mundo()?;
    let def = w.competicoes.get(CompetitionId(0))?.def.clone();
    assert_eq!(
        super::ordem_dos_potes(&w, &def, &ids(&[3, 2, 1, 0])),
        ids(&[0, 1, 2, 3])
    );
    // c4 subiu no lugar de c3; sem elenco, c0 a c2 sao os mais fracos
    for n in 0..3 {
        w.clubes.get_mut(ClubId(n))?.profissionais.clear();
    }
    assert_eq!(
        super::ordem_dos_potes(&w, &def, &ids(&[0, 1, 2, 4])),
        ids(&[4, 0, 1, 2])
    );
    Ok(())
}

/// A `base` com a liga e mais duas que herdam, a segunda das `origens` dadas.
fn mundo_que_herda(origens: EntrySource) -> Result<World, Box<dyn std::error::Error>> {
    let herda = |entrada| {
        let mut l = liga(entrada, Turnos::Unico);
        l.zera_pontos = false;
        StageDef::League(l)
    };
    let mut fases = mundo()?
        .competicoes
        .get(CompetitionId(0))?
        .def
        .fases
        .clone();
    fases.push(herda(de("base", 0, 1, 2)));
    fases.push(herda(origens));
    let mut w = mundo_com(fases)?;
    let mut primeira = encerrada();
    for p in &mut primeira.registro.partidas {
        p.vermelhos = [1, 0];
        p.amarelos = [2, 1];
    }
    w.ligas.insert(FASE, primeira);
    // a segunda fase: c1 vence c0 por 3 a 0, em cima do que trouxeram
    let herdado = herdar_campanha(&w, fase(1), 2027, &ids(&[0, 1]))?;
    let mut volta = jogo(1, 0, 3);
    volta.vermelhos = [0, 1];
    volta.amarelos = [4, 5];
    let mut segunda = encerrada();
    segunda.clubes = ids(&[0, 1]);
    segunda.registro.partidas = vec![volta];
    segunda.herdado = herdado;
    w.ligas.insert(fase(1), segunda);
    Ok(w)
}

#[test]
fn a_campanha_herdada_acumula_e_a_fase_mais_adiante_prevalece() -> R {
    // c0: 3 vitorias na primeira e a derrota na segunda
    let acumulada = Linha {
        clube: ClubId(0),
        posicao: 0,
        jogos: 4,
        vitorias: 3,
        empates: 0,
        derrotas: 1,
        gols_pro: 3,
        gols_contra: 3,
        pontos: 9,
        vermelhos: 4,
        amarelos: 11,
    };
    let (antes, depois) = (de("base", 0, 3, 4), de("base", 1, 1, 2));
    for origens in [vec![antes.clone(), depois.clone()], vec![depois, antes]] {
        let w = mundo_que_herda(EntrySource::Combined(origens))?;
        let herdado = herdar_campanha(&w, fase(2), 2027, &ids(&[0, 1, 2, 3]))?;
        assert_eq!(herdado.first(), Some(&acumulada));
        // c2 so jogou a primeira
        assert_eq!(herdado.get(2).map(|l| (l.jogos, l.pontos)), Some((3, 3)));
    }
    Ok(())
}

proptest! {
    /// Havendo solucao sob o teto, a distribuicao a encontra.
    #[test]
    fn toda_distribuicao_viavel_forma_grupos(
        ufs in prop::collection::vec(0usize..8, 24),
        teto in 1u16..=4,
        regional in any::<bool>(),
        seed in any::<u64>(),
    ) {
        let mut por_uf = [0usize; 8];
        for uf in ufs {
            por_uf[uf] += 1;
        }
        let mut def = grupos(24, 6, Turnos::Unico, Pairing::IntraGroup, Some(teto));
        def.restricao.regional = regional;
        let c = candidatos(&por_uf);
        let formados = data().and_then(|d| formar_grupos(&def, &c, seed, FASE, d));
        let viavel = por_uf.iter().all(|&n| n <= 6 * usize::from(teto));
        prop_assert_eq!(formados.is_ok(), viavel);
        if let Ok(g) = formados {
            prop_assert!(g.iter().all(|g| g.len() == 4));
            prop_assert!(maior_da_uf(&g, &c) <= usize::from(teto));
        }
    }
}

#[test]
fn fr59_potes_poem_um_de_cada_pote_em_cada_grupo() -> R {
    let def = grupos(16, 4, Turnos::Unico, Pairing::IntraGroup, None);
    let ranking: Vec<ClubId> = (0..16).map(ClubId).collect();
    let formados = grupos_por_potes(&def, &ranking, 7, FASE, data()?)?;
    assert_eq!(formados.len(), 4);
    for g in &formados {
        // o k-esimo do grupo vem do pote k (ids 4k..4k+3)
        let potes: Vec<u32> = g.iter().map(|c| c.0 / 4).collect();
        assert_eq!(potes, vec![0, 1, 2, 3]);
    }
    let todos: BTreeSet<_> = formados.iter().flatten().collect();
    assert_eq!(todos.len(), 16);
    assert_eq!(
        grupos_por_potes(&def, &ranking, 7, FASE, data()?)?,
        formados
    );
    assert!(matches!(
        grupos_por_potes(&def, &ranking[..15], 7, FASE, data()?),
        Err(crate::CoreError::InvalidCompetition {
            motivo: "clubes em numero diferente das vagas"
        })
    ));
    Ok(())
}

/// Frente LB: 32 clubes de uma Libertadores, os 4 ultimos vindos da fase
/// anterior da propria competicao (`lib`, fase 2).
fn libertadores_de_32() -> (CompetitionDef, GroupsDef) {
    let mut def = grupos(32, 8, Turnos::TurnoEReturno, Pairing::IntraGroup, None);
    def.restricao.regional = false;
    def.liga.entrada = EntrySource::Combined(vec![
        EntrySource::ContinentalQualifiers {
            from_pos: 1,
            to_pos: 28,
        },
        EntrySource::FromOutcome {
            comp_id: "lib".to_owned(),
            stage_idx: 2,
            from_rank: 1,
            to_rank: 4,
        },
    ]);
    let comp = CompetitionDef {
        id: "lib".to_owned(),
        nome: "lib".to_owned(),
        regras: "padrao".to_owned(),
        participantes: Vec::new(),
        estado: None,
        serie: None,
        renovacao: None,
        valid_from: 2027,
        valid_until: None,
        var_disponivel: false,
        var_padrao_ativo: false,
        impedimento_semiautomatico: false,
        var_revisa_escanteio: false,
        window: None,
        world_cup_pause: false,
        exclude_continental: false,
        virada: None,
        divisao: None,
        fases: vec![StageDef::Groups(def.clone())],
    };
    (comp, def)
}

/// Frente LB (regulamento da Conmebol): 4 potes de 8, o 1o pelo ranking e os
/// 4 da fase anterior no ultimo; um clube de cada pote por grupo e nenhum
/// grupo com dois do mesmo pais, salvo os da fase anterior.
#[test]
fn continental_sorteia_por_potes_sem_compatriotas() -> R {
    let (comp, def) = libertadores_de_32();
    // 7 brasileiros e 6 argentinos entre os diretos; os 4 da fase anterior
    // (28 a 31) sao todos brasileiros
    let c = de_paises(&[7, 6, 4, 4, 3, 2, 1, 1, 4]);
    let pais: BTreeMap<ClubId, NationId> = c
        .iter()
        .filter_map(|c| Some((c.clube, c.pais?)))
        .map(|(id, p)| {
            let p = if id.0 >= 28 { NationId(0) } else { p };
            (id, p)
        })
        .collect();
    let clubes: Vec<ClubId> = c.iter().map(|c| c.clube).collect();
    // o clube 20 lidera o ranking: pote 1
    let ranking = [(ClubId(20), 30)];
    let potes = potes_continentais(&comp, &def, &clubes, &ranking);
    assert_eq!(potes.len(), 4);
    assert!(potes.iter().all(|p| p.len() == 8));
    assert_eq!(potes[0][0], (ClubId(20), false));
    assert!(potes[3][4..].iter().all(|&(c, livre)| c.0 >= 28 && livre));
    for seed in 0..50 {
        let g = grupos_dos_potes(&def, &potes, |c| pais.get(&c).copied(), seed, FASE, data()?);
        assert_eq!(g.len(), 8);
        for grupo in &g {
            assert_eq!(grupo.len(), 4, "seed {seed}");
            // um de cada pote
            for (k, pote) in potes.iter().enumerate() {
                let n = grupo
                    .iter()
                    .filter(|c| pote.iter().any(|p| p.0 == **c))
                    .count();
                assert_eq!(n, 1, "seed {seed} pote {k}");
            }
            let diretos: Vec<NationId> = grupo
                .iter()
                .filter(|c| c.0 < 28)
                .filter_map(|c| pais.get(c).copied())
                .collect();
            let unicos: BTreeSet<_> = diretos.iter().collect();
            assert_eq!(unicos.len(), diretos.len(), "seed {seed}: {grupo:?}");
        }
    }
    let sorteio = |seed| {
        data().map(|d| grupos_dos_potes(&def, &potes, |c| pais.get(&c).copied(), seed, FASE, d))
    };
    assert_eq!(sorteio(3)?, sorteio(3)?);
    assert_ne!(sorteio(3)?, sorteio(4)?);
    Ok(())
}
