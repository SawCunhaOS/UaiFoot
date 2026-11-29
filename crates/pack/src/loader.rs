//! Pack validado -> estruturas indexadas por ID numerico.
//!
//! Cada tipo recebe IDs a partir de 0, na ordem do `id` textual.

use std::collections::BTreeMap;

use uaifoot_core::{Arena, ClubId, CoachId, EntityId, NationId, PlayerId, RefereeId};
use uaifoot_rules::{Calendario, CompetitionDef, RuleSet};

use crate::archive::{self, MAX_UNPACKED_BYTES};
use crate::schema::{self, Estadio, Jogador, Pessoa, Selecao};
use crate::validate::{Records, validate};
use crate::{Files, PackError, PackManifest};

/// Clube com as referencias resolvidas. `id` continua sendo o textual.
pub type Clube = schema::Clube<NationId, CoachId, PlayerId>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pack {
    pub manifest: PackManifest,
    pub regras: BTreeMap<String, RuleSet>,
    pub competicoes: BTreeMap<String, CompetitionDef>,
    pub calendario: Calendario,
    pub estadios: BTreeMap<String, Estadio>,
    pub selecoes: Arena<NationId, Selecao>,
    pub clubes: Arena<ClubId, Clube>,
    pub jogadores: Arena<PlayerId, Jogador<NationId, uaifoot_core::Date>>,
    pub tecnicos: Arena<CoachId, Pessoa<NationId>>,
    pub arbitros: Arena<RefereeId, Pessoa<NationId>>,
}

/// Le um `.uaipack`.
pub fn load_bytes(bytes: &[u8]) -> Result<Pack, PackError> {
    load(&archive::read(bytes, MAX_UNPACKED_BYTES)?)
}

/// Le os arquivos de um pack ja desempacotado.
pub fn load(files: &Files) -> Result<Pack, PackError> {
    let total = files.values().map(|c| c.len() as u64).sum::<u64>();
    if total > MAX_UNPACKED_BYTES {
        return Err(PackError::TooLarge {
            limite: MAX_UNPACKED_BYTES,
        });
    }
    for path in files.keys() {
        archive::check_path(path)?;
    }
    let manifest = PackManifest::read(files)?;
    let computed = manifest.compute_pack_id(files)?;
    if manifest.pack_id != computed {
        return Err(PackError::PackIdMismatch {
            declarado: manifest.pack_id,
            calculado: computed,
        });
    }
    index(manifest, validate(files)?)
}

fn index(manifest: PackManifest, records: Records) -> Result<Pack, PackError> {
    let nations = number(records.selecoes.keys(), NationId);
    let nation = |path: &str, id: &str| resolve(&nations, "selecao", path, id);

    let player_ids = number(
        records
            .clubes
            .values()
            .flat_map(|c| c.profissionais.iter().chain(&c.juniores))
            .map(|j| &j.id),
        PlayerId,
    );
    let coach_ids = number(records.clubes.values().map(|c| &c.tecnico.id), CoachId);

    let mut selecoes = Arena::new();
    for (key, selecao) in records.selecoes {
        insert(&mut selecoes, nation(&key, &key)?, selecao)?;
    }

    let mut arbitros = Arena::new();
    for (n, (key, arbitro)) in (0..).zip(records.arbitros) {
        let pais = nation(&key, &arbitro.pais)?;
        let arbitro = Pessoa {
            id: arbitro.id,
            nome: arbitro.nome,
            pais,
        };
        insert(&mut arbitros, RefereeId(n), arbitro)?;
    }

    let mut clubes = Arena::new();
    let mut jogadores = Arena::new();
    let mut tecnicos = Arena::new();
    for (n, (key, clube)) in (0..).zip(records.clubes) {
        let mut load_squad = |squad: Vec<Jogador>| {
            squad
                .into_iter()
                .map(|j| {
                    let id = resolve(&player_ids, "jogador", &key, &j.id)?;
                    let nascimento = schema::parse_date(&j.nascimento).ok_or_else(|| {
                        PackError::InvalidRecord {
                            caminho: key.clone(),
                            registro: j.id.clone(),
                            motivo: "nascimento invalido".to_owned(),
                        }
                    })?;
                    let jogador = Jogador {
                        pais: nation(&key, &j.pais)?,
                        id: j.id,
                        nome: j.nome,
                        nascimento,
                        posicao: j.posicao,
                    };
                    insert(&mut jogadores, id, jogador)?;
                    Ok(id)
                })
                .collect::<Result<Vec<_>, PackError>>()
        };
        let profissionais = load_squad(clube.profissionais)?;
        let juniores = load_squad(clube.juniores)?;

        let coach = resolve(&coach_ids, "tecnico", &key, &clube.tecnico.id)?;
        let tecnico = Pessoa {
            pais: nation(&key, &clube.tecnico.pais)?,
            id: clube.tecnico.id,
            nome: clube.tecnico.nome,
        };
        insert(&mut tecnicos, coach, tecnico)?;

        let loaded = Clube {
            pais: nation(&key, &clube.pais)?,
            id: clube.id,
            nome: clube.nome,
            estadio: clube.estadio,
            cores: clube.cores,
            uniformes: clube.uniformes,
            tecnico: coach,
            profissionais,
            juniores,
        };
        insert(&mut clubes, ClubId(n), loaded)?;
    }

    Ok(Pack {
        manifest,
        regras: records.regras,
        competicoes: records.competicoes,
        calendario: records.calendario,
        estadios: records.estadios,
        selecoes,
        clubes,
        jogadores,
        tecnicos,
        arbitros,
    })
}

/// Numera os `id`s textuais em ordem lexicografica.
fn number<'a, Id: Copy>(
    slugs: impl Iterator<Item = &'a String>,
    make: fn(u32) -> Id,
) -> BTreeMap<String, Id> {
    let mut sorted: Vec<&String> = slugs.collect();
    sorted.sort_unstable();
    // o limite de tamanho do pack mantem a contagem muito abaixo de u32::MAX
    (0..)
        .zip(sorted)
        .map(|(n, slug)| (slug.clone(), make(n)))
        .collect()
}

fn resolve<Id: Copy>(
    ids: &BTreeMap<String, Id>,
    tipo: &'static str,
    path: &str,
    id: &str,
) -> Result<Id, PackError> {
    ids.get(id)
        .copied()
        .ok_or_else(|| PackError::UnknownReference {
            caminho: path.to_owned(),
            registro: id.to_owned(),
            tipo,
            id: id.to_owned(),
        })
}

fn insert<Id: EntityId, T>(arena: &mut Arena<Id, T>, id: Id, value: T) -> Result<(), PackError> {
    arena
        .insert(id, value)
        .map_err(|e| PackError::InvalidRecord {
            caminho: Id::KIND.to_owned(),
            registro: id.raw().to_string(),
            motivo: e.to_string(),
        })
}
