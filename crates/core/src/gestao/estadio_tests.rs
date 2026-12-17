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
            altitude_m: 0,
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
    let normal = publico(&w, 0, &f);
    com_precos(&mut w, 300);
    let caro = publico(&w, 0, &f);
    com_precos(&mut w, 50);
    let barato = publico(&w, 0, &f);
    assert!(barato.total() > normal.total() && normal.total() > caro.total());
    assert!(caro.total() >= caro.socios && caro.socios > 0);
    assert!(normal.total() <= normal.capacidade);
    // fator casa cresce com o público
    let fator = |w: &World| fator_casa_bps(w, 0, &f).unwrap_or(0);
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
    let base = publico(&w, 0, &f).total();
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
    let (bem, mal) = (
        publico(&vencendo, 0, &f).total(),
        publico(&w, 0, &f).total(),
    );
    assert!(bem > base && base > mal, "{bem} {base} {mal}");
    let mut classico = mundo()?;
    classico.clubes.get_mut(ClubId(0))?.rivais.push(ClubId(1));
    assert!(publico(&classico, 0, &f).total() > base);
    Ok(())
}

#[test]
fn a_work_costs_cash_closes_seats_and_then_adds_them() -> Result<(), CoreError> {
    let mut w = mundo()?;
    w.gestao.financas.insert(
        ClubId(0),
        super::financas::FinancasClube::novo(Money(2_000_000_000)),
    );
    let r = regras(&w).into_owned();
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
    assert!(matches!(
        pode_obra(&w, ClubId(0), tipo),
        Err(crate::CoreError::AcaoInvalida {
            motivo: "obra em andamento ou já no máximo"
        })
    ));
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
    assert!(matches!(
        pode_obra(&w, ClubId(0), TipoObra::Cobertura),
        Err(crate::CoreError::AcaoInvalida {
            motivo: "caixa insuficiente para a obra"
        })
    ));
    Ok(())
}

fn regras_mut(w: &mut World) -> Result<&mut RegrasEstadio, CoreError> {
    w.regras
        .values_mut()
        .next()
        .map(|r| &mut r.clubes.estadio)
        .ok_or(CoreError::InvalidRange)
}

#[test]
fn weather_follows_the_season_and_is_deterministic() -> Result<(), CoreError> {
    let w = mundo()?;
    let mut f = jogo(&w)?;
    let mut chuva = [0; 2];
    for (i, mes) in [1u8, 7].into_iter().enumerate() {
        for dia in 1..=28 {
            for clube in 0..10 {
                f.data = Date::new(2027, mes, dia)?;
                f.mandante = ClubId(clube);
                let c = clima(&w, 0, &f);
                assert_eq!(c, clima(&w, 0, &f));
                chuva[i] += u32::from(c == Clima::ChuvaForte || c == Clima::Chuva);
            }
        }
    }
    assert!(chuva[0] > chuva[1], "{chuva:?}");
    Ok(())
}

#[test]
fn a_bad_pitch_and_altitude_hurt_the_game() -> Result<(), CoreError> {
    let w = mundo()?;
    let mut a = ambiente(&w, 0, &jogo(&w)?);
    assert_eq!(efeito_em_campo(&w, &Ambiente::NEUTRO), ([10_000; 2], 0));
    a.clima = Clima::Normal;
    let (bom, _) = efeito_em_campo(&w, &a);
    a.gramado = 20;
    a.altitude_m = 3_600;
    let (ruim, variancia) = efeito_em_campo(&w, &a);
    assert!(ruim[0] < bom[0] && ruim[1] < ruim[0] && variancia > 0);
    Ok(())
}

#[test]
fn home_games_wear_the_pitch_and_shows_pay_rent() -> Result<(), CoreError> {
    let mut w = mundo()?;
    w.gestao
        .financas
        .insert(ClubId(0), super::financas::FinancasClube::novo(Money(0)));
    w.gestao
        .financas
        .insert(ClubId(4), super::financas::FinancasClube::novo(Money(0)));
    w.partidas.get_mut(MatchId(0))?.resultado = Some(MatchResult {
        gols_mandante: 1,
        gols_visitante: 0,
        acrescimos: [0; 2],
        penaltis: None,
        vencedor_desempate: None,
    });
    for id in 1..4 {
        w.partidas.remove(MatchId(id));
    }
    regras_mut(&mut w)?.show_liberado_bps = 10_000;
    w.gestao.config_estadio.insert(
        ClubId(4),
        ConfigEstadio {
            aluguel: true,
            ..ConfigEstadio::default()
        },
    );
    let mut out = Vec::new();
    gramado_e_shows(&w, 0, &mut out);
    let teto = regras(&w).gramado_teto;
    let gastou = out.iter().any(|c| {
        matches!(c, Command::Gestao(crate::ComandoGestao::Gramado { clube: ClubId(0), valor }) if *valor < teto)
    });
    assert!(gastou);
    let aluguel = out.iter().any(|c| {
        matches!(
            c,
            Command::Gestao(crate::ComandoGestao::Lancar {
                clube: ClubId(4),
                categoria: super::financas::Categoria::Aluguel,
                ..
            })
        )
    });
    assert!(aluguel);
    Ok(())
}

#[test]
fn a_small_stadium_misses_the_requirements() -> Result<(), CoreError> {
    let mut w = mundo()?;
    assert!(cumpre_exigencias(&w, ClubId(0)));
    regras_mut(&mut w)?.exigencia_capacidade = [50_000; 5];
    assert!(!cumpre_exigencias(&w, ClubId(0)));
    Ok(())
}

#[test]
fn the_ai_builds_only_with_cash_beyond_the_reserve() -> Result<(), CoreError> {
    let mut w = mundo()?;
    // o estádio abaixo das exigências: a IA amplia a arquibancada
    regras_mut(&mut w)?.exigencia_capacidade = [50_000; 5];
    let obra = |w: &World| {
        let mut out = Vec::new();
        obras_da_ia(w, 0, &mut out);
        out.iter().find_map(|c| match c {
            Command::Gestao(crate::ComandoGestao::IniciarObra {
                clube: ClubId(0),
                tipo,
            }) => Some(*tipo),
            _ => None,
        })
    };
    let r = regras(&w);
    let custo = custo_obra(&r, &estadio(&w, ClubId(0)), TipoObra::AmpliacaoArquibancada);
    let folha = super::financas::folha(&w, &super::financas::regras(&w), ClubId(0));
    let reserva = folha.0 * i64::from(r.ia_obra_reserva_meses);
    let caixa = |w: &mut World, v: i64| {
        w.gestao
            .financas
            .insert(ClubId(0), super::financas::FinancasClube::novo(Money(v)));
    };
    caixa(&mut w, custo.0 + reserva - 1);
    assert_eq!(obra(&w), None, "a obra comeria a reserva");
    caixa(&mut w, custo.0 + reserva);
    assert_eq!(obra(&w), Some(TipoObra::AmpliacaoArquibancada));
    // com dívida no banco, nada
    w.gestao
        .financas
        .get_mut(&ClubId(0))
        .ok_or(CoreError::InvalidRange)?
        .emprestimo = Some(super::financas::Emprestimo::default());
    assert_eq!(obra(&w), None);
    Ok(())
}
