//! Migracao de saves (AD-9, story 15.5): uma cadeia de passos puros
//! `vN -> vN+1`, sem I/O. O host guarda o original como backup antes de gravar
//! o migrado; qualquer erro aborta sem escrever nada.
//!
//! # Como acrescentar um passo
//!
//! Ao subir [`FORMAT_VERSION`] de `N` para `N+1` (layout do `SimState` ou do
//! `ReplayLog` mudou):
//!
//! 1. Crie `fn vN_para_vN1(corpo: Vec<u8>) -> Result<Vec<u8>, SaveError>`. O
//!    `corpo` e o bloco descomprimido da versao `N`: `postcard(SimState)`
//!    seguido de `postcard(ReplayLog)`. Decodifique-o com copias congeladas dos
//!    tipos da versao `N` que mudaram (por exemplo um modulo `v48` com
//!    `SimStateV48`), converta para os tipos novos e devolva o corpo da `N+1`.
//!    So o que mudou precisa de copia; o resto reusa os tipos atuais.
//! 2. Acrescente `(N, vN_para_vN1)` no fim de [`PASSOS`] (a versao de origem e
//!    a chave; a ordem e crescente e sem buracos).
//! 3. Teste o passo com um save dourado da versao `N` (`tests/golden_save.rs`):
//!    migra, carrega e confere o estado.
//!
//! O cabecalho ([`SaveHeader`]) e lido com o layout atual: se um dia ele mudar,
//! o passo daquela versao tambem precisa le-lo (aqui a cadeia ainda nao cobre
//! isso).
//!
//! A cadeia comeca no formato congelado do `1.0.0` ([`FORMAT_1_0_0`], story
//! 15.6): o primeiro passo de [`PASSOS`] sai dele. Antes do `1.0.0` nao havia
//! migracao: saves `0.x` continuam recusados com
//! [`SaveError::VersaoIncompativel`].

use crate::format::{self, FORMAT_1_0_0, MAGIC};
use crate::{FORMAT_VERSION, ReplayLog, SaveError, SaveFile, SaveHeader};

/// Um degrau da cadeia: o corpo descomprimido da versao `N` vira o da `N+1`.
pub type Passo = fn(Vec<u8>) -> Result<Vec<u8>, SaveError>;

/// `(versao de origem, passo)`, em ordem crescente e sem buracos. A primeira
/// versao daqui e a mais antiga que ainda abre: [`FORMAT_1_0_0`].
pub const PASSOS: &[(u32, Passo)] = &[(FORMAT_1_0_0, v54_para_v55)];

/// Os tipos do formato 54 (`1.0.0`) que mudaram na 55 (`1.1.0`), congelados.
/// O `World` e as opcoes fixas sao os de hoje: se mudarem, copie-os para ca
/// como estavam na 54.
mod v54 {
    use serde::Deserialize;
    use uaifoot_core::{FixedSaveOptions, World};

    use crate::ReplayEntry;

    #[derive(Deserialize)]
    pub struct SimState {
        pub world: World,
        pub opcoes_fixas: FixedSaveOptions,
    }

    #[derive(Deserialize)]
    pub struct ReplayLog {
        pub base: Option<SimState>,
        pub entries: Vec<ReplayEntry>,
    }
}

/// `1.0.0 -> 1.1.0` (story 18.4): o `SimState` ganha `formatos_anteriores`,
/// que guarda a 54. O mundo nao muda: o recorte de paises ativos ja existia no
/// `1.0.0` (vazio = todos os do pack) e segue o mesmo, entao a carreira
/// continua deterministica a partir dali.
fn v54_para_v55(corpo: Vec<u8>) -> Result<Vec<u8>, SaveError> {
    let (state, resto): (v54::SimState, _) = postcard::take_from_bytes(&corpo)?;
    let (log, resto): (v54::ReplayLog, _) = postcard::take_from_bytes(resto)?;
    if !resto.is_empty() {
        let extra = format!("sobram {} bytes", resto.len());
        return Err(SaveError::Decodificacao(extra));
    }
    let novo = |s: v54::SimState| uaifoot_core::SimState {
        world: s.world,
        opcoes_fixas: s.opcoes_fixas,
        formatos_anteriores: vec![FORMAT_1_0_0],
    };
    let log = ReplayLog {
        base: log.base.map(novo),
        entries: log.entries,
    };
    let mut saida = postcard::to_allocvec(&novo(state))?;
    saida.extend(postcard::to_allocvec(&log)?);
    Ok(saida)
}

pub fn checar_versao(versao: u32) -> Result<(), SaveError> {
    if versao > FORMAT_VERSION {
        return Err(SaveError::VersaoFutura {
            encontrada: versao,
            suportada: FORMAT_VERSION,
        });
    }
    if versao != FORMAT_VERSION {
        return Err(SaveError::VersaoIncompativel {
            encontrada: versao,
            esperada: FORMAT_VERSION,
        });
    }
    Ok(())
}

/// A versao de um save, sem ler mais nada.
pub fn versao(bytes: &[u8]) -> Result<u32, SaveError> {
    let Some(rest) = bytes.strip_prefix(&MAGIC) else {
        return Err(if MAGIC.starts_with(bytes) {
            SaveError::Truncado
        } else {
            SaveError::MagicInvalido
        });
    };
    Ok(postcard::take_from_bytes(rest)?.0)
}

/// `None` se o save ja esta na versao atual; senao os bytes do save migrado,
/// ja validados por [`format::decode`]. Os bytes de entrada nunca mudam.
pub fn migrar(bytes: &[u8]) -> Result<Option<Vec<u8>>, SaveError> {
    migrar_com(bytes, PASSOS, FORMAT_VERSION)
}

/// [`migrar`] com outra cadeia e outra versao final (para testes).
pub fn migrar_com(
    bytes: &[u8],
    passos: &[(u32, Passo)],
    atual: u32,
) -> Result<Option<Vec<u8>>, SaveError> {
    let mut v = versao(bytes)?;
    if v > atual {
        return Err(SaveError::VersaoFutura {
            encontrada: v,
            suportada: atual,
        });
    }
    if v == atual {
        return Ok(None);
    }
    let primeira = passos.first().map(|p| p.0);
    if primeira.is_none_or(|p| v < p) {
        return Err(SaveError::VersaoIncompativel {
            encontrada: v,
            esperada: atual,
        });
    }
    let rest = bytes.get(MAGIC.len()..).ok_or(SaveError::Truncado)?;
    let (header, body): (SaveHeader, _) = postcard::take_from_bytes(rest)?;
    let mut corpo = format::descomprimir(body)?;
    while v < atual {
        let (_, passo) =
            passos
                .iter()
                .find(|(de, _)| *de == v)
                .ok_or(SaveError::VersaoIncompativel {
                    encontrada: v,
                    esperada: atual,
                })?;
        corpo = passo(corpo).map_err(|e| SaveError::MigracaoFalhou {
            de: v,
            para: v + 1,
            motivo: e.to_string(),
        })?;
        v += 1;
    }
    let (state, log) = format::ler_corpo(&corpo)?;
    let mut save = SaveFile::new(state, &header.app_version)?;
    save.log = log;
    let novo = format::encode(&save)?;
    // o que o host vai gravar passa pela mesma leitura de um save qualquer
    format::decode(&novo)?;
    Ok(Some(novo))
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::format::tests::full_state;

    type TestResult = Result<(), Box<dyn Error>>;

    const ATUAL: u32 = FORMAT_VERSION;

    /// Um save "antigo" da `versao`: o corpo de hoje com `prefixo` na frente,
    /// que os passos falsos abaixo tiram um byte por vez.
    fn antigo(versao: u32, prefixo: &[u8]) -> Result<(Vec<u8>, SaveFile), Box<dyn Error>> {
        let mut save = SaveFile::new(full_state()?, "0.9.0")?;
        save.header.format_version = versao;
        let mut corpo = prefixo.to_vec();
        corpo.extend(postcard::to_allocvec(&save.state)?);
        corpo.extend(postcard::to_allocvec(&save.log)?);
        let mut bytes = MAGIC.to_vec();
        bytes.extend(postcard::to_allocvec(&save.header)?);
        bytes.extend(lz4_flex::block::compress_prepend_size(&corpo));
        Ok((bytes, save))
    }

    fn tira(marca: u8, corpo: Vec<u8>) -> Result<Vec<u8>, SaveError> {
        match corpo.split_first() {
            Some((&b, resto)) if b == marca => Ok(resto.to_vec()),
            _ => Err(SaveError::Decodificacao(format!("sem a marca {marca:#x}"))),
        }
    }

    const PASSOS_TESTE: &[(u32, Passo)] = &[
        (ATUAL - 2, |c| tira(0xA2, c)),
        (ATUAL - 1, |c| tira(0xA1, c)),
    ];

    #[test]
    fn cadeia_leva_vn_ate_a_atual_passo_a_passo() -> TestResult {
        let (bytes, original) = antigo(ATUAL - 2, &[0xA2, 0xA1])?;
        let novo = migrar_com(&bytes, PASSOS_TESTE, ATUAL)?.ok_or("devia migrar")?;
        let save = format::decode(&novo)?;
        assert_eq!(save.header.format_version, ATUAL);
        assert_eq!(save.header.app_version, "0.9.0");
        assert_eq!(save.state, original.state);
        assert_eq!(save.header.content_hash, original.header.content_hash);

        // da penultima, so o ultimo degrau
        let (bytes, _) = antigo(ATUAL - 1, &[0xA1])?;
        assert!(migrar_com(&bytes, PASSOS_TESTE, ATUAL)?.is_some());
        Ok(())
    }

    /// A cadeia real sai do `1.0.0`, nao tem buracos, chega na atual, e toda
    /// versao desde o `1.0.0` tem versao semantica.
    #[test]
    fn cadeia_real_vai_do_1_0_0_ate_a_atual() {
        use crate::format::{FORMAT_1_0_0, FORMATOS, formato_semver};
        let origens: Vec<u32> = PASSOS.iter().map(|p| p.0).collect();
        let esperadas: Vec<u32> = (FORMAT_1_0_0..FORMAT_VERSION).collect();
        assert_eq!(origens, esperadas);
        let versoes: Vec<u32> = FORMATOS.iter().map(|f| f.0).collect();
        assert_eq!(versoes, (FORMAT_1_0_0..=FORMAT_VERSION).collect::<Vec<_>>());
        assert_eq!(formato_semver(FORMAT_1_0_0), Some("1.0.0"));
        assert_eq!(formato_semver(FORMAT_1_0_0 - 1), None);
    }

    #[test]
    fn versao_atual_nao_migra() -> TestResult {
        let (bytes, _) = antigo(ATUAL, &[])?;
        assert_eq!(migrar_com(&bytes, PASSOS_TESTE, ATUAL)?, None);
        // a cadeia real tambem deixa o save atual como esta
        assert_eq!(migrar(&bytes)?, None);
        Ok(())
    }

    #[test]
    fn falha_no_meio_aponta_o_degrau() -> TestResult {
        let (bytes, _) = antigo(ATUAL - 2, &[0xA2, 0x00])?;
        let copia = bytes.clone();
        let erro = migrar_com(&bytes, PASSOS_TESTE, ATUAL);
        assert!(
            matches!(erro, Err(SaveError::MigracaoFalhou { de, para, .. }) if de == ATUAL - 1 && para == ATUAL),
            "{erro:?}"
        );
        assert_eq!(bytes, copia);
        Ok(())
    }

    #[test]
    fn versao_futura_e_anterior_a_cadeia_sao_recusadas() -> TestResult {
        let (bytes, _) = antigo(ATUAL + 1, &[])?;
        assert!(matches!(
            migrar_com(&bytes, PASSOS_TESTE, ATUAL),
            Err(SaveError::VersaoFutura { encontrada, suportada: ATUAL }) if encontrada == ATUAL + 1
        ));
        assert!(matches!(
            format::decode(&bytes),
            Err(SaveError::VersaoFutura { .. })
        ));
        let (bytes, _) = antigo(ATUAL - 3, &[])?;
        assert!(matches!(
            migrar_com(&bytes, PASSOS_TESTE, ATUAL),
            Err(SaveError::VersaoIncompativel { .. })
        ));
        assert!(matches!(versao(b"lixo"), Err(SaveError::MagicInvalido)));
        Ok(())
    }
}
