use super::*;
use crate::career::experiencia::tests::{USUARIO, mundo};
use crate::{ContractId, apply};

type TestResult = Result<(), CoreError>;

#[test]
fn pontos_distribuidos_nao_passam_do_total_ganho() -> TestResult {
    let mut w = mundo()?;
    apply(
        &mut w,
        Command::Carreira(ComandoCarreira::GanharPontos { pontos: 3 }),
    )?;
    // 4 pedidos de 1 nao cabem num saldo de 3: o quarto e recusado
    let na_fila = [[1, 0, 0, 0, 0, 0, 0]; 3];
    assert!(validar(&w, &[0, 1, 0, 0, 0, 0, 0], &na_fila[..2]).is_ok());
    assert!(matches!(
        validar(&w, &[0, 1, 0, 0, 0, 0, 0], &na_fila),
        Err(CoreError::AcaoInvalida {
            motivo: "pontos alem do saldo livre"
        })
    ));
    // nem aplicado direto o comando passa do saldo
    let r = apply(
        &mut w,
        Command::Carreira(ComandoCarreira::DistribuirPontos {
            coach: USUARIO,
            pontos: [1, 1, 1, 1, 0, 0, 0],
        }),
    );
    assert!(matches!(
        r,
        Err(CoreError::AcaoInvalida {
            motivo: "pontos alem do saldo livre"
        })
    ));
    // um pedido so maior que o saldo tambem
    assert!(matches!(
        validar(&w, &[2, 2, 0, 0, 0, 0, 0], &[]),
        Err(CoreError::AcaoInvalida {
            motivo: "pontos alem do saldo livre"
        })
    ));
    Ok(())
}

#[test]
fn distribuir_soma_aos_atributos_e_tira_do_saldo() -> TestResult {
    let mut w = mundo()?;
    apply(
        &mut w,
        Command::Carreira(ComandoCarreira::GanharPontos { pontos: 3 }),
    )?;
    apply(
        &mut w,
        Command::Carreira(ComandoCarreira::DistribuirPontos {
            coach: USUARIO,
            pontos: [2, 0, 0, 0, 0, 1, 0],
        }),
    )?;
    let t = w.tecnicos.get(USUARIO)?;
    let a = t.ficha.as_ref().ok_or(CoreError::InvalidRange)?.atributos;
    assert_eq!((a.tatica, a.negociacao, t.tatica), (7, 6, 7));
    assert_eq!(
        (
            w.patrimonio.carreira.pontos_livres,
            w.patrimonio.carreira.pontos_ganhos
        ),
        (0, 3)
    );
    Ok(())
}

#[test]
fn atributo_no_teto_recusa_o_ponto() -> TestResult {
    let mut w = mundo()?;
    apply(
        &mut w,
        Command::Carreira(ComandoCarreira::GanharPontos { pontos: 3 }),
    )?;
    // desenvolvimento ja esta em 20
    assert!(matches!(
        validar(&w, &[0, 0, 0, 0, 1, 0, 0], &[]),
        Err(CoreError::AcaoInvalida {
            motivo: "atributo acima do teto"
        })
    ));
    let r = apply(
        &mut w,
        Command::Carreira(ComandoCarreira::DistribuirPontos {
            coach: USUARIO,
            pontos: [0, 0, 0, 0, 1, 0, 0],
        }),
    );
    assert!(matches!(
        r,
        Err(CoreError::AcaoInvalida {
            motivo: "atributo acima do teto"
        })
    ));
    assert_eq!(w.patrimonio.carreira.pontos_livres, 3);
    Ok(())
}

fn amostra(w: &World, dias_atras: i32, valor: u8) -> Result<Command, CoreError> {
    Ok(Command::Carreira(ComandoCarreira::RegistrarConfianca(
        AmostraConfianca {
            data: w.data.add_days(-dias_atras)?,
            contrato: ContractId(0),
            diretoria: valor,
            torcida: valor,
        },
    )))
}

#[test]
fn confianca_de_7_dias_atras_e_a_certa_depois_da_virada() -> TestResult {
    let mut w = mundo()?;
    // dez dias de amostras, de 40 a 49; a virada no meio redefine o valor
    for (i, dias) in (0..10).rev().enumerate() {
        let valor = 40 + u8::try_from(i).map_err(|_| CoreError::InvalidRange)?;
        let c = amostra(&w, dias, valor)?;
        apply(&mut w, c)?;
    }
    w.season += 1;
    // dias 9..0 atras valem 40..49: a de 7 dias atras vale 42
    assert_eq!(confianca_ha_uma_semana(&w, ContractId(0)), Some((42, 42)));
    // so os ultimos 8 dias ficam guardados
    assert_eq!(w.patrimonio.carreira.confianca.len(), 8);
    // outro contrato nao tem historico
    assert_eq!(confianca_ha_uma_semana(&w, ContractId(9)), None);
    Ok(())
}

#[test]
fn amostra_do_dia_sai_uma_vez_so() -> TestResult {
    let mut w = mundo()?;
    let cmds = comandos_confianca_recente(&w);
    assert_eq!(cmds.len(), 1);
    for c in cmds {
        apply(&mut w, c)?;
    }
    assert!(comandos_confianca_recente(&w).is_empty());
    // contrato com menos de 7 dias: vale a primeira amostra
    assert_eq!(confianca_ha_uma_semana(&w, ContractId(0)), Some((60, 60)));
    Ok(())
}

#[test]
fn pedido_na_fila_distribui_os_pontos_no_dia() -> TestResult {
    use crate::System;
    let mut w = mundo()?;
    apply(
        &mut w,
        Command::Carreira(ComandoCarreira::GanharPontos { pontos: 3 }),
    )?;
    let pedido = |pontos| crate::UserCommand::Carreira(PedidoCarreira { pontos });
    apply(&mut w, Command::Enqueue(pedido([2, 0, 0, 0, 0, 0, 0])))?;
    // o segundo pedido passaria sozinho, mas com o primeiro na fila estoura o saldo
    assert!(matches!(
        apply(&mut w, Command::Enqueue(pedido([0, 2, 0, 0, 0, 0, 0]))),
        Err(CoreError::AcaoInvalida {
            motivo: "pontos alem do saldo livre"
        })
    ));
    for c in crate::cycle::UserCommands.run(&w) {
        apply(&mut w, c)?;
    }
    let t = w.tecnicos.get(USUARIO)?;
    let a = t.ficha.as_ref().ok_or(CoreError::InvalidRange)?.atributos;
    assert_eq!(a.tatica, 7);
    assert_eq!(w.patrimonio.carreira.pontos_livres, 1);
    assert!(w.comandos_do_usuario.is_empty());
    Ok(())
}
