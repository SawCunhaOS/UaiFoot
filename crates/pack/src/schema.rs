//! Entidades dos arquivos `.json` do pack.
//!
//! Os parametros de tipo permitem reusar o mesmo registro no fonte (referencias
//! e datas em texto, valores padrao) e depois da carga (IDs numericos).

use serde::{Deserialize, Serialize};
use uaifoot_core::Date;

/// Tecnico ou arbitro.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pessoa<N = String> {
    pub id: String,
    pub nome: String,
    /// Nacionalidade (selecao).
    pub pais: N,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Setor {
    #[serde(rename = "GOL")]
    Goleiro,
    #[serde(rename = "DEF")]
    Defesa,
    #[serde(rename = "MEI")]
    Meio,
    #[serde(rename = "ATA")]
    Ataque,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Jogador<N = String, D = String> {
    pub id: String,
    pub nome: String,
    pub pais: N,
    /// `AAAA-MM-DD` no fonte.
    pub nascimento: D,
    pub posicao: Setor,
}

/// Cores no formato `#rrggbb`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cores {
    pub primaria: String,
    pub secundaria: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Uniforme {
    pub camisa: String,
    pub calcao: String,
    pub meiao: String,
}

/// `clubes/<id>.json`, com o elenco e o tecnico.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clube<N = String, T = Pessoa, J = Jogador> {
    pub id: String,
    pub nome: String,
    pub pais: N,
    /// `id` do estadio.
    pub estadio: String,
    pub cores: Cores,
    pub uniformes: Vec<Uniforme>,
    pub tecnico: T,
    pub profissionais: Vec<J>,
    pub juniores: Vec<J>,
}

/// `estadios/<id>.json`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Estadio {
    pub id: String,
    pub nome: String,
    pub capacidade: u32,
}

/// `selecoes/<id>.json`: um pais e sua selecao.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selecao {
    pub id: String,
    pub nome: String,
    pub cores: Cores,
}

/// So aceita exatamente `AAAA-MM-DD` com uma data existente.
pub fn parse_date(text: &str) -> Option<Date> {
    let shape = text.len() == 10
        && text.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        });
    if !shape {
        return None;
    }
    let year = text.get(0..4)?.parse().ok()?;
    let month = text.get(5..7)?.parse().ok()?;
    let day = text.get(8..10)?.parse().ok()?;
    Date::new(year, month, day).ok()
}
