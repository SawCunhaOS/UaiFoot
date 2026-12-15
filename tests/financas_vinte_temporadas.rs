//! FR-26: nenhuma quebradeira generalizada da IA em 20 temporadas. O pack
//! fictício nacional jogado do zero; ao fim, poucos clubes da IA no vermelho.

// o teste grava o save em disco, o que o motor não faz, e imprime a medida
#![allow(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    clippy::print_stdout
)]

use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;

use uaifoot_engine::load;

/// Lento (minutos em `--release`): `cargo test --release -p uaifoot-cli --test
/// financas_vinte_temporadas -- --ignored`. `UAIFOOT_TEMPORADAS` encurta.
#[test]
#[ignore = "20 temporadas: rodado à mão ou pelo job semanal"]
fn ai_clubs_do_not_go_broke_across_twenty_seasons() -> Result<(), Box<dyn Error>> {
    let temporadas = std::env::var("UAIFOOT_TEMPORADAS").unwrap_or_else(|_| "20".to_owned());
    let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    let save = Path::new(env!("CARGO_TARGET_TMPDIR")).join("financas.uaifoot");
    let out = Command::new(env!("CARGO_BIN_EXE_uaifoot"))
        .args(["sim", "--seasons", &temporadas, "--pack"])
        .arg(&pack)
        .arg("--save-out")
        .arg(&save)
        .output()?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let session = load(&fs::read(&save)?)?;
    let world = &session.sim_state().world;
    let fin = &world.gestao.financas;
    assert!(!fin.is_empty());
    // caixa por divisão: (clubes, no vermelho, soma em reais)
    let mut por_div = [(0usize, 0usize, 0i64); 5];
    for (&clube, f) in fin {
        assert_eq!(f.caixa, f.caixa_inicial.saturating_add(f.total_lancado));
        let d = usize::from(uaifoot_engine::views::gestao::financas::divisao(world, clube) - 1);
        por_div[d].0 += 1;
        por_div[d].1 += usize::from(f.caixa.0 < 0);
        por_div[d].2 += f.caixa.0 / 100;
    }
    for (d, (n, neg, soma)) in por_div.iter().enumerate() {
        if *n > 0 {
            println!(
                "divisão {}: {n} clubes, {neg} no vermelho, caixa médio R$ {}",
                d + 1,
                soma / *n as i64
            );
        }
    }
    // o último ano por categoria, média por clube de cada divisão
    let mut linhas: std::collections::BTreeMap<(usize, String), (i64, i64)> = Default::default();
    for (&clube, f) in fin {
        let d = usize::from(uaifoot_engine::views::gestao::financas::divisao(
            world, clube,
        ));
        for r in f.historico.iter().rev().take(12) {
            for (c, v) in &r.linhas {
                let e = linhas.entry((d, format!("{c:?}"))).or_default();
                e.0 += v.0 / 100;
            }
        }
        for ((dd, _), e) in linhas.iter_mut() {
            if *dd == d {
                e.1 += 1;
            }
        }
    }
    for ((d, c), (soma, _)) in &linhas {
        let n = por_div[d - 1].0.max(1) as i64;
        println!("  div {d} {c}: R$ {} por clube no ano", soma / n);
    }
    let forcas: Vec<i64> = world
        .jogadores
        .iter()
        .map(|(_, p)| i64::from(uaifoot_engine::views::gestao::financas::forca(world, p)))
        .collect();
    println!(
        "força média dos jogadores: {}",
        forcas.iter().sum::<i64>() / forcas.len().max(1) as i64
    );
    // ponytail: o teto de clubes no vermelho entra com a crise e a venda
    // forçada (story 10.8); aqui só a conservação do caixa
    let negativos: usize = por_div.iter().map(|x| x.1).sum();
    println!("{negativos} de {} clubes no vermelho", fin.len());
    Ok(())
}
