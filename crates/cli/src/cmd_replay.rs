//! `uaifoot replay <save>`: reproduz o log de um save e confere o hash.

use std::path::Path;

use anyhow::{Context, anyhow};
use uaifoot_engine::{MAX_SAVE_BYTES, decode_save, migrar_save};

use crate::cmd_sim::hex;
use crate::cmd_validate::read_capped;

/// Nao escreve no save: um save de formato anterior (desde o `1.0.0`) e
/// migrado so em memoria, pela mesma cadeia do `sim`.
pub fn replay(path: &Path) -> anyhow::Result<()> {
    run(path).inspect_err(|e| tracing::error!("{e:#}"))
}

fn run(path: &Path) -> anyhow::Result<()> {
    let name = || path.display().to_string();
    let bytes = read_capped(path, MAX_SAVE_BYTES).map_err(|e| anyhow!("{e}"))?;
    let bytes = migrar_save(&bytes).with_context(name)?.unwrap_or(bytes);
    let save = decode_save(&bytes).with_context(name)?;
    tracing::info!(
        save = %path.display(),
        app_version = save.header.app_version,
        pack_id = save.header.pack_id,
        seed = save.header.seed,
        entradas = save.log.entries.len(),
        "replay iniciado"
    );
    for (indice, entry) in save.log.entries.iter().enumerate() {
        tracing::info!(indice, ?entry, "entrada");
    }
    let session = uaifoot_engine::replay(save).with_context(name)?;
    let entries = session.replay_entries().len();
    let hash = hex(&session.content_hash()?);
    tracing::info!(content_hash = hash, "replay concluido");
    println!("{}: ok, {entries} entradas, content_hash {hash}", name());
    Ok(())
}
