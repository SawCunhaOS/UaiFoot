//! Portoes do `.uaifoot`: retomada identica, save dourado e escrita atomica.

// o teste le os fontes do pack e grava arquivos, o que o motor nao faz
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use uaifoot_engine::{
    EngineError, EventKind, FORMAT_VERSION, FixedSaveOptions, GameSession, ModoJogo,
    OpcaoAjustavel, PackFiles, SaveError, SaveFile, UserCommand, build_pack, decode_save,
    encode_save, load, new_game,
};

type TestResult = Result<(), Box<dyn Error>>;

/// crates/cli/ -> raiz do workspace.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_dir(dir: &Path, prefix: &str, files: &mut PackFiles) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            read_dir(&entry.path(), &format!("{name}/"), files)?;
        } else {
            files.insert(name, fs::read(entry.path())?);
        }
    }
    Ok(())
}

fn sample_files() -> std::io::Result<PackFiles> {
    let mut files = PackFiles::new();
    read_dir(&root().join("data/sample"), "", &mut files)?;
    Ok(files)
}

fn game(files: &PackFiles) -> Result<GameSession, Box<dyn Error>> {
    let (pack, _) = build_pack(files)?;
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed: 0,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    Ok(new_game(&pack, 42, options)?)
}

fn advance(session: &mut GameSession, days: u32) -> TestResult {
    for _ in 0..days {
        session.advance()?;
    }
    Ok(())
}

#[test]
fn thirty_days_save_load_thirty_equals_sixty() -> TestResult {
    let files = sample_files()?;
    let mut straight = game(&files)?;
    advance(&mut straight, 60)?;

    let mut first = game(&files)?;
    advance(&mut first, 30)?;
    let mut resumed = load(&first.save()?)?;
    advance(&mut resumed, 30)?;

    assert_eq!(resumed.content_hash()?, straight.content_hash()?);
    assert_eq!(resumed.save()?, straight.save()?);
    Ok(())
}

#[test]
fn saving_twice_has_no_side_effect() -> TestResult {
    let session = game(&sample_files()?)?;
    let state = session.sim_state().clone();
    let hash = session.content_hash()?;
    assert_eq!(session.save()?, session.save()?);
    assert_eq!(session.sim_state(), &state);
    assert_eq!(session.content_hash()?, hash);
    Ok(())
}

/// A sessao do save dourado: o pack ficticio mais uma competicao, uma virada,
/// opcoes preenchidas e um comando na fila, para nada ficar vazio no layout.
fn golden_session() -> Result<GameSession, Box<dyn Error>> {
    let mut files = sample_files()?;
    files.insert(
        "competicoes/copa.ron".to_owned(),
        br#"(id: "copa", nome: "Copa", regras: "padrao",
            participantes: ["jatoba-rubro"], valid_from: 2000, valid_until: Some(2001))"#
            .to_vec(),
    );
    files.insert(
        "calendario.ron".to_owned(),
        br#"(competicoes: ["copa"], virada: Some((mes: 12, dia: 31)))"#.to_vec(),
    );
    let mut session = game(&files)?;
    advance(&mut session, 3)?;
    let mut state = session.sim_state().clone();
    let (competition, _) = state.world.competicoes.iter().next().ok_or("sem copa")?;
    let (nation, _) = state.world.selecoes.iter().next().ok_or("sem selecao")?;
    state
        .world
        .opcoes
        .var_por_competicao
        .insert(competition, true);
    state
        .world
        .opcoes
        .interrupcoes
        .insert(EventKind::ViradaDeTemporada);
    state.opcoes_fixas.selecao_alvo = Some(nation);
    let mut session = GameSession::from_sim_state(state);
    session.send(UserCommand::Registrar { codigo: 7 })?;
    session.send(UserCommand::DefinirOpcao(OpcaoAjustavel::AutosaveDias(14)))?;
    Ok(session)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Falhou? O layout mudou: incremente `FORMAT_VERSION` e gere os arquivos da
/// nova versao com `UAIFOOT_GERAR_DOURADO=1 cargo test --test golden_save`.
/// So gera com os dois arquivos ausentes: nada e sobrescrito.
#[test]
fn golden_save_is_frozen() -> TestResult {
    let dir = root().join("tests/golden");
    let save_path = dir.join(format!("save-v{FORMAT_VERSION}.uaifoot"));
    let hash_path = dir.join(format!("save-v{FORMAT_VERSION}.hash"));
    let session = golden_session()?;
    let fresh = session.save()?;
    let hash = hex(&session.content_hash()?);
    let absent = !save_path.exists() && !hash_path.exists();
    if std::env::var_os("UAIFOOT_GERAR_DOURADO").is_some() && absent {
        fs::create_dir_all(&dir)?;
        fs::write(&save_path, &fresh)?;
        fs::write(&hash_path, format!("{hash}\n"))?;
    }
    let golden = fs::read(&save_path).map_err(|e| format!("{}: {e}", save_path.display()))?;
    assert_eq!(hash, fs::read_to_string(&hash_path)?.trim_end());

    let loaded = load(&golden)?;
    assert_eq!(loaded.sim_state(), session.sim_state());

    // a versao do app muda a cada release sem mudar o formato
    let mut current: SaveFile = decode_save(&fresh)?;
    current.header.app_version = decode_save(&golden)?.header.app_version;
    assert_eq!(encode_save(&current)?, golden);
    Ok(())
}

#[test]
fn the_v1_golden_save_is_refused() -> TestResult {
    let bytes = fs::read(root().join("tests/golden/save-v1.uaifoot"))?;
    let result = load(&bytes);
    assert!(
        matches!(
            result,
            Err(EngineError::Save(SaveError::VersaoIncompativel {
                encontrada: 1,
                esperada: FORMAT_VERSION,
            }))
        ),
        "{result:?}"
    );
    Ok(())
}

fn uaifoot() -> Command {
    Command::new(env!("CARGO_BIN_EXE_uaifoot"))
}

/// Diretorio so deste teste, com um save recem criado.
fn new_save(name: &str) -> Result<(PathBuf, PathBuf), Box<dyn Error>> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if dir.exists() {
        fs::remove_dir_all(&dir)?;
    }
    fs::create_dir_all(&dir)?;
    let (pack, _) = build_pack(&sample_files()?)?;
    fs::write(dir.join("sample.uaipack"), pack)?;
    let created = uaifoot()
        .args([
            "new",
            "--seed",
            "42",
            "--pack",
            "sample.uaipack",
            "--out",
            "jogo.uaifoot",
        ])
        .current_dir(&dir)
        .output()?;
    assert!(created.status.success(), "{created:?}");
    let save = dir.join("jogo.uaifoot");
    Ok((dir, save))
}

fn names(dir: &Path) -> std::io::Result<Vec<String>> {
    let mut names = fs::read_dir(dir)?
        .map(|e| Ok(e?.file_name().to_string_lossy().into_owned()))
        .collect::<std::io::Result<Vec<_>>>()?;
    names.sort();
    Ok(names)
}

#[test]
fn cli_resumes_from_the_rewritten_save() -> TestResult {
    let (dir, save) = new_save("resume")?;
    let straight = dir.join("direto.uaifoot");
    fs::copy(&save, &straight)?;
    for (path, days) in [(&save, "30"), (&save, "30"), (&straight, "60")] {
        let output = uaifoot()
            .args(["sim", "--days", days, "--save"])
            .arg(path)
            .output()?;
        assert!(output.status.success(), "{output:?}");
    }
    assert_eq!(fs::read(&save)?, fs::read(&straight)?);
    for slot in [1, 2] {
        assert_eq!(
            fs::read(dir.join(format!("jogo.autosave-{slot}.uaifoot")))?,
            fs::read(dir.join(format!("direto.autosave-{slot}.uaifoot")))?
        );
    }
    // nenhum temporario sobra
    assert_eq!(
        names(&dir)?,
        [
            "direto.autosave-1.uaifoot",
            "direto.autosave-2.uaifoot",
            "direto.uaifoot",
            "jogo.autosave-1.uaifoot",
            "jogo.autosave-2.uaifoot",
            "jogo.uaifoot",
            "sample.uaipack"
        ]
    );
    Ok(())
}

#[test]
fn cli_keeps_the_two_latest_autosaves() -> TestResult {
    let (dir, save) = new_save("autosave")?;
    let start = load(&fs::read(&save)?)?.sim_state().world.data;
    // (dias desta execucao, dia de jogo de cada autosave: o 1 e o 2)
    for (days, expected) in [
        ("6", &[][..]),
        ("1", &[7]),
        ("7", &[14, 7]),
        ("20", &[28, 21]),
    ] {
        let output = sim(&dir, "jogo.uaifoot", days)?;
        assert!(output.status.success(), "{output:?}");
        let mut files = vec!["jogo.uaifoot".to_owned(), "sample.uaipack".to_owned()];
        for (slot, day) in (1..).zip(expected) {
            let name = format!("jogo.autosave-{slot}.uaifoot");
            let session = load(&fs::read(dir.join(&name))?)?;
            let world = &session.sim_state().world;
            assert_eq!(world.data, start.add_days(*day)?, "{name} apos {days}");
            assert_eq!(world.dias_desde_autosave, 0);
            files.push(name);
        }
        files.sort();
        assert_eq!(names(&dir)?, files);
    }
    Ok(())
}

#[test]
fn a_failed_autosave_keeps_the_save_and_fails() -> TestResult {
    let (dir, save) = new_save("autosave-blocked")?;
    fs::create_dir(dir.join("jogo.autosave-1.uaifoot"))?;
    let before = fs::read(&save)?;
    let output = sim(&dir, "jogo.uaifoot", "7")?;
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let message = String::from_utf8(output.stderr)?;
    assert!(message.contains("jogo.autosave-1.uaifoot"), "{message}");
    assert_eq!(fs::read(&save)?, before);
    assert!(dir.join("jogo.autosave-1.uaifoot").is_dir());
    Ok(())
}

fn sim(dir: &Path, save: &str, days: &str) -> std::io::Result<Output> {
    uaifoot()
        .args(["sim", "--days", days, "--save", save])
        .current_dir(dir)
        .output()
}

#[test]
fn zero_days_do_not_write() -> TestResult {
    let (dir, save) = new_save("zero-days")?;
    // regravar daria os mesmos bytes; num destino somente leitura, daria erro
    let mut permissions = fs::metadata(&save)?.permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&save, permissions)?;
    let output = sim(&dir, "jogo.uaifoot", "0")?;
    assert!(output.status.success(), "{output:?}");
    Ok(())
}

#[cfg(unix)]
fn mode(path: &Path) -> std::io::Result<u32> {
    use std::os::unix::fs::PermissionsExt;
    Ok(fs::metadata(path)?.permissions().mode() & 0o777)
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

#[cfg(unix)]
#[test]
fn a_read_only_save_is_refused() -> TestResult {
    let (dir, save) = new_save("read-only")?;
    set_mode(&save, 0o400)?;
    let before = fs::read(&save)?;
    let files = names(&dir)?;
    let over = uaifoot()
        .args(["new", "--pack", "sample.uaipack", "--out", "jogo.uaifoot"])
        .current_dir(&dir)
        .output()?;
    for output in [sim(&dir, "jogo.uaifoot", "1")?, over] {
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let message = String::from_utf8(output.stderr)?;
        assert!(message.contains("somente leitura"), "{message}");
    }
    assert_eq!(fs::read(&save)?, before);
    assert_eq!(mode(&save)?, 0o400);
    assert_eq!(names(&dir)?, files);
    Ok(())
}

#[cfg(unix)]
#[test]
fn sim_keeps_permissions() -> TestResult {
    let (dir, save) = new_save("permissions")?;
    set_mode(&save, 0o600)?;
    let before = fs::read(&save)?;
    let output = sim(&dir, "jogo.uaifoot", "1")?;
    assert!(output.status.success(), "{output:?}");
    assert_ne!(fs::read(&save)?, before);
    assert_eq!(mode(&save)?, 0o600);
    Ok(())
}

#[cfg(unix)]
#[test]
fn sim_through_a_symlink_updates_the_target() -> TestResult {
    let (dir, save) = new_save("symlink")?;
    let link = dir.join("atalho.uaifoot");
    std::os::unix::fs::symlink("jogo.uaifoot", &link)?;
    let before = fs::read(&save)?;
    let output = sim(&dir, "atalho.uaifoot", "1")?;
    assert!(output.status.success(), "{output:?}");
    assert!(fs::symlink_metadata(&link)?.is_symlink());
    assert_ne!(fs::read(&save)?, before);
    Ok(())
}

#[test]
fn a_directory_as_output_is_refused() -> TestResult {
    let (dir, _) = new_save("directory-out")?;
    fs::create_dir(dir.join("ocupado"))?;
    let before = names(&dir)?;
    let output = uaifoot()
        .args(["new", "--pack", "sample.uaipack", "--out", "ocupado"])
        .current_dir(&dir)
        .output()?;
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(names(&dir)?, before);
    Ok(())
}

/// Roda a CLI com arquivos limitados a um bloco: a escrita do save para no meio.
#[cfg(unix)]
fn limited(dir: &Path, setup: &str, args: &[&str]) -> std::io::Result<Output> {
    Command::new("sh")
        .arg("-c")
        .arg(format!(
            "{setup} ulimit -c 0; ulimit -f 1; exec \"$0\" \"$@\""
        ))
        .arg(env!("CARGO_BIN_EXE_uaifoot"))
        .args(args)
        .current_dir(dir)
        .output()
}

/// Com `SIGXFSZ` ignorado, a escrita falha com erro em vez de matar o processo.
#[cfg(unix)]
#[test]
fn a_failed_write_removes_the_temporary() -> TestResult {
    let (dir, save) = new_save("failed-write")?;
    let before = fs::read(&save)?;
    let files = names(&dir)?;
    let args = ["sim", "--days", "1", "--save", "jogo.uaifoot"];
    let output = limited(&dir, "trap '' XFSZ;", &args)?;
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(fs::read(&save)?, before);
    assert_eq!(names(&dir)?, files);
    Ok(())
}

/// O limite de tamanho de arquivo mata o processo (`SIGXFSZ`) no meio da
/// escrita, sem chance de limpeza, como um `kill -9`.
#[cfg(unix)]
#[test]
fn a_process_killed_while_writing_keeps_the_previous_save() -> TestResult {
    for (name, args) in [
        (
            "killed-sim",
            &["sim", "--days", "1", "--save", "jogo.uaifoot"][..],
        ),
        (
            "killed-new",
            &[
                "new",
                "--seed",
                "43",
                "--pack",
                "sample.uaipack",
                "--out",
                "jogo.uaifoot",
            ],
        ),
    ] {
        let (dir, save) = new_save(name)?;
        let before = fs::read(&save)?;
        assert!(before.len() > 1024, "o limite precisa cortar o save");
        let output = limited(&dir, "", args)?;
        assert_eq!(output.status.code(), None, "{output:?}");
        assert_eq!(fs::read(&save)?, before);
        load(&before)?;
        let left = names(&dir)?;
        let orphan = left.first().ok_or("vazio")?;
        assert!(
            orphan.starts_with(".jogo.uaifoot.") && orphan.ends_with(".tmp"),
            "{left:?}"
        );
        let partial = fs::metadata(dir.join(orphan))?.len();
        assert!(partial < before.len() as u64, "{partial}");
    }
    Ok(())
}

#[test]
fn a_save_without_extension_names_its_autosave_after_it() -> TestResult {
    let (dir, save) = new_save("autosave-no-extension")?;
    fs::rename(save, dir.join("jogo"))?;
    let output = sim(&dir, "jogo", "7")?;
    assert!(output.status.success(), "{output:?}");
    assert_eq!(names(&dir)?, ["jogo", "jogo.autosave-1", "sample.uaipack"]);
    Ok(())
}

/// Save com os dois autosaves ja gravados.
fn with_autosaves(name: &str) -> Result<PathBuf, Box<dyn Error>> {
    let (dir, _) = new_save(name)?;
    let output = sim(&dir, "jogo.uaifoot", "14")?;
    assert!(output.status.success(), "{output:?}");
    Ok(dir)
}

/// Nome e conteudo de cada arquivo (links seguidos).
fn contents(dir: &Path) -> std::io::Result<Vec<(String, Vec<u8>)>> {
    names(dir)?
        .into_iter()
        .map(|name| Ok((name.clone(), fs::read(dir.join(name))?)))
        .collect()
}

#[cfg(unix)]
#[test]
fn autosaves_take_the_permissions_of_the_save() -> TestResult {
    let (dir, save) = new_save("autosave-permissions")?;
    set_mode(&save, 0o600)?;
    let output = sim(&dir, "jogo.uaifoot", "14")?;
    assert!(output.status.success(), "{output:?}");
    for slot in [1, 2] {
        let autosave = dir.join(format!("jogo.autosave-{slot}.uaifoot"));
        assert_eq!(mode(&autosave)?, 0o600, "{slot}");
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_symlinked_autosave_is_refused_untouched() -> TestResult {
    let dir = with_autosaves("autosave-symlink")?;
    let link = dir.join("jogo.autosave-1.uaifoot");
    fs::rename(&link, dir.join("alvo"))?;
    std::os::unix::fs::symlink("alvo", &link)?;
    let before = contents(&dir)?;
    let output = sim(&dir, "jogo.uaifoot", "7")?;
    assert_rejected(output, "nao e um arquivo comum")?;
    assert!(fs::symlink_metadata(&link)?.is_symlink());
    assert_eq!(contents(&dir)?, before);
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_read_only_autosave_is_refused_untouched() -> TestResult {
    for slot in [1, 2] {
        let dir = with_autosaves(&format!("autosave-read-only-{slot}"))?;
        let locked = dir.join(format!("jogo.autosave-{slot}.uaifoot"));
        set_mode(&locked, 0o400)?;
        let before = contents(&dir)?;
        let output = sim(&dir, "jogo.uaifoot", "7")?;
        assert_rejected(output, "somente leitura")?;
        assert_eq!(mode(&locked)?, 0o400);
        assert_eq!(contents(&dir)?, before);
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_failed_autosave_write_keeps_both_autosaves() -> TestResult {
    let dir = with_autosaves("autosave-failed-write")?;
    let before = contents(&dir)?;
    let args = ["sim", "--days", "7", "--save", "jogo.uaifoot"];
    let output = limited(&dir, "trap '' XFSZ;", &args)?;
    assert_rejected(output, "jogo.autosave-1.uaifoot")?;
    assert_eq!(contents(&dir)?, before);
    Ok(())
}

fn assert_rejected(output: Output, expected: &str) -> TestResult {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let message = String::from_utf8(output.stderr)?;
    assert!(message.contains(expected), "{expected}: {message}");
    Ok(())
}
