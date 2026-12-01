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
    /// Propostas iniciais, negociacao e contrato padrao; o que o pack nao diz
    /// usa [`OfertasRules::default`].
    #[serde(default)]
    pub ofertas: OfertasRules,
}

/// Faixa de uma divisao: reputacao esperada do clube (pontos-base) e verbas
/// anuais em centavos.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaixaDivisao {
    pub reputacao: u16,
    pub orcamento_salarial: i64,
    pub orcamento_transferencias: i64,
    /// Colocacao final esperada pela diretoria.
    pub meta_posicao: u8,
}

/// Parametros inteiros da leva de propostas, da negociacao e do contrato
/// padrao do modo livre. Os `*_bps` sao pontos-base (`10_000` = 100%).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct OfertasRules {
    pub propostas_min: u8,
    pub propostas_max: u8,
    /// Dias que uma proposta fica aberta antes de a politica padrao recusar.
    pub prazo_dias: u16,
    /// Dias entre a ultima proposta e a nova leva, se nada foi aceito.
    pub nova_leva_dias: u16,
    /// Quantas contrapropostas a diretoria aceita fazer por proposta.
    pub rodadas_negociacao: u8,
    pub duracao_min: u8,
    pub duracao_max: u8,
    pub duracao_padrao: u8,
    /// Divisao (`1` = elite) por `id` da serie da competicao.
    pub divisao_por_serie: BTreeMap<String, u8>,
    /// Divisao dos campeonatos estaduais.
    pub divisao_estadual: u8,
    /// Divisao do clube que nao esta em nenhuma competicao conhecida.
    pub divisao_padrao: u8,
    /// Sem passado como atleta, so divisoes iguais ou piores que esta.
    pub divisao_minima_sem_passado: u8,
    pub faixas: BTreeMap<u8, FaixaDivisao>,
    pub peso_reputacao: u16,
    pub peso_estilo: u16,
    pub peso_salario: u16,
    pub bonus_estado_natal: u16,
    pub afinidade_igual: u16,
    pub afinidade_familia: u16,
    /// Descontada do clube pior que a `divisao_minima` da ficha.
    pub penalidade_divisao: u16,
    pub salario_base_bps: u16,
    pub salario_reputacao_bps: u16,
    pub multa_clube_bps: u16,
    pub multa_tecnico_bps: u16,
    pub bonus_meta_bps: u16,
    pub autonomia: u8,
    /// Divisoes ate esta (inclusive) exigem exclusividade.
    pub exclusividade_ate_divisao: u8,
    /// Quanto acima da oferta a diretoria cede ao negociar.
    pub tolerancia_salario_bps: u16,
    pub tolerancia_orcamento_bps: u16,
    /// Pedido alem disto acima da oferta: a diretoria retira a proposta.
    pub ruptura_bps: u16,
}

impl Default for OfertasRules {
    fn default() -> Self {
        let faixa = |reputacao, salario, transferencias, meta_posicao| FaixaDivisao {
            reputacao,
            orcamento_salarial: salario,
            orcamento_transferencias: transferencias,
            meta_posicao,
        };
        Self {
            propostas_min: 3,
            propostas_max: 5,
            prazo_dias: 7,
            nova_leva_dias: 14,
            rodadas_negociacao: 2,
            duracao_min: 1,
            duracao_max: 4,
            duracao_padrao: 2,
            divisao_por_serie: [
                ("serie-a", 1),
                ("serie-b", 2),
                ("serie-c", 3),
                ("serie-d", 4),
            ]
            .into_iter()
            .map(|(serie, d)| (serie.to_owned(), d))
            .collect(),
            divisao_estadual: 5,
            divisao_padrao: 4,
            divisao_minima_sem_passado: 4,
            faixas: [
                (1, faixa(8_000, 600_000_000, 2_000_000_000, 8)),
                (2, faixa(6_000, 240_000_000, 800_000_000, 6)),
                (3, faixa(4_000, 90_000_000, 300_000_000, 5)),
                (4, faixa(2_500, 36_000_000, 100_000_000, 4)),
                (5, faixa(1_500, 18_000_000, 50_000_000, 3)),
            ]
            .into(),
            peso_reputacao: 4_000,
            peso_estilo: 1_500,
            peso_salario: 3_000,
            bonus_estado_natal: 1_000,
            afinidade_igual: 1_500,
            afinidade_familia: 700,
            penalidade_divisao: 2_000,
            salario_base_bps: 7_000,
            salario_reputacao_bps: 3_000,
            multa_clube_bps: 5_000,
            multa_tecnico_bps: 2_500,
            bonus_meta_bps: 1_000,
            autonomia: 50,
            exclusividade_ate_divisao: 2,
            tolerancia_salario_bps: 1_500,
            tolerancia_orcamento_bps: 2_500,
            ruptura_bps: 5_000,
        }
    }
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
