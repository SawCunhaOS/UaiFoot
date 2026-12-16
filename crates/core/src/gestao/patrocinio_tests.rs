use super::*;
use crate::gestao::estadio::tests::mundo;

fn aplicar_tudo(w: &mut World, out: Vec<Command>) -> Result<(), CoreError> {
    for c in out {
        crate::apply(w, c)?;
    }
    Ok(())
}

fn dia(w: &World) -> Vec<Command> {
    let mut out = Vec::new();
    diario(w, 0, &mut out);
    out
}

#[test]
fn ai_clubs_sign_every_quota_and_get_paid_monthly() -> Result<(), CoreError> {
    let mut w = mundo()?;
    w.gestao
        .financas
        .insert(ClubId(0), financas::FinancasClube::novo(Money::ZERO));
    w.data = Date::new(2027, 2, 1)?;
    let out = dia(&w);
    aplicar_tudo(&mut w, out)?;
    let p = do_clube(&w, ClubId(0));
    assert_eq!(p.contratos.len(), 4);
    assert!(p.ofertas.is_empty());
    let fixo: i64 = p.contratos.iter().map(|c| c.termos.mensal.0).sum();
    assert!(fixo > 0);
    // no dia 1 seguinte o fixo entra no caixa
    w.data = Date::new(2027, 3, 1)?;
    let out = dia(&w);
    aplicar_tudo(&mut w, out)?;
    let f = &w.gestao.financas[&ClubId(0)];
    assert_eq!(
        f.mes.get(&financas::Categoria::Patrocinio),
        Some(&Money(fixo))
    );
    let c = do_clube(&w, ClubId(0));
    assert!(c.contratos.iter().all(|c| c.pago == c.termos.mensal));
    Ok(())
}

#[test]
fn offers_scale_with_the_quota_and_rescission_costs_the_fine() -> Result<(), CoreError> {
    let mut w = mundo()?;
    w.gestao.financas.insert(
        ClubId(0),
        financas::FinancasClube::novo(Money(1_000_000_000)),
    );
    let master = termos(&w, 0, ClubId(0), Cota::Master);
    let secundaria = termos(&w, 0, ClubId(0), Cota::Secundaria);
    assert!(master.mensal > secundaria.mensal);
    assert_eq!(master.bonus.0, master.mensal.0 * 6);
    aplicar(&mut w, ClubId(0), AcaoPatrocinio::Assinar(master))?;
    let caixa = w.gestao.financas[&ClubId(0)].caixa;
    aplicar(
        &mut w,
        ClubId(0),
        AcaoPatrocinio::Encerrar {
            cota: Cota::Master,
            multa: master.multa,
        },
    )?;
    assert_eq!(
        w.gestao.financas[&ClubId(0)].caixa.0,
        caixa.0 - master.multa.0
    );
    assert!(do_clube(&w, ClubId(0)).contratos.is_empty());
    Ok(())
}

#[test]
fn negotiation_accepts_within_the_margin_and_drops_greedy_asks() -> Result<(), CoreError> {
    let mut w = mundo()?;
    w.gestao
        .financas
        .insert(ClubId(0), financas::FinancasClube::novo(Money::ZERO));
    let t = termos(&w, 0, ClubId(0), Cota::Material);
    let prazo = w.data.add_days(15)?;
    aplicar(
        &mut w,
        ClubId(0),
        AcaoPatrocinio::Ofertar(Oferta { termos: t, prazo }),
    )?;
    let r = regras(&w);
    let pedir = |mensal: i64| RespostaPatrocinio::Negociar {
        mensal: Money(mensal),
        meses: 12,
    };
    let mut out = Vec::new();
    responder(
        &w,
        0,
        &r,
        ClubId(0),
        Cota::Material,
        pedir(t.mensal.0),
        &mut out,
    );
    assert!(matches!(
        out[..],
        [Command::Gestao(ComandoGestao::Patrocinio {
            acao: AcaoPatrocinio::Assinar(n),
            ..
        })] if n.meses == 12 && n.mensal == t.mensal
    ));
    let mut out = Vec::new();
    responder(
        &w,
        0,
        &r,
        ClubId(0),
        Cota::Material,
        pedir(t.mensal.0 * 2),
        &mut out,
    );
    assert!(matches!(
        out[..],
        [Command::Gestao(ComandoGestao::Patrocinio {
            acao: AcaoPatrocinio::RetirarOferta(Cota::Material),
            ..
        })]
    ));
    Ok(())
}

#[test]
fn relegation_ends_the_contract_without_a_fine() -> Result<(), CoreError> {
    let mut w = mundo()?;
    w.gestao
        .financas
        .insert(ClubId(0), financas::FinancasClube::novo(Money::ZERO));
    let mut t = termos(&w, 0, ClubId(0), Cota::Master);
    t.divisao = 0;
    aplicar(&mut w, ClubId(0), AcaoPatrocinio::Assinar(t))?;
    w.data = Date::new(2027, 2, 1)?;
    let out = dia(&w);
    assert!(out.iter().any(|c| matches!(
        c,
        Command::Gestao(ComandoGestao::Patrocinio {
            acao: AcaoPatrocinio::Encerrar {
                cota: Cota::Master,
                multa: Money::ZERO
            },
            ..
        })
    )));
    Ok(())
}
