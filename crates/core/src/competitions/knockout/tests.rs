use std::collections::BTreeSet;

use uaifoot_rules::{DiaDoAno, EntrySource, MAX_CLUBES_CHAVE, StageDef};

use super::*;
use crate::CompetitionId;

type R = Result<(), Box<dyn std::error::Error>>;

const FASE: FaseId = FaseId {
    competicao: CompetitionId(1),
    fase: 0,
};

fn def(n: u16, sorteio: DrawConstraint, jogos: LegMode, mando: HomeRule) -> EliminationDef {
    EliminationDef {
        entrada: EntrySource::Fixed(n),
        jogos,
        mando,
        sorteio,
        datas: Vec::new(),
    }
}

fn clubs(n: u32) -> Vec<ClubId> {
    (1..=n).map(ClubId).collect()
}

fn sortear(sorteio: DrawConstraint, seed: u64) -> Result<Vec<[u32; 2]>, CoreError> {
    let d = def(8, sorteio, LegMode::Single, HomeRule::Draw);
    let data = Date::new(2027, 3, 1)?;
    Ok(sortear_chave(&d, &clubs(8), seed, FASE, data)?
        .into_iter()
        .map(|par| par.map(|c| c.0))
        .collect())
}

#[test]
fn sorteio_repete_com_a_seed_e_obedece_os_potes() -> R {
    for modo in [DrawConstraint::Open, DrawConstraint::TwoPots] {
        let mut distintos = BTreeSet::new();
        for seed in 0..40 {
            let pares = sortear(modo, seed)?;
            assert_eq!(pares, sortear(modo, seed)?);
            let todos: BTreeSet<u32> = pares.iter().flatten().copied().collect();
            assert_eq!(todos.len(), 8);
            // o melhor do par vem primeiro
            assert!(pares.iter().all(|[a, b]| a < b));
            if modo == DrawConstraint::TwoPots {
                assert!(pares.iter().all(|&[a, b]| a <= 4 && b > 4), "{pares:?}");
            }
            distintos.insert(pares);
        }
        assert!(distintos.len() > 1, "{modo:?}");
    }
    Ok(())
}

#[test]
fn cruzamento_fixo_segue_a_campanha_sem_sorteio() -> R {
    let esperado = vec![[1, 8], [4, 5], [2, 7], [3, 6]];
    for seed in 0..5 {
        assert_eq!(sortear(DrawConstraint::Seeded, seed)?, esperado);
    }
    Ok(())
}

#[test]
fn mandos_seguem_a_regra() -> R {
    let par = [ClubId(1), ClubId(2)];
    let mut rng = stream(1, PROP_MANDOS_CHAVE, Date::new(2027, 1, 1)?, FASE);
    let campanha = |jogos| def(2, DrawConstraint::Open, jogos, HomeRule::BetterSeed);
    // jogo unico em casa; ida e volta, a volta em casa
    let unico = mando_da_ida(&campanha(LegMode::Single), par, &mut rng)?;
    let ida = mando_da_ida(&campanha(LegMode::TwoLegs), par, &mut rng)?;
    assert_eq!((unico, ida), (par, [ClubId(2), ClubId(1)]));
    let sorteado = def(2, DrawConstraint::Open, LegMode::Single, HomeRule::Draw);
    let mandantes: BTreeSet<_> = (0..40)
        .map(|_| mando_da_ida(&sorteado, par, &mut rng))
        .collect::<Result<_, _>>()?;
    assert_eq!(mandantes.len(), 2);
    Ok(())
}

fn placar(m: u8, v: u8, vencedor: Option<u32>) -> MatchResult {
    MatchResult {
        gols_mandante: m,
        gols_visitante: v,
        acrescimos: [0; 2],
        penaltis: vencedor.map(|_| [5, 4]),
        vencedor_desempate: vencedor.map(ClubId),
    }
}

#[test]
fn agregado_sem_gol_fora_e_empate_nos_penaltis() -> R {
    let par = [ClubId(1), ClubId(2)];
    // 1x0 na ida e 3x2 na volta: 3 a 3, e o gol fora do clube 1 nao decide
    let ida = placar(1, 0, None);
    let volta = placar(3, 2, Some(2));
    assert_eq!(agregado(&ida, Some(&volta)), [3, 3]);
    assert_eq!(resolve_tie(par, &ida, Some(&volta))?, ClubId(2));
    // sem empate manda a soma, mesmo perdendo a volta
    let volta = placar(1, 0, None);
    assert_eq!(
        resolve_tie(par, &placar(3, 0, None), Some(&volta))?,
        ClubId(1)
    );
    // o clube 1 desiste da volta liderando o agregado: o W.O. avanca o 2
    let wo = placar(3, 0, Some(2));
    assert_eq!(agregado(&placar(5, 0, None), Some(&wo)), [5, 3]);
    assert_eq!(resolve_tie(par, &placar(5, 0, None), Some(&wo))?, ClubId(2));
    // jogo unico
    assert_eq!(resolve_tie(par, &placar(0, 2, None), None)?, ClubId(2));
    assert_eq!(resolve_tie(par, &placar(1, 1, Some(1)), None)?, ClubId(1));
    // empate sem penaltis, ou com um clube de fora, nao avanca ninguem
    for vencedor in [None, Some(9)] {
        assert!(matches!(
            resolve_tie(par, &placar(1, 1, vencedor), None),
            Err(CoreError::InvalidBracket { .. })
        ));
    }
    Ok(())
}

#[test]
fn recusa_chave_sem_pares() -> R {
    let data = Date::new(2027, 1, 1)?;
    for (n, clubes) in [(5, clubs(5)), (3, clubs(3)), (4, clubs(3))] {
        let d = def(n, DrawConstraint::Open, LegMode::Single, HomeRule::Draw);
        assert!(matches!(
            sortear_chave(&d, &clubes, 1, FASE, data),
            Err(CoreError::InvalidBracket { .. })
        ));
    }
    // o cruzamento fixo so existe numa potencia de 2
    let d = def(6, DrawConstraint::Seeded, LegMode::Single, HomeRule::Draw);
    assert!(matches!(
        sortear_chave(&d, &clubs(6), 1, FASE, data),
        Err(crate::CoreError::InvalidBracket {
            motivo: "a chave precisa de um numero par de clubes, como a fase pede"
        })
    ));
    // um playoff de uma rodada aceita qualquer numero par
    let d = def(6, DrawConstraint::Open, LegMode::Single, HomeRule::Draw);
    assert_eq!(sortear_chave(&d, &clubs(6), 1, FASE, data)?.len(), 3);
    let d = def(2, DrawConstraint::Open, LegMode::Single, HomeRule::Draw);
    let repetido = [ClubId(1), ClubId(1)];
    assert!(matches!(
        sortear_chave(&d, &repetido, 1, FASE, data),
        Err(crate::CoreError::InvalidBracket {
            motivo: "clube repetido"
        })
    ));
    Ok(())
}

#[test]
fn a_definicao_da_fase_exige_chave_e_datas_certas() {
    let com_datas = |n: u16, jogos, quantas: u8| {
        let mut d = def(n, DrawConstraint::Open, jogos, HomeRule::Draw);
        d.datas = (1..=quantas).map(|dia| DiaDoAno { mes: 3, dia }).collect();
        d
    };
    let ok = |s: StageDef| s.validate().is_ok();
    assert!(ok(StageDef::Knockout(com_datas(8, LegMode::Single, 3))));
    assert!(ok(StageDef::Knockout(com_datas(8, LegMode::TwoLegs, 6))));
    assert!(ok(StageDef::Playoff(com_datas(4, LegMode::TwoLegs, 2))));
    assert!(ok(StageDef::Final(com_datas(2, LegMode::Single, 1))));
    assert!(!ok(StageDef::Knockout(com_datas(8, LegMode::Single, 2))));
    assert!(!ok(StageDef::Knockout(com_datas(6, LegMode::Single, 2))));
    assert!(!ok(StageDef::Playoff(com_datas(3, LegMode::Single, 1))));
    assert!(ok(StageDef::Playoff(com_datas(28, LegMode::Single, 1))));
    let mut cruzado = com_datas(28, LegMode::Single, 1);
    cruzado.sorteio = DrawConstraint::Seeded;
    assert!(!ok(StageDef::Playoff(cruzado)));
    assert!(!ok(StageDef::Final(com_datas(4, LegMode::Single, 1))));
    let mut sem_sede = com_datas(2, LegMode::Single, 1);
    sem_sede.mando = HomeRule::NeutralVenue {
        stadium: String::new(),
    };
    assert!(!ok(StageDef::Final(sem_sede)));
}

#[test]
fn a_definicao_recusa_datas_fora_de_ordem_e_chave_grande_demais() {
    let fase = |n: u16, dias: &[u8]| {
        let mut d = def(n, DrawConstraint::Open, LegMode::Single, HomeRule::Draw);
        d.datas = dias.iter().map(|&dia| DiaDoAno { mes: 3, dia }).collect();
        StageDef::Knockout(d).validate()
    };
    assert!(fase(4, &[1, 2]).is_ok());
    let ordem = Err("datas dos jogos fora de ordem ou repetidas");
    assert_eq!(fase(4, &[2, 1]), ordem);
    assert_eq!(fase(4, &[1, 1]), ordem);
    // 512 e potencia de 2 e traz uma data por rodada: so o teto recusa
    let dias: Vec<u8> = (1..=9).collect();
    assert!(fase(MAX_CLUBES_CHAVE, &dias[..8]).is_ok());
    assert_eq!(
        fase(MAX_CLUBES_CHAVE * 2, &dias),
        Err("a chave precisa de 2 a 256 clubes")
    );
}
