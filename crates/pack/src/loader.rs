//! Pack validado -> estruturas indexadas por ID numerico.
//!
//! Cada tipo recebe IDs a partir de 0, na ordem do `id` textual.

use std::collections::{BTreeMap, BTreeSet};

use uaifoot_core::{
    Arena, Club, ClubId, Coach, CoachId, Competition, CompetitionId, Date, EntityId,
    FixedSaveOptions, Fixture, IdCounters, MatchId, ModoJogo, NameTable, Nation, NationDef,
    NationId, Player, PlayerId, PlayerState, Recorte, Referee, RefereeId, Sampling, SaveOptions,
    SeedTree, SimState, Slug, Stadium, StadiumId, SystemTag, TipoPartida, World,
};
use uaifoot_rules::{Calendario, CompetitionDef, PlayerRulesDef, RuleSet};

use crate::archive::{self, MAX_UNPACKED_BYTES};
use crate::manifest::{MANIFEST_PATH, hash_entry};
use crate::schema::{self, Amistoso, Arbitro, Estadio, Jogador, Pessoa, Selecao};
use crate::validate::{PNG_MAGIC, Parser, Records, check, check_inicio, validate_entries};
use crate::{Files, PackError, PackManifest};

/// Clube com as referencias resolvidas. `id` continua sendo o textual.
pub type Clube = schema::Clube<NationId, CoachId, PlayerId>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pack {
    pub manifest: PackManifest,
    pub regras: BTreeMap<String, RuleSet>,
    pub regras_jogadores: PlayerRulesDef,
    pub competicoes: BTreeMap<String, CompetitionDef>,
    pub calendario: Calendario,
    pub estadios: BTreeMap<String, Estadio>,
    pub selecoes: Arena<NationId, Selecao>,
    pub clubes: Arena<ClubId, Clube>,
    pub jogadores: Arena<PlayerId, Jogador<NationId, uaifoot_core::Date>>,
    pub tecnicos: Arena<CoachId, Pessoa<NationId>>,
    pub arbitros: Arena<RefereeId, Arbitro<NationId>>,
    /// Em ordem de `(data, mandante, visitante)`.
    pub amistosos: Vec<Amistoso<ClubId, Date>>,
    /// Assets opcionais em PNG (`assets/escudos/<id>.png`, `assets/escudos-mini/<id>.png`,
    /// `assets/camisas/<id>-<1|2|3>.png` e `assets/trofeus/<competicao>.png`).
    pub assets: BTreeMap<String, Vec<u8>>,
}

impl Pack {
    /// Escudo PNG opcional de um clube ou selecao (`assets/escudos/<id>.png`).
    pub fn escudo(&self, id: &str) -> Option<&[u8]> {
        self.assets
            .get(&format!("assets/escudos/{id}.png"))
            .map(Vec::as_slice)
    }

    /// Mini-escudo PNG opcional de um clube ou selecao (`assets/escudos-mini/<id>.png`).
    pub fn escudo_mini(&self, id: &str) -> Option<&[u8]> {
        self.assets
            .get(&format!("assets/escudos-mini/{id}.png"))
            .map(Vec::as_slice)
    }

    /// Taca PNG opcional da competicao `id` (`assets/trofeus/<id>.png`); sem
    /// ela, o jogo desenha o trofeu padrao.
    pub fn trofeu(&self, id: &str) -> Option<&[u8]> {
        self.assets
            .get(&format!("assets/trofeus/{id}.png"))
            .map(Vec::as_slice)
    }

    /// Camisa PNG opcional (`numero` em `1..=3`: `assets/camisas/<id>-<numero>.png`).
    pub fn camisa(&self, id: &str, numero: u8) -> Option<&[u8]> {
        self.assets
            .get(&format!("assets/camisas/{id}-{numero}.png"))
            .map(Vec::as_slice)
    }
}

/// Le um `.uaipack`, com os PNGs em [`Pack::assets`]. As entradas sao
/// emprestadas dos bytes ([`archive::entries`]): so os PNGs sao copiados, uma
/// vez, para o pack. Quem nao precisa deles usa o [`load_reader`].
pub fn load_bytes(bytes: &[u8]) -> Result<Pack, PackError> {
    load_entries(&archive::entries(bytes, MAX_UNPACKED_BYTES)?)
}

/// Le e valida um `.uaipack` de `r` sem ter o arquivo inteiro na memoria: as
/// entradas chegam uma por vez ([`archive::read_stream`]) e cada uma e lida
/// e solta antes da proxima; o `pack_id` e calculado no caminho e dos PNGs
/// fica so a assinatura, que a validacao confere. Recusa o mesmo que o
/// [`load_bytes`], com o mesmo erro: os de leitura de registro esperam o fim
/// do arquivo, para o `pack_id` errado vir antes, como no [`load`]. O
/// [`Pack::assets`] volta vazio: o jogo le cada PNG sob demanda pelo indice
/// (fase 0d).
pub fn load_reader(r: impl std::io::Read) -> Result<Pack, PackError> {
    let mut parser = Parser::default();
    let mut hasher = blake3::Hasher::new();
    let mut manifest = None;
    let mut adiado: Option<PackError> = None;
    let mut total = 0u64;
    archive::read_stream(r, MAX_UNPACKED_BYTES, |path, content| {
        total += content.len() as u64;
        if total > MAX_UNPACKED_BYTES {
            return Err(PackError::TooLarge {
                limite: MAX_UNPACKED_BYTES,
            });
        }
        if path == MANIFEST_PATH {
            // o manifesto entra no hash sem o `pack_id` (o mesmo do `load`)
            let lido =
                PackManifest::read(&Files::from([(path.to_owned(), content)])).and_then(|m| {
                    hash_entry(&mut hasher, path, &m.unsigned_bytes()?);
                    Ok(m)
                });
            manifest = Some(lido);
            return Ok(());
        }
        hash_entry(&mut hasher, path, &content);
        if adiado.is_none() {
            // a validacao do asset so olha a assinatura do PNG
            let lido = if path.starts_with("assets/") {
                &content[..content.len().min(PNG_MAGIC.len())]
            } else {
                &content
            };
            adiado = parser.entry(path, lido).err();
        }
        Ok(())
    })?;
    // a ordem de erros do `load`: manifesto, `pack_id`, registros
    let manifest = match manifest {
        Some(Ok(m)) => m,
        Some(Err(e)) => return Err(e),
        None => {
            return Err(PackError::MissingFile {
                caminho: MANIFEST_PATH,
            });
        }
    };
    let computed = manifest.pack_id_of(&hasher);
    if manifest.pack_id != computed {
        return Err(PackError::PackIdMismatch {
            declarado: manifest.pack_id,
            calculado: computed,
        });
    }
    if let Some(e) = adiado {
        return Err(e);
    }
    let mut pack = index(manifest, check(parser.finish()?)?)?;
    pack.assets.clear();
    Ok(pack)
}

/// Le os arquivos de um pack ja desempacotado.
pub fn load(files: &Files) -> Result<Pack, PackError> {
    let entradas: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(p, c)| (p.as_str(), c.as_slice()))
        .collect();
    load_entries(&entradas)
}

/// [`load`] de entradas emprestadas, em ordem de caminho e sem repetir.
fn load_entries(files: &[(&str, &[u8])]) -> Result<Pack, PackError> {
    let total = files.iter().map(|(_, c)| c.len() as u64).sum::<u64>();
    if total > MAX_UNPACKED_BYTES {
        return Err(PackError::TooLarge {
            limite: MAX_UNPACKED_BYTES,
        });
    }
    for (path, _) in files {
        archive::check_path(path)?;
    }
    let manifest = files
        .iter()
        .find(|(p, _)| *p == MANIFEST_PATH)
        .ok_or(PackError::MissingFile {
            caminho: MANIFEST_PATH,
        })
        .and_then(|(_, c)| PackManifest::from_bytes(c))?;
    let computed = manifest.pack_id_das(files.iter().copied())?;
    if manifest.pack_id != computed {
        return Err(PackError::PackIdMismatch {
            declarado: manifest.pack_id,
            calculado: computed,
        });
    }
    index(manifest, validate_entries(files.iter().copied())?)
}

fn index(manifest: PackManifest, records: Records) -> Result<Pack, PackError> {
    // o manifesto ja recusou a data invalida
    if let Some(inicio) = schema::parse_date(&manifest.date) {
        check_inicio(&records, inicio)?;
    }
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
        let arbitro = Arbitro {
            id: arbitro.id,
            nome: arbitro.nome,
            pais,
            precisao: arbitro.precisao,
            rigor_cartoes: arbitro.rigor_cartoes,
            condicionamento: arbitro.condicionamento,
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
                        atributos: j.atributos,
                        potencial: j.potencial,
                        caracteristicas: j.caracteristicas,
                        posicoes: j.posicoes,
                        estado: j.estado,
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
            tatica: clube.tecnico.tatica,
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
            estado: clube.estado,
            regiao: clube.regiao,
            rivais: clube.rivais,
            fundacao: clube.fundacao,
            titulos: clube.titulos,
            so_continental: clube.so_continental,
        };
        insert(&mut clubes, ClubId(n), loaded)?;
    }

    let club_ids = number(clubes.iter().map(|(_, c)| &c.id), ClubId);
    let mut textuais: Vec<(u16, Amistoso)> = records
        .amistosos
        .into_iter()
        .flat_map(|(ano, lista)| lista.into_iter().map(move |a| (ano, a)))
        .collect();
    // `AAAA-MM-DD` ordena como data
    textuais.sort_by(|(_, a), (_, b)| {
        (&a.data, &a.mandante, &a.visitante).cmp(&(&b.data, &b.mandante, &b.visitante))
    });
    let amistosos = textuais
        .into_iter()
        .map(|(ano, a)| {
            let path = &format!("calendario-{ano:04}.ron");
            let data = schema::parse_date(&a.data).ok_or_else(|| PackError::InvalidRecord {
                caminho: path.clone(),
                registro: a.data.clone(),
                motivo: "data invalida".to_owned(),
            })?;
            Ok(Amistoso {
                data,
                mandante: resolve(&club_ids, "clube", path, &a.mandante)?,
                visitante: resolve(&club_ids, "clube", path, &a.visitante)?,
                regras: a.regras,
            })
        })
        .collect::<Result<_, PackError>>()?;

    Ok(Pack {
        manifest,
        regras: records.regras,
        regras_jogadores: records.regras_jogadores,
        competicoes: records.competicoes,
        calendario: records.calendario,
        estadios: records.estadios,
        selecoes,
        clubes,
        jogadores,
        tecnicos,
        arbitros,
        amistosos,
        assets: records.assets,
    })
}

/// `proposito` do stream de moral inicial; o `id` e sempre um [`PlayerId`].
const PROPOSITO_MORAL: u32 = 1;
const MORAL_MIN: i32 = 50;
const MORAL_MAX: i32 = 70;

/// Cria o estado inicial de um save a partir dos bytes de um `.uaipack`.
///
/// `seed` e o `pack_id` do pack lido substituem os campos homonimos de
/// `opcoes_fixas`. O resultado nao depende mais do pack.
pub fn instantiate_sim_state(
    pack_bytes: &[u8],
    seed: u64,
    opcoes_fixas: FixedSaveOptions,
) -> Result<SimState, PackError> {
    instantiate_recortado(pack_bytes, seed, opcoes_fixas, &Recorte::default())
}

/// Como [`instantiate_sim_state`], so com os paises ativos e os grupos de
/// competicoes ligados do `recorte` (Story 18.1, FR-51).
pub fn instantiate_recortado(
    pack_bytes: &[u8],
    seed: u64,
    opcoes_fixas: FixedSaveOptions,
    recorte: &Recorte,
) -> Result<SimState, PackError> {
    // o mundo nao usa os PNGs: o `load_reader` nao os copia (o `load_bytes`
    // dobrava os 370 MB do pack full) e valida o mesmo
    instantiate_pack(load_reader(pack_bytes)?, seed, opcoes_fixas, recorte)
}

/// Como [`instantiate_recortado`], com o pack ja lido (por [`load_reader`],
/// sem os bytes do arquivo inteiro na memoria).
pub fn instantiate_pack(
    pack: Pack,
    seed: u64,
    opcoes_fixas: FixedSaveOptions,
    recorte: &Recorte,
) -> Result<SimState, PackError> {
    let pack = crate::recorte::recortar(pack, recorte)?;
    let data = schema::parse_date(&pack.manifest.date).ok_or_else(|| PackError::InvalidRecord {
        caminho: crate::manifest::MANIFEST_PATH.to_owned(),
        registro: pack.manifest.name.clone(),
        motivo: "date invalida".to_owned(),
    })?;
    let pack_id = pack.manifest.pack_id.clone();
    let mut world = world(pack, seed, data, opcoes_fixas.modo)?;
    world.recorte = recorte.clone();
    if let Some(selecao) = opcoes_fixas.selecao_alvo {
        world.selecoes.get(selecao)?;
    }
    Ok(SimState {
        opcoes_fixas: FixedSaveOptions {
            pack_id,
            seed,
            ..opcoes_fixas
        },
        world,
    })
}

/// Converte o pack em mundo. Nomes sao internados em ordem de tipo e de ID.
fn world(pack: Pack, seed: u64, data: Date, modo: ModoJogo) -> Result<World, PackError> {
    let slug = |id: String| Slug::try_from(id).map(Some);
    let mut nomes = NameTable::default();

    let mut selecoes = Arena::new();
    let mut defs = Vec::new();
    for (id, s) in pack.selecoes.iter() {
        let nation = Nation {
            origem: slug(s.id.clone())?,
            nome: nomes.intern(&s.nome)?,
            cores: s.cores.clone(),
            forca: s.geracao.as_ref().map_or(0, |g| g.forca),
            confederacao: s
                .geracao
                .as_ref()
                .map(|g| g.confederacao)
                .or(s.confederacao),
            vaga: None,
            resfriamento: None,
        };
        selecoes.insert(id, nation)?;
        if let Some(g) = &s.geracao {
            defs.push(NationDef {
                nacao: id,
                forca: g.forca,
                nomes: g.nomes.clone(),
                sobrenomes: g.sobrenomes.clone(),
                clubes: g.clubes,
            });
        }
    }

    let mut estadios = Arena::new();
    let stadium_ids = number(pack.estadios.keys(), StadiumId);
    for (key, e) in pack.estadios {
        let id = resolve(&stadium_ids, "estadio", &key, &key)?;
        let stadium = Stadium {
            origem: slug(e.id)?,
            nome: nomes.intern(&e.nome)?,
            capacidade: e.capacidade,
            altitude_m: e.altitude_m,
        };
        estadios.insert(id, stadium)?;
    }

    let mut arbitros = Arena::new();
    for (id, a) in pack.arbitros.iter() {
        let referee = Referee {
            origem: slug(a.id.clone())?,
            nome: nomes.intern(&a.nome)?,
            pais: a.pais,
            precisao: a.precisao,
            rigor_cartoes: a.rigor_cartoes,
            condicionamento: a.condicionamento,
        };
        arbitros.insert(id, referee)?;
    }

    // item 13 da 4.3: a reputacao inicial sai da Tatica, nas regras de
    // carreira do conjunto de menor `id` (as que o mundo usa)
    let ia = pack
        .regras
        .values()
        .next()
        .map(|r| r.carreira.ia.clone())
        .unwrap_or_default();
    let mut tecnicos = Arena::new();
    for (id, t) in pack.tecnicos.iter() {
        let coach = Coach {
            origem: slug(t.id.clone())?,
            nome: nomes.intern(&t.nome)?,
            pais: t.pais,
            tatica: t.tatica,
            controle: uaifoot_core::Controle::Ia,
            ficha: None,
            reputacao: uaifoot_core::career::ai_coaches::reputacao_do_pack(t.tatica, &ia),
            objetivo_selecao: None,
            fidelidade: 10_000,
            salario_mercado: Default::default(),
            ranking: Default::default(),
        };
        tecnicos.insert(id, coach)?;
    }

    let mut jogadores = Arena::new();
    for (id, j) in pack.jogadores.iter() {
        let moral = match j.estado.moral {
            Some(moral) => moral,
            None => SeedTree::stream(
                seed,
                SystemTag::GeracaoInicial,
                PROPOSITO_MORAL,
                data,
                id.0,
                None,
            )
            .range_inclusive(MORAL_MIN, MORAL_MAX)?
            .unsigned_abs() as u8,
        };
        let player = Player {
            origem: slug(j.id.clone())?,
            nome: nomes.intern(&j.nome)?,
            pais: j.pais,
            nascimento: j.nascimento,
            atributos: j.atributos,
            potencial: j.potencial,
            caracteristicas: j.caracteristicas.clone(),
            posicoes: j.posicoes.clone(),
            estado: PlayerState {
                moral,
                condicao: j.estado.condicao,
                forma: j.estado.forma,
                lesao: j.estado.lesao,
                suspensao: j.estado.suspensao,
                amarelos: 0,
                lesao_desde: None,
                suspensao_desde: None,
                craque_bicho_dobrado: false,
                atuou_no_dia: None,
            },
            notas_temporada: uaifoot_core::SeasonRatingStats::default(),
            no_exterior: false,
            aposentado: false,
        };
        jogadores.insert(id, player)?;
    }

    let club_ids: BTreeMap<String, ClubId> = pack
        .clubes
        .iter()
        .map(|(id, c)| (c.id.clone(), id))
        .collect();
    // frente SD: os clubes reais so das continentais entram com os gerados
    let clubes_estrangeiros: BTreeSet<ClubId> = pack
        .clubes
        .iter()
        .filter(|(_, c)| c.so_continental)
        .map(|(id, _)| id)
        .collect();
    let mut clubes = Arena::new();
    for (id, c) in pack.clubes.iter() {
        let club = Club {
            origem: slug(c.id.clone())?,
            nome: nomes.intern(&c.nome)?,
            pais: c.pais,
            estadio: resolve(&stadium_ids, "estadio", &c.id, &c.estadio)?,
            cores: c.cores.clone(),
            uniformes: c.uniformes.clone(),
            tecnico: c.tecnico,
            profissionais: c.profissionais.clone(),
            juniores: c.juniores.clone(),
            estado: c.estado.clone(),
            regiao: c.regiao.clone(),
            escalacao: None,
            numeracao: BTreeMap::new(),
            fator_publico_bps: 0,
            selecao: None,
            rivais: c
                .rivais
                .iter()
                .map(|r| resolve(&club_ids, "clube", &c.id, r))
                .collect::<Result<_, _>>()?,
        };
        clubes.insert(id, club)?;
    }

    let mut competicoes = Arena::new();
    // o mapa ja itera em ordem de `id` textual
    for (n, (key, def)) in (0..).zip(pack.competicoes) {
        let competition = Competition {
            origem: slug(key)?,
            def,
        };
        competicoes.insert(CompetitionId(n), competition)?;
    }

    let mut partidas = Arena::new();
    for (n, a) in (0..).zip(&pack.amistosos) {
        let fixture = Fixture {
            data: a.data,
            mandante: a.mandante,
            visitante: a.visitante,
            tipo: TipoPartida::Amistoso,
            regras: a.regras.clone(),
            fase: None,
            resultado: None,
            notas: Vec::new(),
            publico: 0,
        };
        partidas.insert(MatchId(n), fixture)?;
    }

    // os IDs de cada tipo vao de 0 a len-1
    let next = |len: usize| u32::try_from(len).map_err(|_| uaifoot_core::CoreError::InvalidRange);
    let ids = IdCounters {
        player: next(jogadores.len())?,
        club: next(clubes.len())?,
        coach: next(tecnicos.len())?,
        competition: next(competicoes.len())?,
        nation: next(selecoes.len())?,
        referee: next(arbitros.len())?,
        stadium: next(estadios.len())?,
        match_: next(partidas.len())?,
        ..IdCounters::default()
    };

    // comecando depois da virada do ano, a temporada ja e a seguinte
    let virou = pack
        .calendario
        .virada
        .is_some_and(|v| (data.month(), data.day()) > (v.mes, v.dia));
    let season = u16::try_from(data.year() + i32::from(virou))
        .map_err(|_| uaifoot_core::CoreError::DateOutOfRange)?;

    let mut world = World {
        data,
        nomes,
        regras: pack.regras,
        regras_jogadores: pack.regras_jogadores,
        competicoes,
        calendario: pack.calendario,
        selecoes,
        estadios,
        clubes,
        jogadores,
        tecnicos,
        arbitros,
        partidas,
        ligas: BTreeMap::new(),
        chaves: Default::default(),
        ids,
        inbox: Default::default(),
        pos_jogo: Vec::new(),
        comandos_do_usuario: Vec::new(),
        opcoes: SaveOptions::default(),
        dias_desde_autosave: 0,
        season,
        vagas_continentais: Default::default(),
        reputacao: BTreeMap::new(),
        historico: Default::default(),
        eventos: Default::default(),
        eventos_anterior: Default::default(),
        contratos: Default::default(),
        modo,
        data_inicial: data,
        relatorios_temporada: Default::default(),
        delegacoes: Default::default(),
        convocacoes: Default::default(),
        dia_aberto: None,
        patrimonio: Default::default(),
        recordes: Default::default(),
        clubes_estrangeiros,
        premiacoes: Default::default(),
        historico_carreira: Default::default(),
        gestao: Default::default(),
        mercado: Default::default(),
        recorte: Default::default(),
        indices: Default::default(),
        agendas: Default::default(),
    };
    // K7: fundacao e titulos anteriores ao save
    for (id, c) in pack.clubes.iter() {
        if c.fundacao.is_none() && c.titulos.is_empty() {
            continue;
        }
        let mut titulos: Vec<uaifoot_core::TituloAnterior> = c
            .titulos
            .iter()
            .flat_map(|t| {
                t.temporadas
                    .iter()
                    .map(|&temporada| uaifoot_core::TituloAnterior {
                        temporada,
                        competicao: t.competicao.clone(),
                    })
            })
            .collect();
        titulos.sort();
        titulos.dedup();
        world.historico.anteriores.insert(
            id,
            uaifoot_core::HistoricoAnterior {
                fundacao: c.fundacao,
                titulos,
            },
        );
    }
    uaifoot_core::generate_foreign_based_players(&mut world, &defs, seed)?;
    uaifoot_core::register_national_teams(&mut world, &defs, seed)?;
    // depois das selecoes: os IDs anteriores nao mudam
    uaifoot_core::generate_foreign_clubs(&mut world, &defs, seed)?;
    // frente SB: os clubes estrangeiros sem liga ganham uma propria
    uaifoot_core::criar_ligas_estrangeiras(&mut world)?;
    world.gestao.financas = uaifoot_core::gestao::financas::caixas_iniciais(&world);
    world.mercado.contratos = uaifoot_core::mercado::contratos_iniciais(&world);
    world.calendario.tabelas_continentais = uaifoot_core::tabelas_iniciais(&world);
    Ok(world)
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
