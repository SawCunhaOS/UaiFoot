//! Regras de finanças dos clubes (épico 10, FR-26): cotas, preços, salários,
//! crise e empréstimo. O pack que não traz a seção usa o padrão.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Valores por divisão (`1` = Série A ... `5` = só estadual), em centavos.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RegrasFinancas {
    /// Cota mensal de TV.
    pub tv_mensal: [i64; 5],
    /// Preço médio do ingresso.
    pub ingresso: [i64; 5],
    /// Ocupação base do estádio, em pontos-base.
    pub ocupacao_bps: [u16; 5],
    /// Premiação por vitória em jogo oficial.
    pub premio_vitoria: [i64; 5],
    /// Bicho por atleta que atuou numa vitória (o craque recebe em dobro).
    pub bicho: [i64; 5],
    /// Manutenção mensal por lugar do estádio.
    pub manutencao_por_lugar: i64,
    /// Juros mensais sobre o caixa negativo, em pontos-base.
    pub juros_negativo_bps: u16,
    /// Salário mensal por faixa de força (`0..=100`, de 5 em 5 a partir de 40).
    pub salario_por_forca: [i64; 12],
    /// Fração do salário de profissional paga a um júnior, em pontos-base.
    pub salario_junior_bps: u16,
    /// Meses de TV no caixa inicial.
    pub meses_caixa_inicial: u8,
    /// FR-52: juros totais do empréstimo, em pontos-base do valor.
    pub juros_emprestimo_bps: u16,
    /// FR-52: parcelas mensais do empréstimo.
    pub parcelas: u8,
    /// FR-52: teto do empréstimo sobre a maior entre a receita anual e 12
    /// meses de TV, em pontos-base.
    pub teto_emprestimo_bps: u16,
    /// Story 10.8: meses seguidos no vermelho até a venda forçada.
    pub meses_venda_forcada: u8,
    /// Story 10.8: moral de cada atleta no mês de salário atrasado.
    pub moral_atraso: i64,
    /// Story 10.8: a venda forçada não deixa o elenco menor que isto.
    pub elenco_minimo: u8,
    /// Story 10.8: quem tem tantos profissionais não compra na venda forçada.
    pub elenco_maximo: u8,
    /// Story 10.8: atletas vendidos por mês de crise, no máximo.
    pub vendas_por_mes: u8,
    /// Story 10.9: confiança da diretoria no dia 1 com o caixa no vermelho,
    /// em crise (venda forçada) e com o mês fechado no azul.
    pub confianca_vermelho: i32,
    pub confianca_crise: i32,
    pub confianca_superavit: i32,
    /// Story 10.9: décimos na nota da temporada por superávit no ano, por
    /// fechar no vermelho e por revelar `jovens_base` atletas sub-21.
    pub nota_superavit: i32,
    pub nota_vermelho: i32,
    pub nota_base: i32,
    pub jovens_base: u8,
    /// Story 10.8: o valor de venda, em meses do salário do atleta.
    pub meses_salario_venda: u8,
    /// Story 13.5: prêmio ao campeão de um torneio internacional de clubes
    /// que não está em `premio_titulo`.
    pub premio_titulo_internacional: i64,
    /// Prêmio ao campeão de cada competição, pelo `id` lógico (a `serie` da
    /// definição, ou o `id`). Competição fora da tabela: o internacional
    /// recebe `premio_titulo_internacional` e o nacional, nada a mais que a
    /// premiação por vitória.
    ///
    /// Origem do padrão: a proporção entre os prêmios de campeão de 2024
    /// (CONMEBOL para Libertadores, Sul-Americana e Recopa; CBF para a Copa
    /// do Brasil e o Brasileirão), em ordem de grandeza, ancorada nos R$ 25
    /// mi da Libertadores que o jogo já pagava. O Mundial fica abaixo da
    /// Libertadores porque o jogo é uma final curta, não o torneio de 2025.
    pub premio_titulo: BTreeMap<String, i64>,
    /// Story 14.3: prêmio ao clube do artilheiro de cada competição.
    pub premio_artilharia: i64,
    /// Teto da dívida que rende juros, em meses da cota de TV da divisão: o
    /// caixa negativo além disso não cresce mais (sem ele os juros compostos
    /// passavam a receita de um clube pequeno e a dívida explodia).
    pub juros_teto_meses_tv: u8,
    /// A parcela do empréstimo que a IA toma no vermelho cabe nesta fração
    /// da cota mensal de TV, em pontos-base (pegar o rombo inteiro a 24%
    /// deixava a parcela maior que a receita e cavava um buraco maior).
    pub emprestimo_ia_parcela_tv_bps: u16,
    /// Em crise a IA vende (venda forçada) até este tamanho de elenco, abaixo
    /// do mínimo normal: a folha cara cai e o mercado da IA repõe com livres
    /// mais baratos. Sem isso o elenco no mínimo travava a venda e a folha
    /// acima da receita afundava o clube por anos.
    pub elenco_minimo_crise: u8,
    /// A IA só contrata se a folha com o novo salário couber nesta fração da
    /// receita mensal, em pontos-base (salvo com o elenco abaixo do mínimo).
    /// A raiz da quebradeira: a IA comprava olhando só o caixa e a folha
    /// passava a receita recorrente, que nenhuma venda depois corrigia.
    pub folha_teto_receita_bps: u16,
    /// Item 24: a premiação por colocação de uma liga (nacional com divisão
    /// ou estadual), a média por clube, pela divisão da competição. O `p`º de
    /// `n` recebe `2 * media * (n - p) / (n - 1)`: o campeão o dobro da média,
    /// o último nada, como a tabela da CBF (o 17º ao 20º da Série A sem
    /// prêmio). Paga no dia seguinte à virada, junto do prêmio do título.
    pub premio_posicao_liga: [i64; 5],
    /// Item 24: a cota por jogo de copa nacional (sem divisão nem estado)
    /// disputado, pela divisão do clube; as fases da Copa do Brasil pagam por
    /// fase a todo participante.
    pub cota_jogo_copa: [i64; 5],
    /// Item 24: a cota por jogo de torneio internacional disputado (a
    /// Conmebol paga por jogo da fase de grupos e por fase do mata-mata),
    /// pela divisão do clube desde a frente SB, como a da copa nacional.
    pub cota_jogo_continental: [i64; 5],
    /// Achados de 17/12/2026 (4.3, itens 2 e 3): o bônus ao clube que se
    /// classifica da fase de pontos (liga ou grupos) para o mata-mata de
    /// qualquer campeonato, pela divisão do clube.
    pub premio_mata_mata: [i64; 5],
}

impl Default for RegrasFinancas {
    fn default() -> Self {
        const MIL: i64 = 100_000;
        Self {
            tv_mensal: [4_500 * MIL, 1_400 * MIL, 500 * MIL, 230 * MIL, 100 * MIL],
            ingresso: [6_000, 4_000, 2_500, 1_800, 1_500],
            ocupacao_bps: [6_000, 4_500, 3_500, 2_500, 2_000],
            premio_vitoria: [600 * MIL, 200 * MIL, 60 * MIL, 20 * MIL, 10 * MIL],
            bicho: [20 * MIL, 8 * MIL, 3 * MIL, MIL, MIL / 2],
            manutencao_por_lugar: 150,
            juros_negativo_bps: 150,
            salario_por_forca: [
                MIL * 3 / 2,
                MIL * 5 / 2,
                4 * MIL,
                7 * MIL,
                12 * MIL,
                25 * MIL,
                60 * MIL,
                130 * MIL,
                250 * MIL,
                450 * MIL,
                700 * MIL,
                1_000 * MIL,
            ],
            salario_junior_bps: 2_000,
            meses_caixa_inicial: 4,
            juros_emprestimo_bps: 2_400,
            parcelas: 12,
            teto_emprestimo_bps: 5_000,
            meses_venda_forcada: 3,
            moral_atraso: -5,
            elenco_minimo: 16,
            elenco_maximo: 32,
            vendas_por_mes: 3,
            confianca_vermelho: -3,
            confianca_crise: -6,
            confianca_superavit: 1,
            nota_superavit: 5,
            nota_vermelho: -10,
            nota_base: 3,
            jovens_base: 3,
            meses_salario_venda: 24,
            premio_titulo_internacional: 25_000 * MIL,
            premio_titulo: [
                ("libertadores", 25_000 * MIL),
                ("mundial-de-clubes", 20_000 * MIL),
                ("copa-do-brasil", 15_000 * MIL),
                ("serie-a", 9_000 * MIL),
                ("sul-americana", 7_000 * MIL),
                ("recopa", 2_500 * MIL),
            ]
            .into_iter()
            .map(|(id, v)| (id.to_owned(), v))
            .collect(),
            premio_artilharia: 300 * MIL,
            juros_teto_meses_tv: 3,
            emprestimo_ia_parcela_tv_bps: 2_500,
            elenco_minimo_crise: 13,
            folha_teto_receita_bps: 7_500,
            // Item 24 (16/12/2026). A TV da Série A daqui (R$ 54 mi por ano)
            // é cerca de metade da média dos contratos de 2025 (Libra e LFU);
            // as cotas novas ficam entre um quarto e metade do real, para a
            // receita subir sem deixar todo clube rico:
            // - liga: a premiação da CBF no Brasileirão 2024 foi de ~R$ 48 mi
            //   ao campeão a ~R$ 8 mi ao 16º (média de ~R$ 22 mi nos 20); aqui
            //   R$ 8 mi de média. Na Série B e na C a CBF paga uma fração
            //   pequena disso, e nos estaduais o prêmio é simbólico;
            // - copa nacional: a CBF pagou na Copa do Brasil 2025 de R$ 0,8 a
            //   1,3 mi por clube na 1ª fase até R$ 4 a 10 mi nas quartas e
            //   semis (cota maior para o clube da Série A); aqui por jogo, de
            //   R$ 500 mil na divisão 1 a R$ 40 mil na 5;
            // - continental: a Conmebol pagou na Libertadores 2025 US$ 1 mi
            //   por jogo em casa da fase de grupos e de US$ 1,25 a 2,3 mi por
            //   fase do mata-mata (na Sul-Americana, cerca de um terço); aqui
            //   R$ 600 mil por jogo a cada clube.
            // Calibrado no `financas_vinte_temporadas` (pack de amostra, seed
            // 42): com a divisão do estrangeiro e a renovação a preço de
            // mercado, de 10 para 1 clube no vermelho em 262.
            premio_posicao_liga: [8_000 * MIL, 1_000 * MIL, 300 * MIL, 100 * MIL, 50 * MIL],
            cota_jogo_copa: [500 * MIL, 250 * MIL, 120 * MIL, 60 * MIL, 40 * MIL],
            // Frente SB (17/12/2026): era R$ 600 mil a todo clube. O
            // estrangeiro gerado de folha pequena (divisão 5, TV de R$ 1,2 mi
            // por ano) levava ~R$ 5 mi por ano de cota continental, 59% da
            // receita, e o patrocínio da divisão caía a 5%. Agora escala como
            // a copa nacional, um pouco acima dela.
            cota_jogo_continental: [600 * MIL, 300 * MIL, 150 * MIL, 80 * MIL, 50 * MIL],
            // De memória, a conferir: a classificação ao mata-mata do
            // Paulista e da Libertadores rende cotas na casa dos milhões de
            // reais aos grandes; aqui o bônus fica em torno de duas a três
            // vitórias (`premio_vitoria`) da divisão do clube, de R$ 1,5 mi
            // na divisão 1 a R$ 30 mil na 5.
            premio_mata_mata: [1_500 * MIL, 400 * MIL, 150 * MIL, 60 * MIL, 30 * MIL],
        }
    }
}

impl RegrasFinancas {
    /// O valor da `divisao` (`1..=5`; fora da faixa, a mais próxima).
    pub fn por_divisao<T: Copy>(tabela: &[T; 5], divisao: u8) -> T {
        tabela[usize::from(divisao.clamp(1, 5) - 1)]
    }

    /// Salário mensal de quem tem `forca` (`0..=100`), interpolado na tabela.
    pub fn salario(&self, forca: u8) -> i64 {
        let t = &self.salario_por_forca;
        let x = i64::from(forca.saturating_sub(40));
        let i = usize::try_from(x / 5).unwrap_or(0);
        let Some(&a) = t.get(i) else {
            return t[t.len() - 1];
        };
        let b = t.get(i + 1).copied().unwrap_or(a);
        a + (b - a) * (x % 5) / 5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Frente SB: a cota continental cai com a divisao e fica acima da copa
    /// nacional; a de 600 mil a todos fazia a premiacao passar a TV na 5.
    #[test]
    fn cota_continental_cai_com_a_divisao_e_passa_a_copa() {
        let r = RegrasFinancas::default();
        let c = r.cota_jogo_continental;
        assert!(c.windows(2).all(|w| w[0] > w[1]), "{c:?}");
        assert!(c.iter().zip(r.cota_jogo_copa).all(|(c, copa)| *c >= copa));
        // R$ 50 mil em centavos
        assert_eq!(RegrasFinancas::por_divisao(&c, 5), 5_000_000);
    }
}
