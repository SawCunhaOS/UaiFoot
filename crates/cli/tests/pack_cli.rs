//! O binario de ponta a ponta: sucesso e rejeicao sem panico.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn Error>>;

const CLUB: &str = "clubes/atletico-brumavento.json";
const COUNTS: &str = "(8 clubes, 240 jogadores)";

fn sample() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini")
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
    assert!(tmp.join("mini.uaipack").is_file());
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
    // o diretorio dos fontes tambem pode ser validado
    let validate = || uaifoot().args(["pack", "validate"]).arg(&source).output();
    assert_ok(validate()?)?;
    fs::write(source.join(CLUB), club.replacen("\"GOL\"", "\"ZAG\"", 1))?;
    assert_rejected(validate()?, "GOL: 2 de 3")?;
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

fn new_save(pack: &Path, out: &Path, seed: Option<&str>) -> std::io::Result<Output> {
    let mut command = uaifoot();
    command
        .args(["new", "--pack"])
        .arg(pack)
        .arg("--out")
        .arg(out);
    if let Some(seed) = seed {
        command.args(["--seed", seed]);
    }
    command.output()
}

/// `(seed, content_hash)` impressos por `uaifoot new`.
fn created(output: Output) -> Result<(String, String), Box<dyn Error>> {
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8(output.stdout)?;
    let (_, rest) = text.split_once("ok, seed ").ok_or("sem seed")?;
    let (seed, hash) = rest
        .trim_end()
        .split_once(", content_hash ")
        .ok_or("sem content_hash")?;
    assert_eq!(hash.len(), 64, "{text}");
    Ok((seed.to_owned(), hash.to_owned()))
}

#[test]
fn new_prints_a_reproducible_seed() -> TestResult {
    let dir = scratch("new")?;
    let pack = dir.join("sample.uaipack");
    assert!(build(&sample(), &pack)?.status.success());

    let (seed, hash) = created(new_save(&pack, &dir.join("saves/a.uaifoot"), None)?)?;
    let other = created(new_save(&pack, &dir.join("c.uaifoot"), None)?)?;
    assert_ne!(seed, other.0);
    assert_ne!(hash, other.1);
    let again = created(new_save(&pack, &dir.join("b.uaifoot"), Some(&seed))?)?;
    assert_eq!(again, (seed.clone(), hash.clone()));
    assert_eq!(
        fs::read(dir.join("saves/a.uaifoot"))?,
        fs::read(dir.join("b.uaifoot"))?
    );

    fs::remove_file(&pack)?;
    let session = uaifoot_engine::load(&fs::read(dir.join("saves/a.uaifoot"))?)?;
    let loaded: String = session
        .content_hash()?
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(loaded, hash);
    let options = &session.sim_state().opcoes_fixas;
    assert_eq!(options.seed, seed.parse::<u64>()?);
    assert_eq!(options.modo, uaifoot_engine::ModoJogo::Carreira);
    Ok(())
}

#[test]
fn new_rejects_bad_input_without_writing() -> TestResult {
    let dir = scratch("new-bad")?;
    let pack = dir.join("bad.uaipack");
    let out = dir.join("jogo.uaifoot");
    fs::write(&pack, b"lixo")?;
    assert_rejected(new_save(&pack, &out, Some("1"))?, "bad.uaipack")?;
    assert_rejected(new_save(&pack, &out, Some("-1"))?, "u64")?;
    let usage = uaifoot().args(["new", "--pack"]).arg(&pack).output()?;
    assert_eq!(usage.status.code(), Some(2), "{usage:?}");
    assert!(!out.exists());
    Ok(())
}

#[test]
fn new_refuses_bad_arguments_and_keeps_the_pack() -> TestResult {
    let dir = scratch("new-args")?;
    let pack = dir.join("sample.uaipack");
    assert!(build(&sample(), &pack)?.status.success());
    let original = fs::read(&pack)?;

    // o mesmo arquivo, escrito de outro jeito
    fs::create_dir(dir.join("sub"))?;
    for out in [pack.clone(), dir.join("sub/../sample.uaipack")] {
        assert_rejected(new_save(&pack, &out, Some("1"))?, "sample.uaipack")?;
        assert_eq!(fs::read(&pack)?, original);
    }

    let out = dir.join("jogo.uaifoot");
    let (p, o) = (pack.as_os_str(), out.as_os_str());
    let flag = std::ffi::OsStr::new;
    let (fp, fo, fs_) = (flag("--pack"), flag("--out"), flag("--seed"));
    for args in [
        vec![fp, p, fo, o, fs_, flag("1"), fs_, flag("2")],
        vec![fp, p, fo, o, flag("--modo"), flag("livre")],
        vec![fo, o],
        vec![fp, p],
    ] {
        let output = uaifoot().arg("new").args(&args).output()?;
        assert_eq!(output.status.code(), Some(2), "{args:?}: {output:?}");
        assert!(!out.exists(), "{args:?}");
    }

    let missing = dir.join("sumido.uaipack");
    assert_rejected(new_save(&missing, &out, Some("1"))?, "sumido.uaipack")?;
    assert!(!out.exists());
    Ok(())
}

#[test]
fn sim_gives_the_same_hash_with_any_thread_count_and_rewrites_the_save() -> TestResult {
    let tmp = scratch("sim")?;
    let pack = tmp.join("sample.uaipack");
    let save = tmp.join("jogo.uaifoot");
    assert_ok(build(&sample(), &pack)?)?;
    let created = uaifoot()
        .args(["new", "--seed", "42", "--pack"])
        .arg(&pack)
        .arg("--out")
        .arg(&save)
        .output()?;
    assert!(created.status.success(), "{created:?}");
    let before = fs::read(&save)?;
    let sim = |extra: &[&str]| {
        uaifoot()
            .args(["sim", "--save"])
            .arg(&save)
            .args(extra)
            .output()
    };
    // cada execucao parte do mesmo save, porque `sim` o regrava
    let line = |extra: &[&str]| -> Result<String, Box<dyn Error>> {
        fs::write(&save, &before)?;
        let output = sim(extra)?;
        assert!(output.status.success(), "{output:?}");
        Ok(String::from_utf8(output.stdout)?)
    };

    let one = line(&["--days", "60", "--threads", "1"])?;
    assert!(one.contains("ok, 60 dias, data 2027-01-28"), "{one}");
    assert_eq!(one, line(&["--days", "60", "--threads", "8"])?);
    assert_eq!(one, line(&["--until", "2027-01-28"])?);
    let after = fs::read(&save)?;
    assert_ne!(after, before);
    let date = uaifoot_engine::load(&after)?.sim_state().world.data;
    assert_eq!((date.year(), date.month(), date.day()), (2027, 1, 28));
    fs::write(&save, &before)?;

    // um uso recusado nao toca no save
    assert_rejected(sim(&["--days", "-1"])?, "--days")?;
    assert_rejected(sim(&["--until", "2020-01-01"])?, "a partir de 2026-11-29")?;
    assert_rejected(sim(&["--days", "1", "--threads", "0"])?, "--threads")?;
    for shape in ["2027-1-1", "+2027-+1-+1", "2027-01-1", "2027/01/01"] {
        assert_rejected(sim(&["--until", shape])?, "aaaa-mm-dd")?;
    }
    for usage in [
        &[][..],
        &["--days", "1", "--until", "2027-01-01"],
        &["--days", "1", "--days", "2"],
        &["--days", "1", "--save", "outro"],
        &["--days", "1", "--dias", "2"],
        &["--days"],
        &["--days", "1", "--threads"],
    ] {
        assert_eq!(sim(usage)?.status.code(), Some(2), "{usage:?}");
    }
    let no_save = uaifoot().args(["sim", "--days", "1"]).output()?;
    assert_eq!(no_save.status.code(), Some(2), "{no_save:?}");
    assert_eq!(fs::read(&save)?, before);
    Ok(())
}

#[test]
fn match_prints_the_same_events_for_the_same_seed() -> TestResult {
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini");
    let run = |home: &str, seed: &str| {
        uaifoot()
            .args([
                "match",
                "--home",
                home,
                "--away",
                "porto-zimbro",
                "--seed",
                seed,
            ])
            .arg("--pack")
            .arg(&sample)
            .output()
    };
    let first = run("atletico-brumavento", "2027")?;
    assert!(first.status.success(), "{first:?}");
    let text = String::from_utf8(first.stdout.clone())?;
    assert!(text.starts_with("atletico-brumavento "), "{text}");
    assert!(
        text.contains("acrescimos") && text.contains("Chute"),
        "{text}"
    );
    assert_eq!(run("atletico-brumavento", "2027")?.stdout, first.stdout);
    assert_ne!(run("atletico-brumavento", "2028")?.stdout, first.stdout);

    let missing = run("nao-existe", "1")?;
    assert_eq!(missing.status.code(), Some(1), "{missing:?}");
    assert!(String::from_utf8(missing.stderr)?.contains("nao-existe"));

    // um `.uaipack` montado da a mesma partida
    let pack = scratch("match")?.join("sample.uaipack");
    assert!(build(&sample, &pack)?.status.success());
    let args = [
        "match",
        "--home",
        "atletico-brumavento",
        "--away",
        "porto-zimbro",
        "--seed",
        "2027",
    ];
    let packed = uaifoot().args(args).arg("--pack").arg(&pack).output()?;
    assert_eq!(packed.stdout, first.stdout, "{packed:?}");
    // sem `--pack`, a partir da raiz, vale o pack ficticio nacional
    let root = sample.join("../..");
    let nacional = [
        "match",
        "--home",
        "palmerias-sp",
        "--away",
        "flamerengo-rj",
        "--seed",
        "2027",
    ];
    let default = uaifoot().args(nacional).current_dir(&root).output()?;
    assert!(default.status.success(), "{default:?}");
    let explicit = uaifoot()
        .args(nacional)
        .args(["--pack", "data/sample"])
        .current_dir(&root)
        .output()?;
    assert_eq!(default.stdout, explicit.stdout, "{default:?}");

    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().ok_or("vazio")?.split(' ').collect();
    let score: [u32; 2] = [
        header.get(1).ok_or("sem placar")?.parse()?,
        header.get(3).ok_or("sem placar")?.parse()?,
    ];
    let mut goals = [0, 0];
    for (n, line) in lines.enumerate() {
        // `<minuto>' <evento> <clube> <jogador>`
        let fields: Vec<&str> = line.split_whitespace().collect();
        let [minute, kind, club, player] = fields[..] else {
            return Err(format!("linha inesperada: {line}").into());
        };
        if n == 0 {
            let clock = minute.strip_suffix('\'').ok_or("sem minuto")?;
            let regular = clock.split('+').next().ok_or("sem minuto")?;
            assert!((1..=90).contains(&regular.parse::<u8>()?), "{line}");
            assert!(player.starts_with("jog-sample-"), "{line}");
        }
        let home = club == "atletico-brumavento";
        assert!(home || club == "porto-zimbro", "{line}");
        match kind {
            "GolMarcado" => goals[usize::from(!home)] += 1,
            "GolContraMarcado" => goals[usize::from(home)] += 1,
            _ => {}
        }
    }
    assert_eq!(goals, score, "{text}");
    assert!(score != [0, 0], "{text}");
    // seed fixa com substituicao e vermelho para a comissao
    let text = String::from_utf8(run("atletico-brumavento", "12")?.stdout)?;
    let line = |kind: &str| -> Result<Vec<&str>, Box<dyn Error>> {
        let found = text.lines().find(|l| l.contains(kind));
        Ok(found.ok_or("sem a linha")?.split_whitespace().collect())
    };
    let [_, _, _, who] = line("SubstituicaoFeita")?[..] else {
        return Err("substituicao fora do formato".into());
    };
    let (out, inn) = who.split_once('>').ok_or("sem `sai>entra`")?;
    assert!(out.starts_with("jog-sample-") && inn.starts_with("jog-sample-") && out != inn);
    let [_, _, _, who] = line("CartaoComissao")?[..] else {
        return Err("cartao fora do formato".into());
    };
    assert_eq!(who, "tec-sample-01:vermelho");
    let laws = |id| {
        uaifoot()
            .args(args)
            .args(["--regras", id])
            .arg("--pack")
            .arg(&sample)
            .output()
    };
    assert_eq!(laws("padrao")?.stdout, first.stdout);
    let unknown = laws("nao-existe")?;
    assert_eq!(unknown.status.code(), Some(1), "{unknown:?}");
    assert!(String::from_utf8(unknown.stderr)?.contains("nao-existe"));
    let usage = uaifoot().args(["match", "--seed", "1"]).output()?;
    assert_eq!(usage.status.code(), Some(2));
    Ok(())
}

#[test]
fn match_tiebreak_prints_the_extra_time_and_the_shootout() -> TestResult {
    const CLUBES: [&str; 2] = ["atletico-brumavento", "porto-zimbro"];
    // a seed 8 empata nos 90 minutos e na prorrogacao
    let run = |tiebreak: Option<&str>| {
        let mut command = uaifoot();
        command.args(["match", "--home", CLUBES[0], "--away", CLUBES[1]]);
        command.args(["--seed", "8", "--pack"]).arg(sample());
        if let Some(modo) = tiebreak {
            command.args(["--tiebreak", modo]);
        }
        command.output()
    };
    let text = |modo| -> Result<String, Box<dyn Error>> {
        let output = run(modo)?;
        assert!(output.status.success(), "{output:?}");
        Ok(String::from_utf8(output.stdout)?)
    };
    assert_eq!(text(Some("none"))?, text(None)?);
    assert!(!text(None)?.contains("penaltis"));

    let penalties = text(Some("penalties"))?;
    assert!(!penalties.contains("ExtraTimeStarted"), "{penalties}");
    let mut lines = penalties.lines().skip(1);
    let placar = lines
        .next()
        .and_then(|l| l.strip_prefix("penaltis: "))
        .ok_or("sem o placar dos penaltis")?;
    let (casa, fora) = placar.split_once(" x ").ok_or("placar fora do formato")?;
    let vencedor = CLUBES[usize::from(fora.parse::<u8>()? > casa.parse::<u8>()?)];
    assert_eq!(
        lines.next(),
        Some(format!("vencedor no desempate: {vencedor}").as_str())
    );
    let rows = |kind: &str| -> Vec<Vec<&str>> {
        penalties
            .lines()
            .filter(|l| l.contains(kind))
            .map(|l| l.split_whitespace().collect())
            .collect()
    };
    let kicks = rows("PenaltyShootoutKick");
    assert!(kicks.len() >= 6, "{penalties}");
    for (n, row) in kicks.iter().enumerate() {
        // `- PenaltyShootoutKick <clube> <cobrador>><goleiro>:<n>:<desfecho>:<placar>`
        let [minute, _, club, who] = row[..] else {
            return Err(format!("linha inesperada: {row:?}").into());
        };
        assert!(minute == "-" && CLUBES.contains(&club), "{row:?}");
        let parts: Vec<&str> = who.split(':').collect();
        let [duelo, ordem, desfecho, _] = parts[..] else {
            return Err(format!("cobranca fora do formato: {who}").into());
        };
        assert!(duelo.split_once('>').is_some(), "{who}");
        assert_eq!(ordem.parse::<usize>()?, n + 1);
        assert!(["Scored", "Saved", "Missed"].contains(&desfecho), "{who}");
    }
    let end = rows("PenaltyShootoutEnded");
    assert_eq!(
        end,
        [vec![
            "-",
            "PenaltyShootoutEnded",
            vencedor,
            &format!("{casa}x{fora}")
        ]]
    );

    let extra = text(Some("extra-penalties"))?;
    let started: Vec<&str> = extra
        .lines()
        .find(|l| l.contains("ExtraTimeStarted"))
        .ok_or("sem prorrogacao")?
        .split_whitespace()
        .collect();
    assert_eq!(started, ["-", "ExtraTimeStarted", "-", "-"]);

    let invalid = run(Some("gol-de-ouro"))?;
    assert_eq!(invalid.status.code(), Some(2), "{invalid:?}");
    Ok(())
}

#[test]
fn calibrate_cli_validates_inputs_documents_bands_and_is_deterministic() -> TestResult {
    let help = uaifoot().args(["calibrate", "--help"]).output()?;
    assert!(help.status.success(), "{help:?}");
    let help_text = String::from_utf8(help.stdout)?;
    assert!(help_text.contains("55.00%..=60.00%"), "{help_text}");
    assert!(help_text.contains("17.00%..=23.00%"), "{help_text}");
    assert!(help_text.contains("20.00%..=25.00%"), "{help_text}");
    assert!(help_text.contains("2.80..=3.30"), "{help_text}");
    assert!(help_text.contains("42.00%..=48.00%"), "{help_text}");

    let zero = uaifoot().args(["calibrate", "--n", "0"]).output()?;
    assert_eq!(zero.status.code(), Some(1), "{zero:?}");
    let zero_err = String::from_utf8(zero.stderr)?;
    assert!(zero_err.contains("maior que 0"), "{zero_err}");

    let missing_n = uaifoot().args(["calibrate"]).output()?;
    assert_eq!(missing_n.status.code(), Some(2), "{missing_n:?}");

    // 1T e 4T produzem relatorio identico
    let root = sample().join("../..");
    let run = |threads: &str| {
        uaifoot()
            .args([
                "calibrate",
                "--n",
                "100",
                "--seed",
                "42",
                "--threads",
                threads,
            ])
            .current_dir(&root)
            .output()
    };
    let one = run("1")?;
    let four = run("4")?;
    assert_eq!(one.stdout, four.stdout);
    assert_eq!(one.status.code(), four.status.code());
    // sem `--pack` vale o pack pequeno, e nao o nacional
    let mini = uaifoot()
        .args(["calibrate", "--n", "100", "--seed", "42"])
        .args(["--pack", "data/mini"])
        .current_dir(&root)
        .output()?;
    assert_eq!(one.stdout, mini.stdout, "{mini:?}");
    let report = String::from_utf8(one.stdout)?;
    assert!(report.contains("vitoria favorito (neutro):"), "{report}");
    assert!(report.contains("empate           (neutro):"), "{report}");
    assert!(report.contains("vitoria azarao   (neutro):"), "{report}");
    assert!(report.contains("gols por jogo    (neutro):"), "{report}");
    assert!(report.contains("vitoria mandante (mando):"), "{report}");

    // amostra n=1 quase certamente viola bandas e devolve codigo != 0 com relatorio
    let small = uaifoot()
        .args(["calibrate", "--n", "1", "--seed", "42"])
        .current_dir(&root)
        .output()?;
    assert_eq!(small.status.code(), Some(1), "{small:?}");
    let small_out = String::from_utf8(small.stdout)?;
    assert!(small_out.contains("[FORA]"), "{small_out}");
    let small_err = String::from_utf8(small.stderr)?;
    assert!(small_err.contains("calibragem reprovada"), "{small_err}");

    // pack sem pares com diferenca de XI >= 10 pontos e recusado antes do lote
    let dir = scratch("calibrate-no-pairs")?;
    copy(&sample(), &dir)?;
    // remove os clubes extremos para deixar so clubes proximos em forca
    for entry in fs::read_dir(dir.join("clubes"))? {
        let path = entry?.path();
        if let Some(name) = path.file_name().and_then(|n| n.to_str())
            && !matches!(name, "jatoba-rubro.json" | "ferrolandia.json")
        {
            fs::remove_file(&path)?;
        }
    }
    fs::write(dir.join("calendario-2027.ron"), "(amistosos: [])\n")?;
    fs::write(
        dir.join("competicoes/liga-valdoria.ron"),
        "(id: \"liga-valdoria\", nome: \"Liga\", regras: \"padrao\", participantes: [\"jatoba-rubro\", \"ferrolandia\"], valid_from: 2027, valid_until: None)\n",
    )?;
    fs::write(
        dir.join("competicoes/torneio-regional.ron"),
        "(id: \"torneio-regional\", nome: \"Regional\", regras: \"padrao\", participantes: [\"jatoba-rubro\", \"ferrolandia\"], valid_from: 2027, valid_until: None)\n",
    )?;
    let no_pairs = uaifoot()
        .args(["calibrate", "--n", "10", "--pack"])
        .arg(&dir)
        .output()?;
    assert_eq!(no_pairs.status.code(), Some(1), "{no_pairs:?}");
    let no_pairs_err = String::from_utf8(no_pairs.stderr)?;
    assert!(
        no_pairs_err.contains("diferenca de XI >= 10"),
        "{no_pairs_err}"
    );
    Ok(())
}

#[test]
fn validate_names_the_competition_and_the_orphan_slot() -> TestResult {
    let source = scratch("orphan-slot")?.join("source");
    copy(&sample(), &source)?;
    let path = source.join("competicoes/torneio-regional.ron");
    let text = fs::read_to_string(&path)?.replace(
        "var_disponivel: false,",
        r#"var_disponivel: false, fases: [Final((
            entrada: FromOutcome(comp_id: "fantasma", stage_idx: 0, from_rank: 1, to_rank: 2),
            jogos: Single, mando: Draw, sorteio: Open, datas: [(mes: 5, dia: 1)]))],"#,
    );
    fs::write(&path, text)?;
    let validate = uaifoot().args(["pack", "validate"]).arg(&source).output()?;
    assert_rejected(
        validate,
        "competitions.unresolved_slot: competicao \"torneio-regional\", fase 0, \
         vaga #0 FromOutcome { comp_id: \"fantasma\"",
    )
}

fn sim_seasons(pack: &Path, seasons: &str, out: &Path) -> std::io::Result<Output> {
    uaifoot()
        .args(["sim", "--seasons", seasons, "--pack"])
        .arg(pack)
        .arg("--save-out")
        .arg(out)
        .output()
}

#[test]
fn sim_seasons_refuses_bad_arguments() -> TestResult {
    let dir = scratch("seasons-args")?;
    let out = dir.join("jogo.uaifoot");
    let seasons = [
        "--pack",
        "p",
        "--seasons",
        "1",
        "--save-out",
        "jogo.uaifoot",
    ];
    let mut usages: Vec<Vec<&str>> = vec![
        // falta --pack ou --seasons (--save-out passou a ser opcional)
        seasons[2..].to_vec(),
        [&seasons[..2], &seasons[4..]].concat(),
        vec!["--save", "s", "--days", "1", "--seed", "1"],
        vec!["--save", "s", "--days", "1", "--pack", "p"],
    ];
    // os dois modos misturados
    for extra in [["--save", "s"], ["--days", "1"], ["--until", "2027-02-01"]] {
        usages.push([&seasons[..], &extra].concat());
    }
    for args in usages {
        let output = uaifoot()
            .arg("sim")
            .args(&args)
            .current_dir(&dir)
            .output()?;
        assert_eq!(output.status.code(), Some(2), "{args:?}: {output:?}");
    }
    for n in ["0", "101"] {
        assert_rejected(sim_seasons(&sample(), n, &out)?, "esperado de 1 a 100")?;
    }
    let seed = uaifoot()
        .args(["sim", "--seasons", "1", "--seed", "-1", "--pack"])
        .arg(sample())
        .arg("--save-out")
        .arg(&out)
        .output()?;
    assert_rejected(seed, "u64")?;
    assert!(!out.exists());
    Ok(())
}

#[test]
fn sim_seasons_never_writes_over_the_pack() -> TestResult {
    let dir = scratch("seasons-inside")?;
    let source = dir.join("source");
    copy(&sample(), &source)?;
    let pack = dir.join("sample.uaipack");
    assert!(build(&source, &pack)?.status.success());
    let (calendar, packed) = (fs::read(source.join("calendario.ron"))?, fs::read(&pack)?);
    for (pack, out) in [
        (&pack, pack.clone()),
        (&source, source.clone()),
        (&source, source.join("calendario.ron")),
        (&source, source.join("novo/jogo.uaifoot")),
        (&source, dir.join("nada/../source/jogo.uaifoot")),
    ] {
        let refused = sim_seasons(pack, "1", &out)?;
        assert_rejected(refused, "a saida nao pode ser o pack nem ficar dentro dele")?;
    }
    assert_eq!(fs::read(source.join("calendario.ron"))?, calendar);
    assert_eq!(fs::read(&pack)?, packed);
    assert!(!source.join("novo").exists() && !source.join("jogo.uaifoot").exists());
    Ok(())
}

#[test]
fn sim_seasons_plays_one_season_and_saves_it() -> TestResult {
    let dir = scratch("seasons-ok")?;
    let out = dir.join("saves/jogo.uaifoot");
    let output = sim_seasons(&sample(), "1", &out)?;
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8(output.stdout)?;
    assert!(text.contains("1 temporadas, "), "{text}");

    let bytes = fs::read(&out)?;
    let session = uaifoot_engine::load(&bytes)?;
    let world = &session.sim_state().world;
    assert_eq!(world.season, 2027);
    assert!(world.historico.recent_seasons.contains_key(&2026));
    // houve autosaves: o log so cobre os dias desde o ultimo, com a base dele
    let log = uaifoot_engine::decode_save(&bytes)?.log;
    assert!(log.base.is_some());
    assert!(log.entries.len() <= usize::from(world.opcoes.autosave_dias));
    Ok(())
}

#[test]
fn sim_seasons_without_save_out_writes_nothing() -> TestResult {
    let dir = scratch("seasons-no-out")?;
    let output = uaifoot()
        .args(["sim", "--seasons", "1", "--pack"])
        .arg(sample())
        .current_dir(&dir)
        .output()?;
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8(output.stdout)?.contains("encerrada"));
    assert_eq!(fs::read_dir(&dir)?.count(), 0);
    Ok(())
}

#[test]
fn bench_refuses_bad_arguments() -> TestResult {
    let pack = sample();
    let run = |args: &[&str]| uaifoot().arg("bench").args(args).output();
    let pack = pack.to_string_lossy();
    // uso incorreto: flag desconhecida, falta --pack, --wasm com mais de 1 thread
    for args in [
        vec!["--pack", &pack, "--bogus"],
        vec!["--threads", "1"],
        vec!["--pack", &pack, "--wasm", "--threads", "8"],
    ] {
        assert_eq!(run(&args)?.status.code(), Some(2), "{args:?}");
    }
    assert_rejected(
        run(&["--pack", &pack, "--threads", "0"])?,
        "esperado um inteiro >= 1",
    )?;
    assert_rejected(
        run(&["--pack", &pack, "--threads", "x"])?,
        "esperado um inteiro >= 1",
    )?;
    Ok(())
}

/// `pack unpack` e `pack build` de novo dao os mesmos bytes (e o mesmo
/// `pack_id`); diretorio com arquivos e pack quebrado sao recusados.
#[test]
fn unpack_and_build_round_trip() -> TestResult {
    let tmp = scratch("unpack")?;
    let pack = tmp.join("sample.uaipack");
    assert_ok(build(&sample(), &pack)?)?;

    let dir = tmp.join("unpacked");
    let unpacked = uaifoot()
        .args(["pack", "unpack"])
        .arg(&pack)
        .arg(&dir)
        .output()?;
    assert!(unpacked.status.success(), "{unpacked:?}");
    assert!(dir.join(CLUB).is_file());

    let again = tmp.join("again.uaipack");
    assert_ok(build(&dir, &again)?)?;
    assert!(
        fs::read(&pack)? == fs::read(&again)?,
        "ida e volta mudou o pack"
    );

    // nada e sobrescrito: o destino precisa estar vazio
    let refused = uaifoot()
        .args(["pack", "unpack"])
        .arg(&pack)
        .arg(&dir)
        .output()?;
    assert_rejected(refused, "o diretorio precisa estar vazio")?;

    let broken = tmp.join("broken.uaipack");
    let mut bytes = fs::read(&pack)?;
    bytes.truncate(700);
    fs::write(&broken, bytes)?;
    let rejected = uaifoot()
        .args(["pack", "unpack"])
        .arg(&broken)
        .arg(tmp.join("vazio"))
        .output()?;
    assert_rejected(rejected, "tar invalido")?;
    assert!(!tmp.join("vazio").exists());
    Ok(())
}
