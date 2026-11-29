//! Fontes -> `.uaipack`.

use crate::archive::{self, MAX_UNPACKED_BYTES};
use crate::manifest::MANIFEST_PATH;
use crate::{Files, Pack, PackError, PackManifest, load};

/// Calcula o `pack_id`, valida o conjunto e empacota. Devolve os bytes e o
/// pack carregado deles.
pub fn build(source: &Files) -> Result<(Vec<u8>, Pack), PackError> {
    let mut files = source.clone();
    let mut manifest = PackManifest::read(&files)?;
    manifest.pack_id = manifest.compute_pack_id(&files)?;
    files.insert(MANIFEST_PATH.to_owned(), manifest.to_bytes()?);
    let pack = load(&files)?;
    let bytes = archive::write(&files)?;
    // com os cabecalhos, o tar pode passar do teto que o conteudo respeitou
    if bytes.len() as u64 > MAX_UNPACKED_BYTES {
        return Err(PackError::TooLarge {
            limite: MAX_UNPACKED_BYTES,
        });
    }
    Ok((bytes, pack))
}
