//! Propriedades das fórmulas puras de `uaifoot-rules` (revisão de testes de
//! 16/12/2026, achado 4). Tudo inteiro: as bordas que o `core` e o `engine` só
//! cobrem de passagem (força fora de 40..=95, faixas com lacunas, `bps` nos
//! extremos, `Combined` aninhado).

use proptest::prelude::*;
use uaifoot_rules::{EntrySource, RecoveryRules, RegrasFinancas, escala_bps};

/// Uma tabela de salários em ordem não decrescente, em valores de jogo reais
/// (até 1 bilhão por mês), como as dos packs.
fn tabela_crescente() -> impl Strategy<Value = [i64; 12]> {
    proptest::array::uniform12(0i64..1_000_000_000).prop_map(|mut t| {
        t.sort_unstable();
        t
    })
}

/// Uma fonte simples (sem `Combined`), com os campos que pesam em `vagas`.
fn fonte_simples() -> impl Strategy<Value = EntrySource> {
    prop_oneof![
        any::<u16>().prop_map(EntrySource::Fixed),
        (any::<u16>(), any::<u16>()).prop_map(|(from_rank, to_rank)| EntrySource::FromOutcome {
            comp_id: "c".to_owned(),
            stage_idx: 0,
            from_rank,
            to_rank,
        }),
        (any::<u16>(), any::<u16>())
            .prop_map(|(from_pos, to_pos)| EntrySource::Participants { from_pos, to_pos }),
        any::<u16>().prop_map(|slots| EntrySource::StateQualifiers {
            state: "MG".to_owned(),
            slots,
        }),
    ]
}

proptest! {
    /// `salario` é monótono na força e fica entre a primeira e a última faixa.
    #[test]
    fn salario_monotono_e_dentro_da_tabela(t in tabela_crescente(), a in any::<u8>(), b in any::<u8>()) {
        let r = RegrasFinancas { salario_por_forca: t, ..RegrasFinancas::default() };
        let (menor, maior) = (a.min(b), a.max(b));
        prop_assert!(r.salario(menor) <= r.salario(maior));
        for f in [menor, maior] {
            prop_assert!((t[0]..=t[11]).contains(&r.salario(f)));
        }
    }

    /// Qualquer `(resistencia, idade)` cai numa célula da tabela, mesmo com
    /// faixas desordenadas ou com lacunas.
    #[test]
    fn ganho_condicao_nunca_entra_em_panico(
        faixas_resistencia in any::<[(u8, u8); 4]>(),
        faixas_idade in any::<[(u8, u8); 4]>(),
        resistencia in any::<u8>(),
        idade in any::<u8>(),
    ) {
        let r = RecoveryRules { faixas_resistencia, faixas_idade, ..RecoveryRules::default() };
        let ganho = r.ganho_condicao_para(resistencia, idade);
        prop_assert!(r.ganho_condicao.iter().flatten().any(|&g| g == ganho));
    }

    /// `escala_bps` em `NEUTRO_BPS` é a identidade, e o resultado nunca passa
    /// de `valor` em módulo com `bps <= NEUTRO_BPS`.
    #[test]
    fn escala_bps_neutro_e_limitado(valor in -(1i64 << 40)..(1i64 << 40), bps in any::<u16>()) {
        prop_assert_eq!(escala_bps(valor, uaifoot_rules::NEUTRO_BPS), valor);
        let v = escala_bps(valor, bps);
        if bps <= uaifoot_rules::NEUTRO_BPS {
            prop_assert!(v.abs() <= valor.abs());
        }
        prop_assert_eq!(v.signum() * valor.signum() >= 0, true);
    }

    /// `vagas` de uma lista é a soma (saturada) das partes, mesmo aninhada; um
    /// intervalo invertido dá zero.
    #[test]
    fn vagas_soma_as_fontes(fontes in proptest::collection::vec(fonte_simples(), 0..6)) {
        let soma = fontes.iter().fold(0u16, |s, f| s.saturating_add(f.vagas()));
        let lista = EntrySource::Combined(fontes.clone());
        prop_assert_eq!(lista.vagas(), soma);
        let aninhada = EntrySource::Combined(vec![lista, EntrySource::Fixed(0)]);
        prop_assert_eq!(aninhada.vagas(), soma);
        for f in &fontes {
            if let EntrySource::Participants { from_pos, to_pos } = f {
                prop_assert_eq!(f.vagas() == 0, to_pos < from_pos);
            }
        }
    }
}
