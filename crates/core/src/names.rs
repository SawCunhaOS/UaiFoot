//! Nomes internados: entidades guardam [`NameId`], o texto fica uma vez so.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::CoreError;

/// Posicao de um nome na [`NameTable`].
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct NameId(pub u32);

/// Tabela deduplicada. Serializa so a lista de nomes, em ordem de `NameId`; o
/// indice e reconstruido na leitura.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(from = "Vec<String>", into = "Vec<String>")]
pub struct NameTable {
    names: Vec<String>,
    index: BTreeMap<String, NameId>,
}

impl NameTable {
    /// Devolve o ID do nome, inserindo-o se for novo. A ordem das chamadas
    /// define os IDs, entao quem popula a tabela precisa ter ordem fixa.
    pub fn intern(&mut self, name: &str) -> Result<NameId, CoreError> {
        if let Some(&id) = self.index.get(name) {
            return Ok(id);
        }
        let id = u32::try_from(self.names.len()).map_err(|_| CoreError::NameTableFull)?;
        let id = NameId(id);
        self.names.push(name.to_owned());
        self.index.insert(name.to_owned(), id);
        Ok(id)
    }

    pub fn get(&self, id: NameId) -> Result<&str, CoreError> {
        usize::try_from(id.0)
            .ok()
            .and_then(|i| self.names.get(i))
            .map(String::as_str)
            .ok_or(CoreError::NotFound {
                kind: "NameId",
                id: id.0,
            })
    }

    pub fn len(&self) -> usize {
        self.names.len()
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}

impl From<Vec<String>> for NameTable {
    /// Mantem as posicoes recebidas; num nome repetido vale o primeiro ID.
    fn from(names: Vec<String>) -> Self {
        let mut index = BTreeMap::new();
        for (id, name) in (0..=u32::MAX).zip(&names) {
            index.entry(name.clone()).or_insert(NameId(id));
        }
        Self { names, index }
    }
}

impl From<NameTable> for Vec<String> {
    fn from(table: NameTable) -> Self {
        table.names
    }
}
