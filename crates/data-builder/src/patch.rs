//! `data-builder patch` (story 17.2): aplica patches sobre um `.uaipack` base e
//! gera um pack novo, deterministico e validado, mais o relatorio de cobertura.
//!
//! Um patch e uma pasta com:
//! - `patch.ron` ([`PatchManifest`]): a base aceita (`pack_id` e SHA-256 do
//!   `.uaipack`), remocoes, transferencias e quais clubes trazem elenco completo;
//! - `arquivos/`: arquivos que entram no pack no mesmo caminho. Um
//!   `clubes/<id>.json` de clube existente e mesclado campo a campo; o elenco so
//!   e trocado inteiro se o clube estiver em `elencos_completos`. Senao, os
//!   jogadores da fonte sao atualizados ou acrescentados e os demais ficam:
//!   uma fonte parcial nao conta como saida de atleta.
//!
//! O patch nunca toca em saves (FR-21): so le o pack base e grava um `.uaipack`
//! novo, diferente da base.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use uaifoot_pack::schema::Clube;

use crate::convert::completar_cotas;
use uaifoot_pack::{Files, MAX_UNPACKED_BYTES, PackManifest, archive, build};

/// `patch.ron`.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PatchManifest {
    /// `pack_id` da base aceita.
    pub base_pack_id: String,
    /// SHA-256 (hex) do `.uaipack` base.
    pub base_sha256: String,
    /// Novo `name` do manifesto; `None` = o da base.
    #[serde(default)]
    pub nome: Option<String>,
    /// Nova data do pack (`AAAA-MM-DD`); `None` = a da base.
    #[serde(default)]
    pub data: Option<String>,
    /// Caminhos removidos do pack.
    #[serde(default)]
    pub remover: Vec<String>,
    /// Jogadores levados de um clube a outro.
    #[serde(default)]
    pub transferencias: Vec<Transferencia>,
    /// Clubes cujo `clubes/<id>.json` do patch traz o elenco inteiro.
    #[serde(default)]
    pub elencos_completos: Vec<String>,
    /// Completa com atletas gerados o elenco que ficar abaixo das cotas do
    /// validador (como o `import-csv --completar-cotas`). Sem isso, uma saida
    /// que deixa o clube sem 3 goleiros recusa o patch inteiro. Fica no
    /// `patch.ron`, e nao na linha de comando, para o patch dar sempre o mesmo pack.
    #[serde(default)]
    pub completar_cotas: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Transferencia {
    pub jogador: String,
    pub para: String,
}

/// Relatorio de cobertura de um patch.
#[derive(Debug, Default, Serialize)]
pub struct PatchReport {
    pub patch: String,
    pub base: PackRef,
    pub resultado: PackRef,
    pub contagens: BTreeMap<&'static str, usize>,
    /// Itens do patch que nao entraram, com o motivo.
    pub excluidos: Vec<Item>,
    /// Valores mantidos ou assumidos por falta de fonte.
    pub padroes: Vec<Item>,
    pub limitacoes: Vec<String>,
    /// Origem de cada campo alterado.
    pub origem: Vec<Origem>,
}

#[derive(Debug, Default, Serialize)]
pub struct PackRef {
    pub pack_id: String,
    pub sha256: String,
}

#[derive(Debug, Serialize)]
pub struct Item {
    pub item: String,
    pub motivo: String,
}

#[derive(Debug, Serialize)]
pub struct Origem {
    pub arquivo: String,
    pub campo: String,
    pub origem: String,
}

const PROFISSIONAIS: &str = "profissionais";
const JUNIORES: &str = "juniores";

/// Aplica os patches em cadeia: cada um confere a base contra a saida do
/// anterior. Devolve os bytes do ultimo pack e um relatorio por patch.
pub fn apply_chain(base: &[u8], patches: &[PathBuf]) -> Result<(Vec<u8>, Vec<PatchReport>)> {
    let mut atual = base.to_vec();
    let mut reports = Vec::new();
    for dir in patches {
        let (bytes, report) =
            apply(&atual, dir).with_context(|| format!("patch {}", dir.display()))?;
        atual = bytes;
        reports.push(report);
    }
    Ok((atual, reports))
}

/// Aplica um patch (pasta) sobre os bytes de um `.uaipack`.
pub fn apply(base: &[u8], dir: &Path) -> Result<(Vec<u8>, PatchReport)> {
    let raw = fs::read_to_string(dir.join("patch.ron"))
        .with_context(|| format!("lendo {}/patch.ron", dir.display()))?;
    let pm: PatchManifest = ron::from_str(&raw).context("patch.ron invalido")?;
    let overlay = read_tree(&dir.join("arquivos"))?;
    let nome = dir
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    apply_files(base, &pm, &overlay, &nome)
}

/// O nucleo do patch, sem disco.
pub fn apply_files(
    base: &[u8],
    pm: &PatchManifest,
    overlay: &Files,
    nome: &str,
) -> Result<(Vec<u8>, PatchReport)> {
    let mut files = archive::read(base, MAX_UNPACKED_BYTES).context("lendo o pack base")?;
    let manifest = PackManifest::read(&files).context("manifesto da base")?;
    let sha = sha256_hex(base);
    ensure!(
        manifest.pack_id == pm.base_pack_id && sha.eq_ignore_ascii_case(&pm.base_sha256),
        "base recusada: o patch aceita pack_id {} com SHA-256 {}, mas a base e {} com SHA-256 {sha}",
        pm.base_pack_id,
        pm.base_sha256,
        manifest.pack_id
    );
    let mut r = PatchReport {
        patch: nome.to_owned(),
        base: PackRef {
            pack_id: manifest.pack_id.clone(),
            sha256: sha,
        },
        limitacoes: vec!["saves existentes nao sao alterados (FR-21)".to_owned()],
        ..PatchReport::default()
    };
    let origem = |caminho: &str| format!("{nome}/arquivos/{caminho}");
    let completos: BTreeSet<&str> = pm.elencos_completos.iter().map(String::as_str).collect();

    for path in &pm.remover {
        ensure!(path != "manifest.ron", "o manifesto nao pode ser removido");
        if files.remove(path).is_some() {
            count(&mut r, "arquivos_removidos");
            r.origem.push(Origem {
                arquivo: path.clone(),
                campo: "*".to_owned(),
                origem: format!("{nome}/patch.ron#remover"),
            });
        } else {
            r.excluidos.push(Item {
                item: path.clone(),
                motivo: "remocao de arquivo que nao existe na base".to_owned(),
            });
        }
    }

    for (path, bytes) in overlay {
        ensure!(
            path != "manifest.ron",
            "o manifesto vem do pack; use nome/data no patch.ron"
        );
        archive::check_path(path).with_context(|| format!("caminho {path}"))?;
        let club = path
            .strip_prefix("clubes/")
            .and_then(|p| p.strip_suffix(".json"));
        match (club, files.get(path).cloned()) {
            (Some(id), Some(antes)) => {
                let novo = merge_club(
                    &antes,
                    bytes,
                    completos.contains(id),
                    &mut files,
                    path,
                    &origem(path),
                    &mut r,
                )?;
                files.insert(path.clone(), novo);
                count(&mut r, "clubes_alterados");
            }
            (_, antes) => {
                if club.is_some() && !completos.contains(club.unwrap_or_default()) {
                    r.padroes.push(Item {
                        item: path.clone(),
                        motivo: "clube novo: o elenco da fonte e tomado como completo".to_owned(),
                    });
                }
                count(
                    &mut r,
                    if antes.is_some() {
                        "arquivos_substituidos"
                    } else {
                        "arquivos_novos"
                    },
                );
                r.origem.push(Origem {
                    arquivo: path.clone(),
                    campo: "*".to_owned(),
                    origem: origem(path),
                });
                files.insert(path.clone(), bytes.clone());
            }
        }
    }

    for (i, t) in pm.transferencias.iter().enumerate() {
        let fonte = format!("{nome}/patch.ron#transferencias[{i}]");
        match transfer(&mut files, &t.jogador, &t.para)? {
            Ok(de) => {
                count(&mut r, "transferencias");
                r.origem.push(Origem {
                    arquivo: format!("clubes/{}.json", t.para),
                    campo: format!("{PROFISSIONAIS}[{}]", t.jogador),
                    origem: format!("{fonte} (de {de})"),
                });
            }
            Err(motivo) => r.excluidos.push(Item {
                item: format!("transferencia de {} para {}", t.jogador, t.para),
                motivo,
            }),
        }
    }

    if pm.completar_cotas {
        completar(&mut files, &manifest, &mut r)?;
    }

    let mut novo_manifesto = manifest.clone();
    if let Some(n) = &pm.nome {
        novo_manifesto.name.clone_from(n);
    }
    if let Some(d) = &pm.data {
        novo_manifesto.date.clone_from(d);
    }
    novo_manifesto.pack_id = String::new();
    files.insert("manifest.ron".to_owned(), novo_manifesto.to_bytes()?);
    let (bytes, pack) = build(&files).with_context(|| {
        if pm.completar_cotas {
            "validando o pack resultante".to_owned()
        } else {
            "validando o pack resultante (elenco abaixo das cotas? \
             use `completar_cotas: true` no patch.ron)"
                .to_owned()
        }
    })?;
    ensure!(
        pack.manifest.pack_id != manifest.pack_id,
        "o patch nao altera nada na base"
    );
    r.resultado = PackRef {
        pack_id: pack.manifest.pack_id.clone(),
        sha256: sha256_hex(&bytes),
    };
    Ok((bytes, r))
}

/// Fecha as cotas de cada clube com atletas gerados, nascidos pelo ano do pack.
fn completar(files: &mut Files, manifest: &PackManifest, r: &mut PatchReport) -> Result<()> {
    let ano: u16 = manifest
        .date
        .get(..4)
        .and_then(|a| a.parse().ok())
        .unwrap_or(2026);
    for (path, bytes) in files.iter_mut() {
        if !path.starts_with("clubes/") {
            continue;
        }
        let mut clube: Clube = serde_json::from_slice(bytes)?;
        let gerados = completar_cotas(&mut clube, ano);
        if gerados > 0 {
            *bytes = serde_json::to_vec(&clube)?;
            *r.contagens.entry("jogadores_gerados").or_default() += gerados;
            r.padroes.push(Item {
                item: path.clone(),
                motivo: format!("{gerados} atleta(s) gerado(s) para fechar as cotas do elenco"),
            });
        }
    }
    Ok(())
}

fn count(r: &mut PatchReport, key: &'static str) {
    *r.contagens.entry(key).or_default() += 1;
}

fn as_object(v: Value, what: &str) -> Result<Map<String, Value>> {
    match v {
        Value::Object(m) => Ok(m),
        _ => bail!("{what} nao e um objeto JSON"),
    }
}

/// Mescla o `clubes/<id>.json` do patch no da base. Com elenco completo as
/// listas sao trocadas; sem, cada jogador da fonte e atualizado ou acrescentado
/// e os outros ficam. Jogador que chega de outro clube sai de la.
fn merge_club(
    antes: &[u8],
    fonte: &[u8],
    completo: bool,
    files: &mut Files,
    path: &str,
    origem: &str,
    r: &mut PatchReport,
) -> Result<Vec<u8>> {
    let mut club = as_object(serde_json::from_slice(antes)?, path)?;
    let patch = as_object(
        serde_json::from_slice(fonte).with_context(|| format!("{origem}: JSON invalido"))?,
        origem,
    )?;
    let id = club
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let mut chegam = BTreeSet::new();
    for (campo, valor) in patch {
        let lista = campo == PROFISSIONAIS || campo == JUNIORES;
        if lista && !completo {
            let Value::Array(novos) = valor else {
                bail!("{origem}: {campo} nao e lista");
            };
            let atual = club
                .entry(campo.clone())
                .or_insert_with(|| Value::Array(Vec::new()));
            let Value::Array(atual) = atual else {
                bail!("{path}: {campo} nao e lista");
            };
            let sem_fonte = atual.len();
            let mut tocados = 0;
            for jogador in novos {
                let jogador = as_object(jogador, &format!("{origem}: jogador"))?;
                let Some(jid) = jogador.get("id").and_then(Value::as_str).map(str::to_owned) else {
                    bail!("{origem}: jogador sem id");
                };
                if let Some(Value::Object(existente)) = atual
                    .iter_mut()
                    .find(|j| j.get("id").and_then(Value::as_str) == Some(jid.as_str()))
                {
                    existente.extend(jogador);
                    tocados += 1;
                    count(r, "jogadores_atualizados");
                } else {
                    atual.push(Value::Object(jogador));
                    count(r, "jogadores_novos");
                }
                r.origem.push(Origem {
                    arquivo: path.to_owned(),
                    campo: format!("{campo}[{jid}]"),
                    origem: origem.to_owned(),
                });
                chegam.insert(jid);
            }
            let mantidos = sem_fonte - tocados;
            if mantidos > 0 {
                r.padroes.push(Item {
                    item: format!("{path}#{campo}"),
                    motivo: format!(
                        "fonte parcial: {mantidos} jogador(es) sem fonte mantidos no elenco anterior"
                    ),
                });
            }
        } else {
            if lista {
                let ids = |v: Option<&Value>| -> BTreeSet<String> {
                    v.and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(|j| j.get("id").and_then(Value::as_str).map(str::to_owned))
                        .collect()
                };
                let novos = ids(Some(&valor));
                // a fonte completa tira do pack quem nao veio nela: o relatorio
                // precisa dizer quem saiu (achado da frente S7)
                let sairam: Vec<String> =
                    ids(club.get(&campo)).difference(&novos).cloned().collect();
                if !sairam.is_empty() {
                    *r.contagens.entry("jogadores_removidos").or_default() += sairam.len();
                    r.padroes.push(Item {
                        item: format!("{path}#{campo}"),
                        motivo: format!(
                            "fonte completa: {} jogador(es) fora da fonte sairam do pack: {}",
                            sairam.len(),
                            sairam.join(", ")
                        ),
                    });
                }
                chegam.extend(novos);
            }
            r.origem.push(Origem {
                arquivo: path.to_owned(),
                campo: campo.clone(),
                origem: origem.to_owned(),
            });
            club.insert(campo, valor);
        }
    }
    // quem chegou sai do clube de origem
    for (outro_path, bytes) in files.iter_mut() {
        if outro_path == path || !outro_path.starts_with("clubes/") {
            continue;
        }
        let mut outro: Clube = serde_json::from_slice(bytes)?;
        let antes = outro.profissionais.len() + outro.juniores.len();
        outro.profissionais.retain(|j| !chegam.contains(&j.id));
        outro.juniores.retain(|j| !chegam.contains(&j.id));
        if outro.profissionais.len() + outro.juniores.len() != antes {
            *bytes = serde_json::to_vec(&outro)?;
            r.origem.push(Origem {
                arquivo: outro_path.clone(),
                campo: PROFISSIONAIS.to_owned(),
                origem: format!("{origem} (saida para {id})"),
            });
        }
    }
    // canonico: pelo tipo do schema, que tambem confere o formato
    let clube: Clube = serde_json::from_value(Value::Object(club))
        .with_context(|| format!("{origem}: clube resultante invalido"))?;
    Ok(serde_json::to_vec(&clube)?)
}

/// Move `jogador` para o clube `para`; `Err` = motivo da exclusao.
fn transfer(files: &mut Files, jogador: &str, para: &str) -> Result<Result<String, String>> {
    let destino = format!("clubes/{para}.json");
    if !files.contains_key(&destino) {
        return Ok(Err(format!("clube {para} nao existe")));
    }
    let mut achado = None;
    for (path, bytes) in files.iter_mut() {
        if !path.starts_with("clubes/") || *path == destino {
            continue;
        }
        let mut clube: Clube = serde_json::from_slice(bytes)?;
        // o junior transferido sobe ao profissional, como no `import-csv`
        let lista = if clube.profissionais.iter().any(|j| j.id == jogador) {
            &mut clube.profissionais
        } else {
            &mut clube.juniores
        };
        if let Some(i) = lista.iter().position(|j| j.id == jogador) {
            achado = Some((lista.remove(i), clube.id.clone()));
            *bytes = serde_json::to_vec(&clube)?;
            break;
        }
    }
    let Some((j, de)) = achado else {
        return Ok(Err(format!("jogador {jogador} nao esta em outro clube")));
    };
    let bytes = files.get_mut(&destino).context("destino sumiu")?;
    let mut clube: Clube = serde_json::from_slice(bytes)?;
    clube.profissionais.push(j);
    *bytes = serde_json::to_vec(&clube)?;
    Ok(Ok(de))
}

/// Arquivos de uma pasta, com caminho relativo em `/`; vazio se nao existe.
pub fn read_tree(root: &Path) -> Result<Files> {
    let mut files = Files::new();
    if !root.is_dir() {
        return Ok(files);
    }
    let mut pilha = vec![root.to_path_buf()];
    while let Some(dir) = pilha.pop() {
        for entry in fs::read_dir(&dir).with_context(|| format!("lendo {}", dir.display()))? {
            let path = entry?.path();
            if path.is_dir() {
                pilha.push(path);
            } else {
                let rel = path
                    .strip_prefix(root)?
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("/");
                files.insert(rel, fs::read(&path)?);
            }
        }
    }
    Ok(files)
}

/// SHA-256 (FIPS 180-4) em hex. Implementado aqui para nao trazer um crate
/// externo so por isso.
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a_2f98,
        0x7137_4491,
        0xb5c0_fbcf,
        0xe9b5_dba5,
        0x3956_c25b,
        0x59f1_11f1,
        0x923f_82a4,
        0xab1c_5ed5,
        0xd807_aa98,
        0x1283_5b01,
        0x2431_85be,
        0x550c_7dc3,
        0x72be_5d74,
        0x80de_b1fe,
        0x9bdc_06a7,
        0xc19b_f174,
        0xe49b_69c1,
        0xefbe_4786,
        0x0fc1_9dc6,
        0x240c_a1cc,
        0x2de9_2c6f,
        0x4a74_84aa,
        0x5cb0_a9dc,
        0x76f9_88da,
        0x983e_5152,
        0xa831_c66d,
        0xb003_27c8,
        0xbf59_7fc7,
        0xc6e0_0bf3,
        0xd5a7_9147,
        0x06ca_6351,
        0x1429_2967,
        0x27b7_0a85,
        0x2e1b_2138,
        0x4d2c_6dfc,
        0x5338_0d13,
        0x650a_7354,
        0x766a_0abb,
        0x81c2_c92e,
        0x9272_2c85,
        0xa2bf_e8a1,
        0xa81a_664b,
        0xc24b_8b70,
        0xc76c_51a3,
        0xd192_e819,
        0xd699_0624,
        0xf40e_3585,
        0x106a_a070,
        0x19a4_c116,
        0x1e37_6c08,
        0x2748_774c,
        0x34b0_bcb5,
        0x391c_0cb3,
        0x4ed8_aa4a,
        0x5b9c_ca4f,
        0x682e_6ff3,
        0x748f_82ee,
        0x78a5_636f,
        0x84c8_7814,
        0x8cc7_0208,
        0x90be_fffa,
        0xa450_6ceb,
        0xbef9_a3f7,
        0xc671_78f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for block in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, word) in block.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*word);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::sha256_hex;

    #[test]
    fn sha256_vetores_do_nist() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }
}
