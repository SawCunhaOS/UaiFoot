//! `SimState` <-> bytes. So bytes: ler e gravar arquivo e com o host.

pub mod error;
pub mod format;

pub use error::SaveError;
pub use format::{MAX_UNPACKED_BYTES, compute_content_hash, decode, encode};
