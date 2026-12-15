//! Regras sobre clubes. A composicao minima do elenco e fixa no validador do
//! pack, nao aqui.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegrasClube {
    /// Limite de estrangeiros relacionados por partida.
    pub estrangeiros_por_partida: u8,
    /// Peso dos jogos entre rivais declarados no pack (FR-44).
    #[serde(default)]
    pub classico: ClassicoRules,
}

/// Modificadores do classico. O peso na confianca da diretoria e da torcida e
/// o [`ConfiancaRules::classico_pct`](crate::career_rules::ConfiancaRules).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ClassicoRules {
    /// Variacao de moral do resultado, em porcentagem do normal.
    pub moral_pct: u16,
    /// Ocupacao do estadio num jogo comum, em pontos-base da capacidade.
    pub ocupacao_bps: u16,
    /// Ocupacao a mais num classico, em pontos-base.
    pub publico_extra_bps: u16,
}

impl Default for ClassicoRules {
    fn default() -> Self {
        Self {
            moral_pct: 200,
            ocupacao_bps: 6_000,
            publico_extra_bps: 3_500,
        }
    }
}
