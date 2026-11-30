//! Regras sobre jogadores.
//!
//! [`RegrasJogador`] faz parte do [`RuleSet`](crate::RuleSet);
//! [`PlayerRulesDef`] (`regras/jogadores.ron`) vale para o mundo inteiro.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegrasJogador {
    pub idade_maxima_junior: u8,
}

/// Posicao em campo. Os nomes serde (`GOL`, `ZAG`, ...) sao os dos fontes do
/// pack; a ordem vai da defesa ao ataque.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Position {
    Gol,
    Zag,
    Ld,
    Le,
    Ala,
    Vol,
    Mc,
    Mei,
    Pd,
    Pe,
    Sa,
    Ca,
}

impl Position {
    pub const ALL: [Self; 12] = [
        Self::Gol,
        Self::Zag,
        Self::Ld,
        Self::Le,
        Self::Ala,
        Self::Vol,
        Self::Mc,
        Self::Mei,
        Self::Pd,
        Self::Pe,
        Self::Sa,
        Self::Ca,
    ];
}

/// Quanto o jogador conhece uma posicao.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Familiarity {
    Natural,
    Adaptado,
    Improvisado,
}

/// Um dos 16 atributos base.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Attribute {
    Finalizacao,
    Passe,
    Drible,
    Cruzamento,
    Desarme,
    Cabeceio,
    Velocidade,
    Resistencia,
    Forca,
    Posicionamento,
    Decisao,
    Lideranca,
    Temperamento,
    Reflexo,
    PosicionamentoGoleiro,
    SaidaDoGol,
}

impl Attribute {
    pub const ALL: [Self; 16] = [
        Self::Finalizacao,
        Self::Passe,
        Self::Drible,
        Self::Cruzamento,
        Self::Desarme,
        Self::Cabeceio,
        Self::Velocidade,
        Self::Resistencia,
        Self::Forca,
        Self::Posicionamento,
        Self::Decisao,
        Self::Lideranca,
        Self::Temperamento,
        Self::Reflexo,
        Self::PosicionamentoGoleiro,
        Self::SaidaDoGol,
    ];
}

/// Nome de uma caracteristica do catalogo ([`PlayerRulesDef::caracteristicas`]).
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TraitId(pub String);

/// O unico retrato do potencial que sai do motor.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PotentialBand {
    Medio,
    Alto,
    MuitoAlto,
}

/// Perda de forca por familiaridade, em pontos-base.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FamiliarityLoss {
    pub natural: u16,
    pub adaptado: u16,
    pub improvisado: u16,
}

/// Potencial minimo de cada faixa; abaixo de `alto` e [`PotentialBand::Medio`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PotentialThresholds {
    pub alto: u8,
    pub muito_alto: u8,
}

/// `regras/jogadores.ron`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerRulesDef {
    pub perdas_bps: FamiliarityLoss,
    pub faixas_potencial: PotentialThresholds,
    /// Catalogo de caracteristicas que um jogador pode ter.
    pub caracteristicas: Vec<TraitId>,
    /// Peso de cada atributo na forca de cada posicao, em pontos-base; os
    /// pesos de uma posicao somam 10_000 e atributo ausente pesa zero.
    pub pesos: BTreeMap<Position, BTreeMap<Attribute, u16>>,
}

impl PlayerRulesDef {
    pub fn perda_familiaridade_bps(&self, familiaridade: Familiarity) -> u16 {
        match familiaridade {
            Familiarity::Natural => self.perdas_bps.natural,
            Familiarity::Adaptado => self.perdas_bps.adaptado,
            Familiarity::Improvisado => self.perdas_bps.improvisado,
        }
    }

    pub fn faixa_potencial(&self, potencial: u8) -> PotentialBand {
        if potencial >= self.faixas_potencial.muito_alto {
            PotentialBand::MuitoAlto
        } else if potencial >= self.faixas_potencial.alto {
            PotentialBand::Alto
        } else {
            PotentialBand::Medio
        }
    }
}

/// Celula da grade tatica: `col` e a faixa lateral (`0` = esquerda) e `row` a
/// profundidade (`0` = junto ao proprio gol).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Celula {
    pub col: u8,
    pub row: u8,
}

/// Nome de uma formacao do pack (`4-4-2`).
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FormationId(pub String);

/// Uma formacao: as celulas dos jogadores de linha (o goleiro fica fora da
/// grade).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Formation {
    pub id: FormationId,
    pub celulas: Vec<Celula>,
}

// As variantes dos enums abaixo entram no save pelo indice: so acrescente no
// fim.

#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Posture {
    Retranca,
    Defensiva,
    #[default]
    Equilibrada,
    Ofensiva,
    TudoAoAtaque,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum PlayStyle {
    MarcacaoAlta,
    MarcacaoMedia,
    MarcacaoBaixa,
    ToqueCurto,
    BolaLonga,
    ContraAtaque,
    AtacarPeloMeio,
    AtacarPelasLaterais,
}

/// Funcao de um jogador no time.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Funcao {
    #[default]
    Padrao,
    Marcador,
    Armador,
    Finalizador,
}

/// Multiplicadores dos setores, em pontos-base (`10_000` = neutro).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PesosSetores {
    pub meio: u16,
    pub ataque: u16,
    pub defesa: u16,
}

impl Default for PesosSetores {
    fn default() -> Self {
        Self {
            meio: 10_000,
            ataque: 10_000,
            defesa: 10_000,
        }
    }
}

/// Balanceamento tatico de um [`RuleSet`](crate::RuleSet). Entrada ausente num
/// mapa e neutra.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegrasTatica {
    /// `grade[row][col]`: a posicao real de quem joga na celula.
    pub grade: Vec<Vec<Position>>,
    /// A primeira e a da escalacao automatica.
    pub formacoes: Vec<Formation>,
    /// Bonus (ou onus) da formacao de fora contra a de dentro, em pontos-base.
    pub encaixes: BTreeMap<FormationId, BTreeMap<FormationId, i16>>,
    /// Quanto cada ponto de Tatica do tecnico amplia um bonus de encaixe.
    pub tatica_bps_por_ponto: u16,
    pub posturas: BTreeMap<Posture, PesosSetores>,
    pub estilos: BTreeMap<PlayStyle, PesosSetores>,
    pub funcoes: BTreeMap<Funcao, PesosSetores>,
    pub subir_ao_ataque: PesosSetores,
    pub ficar_na_defesa: PesosSetores,
    /// O custo para quem marca um adversario.
    pub marcador: PesosSetores,
    /// Quanto o adversario marcado perde.
    pub marcacao_bps: u16,
    /// Ao concentrar ataques: ganho no ataque de quem esta no corredor
    /// escolhido e perda de quem esta no outro.
    pub concentracao_bps: u16,
    /// Bonus do time com um capitao de lideranca 99 em campo.
    pub capitao_bps: u16,
    /// Titular abaixo desta condicao entra na sugestao de rodizio.
    pub condicao_rodizio: u8,
}
