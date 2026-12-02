//! Leis do Jogo, no campo `leis` de cada [`RuleSet`](crate::RuleSet)
//! (`regras/<id>.ron`): cada competicao segue as do conjunto que aponta. As
//! faixas aceitas sao conferidas por `pack validate`. As flags de VAR da
//! competicao (disponibilidade, escanteio) vivem em
//! [`CompetitionDef`](crate::CompetitionDef).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LawsDef {
    /// Por time, no inicio da partida: `7..=11`.
    pub jogadores_em_campo: u8,
    /// Com menos que isto em campo a partida acaba em W.O.:
    /// `7..=jogadores_em_campo`.
    pub min_jogadores_em_campo: u8,
    /// Amarelos acumulados que suspendem por um jogo: `1..=10`.
    pub amarelos_suspensao: u8,
    pub substituicoes: SubstitutionRules,
    pub contagens: TimeCountRules,
    pub desempate: TiebreakRules,
    pub var: VarConfig,
}

/// Prorrogacao e disputa de penaltis do mata-mata.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TiebreakRules {
    /// Duracao de cada um dos dois tempos extras: `1..=30`.
    pub prorrogacao_minutos: u8,
    /// Cobrancas de cada time antes das alternadas sucessivas: `1..=11`.
    pub penaltis_cobrancas: u8,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubstitutionRules {
    /// `1..=15`.
    pub trocas_oficiais: u8,
    /// Paradas em que as trocas oficiais podem ser feitas:
    /// `1..=trocas_oficiais`.
    pub paradas_oficiais: u8,
    /// `false`: trocar no intervalo nao consome parada.
    pub intervalo_conta_parada: bool,
    /// `0..=5`.
    pub prorrogacao_trocas_extra: u8,
    /// `0..=prorrogacao_trocas_extra`.
    pub prorrogacao_paradas_extra: u8,
    /// Limite em amistosos de selecao: `1..=15`.
    pub trocas_amistoso_selecao: u8,
    /// Limite em amistosos de selecao quando os dois times concordam:
    /// `trocas_amistoso_selecao..=15`.
    pub trocas_amistoso_selecao_com_acordo: u8,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeCountRules {
    /// Contagem visivel para repor a bola (lateral e tiro de meta): `1..=60`.
    pub reposicao_s: u8,
    /// Tempo maximo do goleiro com a bola nas maos: `1..=60`.
    pub goleiro_maos_s: u8,
    /// Prazo para o substituido sair de campo: `1..=60`.
    pub saida_troca_s: u8,
    /// Minutos fora de campo depois de atendimento medico: `1..=10`.
    pub minutos_fora_atendimento: u8,
}

/// Lance que o protocolo permite ao VAR revisar.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum ReviewablePlay {
    Gol,
    Penalti,
    VermelhoDireto,
    SegundoAmareloErrado,
    IdentidadeErrada,
    /// So onde a competicao declara `var_revisa_escanteio` e o VAR efetivo
    /// esta ligado.
    Escanteio,
}

/// Protocolo do VAR.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VarConfig {
    /// Ao menos um. `Escanteio` so se aplica com o VAR efetivo ligado.
    pub lances_revisaveis: BTreeSet<ReviewablePlay>,
    /// Chance de um erro subjetivo ser claro o bastante para o monitor, em
    /// pontos-base: `0..=10_000`.
    pub erro_claro_bps: u16,
    /// Checagem que nao muda nada.
    pub checagem_silenciosa_s: FaixaSegundos,
    /// Correcao factual sem ida ao monitor.
    pub correcao_factual_s: FaixaSegundos,
    /// Correcao de impedimento com o semiautomatico.
    pub semiautomatico_s: FaixaSegundos,
    /// Revisao no monitor.
    pub monitor_s: FaixaSegundos,
    /// Correcao de escanteio.
    pub escanteio_s: FaixaSegundos,
}

/// Duracao sorteada entre `min` e `max` segundos: `min <= max <= 600`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaixaSegundos {
    pub min: u16,
    pub max: u16,
}

impl LawsDef {
    /// Trocas por time num amistoso de selecao: o limite padrao ou, com o
    /// acordo das duas partes, o limite ampliado.
    pub fn friendly_subs(&self, has_agreement: bool) -> u8 {
        let t = &self.substituicoes;
        if has_agreement {
            t.trocas_amistoso_selecao_com_acordo
        } else {
            t.trocas_amistoso_selecao
        }
    }
}
