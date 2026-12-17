//! Entidades dos arquivos `.json` do pack.
//!
//! Os parametros de tipo permitem reusar o mesmo registro no fonte (referencias
//! e datas em texto, valores padrao) e depois da carga (IDs numericos).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uaifoot_core::Date;
pub use uaifoot_core::rules::{Familiarity, Position, TraitId};
pub use uaifoot_core::{
    Attributes, Confederation, Cores, GoalkeeperAttrs, MentalAttrs, PhysicalAttrs, Setor,
    TechnicalAttrs, Uniforme,
};

/// Um registro de `arbitros.json`, que e a lista deles.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Arbitro<N = String> {
    pub id: String,
    pub nome: String,
    /// Nacionalidade (selecao).
    pub pais: N,
    pub precisao: u8,
    pub rigor_cartoes: u8,
    pub condicionamento: u8,
}

/// Tecnico.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pessoa<N = String> {
    pub id: String,
    pub nome: String,
    /// Nacionalidade (selecao).
    pub pais: N,
    /// Atributo Tatica, `1..=20`.
    #[serde(default = "tatica_media")]
    pub tatica: u8,
}

fn tatica_media() -> u8 {
    10
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Jogador<N = String, D = String> {
    pub id: String,
    pub nome: String,
    pub pais: N,
    /// `AAAA-MM-DD` no fonte.
    pub nascimento: D,
    pub atributos: Attributes,
    pub potencial: u8,
    #[serde(default)]
    pub caracteristicas: Vec<TraitId>,
    pub posicoes: BTreeMap<Position, Familiarity>,
    #[serde(default)]
    pub estado: Estado,
}

/// Estado inicial de um jogador; o que faltar fica no padrao.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Estado {
    /// Ausente: sorteada pela seed na criacao do save.
    pub moral: Option<u8>,
    pub condicao: u8,
    pub forma: u8,
    /// Dias de lesao; 0 = apto.
    pub lesao: u16,
    /// Jogos de suspensao; 0 = liberado.
    pub suspensao: u8,
}

impl Default for Estado {
    fn default() -> Self {
        Self {
            moral: None,
            condicao: 100,
            forma: 50,
            lesao: 0,
            suspensao: 0,
        }
    }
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
    /// UF do clube.
    #[serde(default)]
    pub estado: Option<String>,
    #[serde(default)]
    pub regiao: Option<String>,
    /// `id`s dos clubes rivais: o jogo entre eles e classico (FR-44).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rivais: Vec<String>,
    /// K7: ano de fundacao; opcional, o pack antigo segue valido.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fundacao: Option<u16>,
    /// K7: titulos anteriores ao inicio do save; opcional.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub titulos: Vec<TitulosAnteriores>,
    /// Frente SD: clube real que so disputa as continentais, como os gerados
    /// pela `geracao` da selecao (entra em `World::clubes_estrangeiros`, fora
    /// das ligas e do mercado). O pack com recorte de paises (`brasfoot-bra`)
    /// traz os clubes da base nessas vagas. Opcional: o pack antigo segue
    /// valido.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub so_continental: bool,
}

/// K7: os anos em que o clube ganhou uma competicao antes do save.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TitulosAnteriores {
    /// `id` da competicao no pack ou, se ela nao existe nele, o nome.
    pub competicao: String,
    pub temporadas: Vec<u16>,
}

/// `estadios/<id>.json`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Estadio {
    pub id: String,
    pub nome: String,
    pub capacidade: u32,
    /// Story 12.3: altitude em metros; ausente = nível do mar.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub altitude_m: u16,
}

fn is_zero(v: &u16) -> bool {
    *v == 0
}

/// `selecoes/<id>.json`: um pais e sua selecao.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selecao {
    pub id: String,
    pub nome: String,
    pub cores: Cores,
    /// Geracao de atletas no exterior; ausente = a selecao nao gera atletas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geracao: Option<GeracaoSelecao>,
    /// Story 20.1: a confederacao do pais sem [`Self::geracao`] (packs
    /// importados); com as duas, vale a da geracao.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confederacao: Option<Confederation>,
}

/// Forca, confederacao e nomes ficticios para gerar atletas no exterior.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeracaoSelecao {
    /// `1..=100`.
    pub forca: u8,
    pub confederacao: Confederation,
    pub nomes: Vec<String>,
    pub sobrenomes: Vec<String>,
    /// Clubes que o `new_game` gera na nacao, so para as competicoes
    /// continentais: nao ha liga simulada fora das do pack.
    #[serde(default)]
    pub clubes: u16,
}

/// `calendario-<ano>.ron`: as partidas avulsas de um ano.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalendarioAno {
    pub amistosos: Vec<Amistoso>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Amistoso<C = String, D = String> {
    /// `AAAA-MM-DD` no fonte, dentro do ano do arquivo.
    pub data: D,
    /// `id` do clube.
    pub mandante: C,
    pub visitante: C,
    /// `id` do conjunto de regras cujas Leis a partida segue.
    pub regras: String,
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
