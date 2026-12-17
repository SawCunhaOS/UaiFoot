//! Embute o `.uaipack` padrao no binario, no desktop e no wasm: o mesmo pack
//! nos dois alvos (AD-18), e um binario distribuido nao acha o repositorio
//! (story 16.3).
//!
//! `UAIFOOT_PACK=<arquivo.uaipack>` embute um pack pronto (o pack da release,
//! AD-12), validado aqui. Sem a variavel, ou se o arquivo faltar, o pack
//! ficticio e montado de `data/sample`, como o `uaifoot pack build` faria.
// ponytail: o pack inteiro vai no binario; um pack real com PNGs (centenas de
// MB) deve ir ao lado do executavel e ser lido sob demanda, nao embutido.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::{env, fs};

/// Junta as fontes com caminhos relativos usando `/` (ocultos ficam de fora,
/// como no `read_dir` do `uaifoot-cli`).
fn walk(dir: &Path, prefix: &str, out: &mut uaifoot_pack::Files) -> Result<(), Box<dyn Error>> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let name = format!("{prefix}{name}");
        if entry.file_type()?.is_dir() {
            walk(&entry.path(), &format!("{name}/"), out)?;
        } else {
            out.insert(name, fs::read(entry.path())?);
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-env-changed=UAIFOOT_PACK");
    // Teto de RAM da web: 2 GB (decisao de 17/12/2026, para caber o pack full
    // do Brasfoot). Sem `--max-memory` o wasm32 cresce ate 4 GiB; com ele o
    // jogo falha ao passar do teto em vez de levar o navegador junto.
    // 2147483648 bytes = 32768 paginas de 64 KiB (multiplo de pagina, abaixo
    // dos 4 GiB da memoria de 32 bits). Aqui e nao num `.cargo/config.toml`:
    // os builds rodam da raiz com `--manifest-path`, e o config do `game/`
    // nao seria lido.
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        println!("cargo:rustc-link-arg=--max-memory=2147483648");
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("sem OUT_DIR")?).join("padrao.uaipack");
    if let Some(pack) = env::var_os("UAIFOOT_PACK").map(PathBuf::from) {
        println!("cargo:rerun-if-changed={}", pack.display());
        if pack.is_file() {
            let bytes = fs::read(&pack)?;
            uaifoot_pack::load_bytes(&bytes).map_err(|e| format!("{}: {e}", pack.display()))?;
            fs::write(&out, bytes)?;
            return Ok(());
        }
        println!(
            "cargo:warning=UAIFOOT_PACK={} nao existe; embutindo o pack de exemplo",
            pack.display()
        );
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/sample");
    // uma pasta: o Cargo confere todo arquivo dentro dela
    println!("cargo:rerun-if-changed={}", root.display());
    let mut files = uaifoot_pack::Files::new();
    walk(&root, "", &mut files)?;
    let (bytes, _) = uaifoot_pack::build(&files)?;
    fs::write(&out, bytes)?;
    Ok(())
}
