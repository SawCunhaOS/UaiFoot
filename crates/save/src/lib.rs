//! `.uaifoot` <-> bytes. So bytes: ler e gravar arquivo e com o host.

pub mod error;
pub mod format;
pub mod migration;
pub mod replay;

pub use error::SaveError;
pub use format::{
    FORMAT_VERSION, LIMITE_DESCOMPRIMIDO, MAGIC, ORCAMENTO_SAVE_BYTES, SaveFile, SaveHeader,
    check_size_budget, compute_content_hash, decode, decode_header, encode, encode_state,
};
pub use migration::{Degrau, Passo, checar_versao, migrar, migrar_com, versao};
pub use replay::{ReplayAction, ReplayEntry, ReplayLog, ReplayStamp};
