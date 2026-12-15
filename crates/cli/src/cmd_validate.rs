//! `uaifoot pack build|validate|unpack`: o I/O fica aqui, as regras no engine.

use std::error::Error;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use uaifoot_engine::{
    MAX_PACK_BYTES, PackFiles, PackSummary, build_pack, unpack_pack, validate_pack,
};

pub(crate) type CmdResult = Result<(), Box<dyn Error>>;

pub fn build(dir: &Path, out: Option<&Path>) -> CmdResult {
    let mut files = PackFiles::new();
    read_dir(dir, "", &mut files, &mut 0)?;
    let (bytes, summary) = build_pack(&files)?;
    let out = match out {
        Some(path) => path.to_path_buf(),
        // `<nome>@<data>+<hash>` -> `<nome>.uaipack`
        None => PathBuf::from(format!(
            "{}.uaipack",
            summary.pack_id.split('@').next().unwrap_or("pack")
        )),
    };
    // uma saida dentro dos fontes quebraria o proximo build ou apagaria um fonte
    let source = dir.canonicalize().map_err(|e| context(dir, e))?;
    if canonical_location(&out)
        .map_err(|e| context(&out, e))?
        .starts_with(source)
    {
        return Err(format!(
            "{}: a saida nao pode ficar dentro de {}; use -o com outro diretorio",
            out.display(),
            dir.display()
        )
        .into());
    }
    if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| context(parent, e))?;
    }
    fs::write(&out, bytes).map_err(|e| context(&out, e))?;
    report(&out, &summary);
    Ok(())
}

/// Aceita um `.uaipack` ou o diretorio dos fontes (que nada grava).
pub fn validate(file: &Path) -> CmdResult {
    if file.is_dir() {
        let mut files = PackFiles::new();
        read_dir(file, "", &mut files, &mut 0)?;
        let (_, summary) = build_pack(&files).map_err(|e| format!("{}: {e}", file.display()))?;
        report(file, &summary);
        return Ok(());
    }
    let bytes = read_capped(file, MAX_PACK_BYTES)?;
    let summary = validate_pack(&bytes).map_err(|e| format!("{}: {e}", file.display()))?;
    report(file, &summary);
    Ok(())
}

/// Desempacota qualquer `.uaipack` em `dir`, que precisa estar vazio ou nao
/// existir (nada e sobrescrito).
pub fn unpack(file: &Path, dir: &Path) -> CmdResult {
    let files = unpack_pack(&read_capped(file, MAX_PACK_BYTES)?)
        .map_err(|e| format!("{}: {e}", file.display()))?;
    if dir.exists()
        && fs::read_dir(dir)
            .map_err(|e| context(dir, e))?
            .next()
            .is_some()
    {
        return Err(format!("{}: o diretorio precisa estar vazio", dir.display()).into());
    }
    for (rel, bytes) in &files {
        let full = dir.join(rel);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).map_err(|e| context(parent, e))?;
        }
        fs::write(&full, bytes).map_err(|e| context(&full, e))?;
    }
    println!(
        "{}: {} arquivos em {}",
        file.display(),
        files.len(),
        dir.display()
    );
    Ok(())
}

fn report(file: &Path, summary: &PackSummary) {
    println!(
        "{}: ok, {} ({} clubes, {} jogadores)",
        file.display(),
        summary.pack_id,
        summary.clubes,
        summary.jogadores
    );
}

/// Onde `path` vai parar, resolvendo links e `..` mesmo que ele ainda nao
/// exista. Um link pendente e erro: nao da para saber para onde a escrita vai.
pub(crate) fn canonical_location(path: &Path) -> io::Result<PathBuf> {
    let mut resolved = std::env::current_dir()?.canonicalize()?;
    for part in path.components() {
        match part {
            Component::CurDir => continue,
            Component::ParentDir => {
                resolved.pop();
                continue;
            }
            // so o prefixo (`C:`) ainda nao e um caminho resolvivel
            Component::Prefix(_) => {
                resolved.push(part);
                continue;
            }
            _ => resolved.push(part),
        }
        match resolved.canonicalize() {
            Ok(real) => resolved = real,
            Err(e) if e.kind() == io::ErrorKind::NotFound && !resolved.is_symlink() => {}
            Err(e) => return Err(e),
        }
    }
    Ok(resolved)
}

pub(crate) fn context(path: &Path, error: std::io::Error) -> String {
    format!("{}: {error}", path.display())
}

/// Le no maximo `limit + 1` bytes: o suficiente para o engine recusar o excesso.
pub(crate) fn read_capped(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|f| f.take(limit.saturating_add(1)).read_to_end(&mut bytes))
        .map_err(|e| context(path, e))?;
    Ok(bytes)
}

/// Os bytes de um `.uaipack`, ou o pack montado de um diretorio de fontes.
pub(crate) fn pack_bytes(path: &Path) -> Result<Vec<u8>, Box<dyn Error>> {
    if !path.is_dir() {
        return Ok(read_capped(path, MAX_PACK_BYTES)?);
    }
    let mut files = PackFiles::new();
    read_dir(path, "", &mut files, &mut 0)?;
    let (bytes, _) = build_pack(&files).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(bytes)
}

/// Junta os arquivos de `dir` com caminhos relativos usando `/`. A ordem do
/// sistema de arquivos nao importa: o mapa ordena. Ocultos sao ignorados.
fn read_dir(dir: &Path, prefix: &str, files: &mut PackFiles, total: &mut u64) -> CmdResult {
    for entry in fs::read_dir(dir).map_err(|e| context(dir, e))? {
        let entry = entry.map_err(|e| context(dir, e))?;
        let path = entry.path();
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| format!("{}: nome nao e UTF-8", path.display()))?;
        if name.starts_with('.') {
            continue;
        }
        let relative = format!("{prefix}{name}");
        let kind = entry.file_type().map_err(|e| context(&path, e))?;
        if kind.is_dir() {
            read_dir(&path, &format!("{relative}/"), files, total)?;
        } else if kind.is_file() {
            let content = read_capped(&path, MAX_PACK_BYTES - *total)?;
            *total += content.len() as u64;
            if *total > MAX_PACK_BYTES {
                return Err(format!(
                    "{}: fontes excedem o limite de {MAX_PACK_BYTES} bytes",
                    path.display()
                )
                .into());
            }
            files.insert(relative, content);
        } else {
            return Err(format!(
                "{}: links e arquivos especiais nao sao aceitos",
                path.display()
            )
            .into());
        }
    }
    Ok(())
}
