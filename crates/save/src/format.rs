//! Corpo do save: `postcard(SimState)` comprimido com LZ4, com o tamanho
//! descomprimido prefixado. O cabecalho versionado entra na Story 1.6.

use uaifoot_core::SimState;

use crate::SaveError;

/// Teto do `SimState` descomprimido; conferido antes de alocar.
pub const MAX_UNPACKED_BYTES: u64 = 256 * 1024 * 1024;

/// `blake3(postcard(SimState))`: independe do compressor e do arquivo.
pub fn compute_content_hash(state: &SimState) -> Result<[u8; 32], SaveError> {
    Ok(blake3::hash(&postcard::to_allocvec(state)?).into())
}

pub fn encode(state: &SimState) -> Result<Vec<u8>, SaveError> {
    let raw = postcard::to_allocvec(state)?;
    check_size(raw.len())?;
    Ok(lz4_flex::block::compress_prepend_size(&raw))
}

/// Le bytes nao confiaveis: erro, nunca panico.
pub fn decode(bytes: &[u8]) -> Result<SimState, SaveError> {
    let (size, compressed) = bytes.split_first_chunk().ok_or(SaveError::Truncado)?;
    let size = u32::from_le_bytes(*size) as usize;
    check_size(size)?;
    let raw = lz4_flex::block::decompress(compressed, size)?;
    if raw.len() != size {
        return Err(SaveError::Truncado);
    }
    let (state, rest) = postcard::take_from_bytes(&raw)?;
    if !rest.is_empty() {
        return Err(SaveError::BytesSobrando(rest.len()));
    }
    Ok(state)
}

fn check_size(size: usize) -> Result<(), SaveError> {
    let declarado = size as u64;
    if declarado > MAX_UNPACKED_BYTES {
        return Err(SaveError::LimiteExcedido {
            declarado,
            limite: MAX_UNPACKED_BYTES,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use uaifoot_core::{Date, FixedSaveOptions, ModoJogo, World};

    use super::*;

    fn empty_state() -> Result<SimState, uaifoot_core::CoreError> {
        Ok(SimState {
            world: World {
                data: Date::new(2027, 1, 1)?,
                nomes: Default::default(),
                regras: Default::default(),
                competicoes: Default::default(),
                calendario: Default::default(),
                selecoes: Default::default(),
                estadios: Default::default(),
                clubes: Default::default(),
                jogadores: Default::default(),
                tecnicos: Default::default(),
                arbitros: Default::default(),
                ids: Default::default(),
                comandos_do_usuario: Default::default(),
            },
            opcoes_fixas: FixedSaveOptions {
                pack_id: String::new(),
                seed: 1,
                modo: ModoJogo::Carreira,
                selecao_alvo: None,
            },
            opcoes: Default::default(),
        })
    }

    #[test]
    fn rejects_trailing_bytes_and_wrong_size() -> Result<(), Box<dyn std::error::Error>> {
        let state = empty_state()?;
        let good = encode(&state)?;
        assert_eq!(decode(&good)?, state);

        let mut raw = postcard::to_allocvec(&state)?;
        raw.push(0);
        assert!(matches!(
            decode(&lz4_flex::block::compress_prepend_size(&raw)),
            Err(SaveError::BytesSobrando(1))
        ));

        let (size, body) = good.split_first_chunk().ok_or("save curto")?;
        let size = u32::from_le_bytes(*size);
        let declaring = |n: u32| [&n.to_le_bytes()[..], body].concat();
        assert!(matches!(
            decode(&declaring(size + 1)),
            Err(SaveError::Truncado)
        ));
        assert!(matches!(
            decode(&declaring(size - 1)),
            Err(SaveError::Descompressao(_))
        ));
        Ok(())
    }

    #[test]
    fn rejects_bad_bytes() {
        assert!(matches!(decode(&[1, 2]), Err(SaveError::Truncado)));
        assert!(matches!(
            decode(&u32::MAX.to_le_bytes()),
            Err(SaveError::LimiteExcedido { .. })
        ));
        assert!(decode(&[9, 0, 0, 0, 0xff, 0xff]).is_err());
        let garbage = lz4_flex::block::compress_prepend_size(&[0xff; 64]);
        assert!(matches!(decode(&garbage), Err(SaveError::Postcard(_))));
    }
}
