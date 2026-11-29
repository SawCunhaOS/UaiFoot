//! O arquivo `.uaifoot`, nesta ordem:
//!
//! 1. [`MAGIC`];
//! 2. [`SaveHeader`] em `postcard`, sem compressao, para ser lido sem o corpo;
//! 3. `postcard(SimState)` comprimido com LZ4, com o tamanho descomprimido
//!    prefixado (`u32` little-endian).
//!
//! Mudou o layout do cabecalho ou do `SimState`: incremente [`FORMAT_VERSION`]
//! e gere um novo save dourado (`tests/golden_save.rs`).

use serde::{Deserialize, Serialize};
use uaifoot_core::SimState;

use crate::{SaveError, checar_versao};

pub const MAGIC: [u8; 8] = *b"UAIFOOT\0";
/// Primeiro campo do cabecalho em todas as versoes.
pub const FORMAT_VERSION: u32 = 2;
/// Teto do `SimState` descomprimido; conferido antes de alocar.
pub const LIMITE_DESCOMPRIMIDO: u64 = 256 * 1024 * 1024;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SaveHeader {
    pub format_version: u32,
    pub app_version: String,
    pub pack_id: String,
    pub seed: u64,
    pub content_hash: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveFile {
    pub header: SaveHeader,
    pub state: SimState,
}

impl SaveFile {
    /// Monta o cabecalho da versao atual a partir do estado.
    pub fn new(state: SimState, app_version: &str) -> Result<Self, SaveError> {
        let header = SaveHeader {
            format_version: FORMAT_VERSION,
            app_version: app_version.to_owned(),
            pack_id: state.opcoes_fixas.pack_id.clone(),
            seed: state.opcoes_fixas.seed,
            content_hash: compute_content_hash(&state)?,
        };
        Ok(Self { header, state })
    }
}

/// `blake3(postcard(SimState))`: independe do compressor e do arquivo.
pub fn compute_content_hash(state: &SimState) -> Result<[u8; 32], SaveError> {
    Ok(blake3::hash(&postcard::to_allocvec(state)?).into())
}

/// Grava o cabecalho como recebido; [`SaveFile::new`] o deixa coerente.
pub fn encode(save: &SaveFile) -> Result<Vec<u8>, SaveError> {
    let raw = postcard::to_allocvec(&save.state)?;
    check_size(raw.len() as u64)?;
    let mut bytes = MAGIC.to_vec();
    bytes.extend(postcard::to_allocvec(&save.header)?);
    bytes.extend(lz4_flex::block::compress_prepend_size(&raw));
    Ok(bytes)
}

/// Le bytes nao confiaveis: erro, nunca panico.
pub fn decode(bytes: &[u8]) -> Result<SaveFile, SaveError> {
    let Some(rest) = bytes.strip_prefix(&MAGIC) else {
        return Err(if MAGIC.starts_with(bytes) {
            SaveError::Truncado
        } else {
            SaveError::MagicInvalido
        });
    };
    // a versao vem antes: outra versao pode ter outro cabecalho
    let (version, _) = postcard::take_from_bytes(rest)?;
    checar_versao(version)?;
    let (header, body): (SaveHeader, _) = postcard::take_from_bytes(rest)?;

    let (size, compressed) = body.split_first_chunk().ok_or(SaveError::Truncado)?;
    let size = u32::from_le_bytes(*size);
    check_size(size.into())?;
    let size = size as usize;
    let raw = lz4_flex::block::decompress(compressed, size)
        .map_err(|e| SaveError::Decodificacao(e.to_string()))?;
    if raw.len() != size {
        return Err(SaveError::Truncado);
    }
    if <[u8; 32]>::from(blake3::hash(&raw)) != header.content_hash {
        return Err(SaveError::HashDivergente);
    }
    let (state, rest) = postcard::take_from_bytes(&raw)?;
    if !rest.is_empty() {
        let extra = format!("sobram {} bytes", rest.len());
        return Err(SaveError::Decodificacao(extra));
    }
    // o cabecalho fica fora do hash: precisa concordar com o estado
    let state: SimState = state;
    if header.pack_id != state.opcoes_fixas.pack_id || header.seed != state.opcoes_fixas.seed {
        let mismatch = "cabecalho diverge do estado em pack_id ou seed".to_owned();
        return Err(SaveError::Decodificacao(mismatch));
    }
    Ok(SaveFile { header, state })
}

fn check_size(declarado: u64) -> Result<(), SaveError> {
    if declarado > LIMITE_DESCOMPRIMIDO {
        return Err(SaveError::LimiteExcedido {
            declarado,
            limite: LIMITE_DESCOMPRIMIDO,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::fmt::Debug;

    use serde::de::DeserializeOwned;
    use uaifoot_core::rules::{
        Calendario, CompetitionDef, DiaDoAno, Leis, RegrasCarreira, RegrasClube, RegrasJogador,
        RuleSet,
    };
    use uaifoot_core::{
        Arena, Club, ClubId, Coach, CoachId, Competition, CompetitionId, Cores, Date, EventKind,
        FixedSaveOptions, IdCounters, ModoJogo, NameId, NameTable, Nation, NationId,
        OpcaoAjustavel, OpcaoFixa, Player, PlayerId, Referee, RefereeId, SaveOptions, Setor, Slug,
        Stadium, StadiumId, Uniforme, UserCommand, World,
    };

    use super::*;

    type TestResult = Result<(), Box<dyn Error>>;

    fn round_trip<T>(value: T) -> TestResult
    where
        T: Serialize + DeserializeOwned + PartialEq + Debug,
    {
        let bytes = postcard::to_allocvec(&value)?;
        let (back, rest) = postcard::take_from_bytes::<T>(&bytes)?;
        assert_eq!(back, value);
        assert!(rest.is_empty(), "{value:?}");
        Ok(())
    }

    fn one<Id: uaifoot_core::EntityId, T>(
        id: Id,
        value: T,
    ) -> Result<Arena<Id, T>, uaifoot_core::CoreError> {
        let mut arena = Arena::new();
        arena.insert(id, value)?;
        Ok(arena)
    }

    /// Um valor de cada tipo, sem colecao vazia nem `Option` ausente.
    fn full_state() -> Result<SimState, Box<dyn Error>> {
        let origem = Some(Slug::try_from("a-1".to_owned())?);
        let mut nomes = NameTable::default();
        let nome = nomes.intern("Ana")?;
        let pais = NationId(1);
        let data = Date::new(2027, 1, 1)?;
        let cores = Cores {
            primaria: "#000000".to_owned(),
            secundaria: "#ffffff".to_owned(),
        };
        let regras = RuleSet {
            id: "padrao".to_owned(),
            leis: Leis {
                jogadores_em_campo: 11,
                substituicoes: 5,
                janelas_de_substituicao: 3,
                var_disponivel: true,
            },
            jogadores: RegrasJogador {
                idade_maxima_junior: 20,
            },
            carreira: RegrasCarreira {
                confianca_inicial: 60,
            },
            clubes: RegrasClube {
                estrangeiros_por_partida: 5,
            },
        };
        let competition = Competition {
            origem: origem.clone(),
            def: CompetitionDef {
                id: "copa".to_owned(),
                nome: "Copa".to_owned(),
                regras: "padrao".to_owned(),
                participantes: vec!["a-1".to_owned()],
                valid_from: 2000,
                valid_until: Some(2001),
            },
        };
        let club = Club {
            origem: origem.clone(),
            nome,
            pais,
            estadio: StadiumId(2),
            cores: cores.clone(),
            uniformes: vec![Uniforme {
                camisa: "#000000".to_owned(),
                calcao: "#111111".to_owned(),
                meiao: "#222222".to_owned(),
            }],
            tecnico: CoachId(3),
            profissionais: vec![PlayerId(4)],
            juniores: vec![PlayerId(5)],
        };
        let player = Player {
            origem: origem.clone(),
            nome,
            pais,
            nascimento: data,
            posicao: Setor::Meio,
            moral: 60,
        };
        let world = World {
            data,
            nomes,
            regras: [("padrao".to_owned(), regras)].into(),
            competicoes: one(CompetitionId(1), competition)?,
            calendario: Calendario {
                competicoes: vec!["copa".to_owned()],
                virada: Some(DiaDoAno { mes: 12, dia: 31 }),
            },
            selecoes: one(
                pais,
                Nation {
                    origem: origem.clone(),
                    nome,
                    cores,
                },
            )?,
            estadios: one(
                StadiumId(2),
                Stadium {
                    origem: origem.clone(),
                    nome,
                    capacidade: 30_000,
                },
            )?,
            clubes: one(ClubId(1), club)?,
            jogadores: one(PlayerId(4), player)?,
            tecnicos: one(
                CoachId(3),
                Coach {
                    origem: origem.clone(),
                    nome,
                    pais,
                },
            )?,
            arbitros: one(RefereeId(1), Referee { origem, nome, pais })?,
            ids: IdCounters {
                player: 6,
                ..Default::default()
            },
            comandos_do_usuario: vec![
                UserCommand::Registrar { codigo: 7 },
                UserCommand::DefinirOpcao(OpcaoAjustavel::NivelCaos(2)),
            ],
            opcoes: SaveOptions {
                var_por_competicao: [(CompetitionId(1), true)].into(),
                caos: 3,
                interrupcoes: [EventKind::MesIniciado].into(),
                autosave_dias: 30,
            },
            dias_desde_autosave: 4,
        };
        Ok(SimState {
            world,
            opcoes_fixas: FixedSaveOptions {
                pack_id: "p@2027-01-01+00".to_owned(),
                seed: u64::MAX,
                modo: ModoJogo::Livre,
                selecao_alvo: Some(pais),
            },
        })
    }

    fn save_file() -> Result<SaveFile, Box<dyn Error>> {
        Ok(SaveFile::new(full_state()?, "0.0.0")?)
    }

    /// Bytes de um save com este corpo, cabecalho coerente com ele.
    fn with_body(raw: &[u8]) -> Result<Vec<u8>, Box<dyn Error>> {
        let mut header = save_file()?.header;
        header.content_hash = blake3::hash(raw).into();
        let mut bytes = MAGIC.to_vec();
        bytes.extend(postcard::to_allocvec(&header)?);
        bytes.extend(lz4_flex::block::compress_prepend_size(raw));
        Ok(bytes)
    }

    /// Onde o corpo comeca em um save bem formado.
    fn body_start(save: &SaveFile) -> Result<usize, postcard::Error> {
        Ok(MAGIC.len() + postcard::to_allocvec(&save.header)?.len())
    }

    #[test]
    fn every_sim_state_type_round_trips() -> TestResult {
        let state = full_state()?;
        let w = state.world.clone();
        round_trip(state.clone())?;
        round_trip(w.clone())?;
        round_trip(w.data)?;
        round_trip(w.nomes)?;
        round_trip(NameId(1))?;
        for r in w.regras.into_values() {
            round_trip(r.leis.clone())?;
            round_trip(r.jogadores.clone())?;
            round_trip(r.carreira.clone())?;
            round_trip(r.clubes.clone())?;
            round_trip(r)?;
        }
        for (id, c) in w.competicoes.iter() {
            round_trip(id)?;
            round_trip(c.def.clone())?;
            round_trip(c.clone())?;
        }
        round_trip(w.calendario.virada)?;
        round_trip(w.calendario)?;
        for (id, n) in w.selecoes.iter() {
            round_trip(id)?;
            round_trip(n.cores.clone())?;
            round_trip(n.clone())?;
        }
        for (id, s) in w.estadios.iter() {
            round_trip(id)?;
            round_trip(s.clone())?;
        }
        for (id, c) in w.clubes.iter() {
            round_trip(id)?;
            round_trip(c.uniformes.clone())?;
            round_trip(c.clone())?;
        }
        for (id, p) in w.jogadores.iter() {
            round_trip(id)?;
            round_trip(p.origem.clone())?;
            round_trip(p.clone())?;
        }
        for setor in [Setor::Goleiro, Setor::Defesa, Setor::Meio, Setor::Ataque] {
            round_trip(setor)?;
        }
        for (id, c) in w.tecnicos.iter() {
            round_trip(id)?;
            round_trip(c.clone())?;
        }
        for (id, r) in w.arbitros.iter() {
            round_trip(id)?;
            round_trip(r.clone())?;
        }
        round_trip(w.jogadores)?;
        round_trip(w.ids)?;
        round_trip(w.comandos_do_usuario)?;
        for modo in [ModoJogo::Carreira, ModoJogo::Livre] {
            round_trip(modo)?;
        }
        round_trip(state.opcoes_fixas)?;
        round_trip(w.opcoes)?;
        for opcao in [
            OpcaoAjustavel::VarCompeticao {
                comp: CompetitionId(1),
                ativo: false,
            },
            OpcaoAjustavel::NivelCaos(u8::MAX),
            OpcaoAjustavel::Interrupcoes(vec![EventKind::DiaEncerrado]),
            OpcaoAjustavel::AutosaveDias(1),
            OpcaoAjustavel::Fixa(OpcaoFixa::Seed),
        ] {
            round_trip(UserCommand::DefinirOpcao(opcao))?;
        }
        round_trip(save_file()?.header)
    }

    #[test]
    fn save_file_round_trips() -> TestResult {
        let save = save_file()?;
        let bytes = encode(&save)?;
        assert!(bytes.starts_with(&MAGIC));
        assert_eq!(decode(&bytes)?, save);
        assert_eq!(save.header.seed, u64::MAX);
        assert_eq!(save.header.pack_id, save.state.opcoes_fixas.pack_id);
        assert_eq!(save.header.content_hash, compute_content_hash(&save.state)?);
        Ok(())
    }

    #[test]
    fn rejects_other_files() -> TestResult {
        for bytes in [&b"lixo"[..], b"UAIFOOT!resto"] {
            assert!(matches!(decode(bytes), Err(SaveError::MagicInvalido)));
        }
        Ok(())
    }

    #[test]
    fn rejects_another_version() -> TestResult {
        for versao in [0, FORMAT_VERSION + 1, u32::MAX] {
            let mut save = save_file()?;
            save.header.format_version = versao;
            let error = decode(&encode(&save)?);
            assert!(
                matches!(
                    error,
                    Err(SaveError::VersaoIncompativel { encontrada, esperada })
                        if encontrada == versao && esperada == FORMAT_VERSION
                ),
                "{error:?}"
            );
        }
        // so a versao basta: o resto de outro formato nao e interpretado
        let bytes = [&MAGIC[..], &[9]].concat();
        assert!(matches!(
            decode(&bytes),
            Err(SaveError::VersaoIncompativel { encontrada: 9, .. })
        ));
        Ok(())
    }

    #[test]
    fn every_truncation_is_an_error() -> TestResult {
        let save = save_file()?;
        let bytes = encode(&save)?;
        let body = body_start(&save)?;
        for len in 0..bytes.len() {
            let error = decode(bytes.get(..len).ok_or("fora")?);
            assert!(
                matches!(
                    error,
                    Err(SaveError::Truncado | SaveError::Decodificacao(_))
                ),
                "{len}: {error:?}"
            );
            // sem o cabecalho inteiro e sempre truncamento
            if len < body + 4 {
                assert!(matches!(error, Err(SaveError::Truncado)), "{len}");
            }
        }
        Ok(())
    }

    #[test]
    fn rejects_a_bomb_before_allocating() -> TestResult {
        let save = save_file()?;
        let mut bytes = encode(&save)?;
        bytes.truncate(body_start(&save)?);
        bytes.extend(u32::MAX.to_le_bytes());
        assert!(matches!(
            decode(&bytes),
            Err(SaveError::LimiteExcedido {
                declarado: 0xffff_ffff,
                limite: LIMITE_DESCOMPRIMIDO,
            })
        ));
        Ok(())
    }

    #[test]
    fn rejects_a_changed_body_or_hash() -> TestResult {
        let save = save_file()?;
        let mut other = save.clone();
        other.state.world.opcoes.caos += 1;
        // cabecalho de um, corpo de outro
        assert!(matches!(
            decode(&encode(&other)?),
            Err(SaveError::HashDivergente)
        ));
        let mut wrong = save;
        wrong.header.content_hash = [0; 32];
        assert!(matches!(
            decode(&encode(&wrong)?),
            Err(SaveError::HashDivergente)
        ));
        Ok(())
    }

    #[test]
    fn rejects_a_header_that_disagrees_with_the_state() -> TestResult {
        let mut pack = save_file()?;
        pack.header.pack_id.push('x');
        let mut seed = save_file()?;
        seed.header.seed -= 1;
        for save in [pack, seed] {
            let error = decode(&encode(&save)?);
            assert!(
                matches!(error, Err(SaveError::Decodificacao(_))),
                "{error:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn flipped_bytes_never_panic() -> TestResult {
        let save = save_file()?;
        let good = encode(&save)?;
        for i in body_start(&save)?..good.len() {
            let mut bytes = good.clone();
            *bytes.get_mut(i).ok_or("fora")? ^= 0xff;
            // um byte do LZ4 pode ter duas codificacoes do mesmo corpo
            if let Ok(loaded) = decode(&bytes) {
                assert_eq!(loaded, save, "{i}");
            }
        }
        Ok(())
    }

    #[test]
    fn rejects_bad_body_sizes_and_contents() -> TestResult {
        let mut raw = postcard::to_allocvec(&full_state()?)?;
        raw.push(0);
        assert!(matches!(
            decode(&with_body(&raw)?),
            Err(SaveError::Decodificacao(_))
        ));
        assert!(matches!(
            decode(&with_body(&[0xff; 64])?),
            Err(SaveError::Decodificacao(_))
        ));

        let save = save_file()?;
        let good = encode(&save)?;
        let start = body_start(&save)?;
        let (head, body) = good.split_at_checked(start).ok_or("save curto")?;
        let (size, compressed) = body.split_first_chunk().ok_or("save curto")?;
        let size = u32::from_le_bytes(*size);
        let declaring = |n: u32| [head, &n.to_le_bytes(), compressed].concat();
        assert!(matches!(
            decode(&declaring(size + 1)),
            Err(SaveError::Truncado)
        ));
        assert!(matches!(
            decode(&declaring(size - 1)),
            Err(SaveError::Decodificacao(_))
        ));
        Ok(())
    }
}
