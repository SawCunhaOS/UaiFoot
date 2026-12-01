//! Regras da carreira do tecnico.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegrasCarreira {
    /// Confianca da diretoria na contratacao, 0..=100.
    pub confianca_inicial: u8,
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
