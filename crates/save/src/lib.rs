//! `.uaifoot` <-> bytes. So bytes: ler e gravar arquivo e com o host.

pub mod error;
pub mod format;
pub mod migration;
pub mod replay;

pub use error::SaveError;
pub use format::{
    FORMAT_VERSION, LIMITE_DESCOMPRIMIDO, MAGIC, SaveFile, SaveHeader, compute_content_hash,
    decode, encode,
};
pub use migration::checar_versao;
pub use replay::{ReplayAction, ReplayEntry, ReplayLog, ReplayStamp};
