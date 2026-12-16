//! Propriedades do livro-caixa (`gestao::financas::FinancasClube`), achado 5
//! da revisão de testes de 16/12/2026: uma sequência qualquer de lançamentos,
//! empréstimos, amortizações e fechamentos de mês mantém as contas fechadas.

use proptest::prelude::*;
use uaifoot_core::Money;
use uaifoot_core::gestao::financas::{Categoria, FinancasClube, MESES_HISTORICO};
use uaifoot_rules::RegrasFinancas;

/// Uma operação do livro-caixa, como o `core` as chama.
#[derive(Clone, Debug)]
enum Op {
    Lancar(Categoria, i64),
    Contratar(i64),
    Amortizar(i64),
    FecharMes,
}

/// Valores de jogo na maior parte dos casos, e os extremos de `i64` às vezes,
/// para passar pelo caminho do estouro.
fn valor() -> impl Strategy<Value = i64> {
    prop_oneof![
        8 => -1_000_000_000_000i64..1_000_000_000_000,
        1 => any::<i64>(),
        1 => prop_oneof![Just(i64::MAX), Just(i64::MIN), Just(0)],
    ]
}

fn categoria() -> impl Strategy<Value = Categoria> {
    prop_oneof![
        Just(Categoria::Bilheteria),
        Just(Categoria::Tv),
        Just(Categoria::Folha),
        Just(Categoria::Juros),
        Just(Categoria::Obras),
    ]
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        4 => (categoria(), valor()).prop_map(|(c, v)| Op::Lancar(c, v)),
        1 => valor().prop_map(Op::Contratar),
        2 => valor().prop_map(Op::Amortizar),
        2 => Just(Op::FecharMes),
    ]
}

proptest! {
    #[test]
    fn o_caixa_fecha_com_os_lancamentos(
        caixa in valor(),
        juros_emprestimo_bps in any::<u16>(),
        parcelas in any::<u8>(),
        ops in proptest::collection::vec(op(), 0..80),
    ) {
        let r = RegrasFinancas { juros_emprestimo_bps, parcelas, ..RegrasFinancas::default() };
        let mut f = FinancasClube::novo(Money(caixa));
        for (i, op) in ops.into_iter().enumerate() {
            let antes = f.clone();
            let res = match op {
                Op::Lancar(c, v) => f.lancar(c, Money(v)),
                Op::Contratar(v) => f.contratar(&r, Money(v)),
                Op::Amortizar(v) => f.amortizar(Money(v)),
                Op::FecharMes => {
                    // um mês por operação, a partir de jan/2001
                    let n = i32::try_from(i)?;
                    f.fechar_mes(2001 + n / 12, u8::try_from(n % 12 + 1)?);
                    Ok(())
                }
            };
            // 2. recusa não muda nada
            if res.is_err() {
                prop_assert_eq!(&f, &antes);
            }
            // 1. o caixa é o inicial mais tudo o que foi lançado
            prop_assert_eq!(f.caixa_inicial.checked_add(f.total_lancado), Some(f.caixa));
            // 3. o histórico não cresce sem limite
            prop_assert!(f.historico.len() <= MESES_HISTORICO);
            // 4. dívida quitada some; a que existe tem saldo e parcela positivos
            if let Some(e) = f.emprestimo {
                prop_assert!(e.saldo.0 > 0 && e.parcela.0 > 0);
            }
        }
    }
}
