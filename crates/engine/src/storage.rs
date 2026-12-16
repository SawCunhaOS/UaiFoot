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
        let names: Vec<_> = s.list().into_iter().map(|(n, _)| n).collect();
        assert_eq!(names, ["a.uaifoot"]);
        s.remove("a.uaifoot")?;
        assert!(s.list().is_empty());
        fs::remove_dir_all(&dir)
    }
}
