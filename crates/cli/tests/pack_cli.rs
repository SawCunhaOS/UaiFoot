//! O binario de ponta a ponta: sucesso e rejeicao sem panico.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn Error>>;

const CLUB: &str = "clubes/atletico-brumavento.json";
const COUNTS: &str = "(8 clubes, 240 jogadores)";

fn sample() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample")
}

fn uaifoot() -> Command {
    Command::new(env!("CARGO_BIN_EXE_uaifoot"))
}

fn build(dir: &Path, out: &Path) -> std::io::Result<Output> {
    uaifoot()
        .args(["pack", "build"])
        .arg(dir)
        .arg("-o")
        .arg(out)
        .output()
}

/// Diretorio vazio so deste teste.
fn scratch(name: &str) -> std::io::Result<PathBuf> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if dir.exists() {
        fs::remove_dir_all(&dir)?;
    }
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Saiu com 1 e a mensagem contem `expected`, sem panico.
fn assert_rejected(output: Output, expected: &str) -> TestResult {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let message = String::from_utf8(output.stderr)?;
    assert!(message.starts_with("erro: "), "{message}");
    assert!(message.contains(expected), "{expected}: {message}");
    Ok(())
}

fn assert_ok(output: Output) -> TestResult {
    assert!(output.status.success(), "{output:?}");
    let message = String::from_utf8(output.stdout)?;
    assert!(message.contains(COUNTS), "{message}");
    Ok(())
}

#[test]
fn builds_validates_and_rejects_without_panicking() -> TestResult {
    let tmp = scratch("validate")?;
    let pack = tmp.join("sample.uaipack");

    assert_ok(build(&sample(), &pack)?)?;
    assert_ok(uaifoot().args(["pack", "validate"]).arg(&pack).output()?)?;

    let broken = tmp.join("broken.uaipack");
    let mut bytes = fs::read(&pack)?;
    bytes.truncate(700);
    fs::write(&broken, bytes)?;
    let rejected = uaifoot().args(["pack", "validate"]).arg(&broken).output()?;
    assert_rejected(rejected, &format!("{}: tar invalido", broken.display()))
}

#[test]
fn default_output_is_named_after_the_pack() -> TestResult {
    let tmp = scratch("default-output")?;
    let built = uaifoot()
        .args(["pack", "build"])
        .arg(sample())
        .current_dir(&tmp)
        .output()?;
    assert_ok(built)?;
    assert!(tmp.join("sample.uaipack").is_file());
    Ok(())
}

#[test]
fn hidden_files_are_ignored_and_bad_squads_rejected() -> TestResult {
    let tmp = scratch("sources")?;
    let source = tmp.join("source");
    copy(&sample(), &source)?;
    fs::write(source.join(".DS_Store"), "lixo")?;
    fs::write(source.join("clubes/.rascunho.json"), "{")?;
    fs::create_dir(source.join(".cache"))?;
    fs::write(source.join(".cache/x"), "lixo")?;
    let out = tmp.join("out.uaipack");
    assert_ok(build(&source, &out)?)?;

    let club = fs::read_to_string(source.join(CLUB))?;
    fs::write(source.join(CLUB), club.replacen("\"GOL\"", "\"DEF\"", 1))?;
    assert_rejected(
        build(&source, &out)?,
        "elenco invalido no clube \"atletico-brumavento\": GOL: 2 de 3",
    )
}

#[test]
fn output_inside_the_source_is_refused() -> TestResult {
    let tmp = scratch("inside")?;
    let source = tmp.join("source");
    copy(&sample(), &source)?;
    let refusal = "a saida nao pode ficar dentro de";

    let default = uaifoot()
        .args(["pack", "build", "."])
        .current_dir(&source)
        .output()?;
    assert_rejected(default, refusal)?;
    let calendar = fs::read(source.join("calendario.ron"))?;
    for out in [
        source.join("calendario.ron"),
        source.join("novo/out.uaipack"),
        tmp.join("nada/../source/out.uaipack"),
    ] {
        assert_rejected(build(&source, &out)?, refusal)?;
    }
    assert_eq!(fs::read(source.join("calendario.ron"))?, calendar);
    assert!(!source.join("sample.uaipack").exists());
    assert!(!source.join("novo").exists());
    // um irmao com o mesmo prefixo no nome esta fora
    assert_ok(build(&source, &tmp.join("source.uaipack"))?)
}

#[cfg(unix)]
#[test]
fn symlinks_are_rejected() -> TestResult {
    use std::os::unix::fs::symlink;

    let tmp = scratch("symlinks")?;
    let source = tmp.join("source");
    copy(&sample(), &source)?;

    // saida que entra nos fontes por um link, existente ou pendente
    symlink(&source, tmp.join("atalho"))?;
    let through = build(&source, &tmp.join("atalho/out.uaipack"))?;
    assert_rejected(through, "a saida nao pode ficar dentro de")?;
    symlink(source.join("pendente"), tmp.join("pendente.uaipack"))?;
    let dangling = build(&source, &tmp.join("pendente.uaipack"))?;
    assert_rejected(dangling, "pendente.uaipack")?;
    assert!(!source.join("pendente").exists());

    symlink(source.join("calendario.ron"), source.join("link.ron"))?;
    assert_rejected(
        build(&source, &tmp.join("out.uaipack"))?,
        "links e arquivos especiais nao sao aceitos",
    )
}
