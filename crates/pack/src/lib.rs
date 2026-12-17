//! Formato `.uaipack`: so bytes entram e saem, quem toca o disco e o host.

pub mod archive;
pub mod error;
pub mod loader;
pub mod manifest;
mod recorte;
pub mod schema;
pub mod validate;
pub mod writer;

pub use archive::MAX_UNPACKED_BYTES;
pub use error::PackError;
pub use loader::{
    Pack, instantiate_pack, instantiate_recortado, instantiate_sim_state, load, load_bytes,
    load_reader,
};
pub use manifest::{PackManifest, SCHEMA_VERSION};
pub use recorte::grupo_da_competicao;
// o `data-builder` so depende do pack (AD-1) e sorteia pelo `SeedTree`
pub use uaifoot_core::{CoreError, Date, Sampling, SeedTree, SystemTag};
pub use uaifoot_rules as rules;
pub use validate::validate_stage;
pub use writer::build;

/// Arquivos de um pack: caminho relativo com `/` -> conteudo.
pub type Files = std::collections::BTreeMap<String, Vec<u8>>;
