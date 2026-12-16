//! Tar (ustar) sem compressao, so com arquivos regulares em ordem
//! lexicografica e metadados fixos, para o mesmo conteudo dar os mesmos bytes.
//!
//! ponytail: sem o campo `prefix` do ustar, entao caminhos vao ate 100 bytes;
//! implementar se algum asset precisar de mais.

use std::ops::Range;

use crate::{Files, PackError};

/// Teto do `.uaipack` (sem compressao, e o tamanho descomprimido).
pub const MAX_UNPACKED_BYTES: u64 = 1024 * 1024 * 1024;

const BLOCK: usize = 512;
const NAME: Range<usize> = 0..100;
const SIZE: Range<usize> = 124..136;
const CHECKSUM: Range<usize> = 148..156;
const TYPE: usize = 156;
const MAGIC: Range<usize> = 257..263;
const PREFIX: Range<usize> = 345..500;

/// Caminho relativo, com `/`, sem segmentos vazios, `.` ou `..`.
pub fn check_path(path: &str) -> Result<(), PackError> {
    let motivo = if path.len() > NAME.len() {
        "mais de 100 bytes"
    } else if path.contains(|c: char| c == '\\' || c.is_control()) {
        "contem `\\` ou caractere de controle"
    } else if path.split('/').any(|s| matches!(s, "" | "." | "..")) {
        "nao e um caminho relativo simples"
    } else {
        return Ok(());
    };
    Err(PackError::InvalidPath {
        caminho: path.to_owned(),
        motivo,
    })
}

pub fn write(files: &Files) -> Result<Vec<u8>, PackError> {
    let mut out = Vec::new();
    for (path, content) in files {
        check_path(path)?;
        let size = content.len() as u64;
        if size > MAX_UNPACKED_BYTES {
            return Err(too_large(MAX_UNPACKED_BYTES));
        }
        let mut header = [0; BLOCK];
        put(&mut header, 0, path.as_bytes());
        put(&mut header, 100, b"0000644\0"); // modo
        put(&mut header, 108, b"0000000\0"); // uid
        put(&mut header, 116, b"0000000\0"); // gid
        put(&mut header, SIZE.start, format!("{size:011o}\0").as_bytes());
        put(&mut header, 136, b"00000000000\0"); // mtime
        header[TYPE] = b'0';
        put(&mut header, MAGIC.start, b"ustar\x0000");
        let sum = format!("{:06o}\0 ", checksum(&header));
        put(&mut header, CHECKSUM.start, sum.as_bytes());
        out.extend_from_slice(&header);
        out.extend_from_slice(content);
        out.resize(out.len().next_multiple_of(BLOCK), 0);
    }
    out.resize(out.len() + 2 * BLOCK, 0);
    Ok(out)
}

/// Le o tar sem nunca alocar mais que `limit` bytes de conteudo.
pub fn read(bytes: &[u8], limit: u64) -> Result<Files, PackError> {
    if bytes.len() as u64 > limit {
        return Err(too_large(limit));
    }
    let mut files = Files::new();
    let mut at = 0;
    loop {
        let bad = |motivo| PackError::Archive {
            posicao: at,
            motivo,
        };
        let (header, rest) = bytes
            .get(at..)
            .and_then(|tail| tail.split_first_chunk::<BLOCK>())
            .ok_or_else(|| bad("arquivo truncado"))?;
        if header.iter().all(|&b| b == 0) {
            // fim: pelo menos mais um bloco, e so zeros
            return if rest.len() >= BLOCK && rest.iter().all(|&b| b == 0) {
                Ok(files)
            } else {
                Err(bad("marcador de fim invalido"))
            };
        }
        if &header[MAGIC] != b"ustar\0" {
            return Err(bad("cabecalho nao e ustar"));
        }
        if octal(&header[CHECKSUM]) != Some(checksum(header)) {
            return Err(bad("checksum do cabecalho nao confere"));
        }
        if !matches!(header[TYPE], b'0' | 0) || header[PREFIX].iter().any(|&b| b != 0) {
            return Err(bad("so arquivos regulares de caminho curto sao aceitos"));
        }
        let name = header[NAME].split(|&b| b == 0).next().unwrap_or_default();
        let name = std::str::from_utf8(name).map_err(|_| bad("caminho nao e UTF-8"))?;
        check_path(name)?;
        if files
            .last_key_value()
            .is_some_and(|(last, _)| **last >= *name)
        {
            return Err(bad("entradas repetidas ou fora de ordem"));
        }
        let size = octal(&header[SIZE]).ok_or_else(|| bad("tamanho invalido"))?;
        if size > limit {
            return Err(too_large(limit));
        }
        let size = usize::try_from(size).map_err(|_| too_large(limit))?;
        let content = rest.get(..size).ok_or_else(|| bad("conteudo truncado"))?;
        files.insert(name.to_owned(), content.to_vec());
        at += BLOCK + size.next_multiple_of(BLOCK);
    }
}

fn too_large(limite: u64) -> PackError {
    PackError::TooLarge { limite }
}

fn put(header: &mut [u8; BLOCK], at: usize, value: &[u8]) {
    for (slot, &byte) in header.iter_mut().skip(at).zip(value) {
        *slot = byte;
    }
}

/// Soma dos bytes do cabecalho, com o campo de checksum contado como espacos.
fn checksum(header: &[u8; BLOCK]) -> u64 {
    header
        .iter()
        .enumerate()
        .map(|(i, &b)| u64::from(if CHECKSUM.contains(&i) { b' ' } else { b }))
        .sum()
}

/// Numero octal terminado em NUL ou espaco.
fn octal(field: &[u8]) -> Option<u64> {
    let digits = field.split(|&b| b == 0 || b == b' ').next()?;
    if digits.is_empty() {
        return None;
    }
    digits.iter().try_fold(0u64, |n, &b| match b {
        b'0'..=b'7' => n.checked_mul(8)?.checked_add(u64::from(b - b'0')),
        _ => None,
    })
}
