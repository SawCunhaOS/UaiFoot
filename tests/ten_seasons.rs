//! Marco 0.1 (Story 3.9): `uaifoot sim --seasons 10` sobre `data/sample`
//! termina sem erro, com todas as competicoes encerradas a cada ano.

// o teste roda o binario e le o pack em disco
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::path::Path;
use std::process::Command;

/// Lento (~1 min em `--release`): rodado pelo job semanal e pre-release.
#[test]
#[ignore = "10 temporadas: rodado pelos jobs semanal e pre-release"]
fn ten_seasons_close_every_competition() -> Result<(), Box<dyn std::error::Error>> {
    let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    let output = Command::new(env!("CARGO_BIN_EXE_uaifoot"))
        .args(["sim", "--seasons", "10", "--pack"])
        .arg(&pack)
        .output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        stdout
            .matches("encerrada, todas as partidas jogadas")
            .count(),
        10
    );
    Ok(())
}

/// Story 5.2: um ciclo de Copa (2027..=2030) com eliminatorias, torneio
/// continental de 2028 e Copa de 2030 fecha sem erro.
#[test]
#[ignore = "4 temporadas: rodado pelos jobs semanal e pre-release"]
fn four_seasons_close_the_world_cup_cycle() -> Result<(), Box<dyn std::error::Error>> {
    let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample");
    let output = Command::new(env!("CARGO_BIN_EXE_uaifoot"))
        .args(["sim", "--seasons", "4", "--seed", "42", "--pack"])
        .arg(&pack)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        stdout
            .matches("encerrada, todas as partidas jogadas")
            .count(),
        4
    );
    Ok(())
}
