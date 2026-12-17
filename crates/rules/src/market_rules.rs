//! Regras do mercado de jogadores (épico 11): janelas, limites, prazos e as
//! probabilidades da IA e dos rumores. Valores em centavos e pontos-base.

use serde::{Deserialize, Serialize};

/// Um dia do ano, `(mês, dia)`.
pub type MesDia = (u8, u8);

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RegrasMercado {
    /// As duas janelas do ano, início e fim inclusive.
    pub janelas: [(MesDia, MesDia); 2],
    /// Teto de profissionais inscritos por clube.
    pub teto_inscritos: u8,
    /// Estrangeiros por partida (titulares e reservas).
    pub estrangeiros_por_jogo: u8,
    /// Jogos por um clube numa competição que impedem atuar por outro nela.
    pub jogos_troca_competicao: u8,
    /// Meses antes do fim do contrato com alerta.
    pub alertas_meses: [u8; 2],
    /// Meses finais do contrato em que o pré-contrato é permitido.
    pub pre_contrato_meses: u8,
    /// Dias até o clube responder uma proposta.
    pub dias_resposta_clube: u8,
    /// Dias até o jogador responder (o empresário apressado responde em 1).
    pub dias_resposta_jogador: u8,
    /// Prazo dos itens do mercado na Caixa de entrada.
    pub prazo_caixa_dias: u8,
    /// O valor de mercado em meses do salário de referência.
    pub meses_valor: u16,
    /// Compensação de formação por ano de base de um júnior (até os 21).
    pub compensacao_formacao_ano: i64,
    /// Chance de uma negociação da IA vazar antes como rumor.
    pub chance_rumor_bps: u16,
    /// Chance de um rumor não se confirmar.
    pub chance_rumor_falso_bps: u16,
    /// Chance diária de um clube da IA ir ao mercado com a janela aberta.
    pub chance_ia_bps: u16,
    /// Chance de a IA sondar um jogador do usuário no lugar de outro alvo.
    pub chance_sondagem_usuario_bps: u16,
    /// Abaixo disto a IA busca reforço; acima de `elenco_maximo` dispensa.
    pub elenco_minimo: u8,
    pub elenco_ideal: u8,
    pub elenco_maximo: u8,
    /// Story 10.10: a IA busca reforço com força até a média do elenco mais
    /// isto (o piso é a média menos 2; o livre tem regra própria na IA). Com 8 cada
    /// reforço puxava o elenco para cima, e a divisão 5, que leva os reservas
    /// e os dispensados das de cima, passava 2 pontos da faixa do nível.
    pub ia_faixa_acima: u8,
    /// Idade a partir da qual a IA não renova quem rende pouco.
    pub idade_veterano: u8,
    /// Satisfação inicial e limiares dos pedidos (`0..=100`).
    pub satisfacao_inicial: u8,
    pub satisfacao_pedido: u8,
    pub satisfacao_saida: u8,
    /// Titulares com satisfação média abaixo disto derrubam a moral e a
    /// diretoria.
    pub satisfacao_motim: u8,
    /// Item 14 (16/12/2026): o pedido de rescisão só sai depois de tantos
    /// meses seguidos com a satisfação abaixo de `satisfacao_saida`...
    pub rescisao_meses_insatisfeito: u8,
    /// ... e nunca nos primeiros tantos meses do contrato (contratado ou
    /// renovado há pouco).
    pub rescisao_carencia_meses: u8,
    /// FR-61: multa máxima em pontos-base do salário mensal.
    pub multa_teto_bps: u16,
    /// FR-63: força mínima (`0..=100`) para o status de estrela.
    pub estrela_forca: u8,
    /// FR-63: pretensão salarial da estrela, em pontos-base.
    pub estrela_salario_bps: u16,
    /// Story 19.1 (AD-21): leilões de atletas da IA na janela.
    pub leiloes: bool,
    /// Chance diária de abrir um leilão com a janela aberta.
    pub chance_leilao_bps: u16,
    /// Leilões abertos ao mesmo tempo, no máximo.
    pub leiloes_max: u8,
    /// Dias entre a abertura e o fechamento.
    pub leilao_dias: u8,
    /// Lance mínimo, em pontos-base do valor de mercado.
    pub leilao_minimo_bps: u16,
    /// Cada lance cobre o anterior em ao menos isto do lance mínimo.
    pub leilao_incremento_bps: u16,
    /// Chance diária de um clube da IA interessado dar lance.
    pub chance_lance_ia_bps: u16,
}

impl Default for RegrasMercado {
    fn default() -> Self {
        Self {
            janelas: [((1, 5), (4, 10)), ((7, 1), (8, 31))],
            teto_inscritos: 50,
            estrangeiros_por_jogo: 8,
            jogos_troca_competicao: 12,
            alertas_meses: [12, 6],
            pre_contrato_meses: 6,
            dias_resposta_clube: 2,
            dias_resposta_jogador: 2,
            prazo_caixa_dias: 5,
            meses_valor: 30,
            compensacao_formacao_ano: 5_000_000,
            chance_rumor_bps: 4_000,
            chance_rumor_falso_bps: 3_500,
            chance_ia_bps: 400,
            chance_sondagem_usuario_bps: 1_500,
            elenco_minimo: 20,
            elenco_ideal: 26,
            elenco_maximo: 34,
            ia_faixa_acima: 2,
            idade_veterano: 33,
            satisfacao_inicial: 70,
            satisfacao_pedido: 35,
            satisfacao_saida: 20,
            satisfacao_motim: 30,
            rescisao_meses_insatisfeito: 4,
            rescisao_carencia_meses: 6,
            multa_teto_bps: 4_000,
            estrela_forca: 72,
            estrela_salario_bps: 15_000,
            leiloes: true,
            chance_leilao_bps: 1_500,
            leiloes_max: 3,
            leilao_dias: 5,
            leilao_minimo_bps: 7_000,
            leilao_incremento_bps: 1_000,
            chance_lance_ia_bps: 1_500,
        }
    }
}
