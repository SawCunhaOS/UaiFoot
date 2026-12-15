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
