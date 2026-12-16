//! Embute as fontes do pack de exemplo (`data/sample`) no binario desktop:
//! um binario distribuido nao acha a pasta do repositorio (story 16.3). O
//! wasm segue com o `.uaipack` que `scripts/build-web.sh` gera.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

fn walk(dir: &Path, prefix: &str, out: &mut Vec<(String, PathBuf)>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            walk(&entry.path(), &format!("{name}/"), out)?;
        } else {
            out.push((name, entry.path()));
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/sample");
    // uma pasta: o Cargo confere todo arquivo dentro dela
    println!("cargo:rerun-if-changed={}", root.display());
    let mut files = Vec::new();
    walk(&root, "", &mut files)?;
    files.sort();
    let mut src = String::from("&[\n");
    for (name, path) in files {
        let path = path.canonicalize()?;
        src += &format!("    ({name:?}, include_bytes!({path:?}).as_slice()),\n");
    }
    src += "]\n";
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or(io::ErrorKind::NotFound)?);
    fs::write(out.join("sample_pack.rs"), src)
}
