use super::*;
use crate::match_sim::tests::world;
use crate::{MatchId, MatchResult, Stadium, StadiumId};

/// O mundo de teste com um estádio de 40 mil lugares e o jogo 0 oficial.
pub(crate) fn mundo() -> Result<World, CoreError> {
    let mut w = world()?;
    let nome = w.nomes.intern("Estádio")?;
    w.estadios.insert(
        StadiumId(0),
        Stadium {
            origem: None,
            nome,
            capacidade: 40_000,
        },
    )?;
    w.partidas.get_mut(MatchId(0))?.tipo = TipoPartida::Liga;
    Ok(w)
}

fn jogo(w: &World) -> Result<Fixture, CoreError> {
    Ok(w.partidas.get(MatchId(0))?.clone())
}

fn com_precos(w: &mut World, fator_pct: i64) {
    let r = referencia(w, ClubId(0)).map(|p| p * fator_pct / 100);
    w.gestao.config_estadio.insert(
        ClubId(0),
        ConfigEstadio {
            precos: Some(r),
            ..ConfigEstadio::default()
        },
    );
}

#[test]
fn sectors_split_the_pack_capacity() -> Result<(), CoreError> {
    let w = mundo()?;
    let e = estadio(&w, ClubId(0));
    assert_eq!(e.capacidade(), 40_000);
    assert_eq!(e.lugares, [24_000, 10_000, 2_000, 4_000]);
    Ok(())
}

#[test]
fn higher_prices_empty_the_stands_but_members_still_come() -> Result<(), CoreError> {
    let mut w = mundo()?;
    let f = jogo(&w)?;
    let normal = publico(&w, &f);
    com_precos(&mut w, 300);
    let caro = publico(&w, &f);
    com_precos(&mut w, 50);
    let barato = publico(&w, &f);
    assert!(barato.total() > normal.total() && normal.total() > caro.total());
    assert!(caro.total() >= caro.socios && caro.socios > 0);
    assert!(normal.total() <= normal.capacidade);
    // fator casa cresce com o público
    let fator = |w: &World| fator_casa_bps(w, &f).unwrap_or(0);
    let barato_fc = fator(&w);
    com_precos(&mut w, 300);
    assert!(barato_fc > fator(&w));
    // preço caro pesa na torcida, barato agrada
    assert!(delta_torcida(&w, ClubId(0)) < 0);
    com_precos(&mut w, 50);
    assert!(delta_torcida(&w, ClubId(0)) > 0);
    Ok(())
}

#[test]
fn good_form_and_rivalry_fill_the_stadium() -> Result<(), CoreError> {
    let mut w = mundo()?;
    let f = jogo(&w)?;
    let base = publico(&w, &f).total();
    let passado = |w: &mut World, id: u32, gols: (u8, u8)| -> Result<(), CoreError> {
        let mut p = f.clone();
        p.data = f.data.add_days(-(id as i32))?;
        p.resultado = Some(MatchResult {
            gols_mandante: gols.0,
            gols_visitante: gols.1,
            acrescimos: [0; 2],
            penaltis: None,
            vencedor_desempate: None,
        });
        w.partidas.insert(MatchId(100 + id), p)?;
        Ok(())
    };
    let mut vencendo = w.clone();
    for i in 1..=5 {
        passado(&mut vencendo, i, (2, 0))?;
        passado(&mut w, i, (0, 2))?;
    }
    let (bem, mal) = (publico(&vencendo, &f).total(), publico(&w, &f).total());
    assert!(bem > base && base > mal, "{bem} {base} {mal}");
    let mut classico = mundo()?;
    classico.clubes.get_mut(ClubId(0))?.rivais.push(ClubId(1));
    assert!(publico(&classico, &f).total() > base);
    Ok(())
}

#[test]
fn a_work_costs_cash_closes_seats_and_then_adds_them() -> Result<(), CoreError> {
    let mut w = mundo()?;
    w.gestao.financas.insert(
        ClubId(0),
        super::financas::FinancasClube::novo(Money(2_000_000_000)),
    );
    let r = regras(&w);
    let tipo = TipoObra::AmpliacaoArquibancada;
    let custo = custo_obra(&r, &estadio(&w, ClubId(0)), tipo);
    iniciar_obra(&mut w, ClubId(0), tipo)?;
    let e = estadio(&w, ClubId(0));
    assert_eq!(
        w.gestao.financas[&ClubId(0)].caixa.0,
        2_000_000_000 - custo.0
    );
    assert!(e.disponiveis(&r)[0] < e.lugares[0]);
    // a mesma obra não começa de novo
    assert!(pode_obra(&w, ClubId(0), tipo).is_err());
    assert!(obras_prontas(&w).is_empty());
    w.data = e.obras[0].fim;
    assert_eq!(obras_prontas(&w), vec![(ClubId(0), tipo)]);
    concluir_obra(&mut w, ClubId(0), tipo);
    let e = estadio(&w, ClubId(0));
    assert_eq!(e.lugares[0], 24_000 + r.obras[tipo.indice()].lugares);
    assert_eq!(e.disponiveis(&r), e.lugares);
    // CT sobe de nível e custa mais no seguinte
    let antes = custo_obra(&r, &e, TipoObra::Ct);
    iniciar_obra(&mut w, ClubId(0), TipoObra::Ct)?;
    concluir_obra(&mut w, ClubId(0), TipoObra::Ct);
    let e = estadio(&w, ClubId(0));
    assert_eq!(e.ct, 1);
    assert!(custo_obra(&r, &e, TipoObra::Ct) > antes);
    // sem caixa, não começa
    assert!(pode_obra(&w, ClubId(0), TipoObra::Cobertura).is_err());
    Ok(())
}
