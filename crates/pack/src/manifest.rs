//! `manifest.ron` e o calculo do `pack_id`.

use serde::{Deserialize, Serialize};
use uaifoot_core::Slug;

use crate::{Files, PackError, schema};

/// Versao do schema do pack; muda a cada mudanca de layout (AD-18).
pub const SCHEMA_VERSION: u32 = 13;
pub const MANIFEST_PATH: &str = "manifest.ron";

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackManifest {
    pub schema_version: u32,
    pub name: String,
    /// `AAAA-MM-DD`.
    pub date: String,
    /// `<name>@<date>+<blake3_hex>`; vazio no fonte, preenchido no build.
    #[serde(default)]
    pub pack_id: String,
}

impl PackManifest {
    /// Le `manifest.ron`. A versao e conferida antes do resto, para um schema
    /// futuro com campos novos dar o erro certo.
    pub fn read(files: &Files) -> Result<Self, PackError> {
        let bytes = files.get(MANIFEST_PATH).ok_or(PackError::MissingFile {
            caminho: MANIFEST_PATH,
        })?;
        Self::from_bytes(bytes)
    }

    /// [`Self::read`] dos bytes de `manifest.ron`.
    pub(crate) fn from_bytes(bytes: &[u8]) -> Result<Self, PackError> {
        #[derive(Deserialize)]
        #[serde(rename = "PackManifest")]
        struct Version {
            schema_version: u32,
        }

        let Version { schema_version } = parse(bytes)?;
        if schema_version != SCHEMA_VERSION {
            return Err(PackError::UnknownSchemaVersion {
                encontrada: schema_version,
                suportada: SCHEMA_VERSION,
            });
        }
        let manifest: Self = parse(bytes)?;
        let invalid = |motivo: &str| PackError::InvalidRecord {
            caminho: MANIFEST_PATH.to_owned(),
            registro: manifest.name.clone(),
            motivo: motivo.to_owned(),
        };
        if Slug::try_from(manifest.name.clone()).is_err() {
            return Err(invalid("name aceita so a-z, 0-9 e `-`"));
        }
        if schema::parse_date(&manifest.date).is_none() {
            return Err(invalid("date deve ser uma data AAAA-MM-DD"));
        }
        Ok(manifest)
    }

    /// Bytes canonicos gravados no pack.
    pub fn to_bytes(&self) -> Result<Vec<u8>, PackError> {
        ron::ser::to_string(self)
            .map(String::into_bytes)
            .map_err(|e| PackError::Parse {
                caminho: MANIFEST_PATH.to_owned(),
                motivo: e.to_string(),
            })
    }

    /// `pack_id` do conteudo: blake3 de cada `(caminho, conteudo)` em ordem,
    /// com tamanhos prefixados; o manifesto entra sem o `pack_id`.
    pub fn compute_pack_id(&self, files: &Files) -> Result<String, PackError> {
        self.pack_id_das(files.iter().map(|(p, c)| (p.as_str(), c.as_slice())))
    }

    /// [`Self::compute_pack_id`] de entradas emprestadas, em ordem de caminho.
    pub(crate) fn pack_id_das<'a>(
        &self,
        files: impl IntoIterator<Item = (&'a str, &'a [u8])>,
    ) -> Result<String, PackError> {
        let unsigned = self.unsigned_bytes()?;
        let mut hasher = blake3::Hasher::new();
        for (path, content) in files {
            let content = if path == MANIFEST_PATH {
                &unsigned
            } else {
                content
            };
            hash_entry(&mut hasher, path, content);
        }
        Ok(self.pack_id_of(&hasher))
    }

    /// Os bytes do manifesto como entram no hash do `pack_id`: sem ele.
    pub(crate) fn unsigned_bytes(&self) -> Result<Vec<u8>, PackError> {
        Self {
            pack_id: String::new(),
            ..self.clone()
        }
        .to_bytes()
    }

    /// `<name>@<date>+<hash>` com o hash de todas as entradas.
    pub(crate) fn pack_id_of(&self, hasher: &blake3::Hasher) -> String {
        format!("{}@{}+{}", self.name, self.date, hasher.finalize().to_hex())
    }
}

/// Uma entrada no hash do `pack_id`: caminho e conteudo, cada um com o
/// tamanho prefixado. Em ordem de caminho, como no `.uaipack`.
pub(crate) fn hash_entry(hasher: &mut blake3::Hasher, path: &str, content: &[u8]) {
    for part in [path.as_bytes(), content] {
        hasher.update(&(part.len() as u64).to_le_bytes());
        hasher.update(part);
    }
}

fn parse<T: for<'de> Deserialize<'de>>(bytes: &[u8]) -> Result<T, PackError> {
    ron::de::from_bytes(bytes).map_err(|e| PackError::Parse {
        caminho: MANIFEST_PATH.to_owned(),
        motivo: e.to_string(),
    })
}
