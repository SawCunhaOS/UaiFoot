//! Fachada de pack para os hosts. So bytes: ler e gravar e com o host.

use uaifoot_pack::Pack;

use crate::EngineError;

/// Arquivos fonte de um pack: caminho relativo com `/` -> conteudo.
pub use uaifoot_pack::Files as PackFiles;
/// Teto de um `.uaipack`; o host nao precisa ler alem disso.
pub use uaifoot_pack::MAX_UNPACKED_BYTES as MAX_PACK_BYTES;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackSummary {
    pub pack_id: String,
    pub clubes: usize,
    pub jogadores: usize,
}

impl From<Pack> for PackSummary {
    fn from(pack: Pack) -> Self {
        Self {
            clubes: pack.clubes.len(),
            jogadores: pack.jogadores.len(),
            pack_id: pack.manifest.pack_id,
        }
    }
}

/// Valida os fontes e devolve os bytes do `.uaipack`.
pub fn build_pack(source: &PackFiles) -> Result<(Vec<u8>, PackSummary), EngineError> {
    let (bytes, pack) = uaifoot_pack::build(source)?;
    Ok((bytes, pack.into()))
}

pub fn validate_pack(bytes: &[u8]) -> Result<PackSummary, EngineError> {
    Ok(uaifoot_pack::load_bytes(bytes)?.into())
}
