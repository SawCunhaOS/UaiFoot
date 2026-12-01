//! Regras da carreira do tecnico.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegrasCarreira {
    /// Confianca da diretoria na contratacao, 0..=100.
    pub confianca_inicial: u8,
    /// Limites da ficha e pesos da reputacao inicial do tecnico.
    pub reputacao_inicial: ReputacaoInicialRules,
    /// Formula do Ranking CBF; usada pelo conjunto que
    /// [`CbfRankingSetup::regras`](crate::CbfRankingSetup::regras) aponta.
    #[serde(default)]
    pub ranking_cbf: Option<CbfRankingRules>,
}

/// Formula do Ranking CBF: os pontos de um clube sao a soma, na janela, dos
/// pontos de cada temporada vezes o peso dela.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CbfRankingRules {
    /// Peso por temporada, da mais recente para a mais antiga; o tamanho e o
    /// da janela.
    pub window_weights: Vec<u16>,
    /// Por divisao, os pontos de cada colocacao (a primeira e a do 1o lugar);
    /// alem do fim da lista nao pontua.
    pub division_points: BTreeMap<u8, Vec<u32>>,
    /// Pontos pela fase mais adiantada da copa: cada fase de pontos e cada
    /// rodada eliminatoria conta um degrau, a partir de 0; o campeao fica um
    /// degrau acima do ultimo. Degrau ausente nao pontua.
    pub cup_stage_points: BTreeMap<u8, u32>,
}

/// Limites da ficha do tecnico e pesos inteiros da reputacao inicial, em
/// pontos-base (`0..=10_000`). A reputacao e `base` mais os pesos do passado,
/// da licenca e de cada ponto de atributo, presa em `10_000`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReputacaoInicialRules {
    pub idade_minima: u8,
    pub idade_maxima: u8,
    /// Soma exata dos seis atributos da ficha.
    pub soma_atributos: u8,
    pub base: u16,
    pub passado: PesosPassado,
    pub licenca: PesosLicenca,
    pub atributos: PesosAtributos,
}

/// Pontos-base por nivel do passado como atleta; sem passado soma `0`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PesosPassado {
    pub amador: u16,
    pub profissional: u16,
    pub internacional: u16,
}

/// Pontos-base por licenca CBF.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PesosLicenca {
    pub c: u16,
    pub b: u16,
    pub a: u16,
    pub pro: u16,
}

/// Pontos-base por ponto de cada atributo do tecnico.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PesosAtributos {
    pub tatica: u16,
    pub leitura_de_jogo: u16,
    pub motivacao: u16,
    pub gestao_de_elenco: u16,
    pub desenvolvimento: u16,
    pub negociacao: u16,
}
