use super::*;
use crate::match_sim::tests::world;
use crate::{Command, System, apply};

#[test]
fn players_without_contract_get_one_and_expired_ones_leave_or_renew() -> Result<(), CoreError> {
    let mut w = world()?;
    let sistema = MercadoDia { seed: 1 };
    for c in sistema.run(&w) {
        apply(&mut w, c)?;
    }
    let (id, k) = w
        .mercado
        .contratos
        .iter()
        .next()
        .map(|(i, k)| (*i, *k))
        .ok_or(CoreError::InvalidRange)?;
    assert!(k.salario.0 > 0 && k.fim > w.data);
    assert_eq!(clube_de(&w, id), Some(k.clube));
    // o contrato vence hoje: a IA renova ou libera, nunca deixa vencido
    w.mercado
        .contratos
        .get_mut(&id)
        .ok_or(CoreError::InvalidRange)?
        .fim = w.data;
    for c in sistema.run(&w) {
        apply(&mut w, c)?;
    }
    match w.mercado.contratos.get(&id) {
        Some(k) => assert!(k.fim > w.data),
        None => assert!(w.mercado.livres.contains(&id) && clube_de(&w, id).is_none()),
    }
    Ok(())
}

#[test]
fn payroll_uses_contract_salaries() -> Result<(), CoreError> {
    let mut w = world()?;
    w.mercado.contratos = contratos_iniciais(&w);
    let (&id, k) = w
        .mercado
        .contratos
        .iter()
        .next()
        .ok_or(CoreError::InvalidRange)?;
    let clube = k.clube;
    let antes = financas::folha(&w, &financas::regras(&w), clube);
    w.mercado
        .contratos
        .get_mut(&id)
        .ok_or(CoreError::InvalidRange)?
        .salario
        .0 += 1_000;
    let depois = financas::folha(&w, &financas::regras(&w), clube);
    assert_eq!(depois.0 - antes.0, 1_000);
    let _ = Command::AdvanceDate;
    Ok(())
}

#[test]
fn closed_window_only_allows_free_agents_and_pre_contracts() -> Result<(), CoreError> {
    let mut w = world()?;
    w.mercado.contratos = contratos_iniciais(&w);
    let (&alvo, k) = w
        .mercado
        .contratos
        .iter()
        .next()
        .ok_or(CoreError::InvalidRange)?;
    let outro = w
        .clubes
        .iter()
        .map(|(id, _)| id)
        .find(|&c| c != k.clube)
        .ok_or(CoreError::InvalidRange)?;
    w.data = Date::new(2027, 5, 10)?;
    assert!(!ofertas::janela_aberta(&w, w.data));
    assert!(matches!(
        ofertas::validar_contratacao(&w, outro, alvo, false),
        Err(crate::CoreError::AcaoInvalida {
            motivo: "janela fechada: só atletas sem contrato"
        })
    ));
    assert!(ofertas::validar_contratacao(&w, outro, alvo, true).is_ok());
    w.data = Date::new(2027, 7, 1)?;
    assert!(ofertas::janela_aberta(&w, w.data));
    assert!(ofertas::validar_contratacao(&w, outro, alvo, false).is_ok());
    assert_eq!(
        ofertas::proxima_janela(&w, Date::new(2027, 9, 1)?),
        Date::new(2028, 1, 5)?
    );
    Ok(())
}

/// `leilao::proximo_lance` (achado 5 da revisão de testes): sem lance, é o
/// mínimo; com lance, é o líder mais o passo (ao menos 100), igual à conta
/// exata sempre que ela cabe em `i64` e saturada quando não cabe.
#[test]
fn proximo_lance_e_a_conta_exata_ou_satura() -> Result<(), CoreError> {
    use proptest::prelude::*;
    use proptest::strategy::ValueTree;
    use proptest::test_runner::TestRunner;

    use super::leilao::Leilao;
    use crate::ClubId;

    // um mundo só para todos os casos (montar um por caso é caro): só o
    // `leilao_incremento_bps` muda; por isso o laço à mão, sem `proptest!`
    let mut w = world()?;
    let valor = prop_oneof![0i64..1_000_000_000_000, any::<i64>(), Just(i64::MAX)];
    let caso = (valor.clone(), proptest::option::of(valor), any::<u16>());
    let mut runner = TestRunner::deterministic();
    for _ in 0..1_024 {
        let (minimo, lider, bps) = caso
            .new_tree(&mut runner)
            .map_err(|_| CoreError::InvalidRange)?
            .current();
        for r in w.regras.values_mut() {
            r.mercado.leilao_incremento_bps = bps;
        }
        let l = Leilao {
            id: 1,
            jogador: PlayerId(1),
            vendedor: ClubId(1),
            lance_minimo: Money(minimo),
            lider: lider.map(|v| (ClubId(2), Money(v))),
            prazo: w.data,
        };
        let lance = l.proximo_lance(&w).0;
        let produto = i128::from(minimo) * i128::from(bps);
        let exato = lider.map_or(i128::from(minimo), |v| {
            i128::from(v) + (produto / 10_000).max(100)
        });
        let caso = format!("minimo {minimo}, lider {lider:?}, bps {bps}");
        if i64::try_from(produto).is_ok()
            && let Ok(e) = i64::try_from(exato)
        {
            assert_eq!(lance, e, "{caso}");
        }
        if let Some(v) = lider {
            assert!(lance > v || lance == i64::MAX, "{caso}");
        } else {
            assert_eq!(lance, minimo, "{caso}");
        }
    }
    Ok(())
}
