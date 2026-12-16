//! CLI `uaifoot`: ferramental.
// host: a saida no terminal e o produto
#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::ffi::OsString;
#[cfg(unix)]
use std::fs::File;
use std::fs::{self, OpenOptions, Permissions};
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use anyhow::Context;
use tracing_appender::rolling::{RollingFileAppender, Rotation};

mod cmd_bench;
mod cmd_bindings;
mod cmd_calibrate;
mod cmd_replay;
mod cmd_sim;
mod cmd_validate;

const USAGE: &str = "uso:
  uaifoot pack build <dir> [-o <arquivo.uaipack>]
  uaifoot pack validate <arquivo.uaipack|diretorio>
  uaifoot pack unpack <arquivo.uaipack> <diretorio>
  uaifoot new --pack <arquivo.uaipack> [--seed <n>] --out <save>
  uaifoot sim --save <save> (--days <n> | --until <aaaa-mm-dd>) [--threads <k>]
      (sim atualiza o proprio <save> com os dias simulados e, na frequencia do
      save, grava <nome>.autosave-1.<ext> e guarda o anterior em autosave-2)
  uaifoot sim --pack <arquivo.uaipack|diretorio> --seasons <n> [--save-out <save>]
      [--seed <n>] [--threads <k>]
      (joga <n> temporadas de um jogo novo, imprime o nivel medio de cada
      divisao a cada temporada, confere ao fim de cada uma que nao
      sobra partida sem resultado, grava o save se pedido e falha se ele passa
      de 50 MB; seed padrao 42)
  uaifoot bench --pack <arquivo.uaipack|diretorio> [--threads <k>] [--wasm]
      [--check-budgets]
      (mede novo jogo, carregar, dia cheio, temporada e pico de RAM; com
      --check-budgets sai != 0 acima dos tetos do NFR-1; --wasm usa os tetos
      do WASM)
  uaifoot match --home <clube> --away <clube> --seed <n> [--pack <arquivo.uaipack|diretorio>]
      [--regras <id>] [--tiebreak none|extra-penalties|penalties]
      (partida avulsa, sem save; o pack padrao e data/sample, relativo ao
      diretorio atual, e as Leis padrao sao as do conjunto `padrao`)
  uaifoot calibrate --n <n> [--seed <n>] [--pack <arquivo.uaipack|diretorio>]
      [--regras <id>] [--threads <k>]
      (bateria estatistica deterministica; use `uaifoot calibrate --help` para
      ver as bandas e tolerancias ativas)
  uaifoot replay <save>
      (reaplica o log do save e confere o content_hash; o log da execucao fica
      em logs/, ao lado do save)
  uaifoot bindings [--out <arquivo.ts>] [--check]
      (gera ou verifica app/ui/src/bindings.ts a partir dos DTOs do motor)";

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let result = match args.as_slice() {
        [pack, build, dir] if pack == "pack" && build == "build" => {
            cmd_validate::build(Path::new(dir), None)
        }
        [pack, build, dir, flag, out] if pack == "pack" && build == "build" && flag == "-o" => {
            cmd_validate::build(Path::new(dir), Some(Path::new(out)))
        }
        [pack, validate, file] if pack == "pack" && validate == "validate" => {
            cmd_validate::validate(Path::new(file))
        }
        [pack, unpack, file, dir] if pack == "pack" && unpack == "unpack" => {
            cmd_validate::unpack(Path::new(file), Path::new(dir))
        }
        [new, rest @ ..] if new == "new" => match cmd_sim::parse_new(rest) {
            Some(args) => cmd_sim::new(args),
            None => return usage(),
        },
        [sim, rest @ ..] if sim == "sim" => match cmd_sim::parse_sim(rest) {
            Some(args) => cmd_sim::sim(args),
            None => return usage(),
        },
        [bench, rest @ ..] if bench == "bench" => match cmd_bench::parse(rest) {
            Some(args) => cmd_bench::bench(args),
            None => return usage(),
        },
        [game, rest @ ..] if game == "match" => match cmd_sim::parse_match(rest) {
            Some(args) => cmd_sim::play(args),
            None => return usage(),
        },
        [cal, rest @ ..] if cal == "calibrate" => match cmd_calibrate::parse_calibrate(rest) {
            cmd_calibrate::ParseOutcome::Help => {
                println!("{}", cmd_calibrate::CALIBRATE_HELP);
                return ExitCode::SUCCESS;
            }
            cmd_calibrate::ParseOutcome::Args(args) => {
                cmd_calibrate::calibrate(args).map_err(|e| format!("{e:#}").into())
            }
            cmd_calibrate::ParseOutcome::Invalid => {
                eprintln!("{}", cmd_calibrate::CALIBRATE_HELP);
                return ExitCode::from(2);
            }
        },
        [replay, save] if replay == "replay" => {
            let save = Path::new(save);
            // um caminho errado nao cria `logs/`; sem log, o replay roda igual
            if save.is_file()
                && let Err(e) = init_tracing(save)
            {
                eprintln!("aviso: {e:#}");
            }
            // `{:#}` mantem a cadeia de contexto do anyhow
            cmd_replay::replay(save).map_err(|e| format!("{e:#}").into())
        }
        [bindings, rest @ ..] if bindings == "bindings" => match cmd_bindings::parse(rest) {
            Some(args) => cmd_bindings::run(args),
            None => return usage(),
        },
        _ => return usage(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("erro: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Arquivos de log mantidos; a rotacao e diaria.
const LOGS_MANTIDOS: usize = 7;

/// `tracing` em arquivo rotativo, na pasta `logs/` ao lado do save.
fn init_tracing(save: &Path) -> anyhow::Result<()> {
    let dir = save.parent().unwrap_or(Path::new("")).join("logs");
    let unavailable = || format!("{}: log indisponivel", dir.display());
    // criada antes: o appender reclama no stderr de uma pasta que nao existe
    match fs::create_dir(&dir) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => {
            return Err(e).with_context(unavailable);
        }
        _ => {}
    }
    let file = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("uaifoot")
        .filename_suffix("log")
        .max_log_files(LOGS_MANTIDOS)
        .build(&dir)
        .with_context(unavailable)?;
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(file)
        .try_init()
        .map_err(|e| anyhow::anyhow!("tracing: {e}"))
        .with_context(unavailable)
}

/// Grava por temporario no mesmo diretorio + `sync_all` + `rename`: `path` tem
/// sempre o conteudo antigo ou o novo, inteiro. Um processo morto no meio deixa
/// so o temporario `.<nome>.<pid>.tmp`. Um destino somente leitura ou que nao
/// seja um arquivo comum e recusado. Um destino novo recebe `modelo`, se houver;
/// um que ja existe mantem as proprias permissoes.
fn gravar_atomico(path: &Path, bytes: &[u8], modelo: Option<Permissions>) -> io::Result<()> {
    // um link continua apontando para o save, em vez de virar um arquivo comum
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "falta o nome do arquivo"))?;
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp_name = OsString::from(".");
    temp_name.push(name);
    temp_name.push(format!(".{}.tmp", std::process::id()));
    let temp = dir.join(temp_name);
    // sem seguir links: um link pendente tambem nao e um arquivo comum
    let previous = match fs::symlink_metadata(&path) {
        Ok(m) if !m.is_file() => return Err(io::Error::other("o destino nao e um arquivo comum")),
        Ok(m) if m.permissions().readonly() => {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "o destino e somente leitura",
            ));
        }
        Ok(m) => Some(m.permissions()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => modelo,
        Err(e) => return Err(e),
    };
    // sobra de um processo morto com o mesmo pid; `create_new` nao segue nem
    // trunca o que restar no caminho
    match fs::remove_file(&temp) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }

    let written = (|| {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        if let Some(permissions) = previous {
            file.set_permissions(permissions)?;
        }
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, &path)
    })();
    if written.is_err() {
        // o erro que interessa e o da gravacao
        let _ = fs::remove_file(&temp);
        return written;
    }
    sincronizar_diretorio(dir, &path);
    Ok(())
}

/// O rename so e duravel depois do sync do diretorio; o Windows nao oferece.
/// `path` ja foi trocado: falhar aqui faria o usuario repetir o comando.
fn sincronizar_diretorio(dir: &Path, path: &Path) {
    #[cfg(unix)]
    match File::open(dir).and_then(|d| d.sync_all()) {
        Err(e) if e.kind() != io::ErrorKind::InvalidInput => eprintln!(
            "aviso: {}: gravado, mas o diretorio nao foi sincronizado: {e}",
            path.display()
        ),
        _ => {}
    }
    #[cfg(not(unix))]
    let _ = (dir, path);
}

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}
