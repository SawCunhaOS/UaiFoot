//! Onde o host guarda saves e de onde le packs. O motor so conhece bytes: o
//! desktop usa [`FileStorage`] (uma pasta) e o build web implementa
//! [`Storage`] sobre o IndexedDB (em `game/`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::PackFiles;

/// Chave -> bytes, sem pastas. A chave e um nome simples (`slot.uaifoot`) que
/// o host ja limpou.
pub trait Storage {
    /// Le tudo; recusa (`InvalidData`) o que passa de `max` bytes sem ler.
    fn read(&self, name: &str, max: u64) -> io::Result<Vec<u8>>;
    /// Tudo ou nada: uma gravacao pela metade nunca substitui a anterior.
    fn write(&self, name: &str, bytes: &[u8]) -> io::Result<()>;
    fn remove(&self, name: &str) -> io::Result<()>;
    /// Os nomes com a hora da ultima gravacao (segundos desde 1970); vazio se
    /// nao ha nada.
    fn list(&self) -> Vec<(String, u64)>;

    fn exists(&self, name: &str) -> bool {
        self.list().iter().any(|(n, _)| n == name)
    }

    /// Tamanho em bytes, sem ler o conteudo (o padrao le tudo).
    fn len(&self, name: &str) -> io::Result<u64> {
        Ok(self.read(name, u64::MAX)?.len() as u64)
    }

    /// Preenche `buf` a partir do byte `pos`: os PNGs do pack sob demanda
    /// (fase 0d), sem ler o pack inteiro. O padrao le tudo e recorta; o
    /// disco e o IndexedDB leem so o pedaco.
    fn read_at(&self, name: &str, pos: u64, buf: &mut [u8]) -> io::Result<()> {
        let all = self.read(name, u64::MAX)?;
        buf.copy_from_slice(slice_at(&all, pos, buf.len())?);
        Ok(())
    }
}

/// Um arquivo do [`Storage`] lido aos pedacos pelo [`Storage::read_at`]: o
/// pack validado e carregado por streaming (`abrir_pack`), sem a copia
/// inteira que o [`Storage::read`] faz. Use dentro de um `BufReader`: cada
/// `read` vira um `read_at`.
pub struct StorageReader<'a> {
    store: &'a dyn Storage,
    name: String,
    pos: u64,
    len: u64,
}

impl<'a> StorageReader<'a> {
    /// Abre `name`; falha se ele nao existe.
    pub fn new(store: &'a dyn Storage, name: &str) -> io::Result<Self> {
        Ok(Self {
            store,
            name: name.to_owned(),
            pos: 0,
            len: store.len(name)?,
        })
    }
}

impl io::Read for StorageReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let resta = usize::try_from(self.len - self.pos).unwrap_or(usize::MAX);
        let n = buf.len().min(resta);
        if n == 0 {
            return Ok(0);
        }
        self.store.read_at(&self.name, self.pos, &mut buf[..n])?;
        self.pos += n as u64;
        Ok(n)
    }
}

/// `bytes[pos..pos + len]`, ou `UnexpectedEof` se passa do fim.
pub fn slice_at(bytes: &[u8], pos: u64, len: usize) -> io::Result<&[u8]> {
    usize::try_from(pos)
        .ok()
        .and_then(|p| bytes.get(p..p.checked_add(len)?))
        .ok_or_else(|| io::ErrorKind::UnexpectedEof.into())
}

/// Uma pasta do disco.
pub struct FileStorage {
    dir: PathBuf,
}

impl FileStorage {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

fn too_big(len: u64) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("arquivo grande demais ({len} bytes)"),
    )
}

impl Storage for FileStorage {
    fn read(&self, name: &str, max: u64) -> io::Result<Vec<u8>> {
        let path = self.dir.join(name);
        let len = fs::metadata(&path)?.len();
        if len > max {
            return Err(too_big(len));
        }
        fs::read(path)
    }

    /// Grava num `.tmp`, leva ao disco (`sync_all`) e renomeia: sem o sync,
    /// uma queda de energia logo apos o `rename` pode deixar o save vazio.
    fn write(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        use std::io::Write;
        fs::create_dir_all(&self.dir)?;
        let path = self.dir.join(name);
        let tmp = self.dir.join(format!("{name}.tmp"));
        let mut file = fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, &path)
    }

    fn remove(&self, name: &str) -> io::Result<()> {
        fs::remove_file(self.dir.join(name))
    }

    fn list(&self) -> Vec<(String, u64)> {
        let Ok(dir) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        dir.filter_map(Result::ok)
            .filter_map(|e| {
                let meta = e.metadata().ok().filter(fs::Metadata::is_file)?;
                let modified = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_secs());
                Some((e.file_name().into_string().ok()?, modified))
            })
            .collect()
    }

    fn exists(&self, name: &str) -> bool {
        self.dir.join(name).is_file()
    }

    fn len(&self, name: &str) -> io::Result<u64> {
        Ok(fs::metadata(self.dir.join(name))?.len())
    }

    fn read_at(&self, name: &str, pos: u64, buf: &mut [u8]) -> io::Result<()> {
        use std::io::{Read, Seek, SeekFrom};
        let mut file = fs::File::open(self.dir.join(name))?;
        file.seek(SeekFrom::Start(pos))?;
        file.read_exact(buf)
    }
}

/// Os fontes de um pack numa pasta (`clubes/x.json` -> bytes), para `build_pack`.
pub fn read_pack_dir(dir: &Path) -> io::Result<PackFiles> {
    fn walk(dir: &Path, prefix: &str, files: &mut PackFiles) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
            if entry.file_type()?.is_dir() {
                walk(&entry.path(), &format!("{name}/"), files)?;
            } else {
                files.insert(name, fs::read(entry.path())?);
            }
        }
        Ok(())
    }
    let mut files = PackFiles::new();
    walk(dir, "", &mut files)?;
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_storage_round_trip() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("uaifoot-storage-{}", std::process::id()));
        let s = FileStorage::new(&dir);
        assert!(s.list().is_empty());
        s.write("a.uaifoot", b"um")?;
        s.write("a.uaifoot", b"dois")?;
        assert_eq!(s.read("a.uaifoot", 10)?, b"dois");
        assert!(matches!(s.read("a.uaifoot", 3), Err(e) if e.kind() == io::ErrorKind::InvalidData));
        assert!(s.exists("a.uaifoot") && !s.exists("b.uaifoot"));
        let mut buf = [0; 3];
        s.read_at("a.uaifoot", 1, &mut buf)?;
        assert_eq!((&buf, s.len("a.uaifoot")?), (b"ois", 4));
        assert!(s.read_at("a.uaifoot", 2, &mut buf).is_err());
        let mut lido = Vec::new();
        io::Read::read_to_end(&mut StorageReader::new(&s, "a.uaifoot")?, &mut lido)?;
        assert_eq!(lido, b"dois");
        let names: Vec<_> = s.list().into_iter().map(|(n, _)| n).collect();
        assert_eq!(names, ["a.uaifoot"]);
        s.remove("a.uaifoot")?;
        assert!(s.list().is_empty());
        fs::remove_dir_all(&dir)
    }
}
