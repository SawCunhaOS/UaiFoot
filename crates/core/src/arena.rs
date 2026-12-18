//! Conteiner de entidades por valor, iterado sempre em ordem de ID.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt;
use std::marker::PhantomData;

use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use crate::{CoreError, EntityId};

/// Dona das entidades de um tipo. Relacoes entre entidades sao IDs, nunca
/// referencias. So a poda do historico remove; IDs nao sao reutilizados.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(bound(deserialize = "Id: EntityId + Deserialize<'de>, T: Deserialize<'de>"))]
pub struct Arena<Id: Ord, T> {
    #[serde(deserialize_with = "unique_ids")]
    items: BTreeMap<Id, T>,
}

impl<Id: EntityId, T> Default for Arena<Id, T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Id: EntityId, T> Arena<Id, T> {
    pub fn new() -> Self {
        Self {
            items: BTreeMap::new(),
        }
    }

    /// Insere uma entidade nova; um ID ocupado e erro e preserva a anterior.
    pub fn insert(&mut self, id: Id, value: T) -> Result<(), CoreError> {
        match self.items.entry(id) {
            Entry::Vacant(slot) => {
                slot.insert(value);
                Ok(())
            }
            Entry::Occupied(_) => Err(CoreError::DuplicateId {
                kind: Id::KIND,
                id: id.raw(),
            }),
        }
    }

    pub fn get(&self, id: Id) -> Result<&T, CoreError> {
        self.items.get(&id).ok_or_else(|| not_found(id))
    }

    pub fn get_mut(&mut self, id: Id) -> Result<&mut T, CoreError> {
        self.items.get_mut(&id).ok_or_else(|| not_found(id))
    }

    /// Pares em ordem crescente de ID.
    pub fn iter(&self) -> impl Iterator<Item = (Id, &T)> {
        self.items.iter().map(|(&id, value)| (id, value))
    }

    /// So para a poda do historico: quem chama garante que nada aponta para o
    /// que sai.
    pub(crate) fn retain(&mut self, mut fica: impl FnMut(&T) -> bool) {
        self.items.retain(|_, v| fica(v));
    }

    /// Story 10.6: só para cancelar o amistoso ainda não jogado, que nada aponta.
    pub(crate) fn remove(&mut self, id: Id) -> Option<T> {
        self.items.remove(&id)
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Id, &mut T)> {
        self.items.iter_mut().map(|(&id, value)| (id, value))
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl<Id: Ord, T> IntoIterator for Arena<Id, T> {
    type Item = (Id, T);
    type IntoIter = std::collections::btree_map::IntoIter<Id, T>;

    /// Pares em ordem crescente de ID.
    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

/// Le o mapa por `insert`: um ID repetido (save ou pack adulterado) e erro, em
/// vez de o ultimo valor vencer em silencio.
fn unique_ids<'de, D, Id, T>(deserializer: D) -> Result<BTreeMap<Id, T>, D::Error>
where
    D: Deserializer<'de>,
    Id: EntityId + Deserialize<'de>,
    T: Deserialize<'de>,
{
    struct Unique<Id, T>(PhantomData<(Id, T)>);

    impl<'de, Id, T> Visitor<'de> for Unique<Id, T>
    where
        Id: EntityId + Deserialize<'de>,
        T: Deserialize<'de>,
    {
        type Value = BTreeMap<Id, T>;

        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("um mapa de IDs sem repeticao")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut arena = Arena::new();
            while let Some((id, value)) = map.next_entry()? {
                arena.insert(id, value).map_err(Error::custom)?;
            }
            Ok(arena.items)
        }
    }

    deserializer.deserialize_map(Unique(PhantomData))
}

fn not_found<Id: EntityId>(id: Id) -> CoreError {
    CoreError::NotFound {
        kind: Id::KIND,
        id: id.raw(),
    }
}
