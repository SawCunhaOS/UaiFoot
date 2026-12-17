//! Perf item F: dados derivados que várias funções recalculavam varrendo o
//! mundo inteiro, chamadas uma vez por clube (pack full: 8.622 clubes, 1.389
//! competições). Montados uma vez por etapa do dia e lidos pelos sistemas.
//!
//! Por que por etapa, e só durante a leitura: o índice é montado em
//! [`crate::run_stages`] logo antes de os sistemas da etapa lerem o `&World` e
//! apagado logo depois, antes de aplicar os comandos. Enquanto existe, ninguém
//! consegue mudar o mundo (todos só têm `&World`), então ele nunca fica velho:
//! não há ponto de invalidação para esquecer em `apply`, na virada ou na carga
//! do save. Fora dessa janela (telas, `apply`, testes) as funções voltam à
//! varredura de antes. O custo é uma passada linear pelo mundo por etapa, em
//! vez de uma varredura por clube.

use std::collections::BTreeMap;

use crate::{ClubId, CoachId, Competition, CompetitionId, Controle, EmployerKind, World};

/// Os índices de um instante do mundo. Ver o módulo.
#[derive(Debug, Default)]
pub struct IndicesDoMundo {
    tecnico_do_usuario: Option<CoachId>,
    clube_do_usuario: Option<ClubId>,
    /// `id` de origem do clube (como em `CompetitionDef::participantes`) ->
    /// competições vigentes na temporada que o listam, em ordem de id.
    vigentes: BTreeMap<String, Vec<CompetitionId>>,
}

impl IndicesDoMundo {
    /// Monta os índices varrendo o mundo uma vez.
    pub fn de(world: &World) -> Self {
        let tecnico_do_usuario = tecnico_por_varredura(world);
        let clube_do_usuario = tecnico_do_usuario.and_then(|t| clube_por_varredura(world, t));
        let mut vigentes: BTreeMap<String, Vec<CompetitionId>> = BTreeMap::new();
        for (id, c) in world.competicoes.iter() {
            if !vigente(world, c) {
                continue;
            }
            for p in &c.def.participantes {
                let lista = vigentes.entry(p.clone()).or_default();
                // participante repetido na mesma competição conta uma vez só
                if lista.last() != Some(&id) {
                    lista.push(id);
                }
            }
        }
        Self {
            tecnico_do_usuario,
            clube_do_usuario,
            vigentes,
        }
    }
}

/// O índice guardado no [`World`]: vazio fora da leitura de uma etapa. Fica
/// fora do save (`#[serde(skip)]`, logo fora do `content_hash`), a cópia sai
/// vazia (um clone mudado depois não herda índice velho) e a igualdade o
/// ignora (dois mundos iguais seguem iguais com ou sem índice).
#[derive(Debug, Default)]
pub struct CacheDeIndices(Option<IndicesDoMundo>);

impl CacheDeIndices {
    /// Os índices, se o mundo está na leitura de uma etapa.
    pub fn get(&self) -> Option<&IndicesDoMundo> {
        self.0.as_ref()
    }
}

impl Clone for CacheDeIndices {
    fn clone(&self) -> Self {
        Self(None)
    }
}

impl PartialEq for CacheDeIndices {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for CacheDeIndices {}

/// Monta o índice antes da leitura de uma etapa ([`crate::run_stages`]).
pub(crate) fn montar(world: &mut World) {
    world.indices = CacheDeIndices(Some(IndicesDoMundo::de(world)));
}

/// Apaga o índice depois da leitura, antes de qualquer mudança no mundo.
pub(crate) fn apagar(world: &mut World) {
    world.indices = CacheDeIndices(None);
}

/// O técnico do usuário: do índice, ou varrendo os técnicos.
pub(crate) fn tecnico_do_usuario(world: &World) -> Option<CoachId> {
    match world.indices.get() {
        Some(i) => i.tecnico_do_usuario,
        None => tecnico_por_varredura(world),
    }
}

/// O clube do contrato ativo do técnico do usuário: do índice, ou varrendo
/// os contratos.
pub(crate) fn clube_do_usuario(world: &World) -> Option<ClubId> {
    match world.indices.get() {
        Some(i) => i.clube_do_usuario,
        None => clube_por_varredura(world, tecnico_por_varredura(world)?),
    }
}

/// Chama `f` em cada competição vigente que lista `origem`, em ordem de id:
/// pelo índice, ou varrendo todas as competições.
pub(crate) fn para_cada_vigente(
    world: &World,
    origem: &str,
    mut f: impl FnMut(CompetitionId, &Competition),
) {
    match world.indices.get() {
        Some(i) => {
            for &id in i.vigentes.get(origem).map_or(&[][..], Vec::as_slice) {
                if let Ok(c) = world.competicoes.get(id) {
                    f(id, c);
                }
            }
        }
        None => {
            for (id, c) in world.competicoes.iter() {
                if vigente(world, c) && c.def.participantes.iter().any(|p| p == origem) {
                    f(id, c);
                }
            }
        }
    }
}

/// A competição vale na temporada do mundo.
fn vigente(world: &World, c: &Competition) -> bool {
    let d = &c.def;
    d.valid_from <= world.season && d.valid_until.is_none_or(|u| world.season <= u)
}

fn tecnico_por_varredura(world: &World) -> Option<CoachId> {
    world
        .tecnicos
        .iter()
        .find(|(_, c)| c.controle == Controle::Usuario)
        .map(|(id, _)| id)
}

fn clube_por_varredura(world: &World, tecnico: CoachId) -> Option<ClubId> {
    // o contrato ativo de clube, como a tela Início
    world.contratos.iter().find_map(|(_, c)| match c.employer {
        EmployerKind::Clube(clube) if c.coach_id == tecnico && c.ativo(world.data) => Some(clube),
        _ => None,
    })
}
