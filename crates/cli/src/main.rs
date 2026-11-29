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

mod cmd_sim;
mod cmd_validate;

const USAGE: &str = "uso:
  uaifoot pack build <dir> [-o <arquivo.uaipack>]
  uaifoot pack validate <arquivo.uaipack>
  uaifoot new --pack <arquivo.uaipack> [--seed <n>] --out <save>
  uaifoot sim --save <save> (--days <n> | --until <aaaa-mm-dd>) [--threads <k>]
      (sim atualiza o proprio <save> com os dias simulados e, na frequencia do
      save, grava <nome>.autosave-1.<ext> e guarda o anterior em autosave-2)";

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
        [new, rest @ ..] if new == "new" => match cmd_sim::parse_new(rest) {
            Some(args) => cmd_sim::new(args),
            None => return usage(),
        },
        [sim, rest @ ..] if sim == "sim" => match cmd_sim::parse_sim(rest) {
            Some(args) => cmd_sim::sim(args),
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
