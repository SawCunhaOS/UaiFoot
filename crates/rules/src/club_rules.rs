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
    /// Story 10.7: caixa, receitas e despesas por divisão.
    #[serde(default)]
    pub financas: RegrasFinancas,
    /// Épico 12: setores, público, obras, gramado e aluguel do estádio.
    #[serde(default)]
    pub estadio: RegrasEstadio,
    /// Story 12.4: cotas de patrocínio.
    #[serde(default)]
    pub patrocinio: RegrasPatrocinio,
}

/// Story 12.4: patrocínio. Cotas na ordem master, material esportivo,
/// secundária e naming rights; valores em centavos.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RegrasPatrocinio {
    /// Fixo mensal de cada cota na Série A.
    pub mensal: [i64; 4],
    /// O fixo em cada divisão, em pontos-base do da Série A.
    pub divisao_bps: [u16; 5],
    /// Valor a mais por ponto de reputação do clube, até o teto.
    pub reputacao_bps_por_ponto: u16,
    pub reputacao_teto_bps: u16,
    /// Campanha da última temporada: primeiro quarto da liga soma, último
    /// quarto tira.
    pub campanha_bps: u16,
    /// Duração proposta de cada cota, em meses.
    pub meses: [u8; 4],
    /// Bônus da meta e multa da rescisão, em meses do fixo.
    pub bonus_meses: u8,
    pub multa_meses: u8,
    /// Colocação da meta na liga, por divisão.
    pub meta_posicao: [u8; 5],
    /// Dias para responder a proposta.
    pub prazo_dias: u8,
    /// Quanto acima do fixo proposto a marca aceita negociar, no máximo.
    pub margem_bps: u16,
    pub meses_min: u8,
    pub meses_max: u8,
}

impl Default for RegrasPatrocinio {
    fn default() -> Self {
        const MIL: i64 = 100_000;
        Self {
            // story 12.6: calibrado para ~20% da receita em todas as divisões
            mensal: [800 * MIL, 400 * MIL, 150 * MIL, 250 * MIL],
            divisao_bps: [10_000, 3_500, 1_200, 500, 200],
            reputacao_bps_por_ponto: 50,
            reputacao_teto_bps: 5_000,
            campanha_bps: 1_500,
            meses: [24, 36, 12, 60],
            bonus_meses: 6,
            multa_meses: 3,
            meta_posicao: [6, 4, 4, 4, 1],
            prazo_dias: 15,
            margem_bps: 2_000,
            meses_min: 6,
            meses_max: 60,
        }
    }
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

/// Valores por divisão (`1` = Série A ... `5` = só estadual), em centavos.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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
        }
    }
}

impl RegrasFinancas {
    /// O valor da `divisao` (`1..=5`) numa tabela por divisão.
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

/// Épico 12: o estádio. Setores na ordem arquibancada, cadeiras, camarotes e
/// visitante; valores em centavos e pontos-base.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RegrasEstadio {
    /// A divisão da capacidade do pack entre os setores (soma `10_000`).
    pub setores_bps: [u16; 4],
    /// O preço de referência de cada setor, em % do ingresso médio da divisão.
    pub preco_setor_pct: [u16; 4],
    /// Quanto a demanda muda (pontos-base) com o preço no dobro ou de graça.
    pub elasticidade_bps: u16,
    /// Sócios-torcedores por divisão, em pontos-base dos lugares de
    /// arquibancada e cadeiras: vêm sempre e pagam com desconto.
    pub socios_bps: [u16; 5],
    pub desconto_socio_bps: u16,
    /// Fase do time: pontos nos últimos `jogos_fase` jogos; cada ponto acima
    /// ou abaixo da média (1,4 por jogo) muda a demanda.
    pub jogos_fase: u8,
    pub fase_por_ponto_bps: u16,
    /// Ocupação do setor visitante (o dobro no clássico).
    pub visitante_bps: u16,
    /// Demanda de um amistoso, em pontos-base de um jogo oficial.
    pub amistoso_bps: u16,
    /// Fator casa: o fixo, o que cresce com a lotação e o que cresce com o
    /// público até `casa_publico_ref`.
    pub casa_base_bps: u16,
    pub casa_lotacao_bps: u16,
    pub casa_publico_bps: u16,
    pub casa_publico_ref: u32,
    /// Torcida no dia 1: preço médio acima de `caro_pct` da referência tira
    /// `torcida_caro`; abaixo de `barato_pct`, soma `torcida_barato`.
    pub caro_pct: u16,
    pub barato_pct: u16,
    pub torcida_caro: i32,
    pub torcida_barato: i32,
    /// Teto do preço de um setor, em % da referência.
    pub preco_max_pct: u16,
    /// Story 12.2: as obras, na ordem de [`TipoObra::ALL`].
    pub obras: [ObraDef; 8],
    /// Nível máximo de CT e de base.
    pub nivel_max: u8,
    /// Pontos de treino a mais por nível de CT, em cada grupo treinado.
    pub ct_pontos: u16,
    /// Potencial a mais dos jovens gerados por nível de base.
    pub base_potencial: u8,
    /// Juniores a mais gerados por nível de base na virada.
    pub base_juniores: u8,
    /// Story 12.3: gramado (`0..=100`). Teto sem reforma, desgaste por jogo
    /// em casa, a mais com jogo em casa nos `sequencia_dias` anteriores, com
    /// chuva, chuva forte e show.
    pub gramado_teto: u8,
    pub gramado_jogo: u8,
    pub gramado_sequencia: u8,
    pub sequencia_dias: u8,
    pub gramado_chuva: u8,
    pub gramado_chuva_forte: u8,
    pub gramado_show: u8,
    /// Dias por ponto de recuperação, e custo da manutenção em % do normal,
    /// por nível (baixa, normal, alta).
    pub recuperacao_dias: [u8; 3],
    pub manutencao_pct: [u16; 3],
    /// Abaixo do limiar, cada ponto de gramado tira técnica, soma variância e
    /// risco de lesão, e espanta público (pontos-base).
    pub gramado_limiar: u8,
    pub gramado_tecnica_bps: u16,
    pub gramado_variancia_bps: u16,
    pub gramado_lesao_bps: u16,
    pub gramado_publico_bps: u16,
    /// Chance de chuva, de chuva forte e de calor intenso por mês (jan a dez).
    pub chuva_bps: [u16; 12],
    pub chuva_forte_bps: [u16; 12],
    pub calor_bps: [u16; 12],
    /// Precisão a menos com chuva e chuva forte; faltas a mais com chuva forte;
    /// público a menos com chuva sem cobertura (o dobro na forte).
    pub chuva_precisao_bps: u16,
    pub chuva_forte_precisao_bps: u16,
    pub chuva_forte_falta_bps: u16,
    pub chuva_publico_bps: u16,
    /// Calor intenso e altitude acima do limiar: vigor a menos do visitante e
    /// desgaste a mais (em % da queda de condição) depois do jogo.
    pub calor_visitante_bps: u16,
    pub calor_desgaste_pct: u16,
    pub altitude_limiar_m: u16,
    pub altitude_visitante_bps: u16,
    pub altitude_desgaste_pct: u16,
    /// Exigências por divisão para jogo oficial: capacidade mínima e
    /// iluminação; sem elas o clube joga em estádio emprestado e perde parte
    /// da renda.
    pub exigencia_capacidade: [u32; 5],
    pub exigencia_iluminacao: [bool; 5],
    pub perda_emprestado_bps: u16,
    /// Estádio do pack com ao menos tantos lugares já tem iluminação.
    pub iluminacao_capacidade: u32,
    /// Aluguel para shows em data livre (sem jogo a `show_folga_dias`): chance
    /// por dia da diretoria e, com o aluguel liberado, a maior; renda por
    /// lugar.
    pub show_diretoria_bps: u16,
    pub show_liberado_bps: u16,
    pub show_por_lugar: i64,
    pub show_folga_dias: u8,
}

impl Default for RegrasEstadio {
    fn default() -> Self {
        Self {
            setores_bps: [6_000, 2_500, 500, 1_000],
            preco_setor_pct: [70, 150, 500, 100],
            elasticidade_bps: 8_000,
            socios_bps: [2_500, 1_500, 1_000, 500, 300],
            desconto_socio_bps: 3_000,
            jogos_fase: 5,
            fase_por_ponto_bps: 400,
            visitante_bps: 3_000,
            amistoso_bps: 5_000,
            casa_base_bps: 200,
            casa_lotacao_bps: 300,
            casa_publico_bps: 200,
            casa_publico_ref: 50_000,
            caro_pct: 130,
            barato_pct: 80,
            torcida_caro: -2,
            torcida_barato: 1,
            preco_max_pct: 500,
            obras: [
                obra(2_000_000, 1_500, 180, 5_000, 2_000),
                obra(1_000_000, 3_000, 150, 2_000, 2_000),
                obra(1_000_000, 20_000, 120, 200, 3_000),
                obra(15_000_000, 0, 240, 0, 1_000),
                obra(1_500_000, 0, 30, 0, 0),
                obra(3_000_000, 0, 60, 0, 0),
                obra(5_000_000, 0, 180, 0, 0),
                obra(4_000_000, 0, 180, 0, 0),
            ],
            nivel_max: 3,
            ct_pontos: 1,
            base_potencial: 3,
            base_juniores: 1,
            gramado_teto: 90,
            gramado_jogo: 3,
            gramado_sequencia: 2,
            sequencia_dias: 3,
            gramado_chuva: 2,
            gramado_chuva_forte: 4,
            gramado_show: 15,
            recuperacao_dias: [4, 2, 1],
            manutencao_pct: [50, 100, 200],
            gramado_limiar: 60,
            gramado_tecnica_bps: 15,
            gramado_variancia_bps: 10,
            gramado_lesao_bps: 200,
            gramado_publico_bps: 50,
            chuva_bps: [
                2_300, 2_300, 2_000, 1_500, 900, 600, 500, 500, 700, 1_300, 1_700, 2_100,
            ],
            chuva_forte_bps: [
                1_200, 1_200, 1_000, 500, 300, 200, 100, 100, 300, 500, 800, 1_100,
            ],
            calor_bps: [
                2_500, 2_500, 2_000, 1_000, 300, 0, 0, 300, 800, 1_200, 1_800, 2_200,
            ],
            chuva_precisao_bps: 100,
            chuva_forte_precisao_bps: 300,
            chuva_forte_falta_bps: 300,
            chuva_publico_bps: 1_000,
            calor_visitante_bps: 200,
            calor_desgaste_pct: 15,
            altitude_limiar_m: 2_000,
            altitude_visitante_bps: 300,
            altitude_desgaste_pct: 30,
            exigencia_capacidade: [15_000, 10_000, 5_000, 2_000, 0],
            exigencia_iluminacao: [true, true, true, false, false],
            perda_emprestado_bps: 4_000,
            iluminacao_capacidade: 10_000,
            show_diretoria_bps: 30,
            show_liberado_bps: 150,
            show_por_lugar: 500,
            show_folga_dias: 3,
        }
    }
}

/// Story 12.2: as obras, na ordem de [`TipoObra::ALL`].
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum TipoObra {
    AmpliacaoArquibancada,
    AmpliacaoCadeiras,
    Camarotes,
    Cobertura,
    Gramado,
    Iluminacao,
    Ct,
    Base,
}

impl TipoObra {
    pub const ALL: [Self; 8] = [
        Self::AmpliacaoArquibancada,
        Self::AmpliacaoCadeiras,
        Self::Camarotes,
        Self::Cobertura,
        Self::Gramado,
        Self::Iluminacao,
        Self::Ct,
        Self::Base,
    ];

    pub fn indice(self) -> usize {
        self as usize
    }
}

/// Custo, prazo e efeito de uma obra.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObraDef {
    /// Custo fixo, em centavos; CT e base multiplicam pelo nível alvo.
    pub custo: i64,
    /// Custo por lugar novo, em centavos.
    pub custo_por_lugar: i64,
    pub dias: u16,
    /// Lugares novos no setor da obra.
    pub lugares: u32,
    /// Lugares do setor fechados durante a obra, em pontos-base.
    pub interdita_bps: u16,
}

/// Uma obra com custos em reais.
const fn obra(
    reais: i64,
    reais_por_lugar: i64,
    dias: u16,
    lugares: u32,
    interdita_bps: u16,
) -> ObraDef {
    ObraDef {
        custo: reais * 100,
        custo_por_lugar: reais_por_lugar * 100,
        dias,
        lugares,
        interdita_bps,
    }
}
