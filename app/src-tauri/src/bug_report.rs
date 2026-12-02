//! Relatorio de bug (.zip) e configuracao de log `tracing` rotativo no desktop.
//!
//! Mantem toda escrita de arquivo rotativo e geracao do `.zip` exclusivamente no
//! host desktop (executada pela `io_thread` via escrita atomica).

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tracing_appender::rolling::{RollingFileAppender, Rotation};

use crate::io_thread::{
    IoError, format_unix_secs_compact, list_autosave_ids_desc, read_bounded_save_file,
    slot_file_path, write_atomic,
};

/// Subpasta de logs `tracing` rotativos dentro da pasta de saves.
pub const LOGS_DIR_NAME: &str = "logs";
/// Quantidade maxima de arquivos diarios de log mantidos em rotacao.
pub const MAX_LOG_FILES: usize = 7;
/// Limite maximo de bytes de log incluidos no `.zip` (2 MiB).
const MAX_LOG_BYTES: usize = 2 * 1024 * 1024;
/// Limite maximo de bytes de `extra_logs` anexados ao log do `.zip` (256 KiB).
const MAX_EXTRA_LOG_BYTES: usize = 256 * 1024;

/// Pasta de logs efetivamente aberta pelo `RollingFileAppender` no arranque.
/// Garante que alterar `saves_dir` em tempo de execucao (`SetSavesDir`) nao
/// perca os logs ativos gravados na pasta original.
static ACTIVE_LOGS_DIR: OnceLock<PathBuf> = OnceLock::new();

/// Dados coletados fora da `io_thread` para compor o relatorio de bug.
#[derive(Clone, Debug, Default)]
pub struct BugReportInputs {
    pub replay_json: Vec<u8>,
    pub extra_logs: Vec<String>,
}

/// Resultado retornado ao frontend apos gerar o `.zip` de relatorio de bug.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BugReportResult {
    pub path: String,
    pub file_name: String,
    pub included_autosave: bool,
    pub included_replay: bool,
    pub included_logs: bool,
}

/// Cria o appender rotativo diario em `<saves_dir>/logs/uaifoot.<data>.log`.
pub fn create_rotating_log_appender(
    saves_dir: &Path,
) -> Result<(PathBuf, RollingFileAppender), io::Error> {
    let logs_dir = saves_dir.join(LOGS_DIR_NAME);
    fs::create_dir_all(&logs_dir)?;
    let appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("uaifoot")
        .filename_suffix("log")
        .max_log_files(MAX_LOG_FILES)
        .build(&logs_dir)
        .map_err(|e| io::Error::other(format!("falha ao inicializar log rotativo: {e}")))?;
    Ok((logs_dir, appender))
}

/// Inicializa o subscriber global de `tracing` gravando no arquivo rotativo em
/// `<saves_dir>/logs/`. Repetir a chamada nao falha.
pub fn init_rotating_log(saves_dir: &Path) -> Result<PathBuf, io::Error> {
    let (logs_dir, appender) = create_rotating_log_appender(saves_dir)?;
    let _ = ACTIVE_LOGS_DIR.set(logs_dir.clone());
    let _ = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(appender)
        .try_init();
    Ok(logs_dir)
}

/// Le no maximo os ultimos `max_bytes` de um arquivo de texto via `seek`,
/// descartando eventual primeira linha/caractere UTF-8 truncado no corte.
fn read_bounded_tail(path: &Path, max_bytes: usize) -> Vec<u8> {
    let Ok(mut file) = File::open(path) else {
        return Vec::new();
    };
    let Ok(meta) = file.metadata() else {
        return Vec::new();
    };
    let file_len = meta.len();
    let max_u64 = max_bytes as u64;
    let truncated = file_len > max_u64;
    if truncated
        && file
            .seek(SeekFrom::Start(file_len.saturating_sub(max_u64)))
            .is_err()
    {
        return Vec::new();
    }
    let mut buf = Vec::new();
    if file.take(max_u64).read_to_end(&mut buf).is_err() {
        return Vec::new();
    }
    if truncated {
        if let Some(pos) = buf.iter().position(|&b| b == b'\n') {
            return buf.get(pos + 1..).map_or_else(Vec::new, |s| s.to_vec());
        }
        // Sem quebra de linha no trecho: avanca ate um byte inicial UTF-8 valido
        if let Some(pos) = buf.iter().position(|&b| (b & 0b1100_0000) != 0b1000_0000) {
            return buf.get(pos..).map_or_else(Vec::new, |s| s.to_vec());
        }
    }
    buf
}

fn read_latest_log_bytes_in_dir(logs_dir: &Path) -> Vec<u8> {
    let Ok(entries) = fs::read_dir(logs_dir) else {
        return Vec::new();
    };

    let mut candidates: Vec<(String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name.starts_with("uaifoot") && name.contains(".log") {
            candidates.push((name.to_owned(), path));
        }
    }

    // `uaifoot.YYYY-MM-DD.log` ordena lexicograficamente do mais antigo ao mais novo.
    candidates.sort_by(|a, b| a.0.cmp(&b.0));
    let Some((_, latest_path)) = candidates.last() else {
        return Vec::new();
    };

    read_bounded_tail(latest_path, MAX_LOG_BYTES)
}

/// Le o arquivo de log `tracing` rotativo mais recente. Prefere a pasta ativa
/// inicializada por [`init_rotating_log`] (se ja existir) e faz fallback para
/// `<saves_dir>/logs/`.
pub fn read_latest_log_bytes(saves_dir: &Path) -> Vec<u8> {
    if let Some(active_dir) = ACTIVE_LOGS_DIR.get() {
        let bytes = read_latest_log_bytes_in_dir(active_dir);
        if !bytes.is_empty() {
            return bytes;
        }
    }
    read_latest_log_bytes_in_dir(&saves_dir.join(LOGS_DIR_NAME))
}

/// Entrada individual para o escritor ZIP em modo Store (sem compressao extra).
pub struct ZipEntry<'a> {
    pub name: &'a str,
    pub data: &'a [u8],
}

/// Calcula CRC-32 IEEE 802.3 (polinomio refletido `0xEDB8_8320`) sem dependencias externas.
fn crc32_ieee(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Monta um arquivo `.zip` valido (PKZIP 2.0, metodo Store) em memoria.
pub fn build_zip_archive(entries: &[ZipEntry<'_>]) -> Result<Vec<u8>, io::Error> {
    let mut out: Vec<u8> = Vec::new();
    let mut central_directory: Vec<u8> = Vec::new();

    for entry in entries {
        let name_bytes = entry.name.as_bytes();
        let name_len = u16::try_from(name_bytes.len()).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidInput, "nome de entrada ZIP longo")
        })?;
        let data_len = u32::try_from(entry.data.len()).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidInput, "arquivo excede limite ZIP32")
        })?;
        let local_header_offset = u32::try_from(out.len()).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "arquivo ZIP excede limite ZIP32",
            )
        })?;
        let crc = crc32_ieee(entry.data);

        // Local File Header (30 bytes + nome + dados)
        out.extend_from_slice(&0x0403_4B50u32.to_le_bytes()); // signature
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed to extract (2.0)
        out.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 filename flag
        out.extend_from_slice(&0u16.to_le_bytes()); // compression method: Store (0)
        out.extend_from_slice(&0u16.to_le_bytes()); // last mod file time
        out.extend_from_slice(&0x0021u16.to_le_bytes()); // last mod file date (1980-01-01)
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&data_len.to_le_bytes()); // compressed size
        out.extend_from_slice(&data_len.to_le_bytes()); // uncompressed size
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra field length
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(entry.data);

        // Central Directory File Header (46 bytes + nome)
        central_directory.extend_from_slice(&0x0201_4B50u32.to_le_bytes()); // signature
        central_directory.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central_directory.extend_from_slice(&20u16.to_le_bytes()); // version needed
        central_directory.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 filename flag
        central_directory.extend_from_slice(&0u16.to_le_bytes()); // compression method: Store
        central_directory.extend_from_slice(&0u16.to_le_bytes()); // mod time
        central_directory.extend_from_slice(&0x0021u16.to_le_bytes()); // mod date
        central_directory.extend_from_slice(&crc.to_le_bytes());
        central_directory.extend_from_slice(&data_len.to_le_bytes());
        central_directory.extend_from_slice(&data_len.to_le_bytes());
        central_directory.extend_from_slice(&name_len.to_le_bytes());
        central_directory.extend_from_slice(&0u16.to_le_bytes()); // extra len
        central_directory.extend_from_slice(&0u16.to_le_bytes()); // comment len
        central_directory.extend_from_slice(&0u16.to_le_bytes()); // disk number start
        central_directory.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        central_directory.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        central_directory.extend_from_slice(&local_header_offset.to_le_bytes());
        central_directory.extend_from_slice(name_bytes);
    }

    let cd_offset = u32::try_from(out.len()).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "arquivo ZIP excede limite ZIP32",
        )
    })?;
    let cd_size = u32::try_from(central_directory.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "diretorio ZIP excede limite"))?;
    let entry_count = u16::try_from(entries.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "muitas entradas no ZIP"))?;

    out.extend_from_slice(&central_directory);

    // End of Central Directory Record (22 bytes)
    out.extend_from_slice(&0x0605_4B50u32.to_le_bytes()); // signature
    out.extend_from_slice(&0u16.to_le_bytes()); // disk number
    out.extend_from_slice(&0u16.to_le_bytes()); // disk with start of CD
    out.extend_from_slice(&entry_count.to_le_bytes()); // entries on this disk
    out.extend_from_slice(&entry_count.to_le_bytes()); // total entries
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // comment length

    Ok(out)
}

#[allow(clippy::disallowed_methods, clippy::disallowed_types)] // relogio do host desktop apenas para carimbo do nome do arquivo .zip
fn choose_report_file_name(saves_dir: &Path, counter: &mut u64) -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let stamp = format_unix_secs_compact(secs);
    let base = format!("uaifoot-bug-{stamp}.zip");
    if !saves_dir.join(&base).exists() {
        return base;
    }
    loop {
        *counter = counter.wrapping_add(1);
        let candidate = format!("uaifoot-bug-{stamp}-{counter}.zip");
        if !saves_dir.join(&candidate).exists() {
            return candidate;
        }
    }
}

/// Monta e grava atomicamente `uaifoot-bug-<timestamp>.zip` na pasta de saves.
///
/// Conteudo exato do `.zip`:
/// - `autosave.uaifoot` (apenas se existir algum autosave na pasta)
/// - `replay.json` (log de replay disponivel, ou `[]`)
/// - `tracing.log` (log `tracing` rotativo mais recente + eventuais linhas extras)
pub fn write_bug_report_in_dir(
    saves_dir: &Path,
    inputs: &BugReportInputs,
    counter: &mut u64,
) -> Result<BugReportResult, IoError> {
    fs::create_dir_all(saves_dir)?;

    let autosave_bytes = list_autosave_ids_desc(saves_dir)?
        .into_iter()
        .find_map(|(_, id)| read_bounded_save_file(&slot_file_path(saves_dir, &id)).ok());

    let replay_bytes: Vec<u8> = if inputs.replay_json.is_empty() {
        b"[]".to_vec()
    } else {
        inputs.replay_json.clone()
    };

    let mut log_bytes = read_latest_log_bytes(saves_dir);
    if !inputs.extra_logs.is_empty() {
        if !log_bytes.is_empty() && !log_bytes.ends_with(b"\n") {
            log_bytes.push(b'\n');
        }
        let mut extra_written = 0usize;
        for line in &inputs.extra_logs {
            let needed = line.len().saturating_add(1);
            if extra_written.saturating_add(needed) > MAX_EXTRA_LOG_BYTES {
                break;
            }
            log_bytes.extend_from_slice(line.as_bytes());
            log_bytes.push(b'\n');
            extra_written = extra_written.saturating_add(needed);
        }
    }

    let mut entries: Vec<ZipEntry<'_>> = Vec::with_capacity(3);
    if let Some(ref bytes) = autosave_bytes {
        entries.push(ZipEntry {
            name: "autosave.uaifoot",
            data: bytes,
        });
    }
    entries.push(ZipEntry {
        name: "replay.json",
        data: &replay_bytes,
    });
    entries.push(ZipEntry {
        name: "tracing.log",
        data: &log_bytes,
    });

    let zip_bytes = build_zip_archive(&entries)?;
    let file_name = choose_report_file_name(saves_dir, counter);
    let target = saves_dir.join(&file_name);
    write_atomic(&target, &zip_bytes, counter)?;

    Ok(BugReportResult {
        path: target.to_string_lossy().into_owned(),
        file_name,
        included_autosave: autosave_bytes.is_some(),
        included_replay: true,
        included_logs: !log_bytes.is_empty(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

    fn temp_dir(label: &str) -> PathBuf {
        let seq = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "uaifoot-bug-report-{label}-{}-{seq}",
            std::process::id()
        ))
    }

    /// Le e valida Local File Headers, Central Directory e EOCD de um ZIP Store-mode.
    fn parse_store_zip(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
        let mut cursor = 0usize;
        let mut out: Vec<(String, Vec<u8>)> = Vec::new();
        let mut local_meta: Vec<(String, u32, usize, usize)> = Vec::new();

        while cursor + 4 <= bytes.len() {
            let sig = u32::from_le_bytes([
                bytes[cursor],
                bytes[cursor + 1],
                bytes[cursor + 2],
                bytes[cursor + 3],
            ]);
            if sig != 0x0403_4B50 {
                break;
            }
            if cursor + 30 > bytes.len() {
                return Err("cabecalho local truncado".to_owned());
            }
            let local_offset = cursor;
            let crc = u32::from_le_bytes([
                bytes[cursor + 14],
                bytes[cursor + 15],
                bytes[cursor + 16],
                bytes[cursor + 17],
            ]);
            let size = u32::from_le_bytes([
                bytes[cursor + 18],
                bytes[cursor + 19],
                bytes[cursor + 20],
                bytes[cursor + 21],
            ]) as usize;
            let name_len = u16::from_le_bytes([bytes[cursor + 26], bytes[cursor + 27]]) as usize;
            let extra_len = u16::from_le_bytes([bytes[cursor + 28], bytes[cursor + 29]]) as usize;
            let name_start = cursor + 30;
            let data_start = name_start + name_len + extra_len;
            let data_end = data_start + size;
            if data_end > bytes.len() {
                return Err("dados de entrada truncados".to_owned());
            }
            let name =
                String::from_utf8_lossy(&bytes[name_start..name_start + name_len]).into_owned();
            let data = bytes[data_start..data_end].to_vec();
            if crc32_ieee(&data) != crc {
                return Err(format!("CRC divergente para {name}"));
            }
            local_meta.push((name.clone(), crc, size, local_offset));
            out.push((name, data));
            cursor = data_end;
        }

        // Valida Central Directory File Headers
        let cd_start = cursor;
        for (expected_name, expected_crc, expected_size, expected_offset) in &local_meta {
            if cursor + 46 > bytes.len() {
                return Err("central directory truncado".to_owned());
            }
            let sig = u32::from_le_bytes([
                bytes[cursor],
                bytes[cursor + 1],
                bytes[cursor + 2],
                bytes[cursor + 3],
            ]);
            if sig != 0x0201_4B50 {
                return Err("assinatura de central directory invalida".to_owned());
            }
            let crc = u32::from_le_bytes([
                bytes[cursor + 16],
                bytes[cursor + 17],
                bytes[cursor + 18],
                bytes[cursor + 19],
            ]);
            let size = u32::from_le_bytes([
                bytes[cursor + 20],
                bytes[cursor + 21],
                bytes[cursor + 22],
                bytes[cursor + 23],
            ]) as usize;
            let name_len = u16::from_le_bytes([bytes[cursor + 28], bytes[cursor + 29]]) as usize;
            let extra_len = u16::from_le_bytes([bytes[cursor + 30], bytes[cursor + 31]]) as usize;
            let comment_len = u16::from_le_bytes([bytes[cursor + 32], bytes[cursor + 33]]) as usize;
            let local_offset = u32::from_le_bytes([
                bytes[cursor + 42],
                bytes[cursor + 43],
                bytes[cursor + 44],
                bytes[cursor + 45],
            ]) as usize;
            let name_start = cursor + 46;
            let next_cursor = name_start + name_len + extra_len + comment_len;
            if next_cursor > bytes.len() {
                return Err("entrada de central directory truncada".to_owned());
            }
            let name = String::from_utf8_lossy(&bytes[name_start..name_start + name_len]);
            if name != expected_name.as_str()
                || crc != *expected_crc
                || size != *expected_size
                || local_offset != *expected_offset
            {
                return Err(format!(
                    "central directory inconsistente para {expected_name}"
                ));
            }
            cursor = next_cursor;
        }
        let cd_size = cursor - cd_start;

        // Valida End of Central Directory (EOCD)
        if cursor + 22 > bytes.len() {
            return Err("EOCD ausente ou truncado".to_owned());
        }
        let eocd_sig = u32::from_le_bytes([
            bytes[cursor],
            bytes[cursor + 1],
            bytes[cursor + 2],
            bytes[cursor + 3],
        ]);
        if eocd_sig != 0x0605_4B50 {
            return Err("assinatura EOCD invalida".to_owned());
        }
        let total_entries = u16::from_le_bytes([bytes[cursor + 10], bytes[cursor + 11]]) as usize;
        let eocd_cd_size = u32::from_le_bytes([
            bytes[cursor + 12],
            bytes[cursor + 13],
            bytes[cursor + 14],
            bytes[cursor + 15],
        ]) as usize;
        let eocd_cd_offset = u32::from_le_bytes([
            bytes[cursor + 16],
            bytes[cursor + 17],
            bytes[cursor + 18],
            bytes[cursor + 19],
        ]) as usize;
        if total_entries != out.len() || eocd_cd_size != cd_size || eocd_cd_offset != cd_start {
            return Err("metadados EOCD divergentes".to_owned());
        }

        Ok(out)
    }

    #[test]
    fn generates_zip_with_autosave_replay_and_rotating_log()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = temp_dir("with-autosave");
        fs::create_dir_all(&dir)?;

        // Simula dois autosaves para garantir que o mais recente e escolhido.
        fs::write(dir.join("autosave-1.uaifoot"), b"AUTOSAVE-ANTIGO")?;
        fs::write(dir.join("autosave-2.uaifoot"), b"AUTOSAVE-RECENTE")?;

        // Cria log rotativo via appender oficial na pasta logs/.
        let (_logs_dir, mut appender) = create_rotating_log_appender(&dir)?;
        writeln!(appender, "INFO motor inicializado no teste")?;
        appender.flush()?;

        let mut counter = 0;
        let result = write_bug_report_in_dir(
            &dir,
            &BugReportInputs {
                replay_json: br#"[{"action":"Advance"}]"#.to_vec(),
                extra_logs: vec!["ERROR falha simulada".to_owned()],
            },
            &mut counter,
        )?;

        assert!(result.included_autosave);
        assert!(result.included_replay);
        assert!(result.included_logs);
        assert!(result.file_name.starts_with("uaifoot-bug-"));
        assert!(result.file_name.ends_with(".zip"));

        // Nenhum arquivo temporario .tmp deixado para tras
        let leftovers: Vec<_> = fs::read_dir(&dir)?
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty());

        let zip_bytes = fs::read(&result.path)?;
        let entries = parse_store_zip(&zip_bytes)?;
        let names: Vec<&str> = entries.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            names,
            vec!["autosave.uaifoot", "replay.json", "tracing.log"]
        );

        assert_eq!(entries[0].1, b"AUTOSAVE-RECENTE");
        assert_eq!(entries[1].1, br#"[{"action":"Advance"}]"#);
        let log_text = String::from_utf8_lossy(&entries[2].1);
        assert!(log_text.contains("INFO motor inicializado no teste"));
        assert!(log_text.contains("ERROR falha simulada"));

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn generates_zip_without_autosave_when_none_exists() -> Result<(), Box<dyn std::error::Error>> {
        let dir = temp_dir("no-autosave");
        fs::create_dir_all(&dir)?;

        let mut counter = 0;
        let result = write_bug_report_in_dir(
            &dir,
            &BugReportInputs {
                replay_json: Vec::new(),
                extra_logs: vec!["WARN erro antes do primeiro autosave".to_owned()],
            },
            &mut counter,
        )?;

        assert!(!result.included_autosave);
        assert!(result.included_replay);
        assert!(result.included_logs);

        let zip_bytes = fs::read(&result.path)?;
        let entries = parse_store_zip(&zip_bytes)?;
        let names: Vec<&str> = entries.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, vec!["replay.json", "tracing.log"]);
        assert_eq!(entries[0].1, b"[]");
        assert!(
            String::from_utf8_lossy(&entries[1].1).contains("WARN erro antes do primeiro autosave")
        );

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn rotating_log_reads_newest_daily_file() -> Result<(), Box<dyn std::error::Error>> {
        let dir = temp_dir("log-rotation");
        let logs_dir = dir.join(LOGS_DIR_NAME);
        fs::create_dir_all(&logs_dir)?;
        fs::write(logs_dir.join("uaifoot.2026-11-30.log"), b"log-antigo\n")?;
        fs::write(
            logs_dir.join("uaifoot.2026-12-02.log"),
            b"log-mais-recente\n",
        )?;

        let latest = read_latest_log_bytes(&dir);
        assert_eq!(latest, b"log-mais-recente\n");

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn bounded_tail_skips_partial_first_line_on_large_log() -> Result<(), Box<dyn std::error::Error>>
    {
        let dir = temp_dir("bounded-tail");
        fs::create_dir_all(&dir)?;
        let log_path = dir.join("uaifoot.2026-12-02.log");
        fs::write(&log_path, "primeira-linha-longa\nsegunda\nterceira\n")?;

        let tail = read_bounded_tail(&log_path, 20);
        assert_eq!(String::from_utf8(tail)?, "segunda\nterceira\n");

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
