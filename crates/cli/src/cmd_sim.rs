//! `uaifoot new`: cria o save. A seed aleatoria e o disco sao do host.

use std::ffi::OsString;
use std::fs;
use std::path::Path;

use uaifoot_engine::{FixedSaveOptions, MAX_PACK_BYTES, ModoJogo, new_game};

use crate::cmd_validate::{CmdResult, canonical_location, context, read_capped};

pub struct NewArgs<'a> {
    pack: &'a Path,
    seed: Option<&'a OsString>,
    out: &'a Path,
}

/// Pares `--flag valor` em qualquer ordem; `None` = uso incorreto.
pub fn parse_new(args: &[OsString]) -> Option<NewArgs<'_>> {
    let (mut pack, mut seed, mut out) = (None, None, None);
    let (pairs, rest) = args.as_chunks::<2>();
    for [flag, value] in pairs {
        let slot = match flag.to_str()? {
            "--pack" => &mut pack,
            "--seed" => &mut seed,
            "--out" => &mut out,
            _ => return None,
        };
        if slot.replace(value).is_some() {
            return None;
        }
    }
    if !rest.is_empty() {
        return None;
    }
    Some(NewArgs {
        pack: Path::new(pack?),
        seed,
        out: Path::new(out?),
    })
}

pub fn new(args: NewArgs) -> CmdResult {
    let seed = match args.seed {
        Some(text) => text
            .to_str()
            .and_then(|t| t.parse().ok())
            .ok_or_else(|| format!("--seed {text:?}: esperado um inteiro u64"))?,
        None => getrandom::u64().map_err(|e| format!("getrandom: {e}"))?,
    };
    let bytes = read_capped(args.pack, MAX_PACK_BYTES)?;
    let location = |path| canonical_location(path).map_err(|e| context(path, e));
    if location(args.out)? == location(args.pack)? {
        return Err(format!(
            "{}: a saida nao pode ser o proprio pack",
            args.out.display()
        )
        .into());
    }
    // `new_game` preenche `pack_id` e `seed`
    let options = FixedSaveOptions {
        pack_id: String::new(),
        seed,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    let session =
        new_game(&bytes, seed, options).map_err(|e| format!("{}: {e}", args.pack.display()))?;
    let save = session.save()?;
    let hash: String = session
        .content_hash()?
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if let Some(parent) = args.out.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| context(parent, e))?;
    }
    // ponytail: escrita direta; a atomica (temporario + rename) entra na Story 1.6
    fs::write(args.out, save).map_err(|e| context(args.out, e))?;
    println!(
        "{}: ok, seed {seed}, content_hash {hash}",
        args.out.display()
    );
    Ok(())
}
