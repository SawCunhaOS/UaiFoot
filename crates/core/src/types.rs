//! Tipos de dominio inteiros: dinheiro, datas, slugs e opcoes do save.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{CompetitionId, CoreError, EventKind, EventPriority, NationId};

/// Dinheiro em centavos.
///
/// `checked_*` devolve `None` no estouro: use quando o chamador precisa saber
/// que a operacao nao cabe. `saturating_*` prende o resultado em
/// `i64::MIN..=i64::MAX`: use em acumuladores que nunca podem falhar.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Money(pub i64);

impl Money {
    pub const ZERO: Self = Self(0);

    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }

    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.0.checked_sub(other.0).map(Self)
    }

    pub fn checked_mul(self, factor: i64) -> Option<Self> {
        self.0.checked_mul(factor).map(Self)
    }

    pub fn saturating_add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }

    pub fn saturating_sub(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }

    pub fn saturating_mul(self, factor: i64) -> Self {
        Self(self.0.saturating_mul(factor))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Weekday {
    Segunda,
    Terca,
    Quarta,
    Quinta,
    Sexta,
    Sabado,
    Domingo,
}

/// Data do calendario gregoriano (proleptico), de 0001-01-01 a 9999-12-31,
/// guardada e serializada como dias desde 1970-01-01.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "i32", into = "i32")]
pub struct Date(i32);

const MIN_DAYS: i32 = days_from_civil(1, 1, 1);
const MAX_DAYS: i32 = days_from_civil(9999, 12, 31);

// Conversoes de Howard Hinnant (`days_from_civil` / `civil_from_days`): o ano
// comeca em marco, o que deixa o dia bissexto no fim.
const fn days_from_civil(year: i32, month: i32, day: i32) -> i32 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year.rem_euclid(400);
    let doy = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

const fn civil_from_days(days: i32) -> (i32, i32, i32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + if month <= 2 { 1 } else { 0 };
    (year, month, day)
}

impl Date {
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, CoreError> {
        let invalid = CoreError::InvalidDate { year, month, day };
        if !(1..=9999).contains(&year) {
            return Err(CoreError::DateOutOfRange);
        }
        if !(1..=12).contains(&month) {
            return Err(invalid);
        }
        let (m, d) = (i32::from(month), i32::from(day));
        let days = days_from_civil(year, m, d);
        // um dia inexistente (0, 31/04, 29/02 comum) volta como outra data
        if civil_from_days(days) != (year, m, d) {
            return Err(invalid);
        }
        Ok(Self(days))
    }

    /// Dias desde 1970-01-01 (negativo antes disso).
    pub fn days(self) -> i32 {
        self.0
    }

    pub fn year(self) -> i32 {
        civil_from_days(self.0).0
    }

    /// `(ano, mes, dia)` numa conta so; `year`, `month` e `day` refazem a
    /// conversao cada um.
    pub fn ymd(self) -> (i32, u8, u8) {
        let (y, m, d) = civil_from_days(self.0);
        (y, m.unsigned_abs() as u8, d.unsigned_abs() as u8)
    }

    /// 1..=12.
    pub fn month(self) -> u8 {
        civil_from_days(self.0).1.unsigned_abs() as u8
    }

    /// 1..=31.
    pub fn day(self) -> u8 {
        civil_from_days(self.0).2.unsigned_abs() as u8
    }

    pub fn weekday(self) -> Weekday {
        // 1970-01-01 foi uma quinta-feira
        match (self.0 + 3).rem_euclid(7) {
            0 => Weekday::Segunda,
            1 => Weekday::Terca,
            2 => Weekday::Quarta,
            3 => Weekday::Quinta,
            4 => Weekday::Sexta,
            5 => Weekday::Sabado,
            _ => Weekday::Domingo,
        }
    }

    /// Soma (ou subtrai) dias, sem sair da faixa valida.
    pub fn add_days(self, days: i32) -> Result<Self, CoreError> {
        let sum = self.0.checked_add(days).ok_or(CoreError::DateOutOfRange)?;
        Self::try_from(sum)
    }

    /// `self - earlier` em dias; negativo se `earlier` for posterior.
    pub fn days_since(self, earlier: Self) -> i32 {
        self.0 - earlier.0
    }
}

impl TryFrom<i32> for Date {
    type Error = CoreError;

    fn try_from(days: i32) -> Result<Self, CoreError> {
        if (MIN_DAYS..=MAX_DAYS).contains(&days) {
            Ok(Self(days))
        } else {
            Err(CoreError::DateOutOfRange)
        }
    }
}

impl From<Date> for i32 {
    fn from(date: Date) -> Self {
        date.0
    }
}

/// Identificador textual estavel de pack: `a-z`, `0-9` e `-`, nao vazio.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Slug(String);

impl Slug {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Slug {
    type Error = CoreError;

    fn try_from(text: String) -> Result<Self, CoreError> {
        let valid = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
        if !text.is_empty() && text.bytes().all(valid) {
            Ok(Self(text))
        } else {
            Err(CoreError::InvalidSlug(text))
        }
    }
}

impl From<Slug> for String {
    fn from(slug: Slug) -> Self {
        slug.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ModoJogo {
    Carreira,
    Livre,
}

/// FR-51: grupo de competicoes que o Novo jogo pode desligar.
// INVARIANTE: variante nova vai no fim (o serde grava a posicao).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum GrupoCompeticao {
    Estaduais,
    CopasRegionais,
    Continentais,
    Selecoes,
}

impl GrupoCompeticao {
    pub const ALL: [Self; 4] = [
        Self::Estaduais,
        Self::CopasRegionais,
        Self::Continentais,
        Self::Selecoes,
    ];
}

/// Story 18.1 e FR-51: o recorte do pack escolhido no Novo jogo. Vale a
/// carreira inteira.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Recorte {
    /// Paises com ligas simuladas (AD-19); vazio = todos os do pack.
    pub paises_ativos: Vec<NationId>,
    /// Grupos de competicoes desligados: nao geram jogos nem vagas.
    pub grupos_desligados: Vec<GrupoCompeticao>,
}

/// Opcoes definidas na criacao do save e imutaveis depois.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FixedSaveOptions {
    pub pack_id: String,
    pub seed: u64,
    pub modo: ModoJogo,
    pub selecao_alvo: Option<NationId>,
}

/// Opcoes do save que o usuario pode ajustar durante o jogo, so por
/// [`UserCommand::DefinirOpcao`](crate::UserCommand::DefinirOpcao).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SaveOptions {
    pub var_por_competicao: BTreeMap<CompetitionId, bool>,
    /// Nivel de caos, `0..=100`: amplia o fator do dia e o "jogo da vida".
    pub caos: u8,
    /// Tipos de evento que interrompem o avanco.
    pub interrupcoes: BTreeSet<EventKind>,
    /// Prioridade por tipo de evento; o que falta usa o padrao de quem emite.
    pub prioridades: BTreeMap<EventKind, EventPriority>,
    /// Frequencia do autosave, em dias de jogo.
    pub autosave_dias: u16,
}

impl Default for SaveOptions {
    /// Opcoes de um save novo: VAR conforme o pack, caos 50, nenhuma
    /// interrupcao, autosave semanal.
    fn default() -> Self {
        Self {
            var_por_competicao: BTreeMap::new(),
            caos: 50,
            interrupcoes: BTreeSet::new(),
            prioridades: BTreeMap::new(),
            autosave_dias: 7,
        }
    }
}

impl SaveOptions {
    /// A prioridade de um evento: a configurada para o tipo; senao `Interrompe`
    /// se o tipo esta em `interrupcoes`; senao o `padrao` de quem emitiu.
    pub fn prioridade(&self, kind: EventKind, padrao: EventPriority) -> EventPriority {
        match self.prioridades.get(&kind) {
            Some(&p) => p,
            None if self.interrupcoes.contains(&kind) => EventPriority::Interrompe,
            None => padrao,
        }
    }
}

/// Um pedido de mudanca de opcao do save.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum OpcaoAjustavel {
    VarCompeticao {
        comp: CompetitionId,
        ativo: bool,
    },
    /// `0..=100`.
    NivelCaos(u8),
    /// Substitui o conjunto inteiro; ordem e repeticoes nao contam.
    Interrupcoes(Vec<EventKind>),
    /// Sobrescreve a prioridade de um tipo de evento.
    Prioridade {
        tipo: EventKind,
        prioridade: EventPriority,
    },
    /// Maior que zero.
    AutosaveDias(u16),
    /// Mira uma opcao fixa: sempre recusado com
    /// [`CoreError::ImmutableOption`].
    Fixa(OpcaoFixa),
}

/// Os campos de [`FixedSaveOptions`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum OpcaoFixa {
    PackId,
    Seed,
    Modo,
    SelecaoAlvo,
}
