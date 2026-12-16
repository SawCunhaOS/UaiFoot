//! Nomes internados: entidades guardam [`NameId`], o texto fica uma vez so.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::CoreError;

/// Posicao de um nome na [`NameTable`].
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct NameId(pub u32);

/// Tabela deduplicada. Serializa so a lista de nomes, em ordem de `NameId`; o
/// indice e reconstruido na leitura.
///
/// A lista e o indice dividem o mesmo texto (`Arc<str>`): cada nome fica uma
/// vez so na memoria, e o clone diario do `World` so conta referencias em vez
/// de copiar ~2 strings por nome. O formato do save nao muda.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(from = "Vec<String>", into = "Vec<String>")]
pub struct NameTable {
    names: Vec<Arc<str>>,
    index: BTreeMap<Arc<str>, NameId>,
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
        let name: Arc<str> = Arc::from(name);
        self.names.push(Arc::clone(&name));
        self.index.insert(name, id);
        Ok(id)
    }

    pub fn get(&self, id: NameId) -> Result<&str, CoreError> {
        usize::try_from(id.0)
            .ok()
            .and_then(|i| self.names.get(i))
            .map(|n| &**n)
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
        let names: Vec<Arc<str>> = names.into_iter().map(Arc::from).collect();
        let mut index = BTreeMap::new();
        for (id, name) in (0..=u32::MAX).zip(&names) {
            index.entry(Arc::clone(name)).or_insert(NameId(id));
        }
        Self { names, index }
    }
}

impl From<NameTable> for Vec<String> {
    fn from(table: NameTable) -> Self {
        table.names.iter().map(|n| n.to_string()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O texto fica uma vez so, e a volta pela lista (o save) mantem os IDs,
    /// com o primeiro ID num nome repetido.
    #[test]
    fn nome_uma_vez_e_ids_estaveis() -> Result<(), CoreError> {
        let mut t = NameTable::default();
        let a = t.intern("Ana")?;
        let b = t.intern("Bia")?;
        assert_eq!(t.intern("Ana")?, a);
        assert_eq!(t.len(), 2);
        assert!(Arc::ptr_eq(
            &t.names[0],
            t.index.keys().next().ok_or(CoreError::NameTableVazia)?
        ));
        let lista: Vec<String> = t.clone().into();
        assert_eq!(lista, ["Ana", "Bia"]);
        let mut volta = NameTable::from(vec!["Ana".into(), "Bia".into(), "Ana".into()]);
        assert_eq!(volta.intern("Ana")?, a);
        assert_eq!(volta.get(b)?, "Bia");
        Ok(())
    }
}
