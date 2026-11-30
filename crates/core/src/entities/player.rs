use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uaifoot_rules::{Attribute, Familiarity, PlayerRulesDef, Position, TraitId};

use crate::{Date, NameId, NationId, Slug};

/// Setor de campo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Setor {
    Goleiro,
    Defesa,
    Meio,
    Ataque,
}

impl Setor {
    /// Setor da primeira posicao [`Familiarity::Natural`] na ordem de
    /// [`Position`]; `None` sem posicao natural.
    pub fn natural(posicoes: &BTreeMap<Position, Familiarity>) -> Option<Self> {
        let (&posicao, _) = posicoes.iter().find(|&(_, &f)| f == Familiarity::Natural)?;
        Some(match posicao {
            Position::Gol => Self::Goleiro,
            Position::Zag | Position::Ld | Position::Le | Position::Ala => Self::Defesa,
            Position::Vol | Position::Mc | Position::Mei => Self::Meio,
            Position::Pd | Position::Pe | Position::Sa | Position::Ca => Self::Ataque,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechnicalAttrs {
    pub finalizacao: u8,
    pub passe: u8,
    pub drible: u8,
    pub cruzamento: u8,
    pub desarme: u8,
    pub cabeceio: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhysicalAttrs {
    pub velocidade: u8,
    pub resistencia: u8,
    pub forca: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MentalAttrs {
    pub posicionamento: u8,
    pub decisao: u8,
    pub lideranca: u8,
    pub temperamento: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoalkeeperAttrs {
    pub reflexo: u8,
    pub posicionamento: u8,
    pub saida_do_gol: u8,
}

/// Os atributos base, cada um em `1..=99`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attributes {
    pub tecnicos: TechnicalAttrs,
    pub fisicos: PhysicalAttrs,
    pub mentais: MentalAttrs,
    pub goleiro: GoalkeeperAttrs,
}

impl Attributes {
    pub fn get(&self, atributo: Attribute) -> u8 {
        match atributo {
            Attribute::Finalizacao => self.tecnicos.finalizacao,
            Attribute::Passe => self.tecnicos.passe,
            Attribute::Drible => self.tecnicos.drible,
            Attribute::Cruzamento => self.tecnicos.cruzamento,
            Attribute::Desarme => self.tecnicos.desarme,
            Attribute::Cabeceio => self.tecnicos.cabeceio,
            Attribute::Velocidade => self.fisicos.velocidade,
            Attribute::Resistencia => self.fisicos.resistencia,
            Attribute::Forca => self.fisicos.forca,
            Attribute::Posicionamento => self.mentais.posicionamento,
            Attribute::Decisao => self.mentais.decisao,
            Attribute::Lideranca => self.mentais.lideranca,
            Attribute::Temperamento => self.mentais.temperamento,
            Attribute::Reflexo => self.goleiro.reflexo,
            Attribute::PosicionamentoGoleiro => self.goleiro.posicionamento,
            Attribute::SaidaDoGol => self.goleiro.saida_do_gol,
        }
    }
}

/// O estado dinamico do atleta.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PlayerState {
    /// 1..=99; sem valor no pack, o inicial vem da seed.
    pub moral: u8,
    /// 0..=100.
    pub condicao: u8,
    /// 1..=99.
    pub forma: u8,
    /// Dias que faltam para a lesao sarar; 0 = apto.
    pub lesao: u16,
    /// Jogos que faltam cumprir; 0 = liberado.
    pub suspensao: u8,
    /// Amarelos acumulados desde a ultima suspensao por amarelos.
    // ponytail: um acumulado so; separar por competicao quando elas existirem
    pub amarelos: u8,
    /// Primeiro dia em que a lesao vale; `None` = ja valia na criacao.
    pub lesao_desde: Option<Date>,
    /// Idem, para a suspensao.
    pub suspensao_desde: Option<Date>,
    /// Flag de craque do jogo para o dobro do bicho (sem movimentar caixa no `0.1`).
    pub craque_bicho_dobrado: bool,
}

/// Limite de entradas guardadas no historico recente de notas do atleta.
pub const MAX_HISTORICO_NOTAS: usize = 10;

/// Acumulador de notas da temporada e historico recente (em meias estrelas:
/// `1..=20` = `0,5..=10,0`; `None` = `"s/n"`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct SeasonRatingStats {
    /// Jogos avaliados na temporada (exclui `"s/n"`).
    pub jogos_avaliados: u16,
    /// Soma das meias estrelas dos jogos avaliados na temporada.
    pub soma_meias_estrelas: u32,
    /// Ultimas notas recebidas (mais recente no fim), limitadas a [`MAX_HISTORICO_NOTAS`].
    pub historico_recente: Vec<Option<u8>>,
}

impl SeasonRatingStats {
    /// Registra uma nota de partida (`None` = `"s/n"` nao altera a media).
    pub fn registrar(&mut self, half_stars: Option<u8>) {
        if let Some(hs) = half_stars
            && self.jogos_avaliados < u16::MAX
        {
            self.jogos_avaliados += 1;
            self.soma_meias_estrelas = self.soma_meias_estrelas.saturating_add(u32::from(hs));
        }
        if self.historico_recente.len() >= MAX_HISTORICO_NOTAS {
            let excedente = self.historico_recente.len() + 1 - MAX_HISTORICO_NOTAS;
            self.historico_recente.drain(..excedente);
        }
        self.historico_recente.push(half_stars);
    }

    /// Media da temporada em centesimos de ponto (`800` = `8,00`), ou `None` se
    /// houver menos de `min_jogos` jogos avaliados.
    pub fn media_centesimos(&self, min_jogos: u16) -> Option<u16> {
        if self.jogos_avaliados == 0 || self.jogos_avaliados < min_jogos {
            return None;
        }
        let jogos = u64::from(self.jogos_avaliados);
        let numerador = u64::from(self.soma_meias_estrelas) * 50 + jogos / 2;
        u16::try_from(numerador / jogos).ok()
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub origem: Option<Slug>,
    pub nome: NameId,
    /// Nacionalidade.
    pub pais: NationId,
    pub nascimento: Date,
    pub atributos: Attributes,
    /// Oculto, 1..=99: as Views so mostram a faixa.
    pub potencial: u8,
    /// Ate 2, do catalogo das regras.
    pub caracteristicas: Vec<TraitId>,
    /// Posicao ausente vale [`Familiarity::Improvisado`].
    pub posicoes: BTreeMap<Position, Familiarity>,
    pub estado: PlayerState,
    /// Acumulador de notas na temporada e historico recente.
    pub notas_temporada: SeasonRatingStats,
}

impl Player {
    pub fn familiaridade(&self, posicao: Position) -> Familiarity {
        self.posicoes
            .get(&posicao)
            .copied()
            .unwrap_or(Familiarity::Improvisado)
    }

    pub fn setor(&self) -> Option<Setor> {
        Setor::natural(&self.posicoes)
    }
}

/// Forca do jogador na posicao, em pontos-base (`0..=10_000`): a media dos
/// atributos pelos pesos da posicao, menos a perda de familiaridade. Posicao
/// sem pesos nas regras vale 0.
pub fn forca_efetiva_posicao(p: &Player, pos: Position, rules: &PlayerRulesDef) -> u16 {
    let soma: u64 = rules.pesos.get(&pos).map_or(0, |pesos| {
        pesos
            .iter()
            .map(|(&atributo, &peso)| u64::from(p.atributos.get(atributo)) * u64::from(peso))
            .sum()
    });
    // com pesos somando 10_000: atributos 1..=99 dao 100..=9_900
    let base_bps = ((soma + 50) / 100).min(10_000);
    let perda = rules.perda_familiaridade_bps(p.familiaridade(pos));
    let fator_bps = u64::from(10_000u16.saturating_sub(perda));
    // base e fator vao ate 10_000, entao o resultado cabe em u16
    ((base_bps * fator_bps + 5_000) / 10_000) as u16
}
