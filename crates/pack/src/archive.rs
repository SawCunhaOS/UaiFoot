//! Tar (ustar) sem compressao, so com arquivos regulares em ordem
//! lexicografica e metadados fixos, para o mesmo conteudo dar os mesmos bytes.
//!
//! ponytail: sem o campo `prefix` do ustar, entao caminhos vao ate 100 bytes;
//! implementar se algum asset precisar de mais.

use std::collections::BTreeMap;
use std::io::Read;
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

/// Le o tar copiando cada arquivo para um [`Files`] (quem vai editar os
/// fontes). So para ler, [`entries`] empresta dos bytes e nao copia nada.
pub fn read(bytes: &[u8], limit: u64) -> Result<Files, PackError> {
    Ok(entries(bytes, limit)?
        .into_iter()
        .map(|(name, content)| (name.to_owned(), content.to_vec()))
        .collect())
}

/// As entradas do tar `(caminho, conteudo)` em ordem, emprestadas de `bytes`:
/// nenhum conteudo e copiado (os PNGs sao quase todo o pack full, 370 MB).
/// Recusa o mesmo que o [`read_stream`], com os mesmos erros e posicoes.
pub fn entries(bytes: &[u8], limit: u64) -> Result<Vec<(&str, &[u8])>, PackError> {
    if bytes.len() as u64 > limit {
        return Err(too_large(limit));
    }
    let mut out: Vec<(&str, &[u8])> = Vec::new();
    let mut at = 0usize;
    loop {
        let bad = |motivo| PackError::Archive {
            posicao: at,
            motivo,
        };
        let header: &[u8; BLOCK] = bytes
            .get(at..at + BLOCK)
            .and_then(|h| h.try_into().ok())
            .ok_or_else(|| bad("arquivo truncado"))?;
        let Some((name, size)) = entry(header, at)? else {
            // fim: pelo menos mais um bloco, e tudo dali ate o fim so zeros
            let resto = &bytes[at + BLOCK..];
            return if resto.len() >= BLOCK && resto.iter().all(|&b| b == 0) {
                Ok(out)
            } else {
                Err(bad("marcador de fim invalido"))
            };
        };
        if out.last().is_some_and(|&(l, _)| l >= name) {
            return Err(bad("entradas repetidas ou fora de ordem"));
        }
        if size > limit {
            return Err(too_large(limit));
        }
        let inicio = at + BLOCK;
        let content = usize::try_from(size)
            .ok()
            .and_then(|n| bytes.get(inicio..inicio.checked_add(n)?))
            .ok_or_else(|| bad("conteudo truncado"))?;
        at = inicio + content.len().next_multiple_of(BLOCK);
        // o enchimento ate o bloco: se faltar, o proximo cabecalho esta truncado
        if at > bytes.len() {
            return Err(PackError::Archive {
                posicao: at,
                motivo: "arquivo truncado",
            });
        }
        out.push((name, content));
    }
}

/// Le o tar de `r` uma entrada por vez e entrega cada `(caminho, conteudo)` a
/// `entrada`, em ordem: so a entrada da vez fica na memoria, entao validar ou
/// instalar um pack de 370 MB nao pede 370 MB de RAM (teto de 2 GB na web).
/// Recusa o mesmo que o [`read`]: arquivo truncado, cabecalho invalido,
/// entradas fora de ordem, conteudo acima de `limit` e lixo depois do fim.
/// O conteudo cresce com o que chega, nunca pelo tamanho declarado.
pub fn read_stream(
    mut r: impl Read,
    limit: u64,
    mut entrada: impl FnMut(&str, Vec<u8>) -> Result<(), PackError>,
) -> Result<(), PackError> {
    let mut at = 0usize;
    let mut last: Option<String> = None;
    let mut header = [0; BLOCK];
    loop {
        let bad = |motivo| PackError::Archive {
            posicao: at,
            motivo,
        };
        if at as u64 > limit {
            return Err(too_large(limit));
        }
        r.read_exact(&mut header)
            .map_err(|_| bad("arquivo truncado"))?;
        let Some((name, size)) = entry(&header, at)? else {
            // fim: pelo menos mais um bloco, e tudo dali ate o fim so zeros
            let mut resto = Vec::new();
            let lidos = r
                .take(limit.saturating_sub(at as u64) + 1)
                .read_to_end(&mut resto)
                .map_err(|_| bad("marcador de fim invalido"))?;
            return if lidos >= BLOCK && resto.iter().all(|&b| b == 0) {
                Ok(())
            } else {
                Err(bad("marcador de fim invalido"))
            };
        };
        if last.as_deref().is_some_and(|l| l >= name) {
            return Err(bad("entradas repetidas ou fora de ordem"));
        }
        if size > limit {
            return Err(too_large(limit));
        }
        let mut content = Vec::new();
        (&mut r)
            .take(size)
            .read_to_end(&mut content)
            .map_err(|_| bad("conteudo truncado"))?;
        if content.len() as u64 != size {
            return Err(bad("conteudo truncado"));
        }
        let name = name.to_owned();
        let size = usize::try_from(size).map_err(|_| too_large(limit))?;
        at += BLOCK + size.next_multiple_of(BLOCK);
        // o enchimento ate o bloco: se faltar, o proximo cabecalho esta truncado
        let mut enchimento = [0; BLOCK];
        r.read_exact(&mut enchimento[..size.next_multiple_of(BLOCK) - size])
            .map_err(|_| PackError::Archive {
                posicao: at,
                motivo: "arquivo truncado",
            })?;
        entrada(&name, content)?;
        last = Some(name);
    }
}

/// O cabecalho em `at`: `None` no bloco de zeros do fim, senao o caminho
/// (ja conferido) e o tamanho do conteudo.
fn entry(header: &[u8; BLOCK], at: usize) -> Result<Option<(&str, u64)>, PackError> {
    let bad = |motivo| PackError::Archive {
        posicao: at,
        motivo,
    };
    if header.iter().all(|&b| b == 0) {
        return Ok(None);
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
    let size = octal(&header[SIZE]).ok_or_else(|| bad("tamanho invalido"))?;
    Ok(Some((name, size)))
}

/// Caminho -> (posicao do conteudo no `.uaipack`, tamanho em bytes).
pub type Indice = BTreeMap<String, (u64, u64)>;

/// Monta o [`Indice`] lendo so os cabecalhos de 512 bytes, sem carregar o
/// conteudo: o jogo le cada PNG sob demanda (fase 0d), em vez de desempacotar
/// o pack inteiro (367 MB no `brasfoot-full-assets`). `len` e o tamanho do
/// arquivo; `ler(pos, bloco)` preenche o bloco a partir de `pos` e devolve
/// `false` se nao conseguiu. Para no bloco de zeros do fim; um conteudo que
/// passa do fim do arquivo e recusado.
pub fn index(
    len: u64,
    mut ler: impl FnMut(u64, &mut [u8; BLOCK]) -> bool,
) -> Result<Indice, PackError> {
    let mut indice = Indice::new();
    let mut at = 0u64;
    let mut header = [0; BLOCK];
    loop {
        let posicao = usize::try_from(at).unwrap_or(usize::MAX);
        let bad = |motivo| PackError::Archive { posicao, motivo };
        if at + BLOCK as u64 > len || !ler(at, &mut header) {
            return Err(bad("arquivo truncado"));
        }
        let Some((name, size)) = entry(&header, posicao)? else {
            return Ok(indice);
        };
        let inicio = at + BLOCK as u64;
        if size > len.saturating_sub(inicio) {
            return Err(bad("conteudo truncado"));
        }
        indice.insert(name.to_owned(), (inicio, size));
        at = inicio + size.next_multiple_of(BLOCK as u64);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// O indice aponta para o mesmo conteudo que o `read` desempacota, e um
    /// arquivo cortado e recusado.
    #[test]
    fn indice_aponta_para_o_conteudo() -> Result<(), PackError> {
        let mut files = Files::new();
        files.insert("a.json".into(), b"{}".to_vec());
        files.insert("assets/escudos/x.png".into(), vec![7; 700]);
        let bytes = write(&files)?;
        let ler = |b: &[u8]| {
            let b = b.to_vec();
            move |pos: u64, bloco: &mut [u8; BLOCK]| {
                let pos = pos as usize;
                b.get(pos..pos + BLOCK)
                    .map(|s| bloco.copy_from_slice(s))
                    .is_some()
            }
        };
        let indice = index(bytes.len() as u64, ler(&bytes))?;
        assert_eq!(indice.len(), 2);
        for (path, &(pos, len)) in &indice {
            assert_eq!(&bytes[pos as usize..(pos + len) as usize], &files[path][..]);
        }
        let cortado = &bytes[..BLOCK * 3 + 100];
        assert!(matches!(
            index(cortado.len() as u64, ler(cortado)),
            Err(PackError::Archive {
                motivo: "conteudo truncado",
                ..
            })
        ));
        Ok(())
    }
}
