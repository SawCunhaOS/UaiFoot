//! `export-csv` e `import-csv` (story 17.2): clubes, jogadores e transferencias
//! em planilha, e de volta a um `.uaipack` validado.
//!
//! A pasta exportada tem `pack/` (o pack desempacotado, base do reempacote),
//! `clubes.csv`, `jogadores.csv` (uma linha por atleta, com `clube` e `elenco`)
//! e `transferencias.csv` (`jogador,para`). Na volta, o `jogadores.csv` e a
//! fonte completa dos elencos: linha apagada e atleta que sai. Clube fora do
//! `clubes.csv` fica como estava. Campos que nao sao escalares (`posicoes`,
//! `caracteristicas`, `uniformes`) vao como JSON na celula. Com
//! `--completar-cotas`, o elenco abaixo das cotas e completado com atletas
//! gerados em vez de recusado.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value};
use uaifoot_pack::schema::Clube;
use uaifoot_pack::{Files, MAX_UNPACKED_BYTES, Pack, PackManifest, archive, build};

use crate::convert::{completar_cotas, write_files_dir};
use crate::patch::read_tree;

const ELENCOS: [(&str, &str); 2] = [("profissionais", "profissional"), ("juniores", "junior")];

/// Folhas escalares de `v` em `prefixo.campo`; objetos de `posicoes` e listas
/// viram JSON na celula.
fn flatten(v: &Map<String, Value>, prefixo: &str, out: &mut Vec<(String, String)>) {
    for (k, valor) in v {
        let chave = format!("{prefixo}{k}");
        match valor {
            Value::Object(m) if k != "posicoes" => flatten(m, &format!("{chave}."), out),
            Value::String(s) => out.push((chave, s.clone())),
            Value::Null => out.push((chave, String::new())),
            outro => out.push((chave, outro.to_string())),
        }
    }
}

fn cell(s: &str) -> String {
    if s.contains([',', ';', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_owned()
    }
}

/// Grava a tabela com as colunas `fixas` primeiro e o resto em ordem.
fn write_table(path: &Path, fixas: &[&str], linhas: &[Vec<(String, String)>]) -> Result<()> {
    let mut colunas: Vec<String> = fixas.iter().map(|&c| c.to_owned()).collect();
    let resto: BTreeSet<&String> = linhas
        .iter()
        .flatten()
        .map(|(k, _)| k)
        .filter(|k| !fixas.contains(&k.as_str()))
        .collect();
    colunas.extend(resto.into_iter().cloned());
    let mut out = colunas
        .iter()
        .map(|c| cell(c))
        .collect::<Vec<_>>()
        .join(",");
    out.push('\n');
    for linha in linhas {
        let valores: BTreeMap<&str, &str> = linha
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        let campos: Vec<String> = colunas
            .iter()
            .map(|c| cell(valores.get(c.as_str()).copied().unwrap_or_default()))
            .collect();
        out.push_str(&campos.join(","));
        out.push('\n');
    }
    fs::write(path, out).with_context(|| format!("gravando {}", path.display()))
}

/// Le um CSV (RFC 4180); `;` como separador se o cabecalho o usar (Excel em
/// portugues). Devolve as linhas como `coluna -> valor`.
fn read_table(path: &Path) -> Result<Vec<BTreeMap<String, String>>> {
    let texto = fs::read_to_string(path).with_context(|| format!("lendo {}", path.display()))?;
    let texto = texto.trim_start_matches('\u{feff}');
    let cabecalho = texto.lines().next().unwrap_or_default();
    let sep = if cabecalho.contains(';') && !cabecalho.contains(',') {
        ';'
    } else {
        ','
    };
    let mut linhas: Vec<Vec<String>> = Vec::new();
    let (mut linha, mut campo, mut aspas) = (Vec::new(), String::new(), false);
    let mut chars = texto.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if aspas && chars.peek() == Some(&'"') => {
                chars.next();
                campo.push('"');
            }
            '"' => aspas = !aspas,
            c if c == sep && !aspas => linha.push(std::mem::take(&mut campo)),
            '\r' if !aspas => {}
            '\n' if !aspas => {
                linha.push(std::mem::take(&mut campo));
                linhas.push(std::mem::take(&mut linha));
            }
            c => campo.push(c),
        }
    }
    if !campo.is_empty() || !linha.is_empty() {
        linha.push(campo);
        linhas.push(linha);
    }
    let mut it = linhas.into_iter();
    let colunas = it.next().unwrap_or_default();
    Ok(it
        .filter(|l| l.iter().any(|c| !c.is_empty()))
        .map(|l| colunas.iter().cloned().zip(l).collect())
        .collect())
}

/// `data-builder export-csv <pack> <dir>`.
pub fn export(pack: &Path, dir: &Path) -> Result<()> {
    let bytes = fs::read(pack).with_context(|| format!("lendo {}", pack.display()))?;
    let files = archive::read(&bytes, MAX_UNPACKED_BYTES)?;
    ensure!(
        !dir.join("pack").exists(),
        "{} ja tem um pack/: use uma pasta nova",
        dir.display()
    );
    write_files_dir(&dir.join("pack"), &files)?;
    let (mut clubes, mut jogadores) = (Vec::new(), Vec::new());
    for (path, raw) in &files {
        if !path.starts_with("clubes/") {
            continue;
        }
        let Value::Object(mut clube) = serde_json::from_slice(raw)? else {
            bail!("{path} nao e objeto");
        };
        let id = clube
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        for (campo, elenco) in ELENCOS {
            for j in clube
                .remove(campo)
                .and_then(|v| v.as_array().cloned())
                .unwrap_or_default()
            {
                let Value::Object(j) = j else { continue };
                let mut linha = vec![
                    ("clube".to_owned(), id.clone()),
                    ("elenco".to_owned(), elenco.to_owned()),
                ];
                flatten(&j, "", &mut linha);
                jogadores.push(linha);
            }
        }
        let mut linha = Vec::new();
        flatten(&clube, "", &mut linha);
        clubes.push(linha);
    }
    write_table(&dir.join("clubes.csv"), &["id", "nome"], &clubes)?;
    write_table(
        &dir.join("jogadores.csv"),
        &["clube", "elenco", "id", "nome"],
        &jogadores,
    )?;
    write_table(&dir.join("transferencias.csv"), &["jogador", "para"], &[])?;
    Ok(())
}

/// Escreve `texto` em `obj` no caminho `a.b.c`, no tipo do valor anterior (ou
/// inferido, se nao havia).
fn set_path(obj: &mut Map<String, Value>, path: &str, texto: &str) -> Result<()> {
    let (cabeca, resto) = match path.split_once('.') {
        Some((c, r)) => (c, Some(r)),
        None => (path, None),
    };
    if let Some(resto) = resto {
        let filho = obj
            .entry(cabeca.to_owned())
            .or_insert_with(|| Value::Object(Map::new()));
        let Value::Object(filho) = filho else {
            bail!("{cabeca} nao e objeto");
        };
        return set_path(filho, resto, texto);
    }
    let novo = match obj.get(cabeca) {
        // celula vazia de campo que o registro nao tem (a coluna veio de outro
        // clube, como `rivais`): fica ausente, e o `serde(default)` vale
        None if texto.is_empty() => return Ok(()),
        Some(Value::String(_)) => Value::String(texto.to_owned()),
        _ if texto.is_empty() => Value::Null,
        Some(Value::Number(_)) => serde_json::from_str(texto)
            .with_context(|| format!("{path}: {texto:?} nao e numero"))?,
        _ => serde_json::from_str(texto).unwrap_or_else(|_| Value::String(texto.to_owned())),
    };
    obj.insert(cabeca.to_owned(), novo);
    Ok(())
}

fn apply_row(
    base: &mut Map<String, Value>,
    row: &BTreeMap<String, String>,
    pular: &[&str],
) -> Result<()> {
    for (coluna, valor) in row {
        if !pular.contains(&coluna.as_str()) {
            set_path(base, coluna, valor).with_context(|| format!("coluna {coluna}"))?;
        }
    }
    Ok(())
}

/// `data-builder import-csv <dir> <saida.uaipack> [--completar-cotas]`: devolve
/// o pack validado e quantos atletas foram gerados para fechar as cotas.
pub fn import(dir: &Path, output: &Path, completar: bool) -> Result<(Pack, usize)> {
    let mut files: Files = read_tree(&dir.join("pack"))?;
    ensure!(!files.is_empty(), "{}/pack esta vazio", dir.display());
    // os gerados nascem pela data do pack
    let ano: u16 = PackManifest::read(&files)?
        .date
        .get(..4)
        .and_then(|a| a.parse().ok())
        .context("manifest.ron sem data AAAA-MM-DD")?;
    let mut gerados = 0;
    let mut clubes: BTreeMap<String, Map<String, Value>> = BTreeMap::new();
    let mut jogadores: BTreeMap<String, Map<String, Value>> = BTreeMap::new();
    for (path, raw) in &files {
        let Some(id) = path
            .strip_prefix("clubes/")
            .and_then(|p| p.strip_suffix(".json"))
        else {
            continue;
        };
        let Value::Object(mut c) = serde_json::from_slice(raw)? else {
            bail!("{path} nao e objeto");
        };
        for (campo, _) in ELENCOS {
            for j in c
                .insert(campo.to_owned(), Value::Array(Vec::new()))
                .and_then(|v| v.as_array().cloned())
                .unwrap_or_default()
            {
                if let Value::Object(j) = j
                    && let Some(jid) = j.get("id").and_then(Value::as_str)
                {
                    jogadores.insert(jid.to_owned(), j.clone());
                }
            }
        }
        clubes.insert(id.to_owned(), c);
    }
    for (n, row) in read_table(&dir.join("clubes.csv"))?.iter().enumerate() {
        let id = row
            .get("id")
            .filter(|s| !s.is_empty())
            .with_context(|| format!("clubes.csv linha {}: sem id", n + 2))?;
        let c = clubes.entry(id.clone()).or_default();
        apply_row(c, row, &[]).with_context(|| format!("clubes.csv linha {}", n + 2))?;
    }
    let mut vistos = BTreeSet::new();
    for (n, row) in read_table(&dir.join("jogadores.csv"))?.iter().enumerate() {
        let linha = n + 2;
        let campo = |k: &str| row.get(k).map(String::as_str).unwrap_or_default();
        let (clube, id) = (campo("clube"), campo("id"));
        ensure!(!id.is_empty(), "jogadores.csv linha {linha}: sem id");
        ensure!(
            vistos.insert(id.to_owned()),
            "jogadores.csv linha {linha}: {id} repetido"
        );
        let elenco = match campo("elenco") {
            "junior" => "juniores",
            "profissional" | "" => "profissionais",
            outro => {
                bail!("jogadores.csv linha {linha}: elenco {outro:?} (use profissional ou junior)")
            }
        };
        let mut j = jogadores.get(id).cloned().unwrap_or_default();
        apply_row(&mut j, row, &["clube", "elenco"])
            .with_context(|| format!("jogadores.csv linha {linha}"))?;
        let c = clubes
            .get_mut(clube)
            .with_context(|| format!("jogadores.csv linha {linha}: clube {clube:?} nao existe"))?;
        if let Some(Value::Array(lista)) = c.get_mut(elenco) {
            lista.push(Value::Object(j));
        }
    }
    for (n, row) in read_table(&dir.join("transferencias.csv"))?
        .iter()
        .enumerate()
    {
        let campo = |k: &str| row.get(k).map(String::as_str).unwrap_or_default();
        let (jid, para) = (campo("jogador"), campo("para"));
        let mut achado = None;
        for c in clubes.values_mut() {
            for (campo, _) in ELENCOS {
                if let Some(Value::Array(lista)) = c.get_mut(campo)
                    && let Some(i) = lista
                        .iter()
                        .position(|j| j.get("id").and_then(Value::as_str) == Some(jid))
                {
                    achado = Some(lista.remove(i));
                }
            }
        }
        let j = achado
            .with_context(|| format!("transferencias.csv linha {}: {jid} nao existe", n + 2))?;
        let destino = clubes.get_mut(para).with_context(|| {
            format!(
                "transferencias.csv linha {}: clube {para:?} nao existe",
                n + 2
            )
        })?;
        if let Some(Value::Array(lista)) = destino.get_mut("profissionais") {
            lista.push(j);
        }
    }
    for (id, c) in clubes {
        let mut clube: Clube = serde_json::from_value(Value::Object(c))
            .with_context(|| format!("clube {id} invalido"))?;
        if completar {
            gerados += completar_cotas(&mut clube, ano);
        }
        files.insert(format!("clubes/{id}.json"), serde_json::to_vec(&clube)?);
    }
    let (bytes, pack) = build(&files).context("validando o pack")?;
    fs::write(output, bytes).with_context(|| format!("gravando {}", output.display()))?;
    Ok((pack, gerados))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_com_aspas_e_ponto_e_virgula() {
        let dir = std::env::temp_dir().join(format!("uaifoot-csv-{}", std::process::id()));
        fs::create_dir_all(&dir).ok();
        let path = dir.join("t.csv");
        let linhas = vec![vec![
            ("a".to_owned(), "x, \"y\"".to_owned()),
            ("b".to_owned(), "1".to_owned()),
        ]];
        assert!(write_table(&path, &["a"], &linhas).is_ok());
        let lido = read_table(&path).unwrap_or_default();
        assert_eq!(lido[0]["a"], "x, \"y\"");
        assert!(fs::write(&path, "a;b\n1;\"2;3\"\n").is_ok());
        let lido = read_table(&path).unwrap_or_default();
        assert_eq!(lido[0]["b"], "2;3");
        fs::remove_dir_all(&dir).ok();
    }
}
