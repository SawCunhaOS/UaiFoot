//! Portao semanal do NFR-4: o pack ficticio nacional jogado por 30 temporadas,
//! com o historico compactado, cabe em 50 MB. O nome do arquivo vem do plano da
//! Story 3.8.

// o teste grava o save em disco, o que o motor nao faz, e imprime a medida
#![allow(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    clippy::print_stdout
)]

use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use uaifoot_engine::{check_size_budget, history_seasons, load, season_history_view};

const TEMPORADAS: u16 = 30;

/// Lento (minutos mesmo em `--release`): so o job `save-size` do CI o roda.
#[test]
#[ignore = "30 temporadas: rodado pelo job semanal"]
fn thirty_seasons_fit_the_save_budget() -> Result<(), Box<dyn Error>> {
    // crates/cli/ -> raiz do workspace
    let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    // as duas rodam juntas, com 1 e com 8 threads
    let runs = ["1", "8"].map(|threads| {
        let save = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("trinta-{threads}.uaifoot"));
        let child = Command::new(env!("CARGO_BIN_EXE_uaifoot"))
            .args(["sim", "--seasons", &TEMPORADAS.to_string(), "--pack"])
            .arg(&pack)
            .arg("--save-out")
            .arg(&save)
            .args(["--threads", threads])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        (save, child)
    });
    let mut sessoes = Vec::new();
    for (save, child) in runs {
        let output = child?.wait_with_output()?;
        // a CLI ja falha com `SaveSizeBudgetExceeded` e o tamanho medido
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        println!("{}", String::from_utf8_lossy(&output.stdout));
        let bytes = fs::read(&save)?;
        check_size_budget(bytes.len() as u64)?;
        // o `load` confere o content_hash do cabecalho contra o estado
        sessoes.push(load(&bytes)?);
    }
    let [uma, oito] = sessoes.as_slice() else {
        return Err("esperados dois saves".into());
    };
    assert_eq!(uma.content_hash()?, oito.content_hash()?);

    let session = uma;
    let temporadas = history_seasons(session.sim_state());
    assert_eq!(temporadas.len(), usize::from(TEMPORADAS));
    assert_eq!(temporadas.iter().filter(|t| t.completa).count(), 2);
    // nenhum ano, resumido ou nao, perde campeao, classificacao ou artilharia
    for t in temporadas {
        let view = season_history_view(session.sim_state(), t.temporada)?;
        assert!(!view.competicoes.is_empty(), "{t:?}");
        // uma decisao de jogo unico pode acabar 0 x 0: a artilharia e do ano
        assert!(view.competicoes.iter().any(|c| !c.artilharia.is_empty()));
        for c in view.competicoes {
            let completa = c.campeao.is_some() && !c.classificacao.is_empty();
            assert!(completa, "{t:?} {}", c.nome);
        }
    }
    Ok(())
}
