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
    /// Confianca da diretoria e da torcida: limiares, perfis e pesos.
    #[serde(default)]
    pub confianca: ConfiancaRules,
    /// Danca das cadeiras: mercado de tecnicos da IA.
    #[serde(default)]
    pub ia: IaRules,
    /// Ranking mensal de tecnicos: pesos da pontuacao, reputacao e salario.
    #[serde(default)]
    pub ranking_tecnicos: CoachRankingWeights,
    /// Cargo vago de selecao: reputacao exigida, nacionalidade e resfriamento.
    #[serde(default)]
    pub selecao: SelecaoRules,
    /// Cursos e taxa anual da licenca, pagos do patrimonio do tecnico.
    #[serde(default)]
    pub licenca: LicencaRules,
    /// Evolucao anual dos atributos do tecnico (Story 14.1).
    #[serde(default)]
    pub evolucao: EvolucaoRules,
    /// Premios mensais e anuais (Story 14.3).
    #[serde(default)]
    pub premios: PremiosRules,
    /// Candidatura a vagas abertas (FR-53).
    #[serde(default)]
    pub candidatura: CandidaturaRules,
    /// Itens 10 a 12 da 4.3 (17/12/2026): cursos de habilitacao e de
    /// atributo e o auxiliar, pagos do patrimonio do tecnico.
    #[serde(default)]
    pub cursos: CursosRules,
}

/// Itens 10 a 12 da 4.3: custo (centavos) e duracao (dias) dos cursos que nao
/// sao de licenca e do auxiliar. Tudo sai do patrimonio do tecnico, nunca do
/// caixa do clube.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct CursosRules {
    /// Curso que habilita a treinar selecoes.
    pub selecoes_custo: i64,
    pub selecoes_dias: u16,
    /// Licenca minima (nivel `0` = C a `3` = Pro) para se inscrever.
    pub selecoes_licenca_minima: u8,
    /// Curso que habilita a treinar clubes de outro pais.
    pub exterior_custo: i64,
    pub exterior_dias: u16,
    pub exterior_licenca_minima: u8,
    /// Curso de um atributo: soma `atributo_pontos` a ele, ate o teto da
    /// evolucao. Repetivel.
    pub atributo_custo: i64,
    pub atributo_dias: u16,
    pub atributo_pontos: u8,
    /// Contratar (ou trocar) o auxiliar, que comeca no nivel 1.
    pub auxiliar_contratacao: i64,
    /// Curso do auxiliar: sobe um nivel, ate `auxiliar_nivel_max`; o custo
    /// vale por nivel de destino.
    pub auxiliar_curso_custo_por_nivel: i64,
    pub auxiliar_curso_dias: u16,
    pub auxiliar_nivel_max: u8,
}

impl Default for CursosRules {
    fn default() -> Self {
        // da mesma ordem dos cursos de licenca (B custa R$ 15 mil)
        Self {
            selecoes_custo: 6_000_000,
            selecoes_dias: 120,
            selecoes_licenca_minima: 2,
            exterior_custo: 3_000_000,
            exterior_dias: 90,
            exterior_licenca_minima: 1,
            atributo_custo: 1_000_000,
            atributo_dias: 60,
            atributo_pontos: 2,
            auxiliar_contratacao: 500_000,
            auxiliar_curso_custo_por_nivel: 400_000,
            auxiliar_curso_dias: 45,
            auxiliar_nivel_max: 5,
        }
    }
}

/// Candidatura a vagas abertas de clube e selecao (FR-53).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct CandidaturaRules {
    /// Dias que a vaga fica aberta a candidatura antes de a IA a preencher;
    /// `0` = a IA contrata no dia.
    pub espera_dias: u16,
    /// Pontos de reputacao que cada titulo da carreira soma a candidatura.
    pub bonus_por_titulo: u16,
    /// Pontos de reputacao que cada premio do tecnico soma.
    pub bonus_por_premio: u16,
    /// Dias que o aviso de recusa fica na Caixa de entrada.
    pub aviso_prazo_dias: u16,
}

impl Default for CandidaturaRules {
    fn default() -> Self {
        Self {
            espera_dias: 0,
            bonus_por_titulo: 200,
            bonus_por_premio: 100,
            aviso_prazo_dias: 7,
        }
    }
}

/// Premios de tecnicos, clubes, paises e jogadores (Story 14.3, FR-34). Tudo
/// inteiro; medias em centesimos e forca em pontos-base.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct PremiosRules {
    /// Quanto um titulo vale, em pontos de jogo (3 por vitoria), na nota de
    /// tecnicos, clubes e paises.
    pub titulo_pontos: u32,
    /// Temporadas no ranking ate as quais o tecnico concorre a revelacao.
    pub revelacao_max_temporadas: u8,
    /// Jogos avaliados minimos para concorrer aos premios de jogador.
    pub jogador_min_jogos: u16,
    /// Titulo de Craque: forca efetiva na posicao natural, em pontos-base.
    pub craque_forca_bps: u16,
    /// Titulo de Craque: media da temporada, em centesimos...
    pub craque_media: u16,
    /// ... com ao menos estes jogos avaliados.
    pub craque_min_jogos: u16,
}

impl Default for PremiosRules {
    fn default() -> Self {
        Self {
            titulo_pontos: 30,
            revelacao_max_temporadas: 3,
            jogador_min_jogos: 10,
            craque_forca_bps: 8_500,
            craque_media: 800,
            craque_min_jogos: 15,
        }
    }
}

/// Evolucao dos atributos do tecnico com a experiencia (Story 14.1, FR-34):
/// na virada, cada tecnico ganha pontos pelos jogos e titulos da temporada.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct EvolucaoRules {
    /// Jogos dirigidos na temporada que valem um ponto de atributo.
    pub jogos_por_ponto: u16,
    /// Pontos de atributo por titulo da temporada.
    pub pontos_por_titulo: u8,
    /// Teto de cada atributo.
    pub teto: u8,
}

impl Default for EvolucaoRules {
    fn default() -> Self {
        Self {
            jogos_por_ponto: 20,
            pontos_por_titulo: 1,
            teto: 20,
        }
    }
}

impl EvolucaoRules {
    /// Os pontos de uma temporada com `jogos` dirigidos e `titulos`.
    pub fn pontos(&self, jogos: u16, titulos: u16) -> u16 {
        (jogos / self.jogos_por_ponto.max(1))
            .saturating_add(titulos.saturating_mul(u16::from(self.pontos_por_titulo)))
    }
}

/// Um valor inteiro por nivel de licenca.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValorPorLicenca {
    pub c: i64,
    pub b: i64,
    pub a: i64,
    pub pro: i64,
}

impl ValorPorLicenca {
    /// O valor do nivel `0` (C) a `3` (Pro); acima de `3`, o de Pro.
    pub fn do_nivel(&self, nivel: u8) -> i64 {
        match nivel {
            0 => self.c,
            1 => self.b,
            2 => self.a,
            _ => self.pro,
        }
    }
}

/// Cursos de licenca (Story 14.2) e taxa anual (FR-57). Niveis: `0` = C,
/// `1` = B, `2` = A, `3` = Pro.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct LicencaRules {
    /// Taxa anual para manter cada nivel enquanto empregado, em centavos.
    pub taxa_anual: ValorPorLicenca,
    /// Custo do curso que leva ao nivel (o de C nao se usa), em centavos.
    pub curso_custo: ValorPorLicenca,
    /// Duracao do curso que leva ao nivel, em meses de 30 dias.
    pub curso_meses: ValorPorLicenca,
    /// Pontos que cada atributo do tecnico ganha ao concluir um curso.
    pub curso_pontos_atributo: u8,
    /// Dias que o aviso da taxa em atraso fica aberto na Caixa de entrada.
    pub aviso_prazo_dias: u16,
    /// Licenca minima (nivel) para receber proposta de cada divisao; divisao
    /// ausente nao exige nada.
    pub minima_por_divisao: BTreeMap<u8, u8>,
    /// Dias entre as aulas do curso, contados para tras a partir da
    /// conclusao; nesses dias o auxiliar comanda o jogo do clube. `0` = sem
    /// ausencia.
    pub curso_ausencia_dias: u16,
}

impl Default for LicencaRules {
    fn default() -> Self {
        Self {
            taxa_anual: ValorPorLicenca {
                c: 50_000,
                b: 150_000,
                a: 400_000,
                pro: 1_000_000,
            },
            curso_custo: ValorPorLicenca {
                c: 0,
                b: 1_500_000,
                a: 4_000_000,
                pro: 10_000_000,
            },
            curso_meses: ValorPorLicenca {
                c: 0,
                b: 3,
                a: 6,
                pro: 12,
            },
            curso_pontos_atributo: 1,
            aviso_prazo_dias: 30,
            minima_por_divisao: BTreeMap::new(),
            curso_ausencia_dias: 30,
        }
    }
}

/// Convite de selecao por reputacao. Tudo inteiro; `*_bps` sao pontos-base.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SelecaoRules {
    /// Reputacao exigida de uma selecao de forca `0`.
    pub reputacao_base: u16,
    /// Reputacao exigida a mais por ponto de forca (`1..=100`).
    pub reputacao_por_forca: u16,
    /// Pontos de reputacao somados ao candidato do proprio pais da selecao.
    pub bonus_nacionalidade: u16,
    /// Dias, a partir da recusa, em que a selecao desconfia do usuario.
    pub resfriamento_dias: u16,
    /// Dentro do resfriamento, a chance de novo convite cai este tanto.
    pub penalidade_bps: u16,
    /// Dias que o convite fica aberto antes de a politica padrao recusar.
    pub prazo_dias: u16,
    /// Duracao do contrato: o ciclo de Copa.
    pub duracao_anos: u8,
    /// Salario anual, em centavos, por ponto de forca da selecao.
    pub salario_por_forca: i64,
    /// Menor lista de convocados aceita.
    pub convocacao_min: u8,
    /// Maior lista de convocados aceita.
    pub convocacao_max: u8,
    /// Goleiros que a lista precisa ter, no minimo.
    pub convocacao_goleiros_min: u8,
    /// Dias antes da janela FIFA em que o prazo de convocacao abre.
    pub convocacao_antecedencia_dias: u16,
    /// Lesao restante (dias) acima da qual o atleta nao pode ser convocado.
    pub convocacao_lesao_max_dias: u16,
    /// Delta da confianca da diretoria por convocado do proprio clube.
    pub convocacao_proprio_diretoria: i32,
    /// Delta da confianca da torcida por convocado do proprio clube.
    pub convocacao_proprio_torcida: i32,
}

impl Default for SelecaoRules {
    fn default() -> Self {
        Self {
            reputacao_base: 1_000,
            reputacao_por_forca: 60,
            bonus_nacionalidade: 1_500,
            resfriamento_dias: 365,
            penalidade_bps: 7_500,
            prazo_dias: 7,
            duracao_anos: 4,
            salario_por_forca: 6_000_000,
            convocacao_min: 18,
            convocacao_max: 23,
            convocacao_goleiros_min: 2,
            convocacao_antecedencia_dias: 7,
            convocacao_lesao_max_dias: 7,
            convocacao_proprio_diretoria: -3,
            convocacao_proprio_torcida: -2,
        }
    }
}

impl SelecaoRules {
    /// Reputacao minima (pontos-base, presa em `10_000`) para a selecao de
    /// `forca` considerar um tecnico.
    pub fn required_reputation(&self, forca: u8) -> u16 {
        let total =
            u32::from(self.reputacao_base) + u32::from(self.reputacao_por_forca) * u32::from(forca);
        total.min(10_000) as u16
    }

    /// Bonus de reputacao do tecnico de `pais_do_tecnico` para a selecao.
    pub fn nation_affinity_bonus(&self, mesmo_pais: bool) -> u16 {
        if mesmo_pais {
            self.bonus_nacionalidade
        } else {
            0
        }
    }
}

/// Ranking nacional de tecnicos (todo dia 1o). Pontuacao em milesimos inteiros;
/// os `*_pct` sao percentuais (`100` = sem ajuste) e os `*_bp` pontos-base.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct CoachRankingWeights {
    /// Pontos de uma vitoria contra adversario de forca igual, em liga.
    pub vitoria_pontos: i64,
    /// Cada ponto-base de forca do adversario acima (ou abaixo) do clube vale
    /// `1 / divisor` por cento sobre a vitoria.
    pub forca_adversario_divisor_bps: u32,
    pub forca_adversario_max_pct: i32,
    /// Peso da competicao sobre a vitoria.
    pub peso_liga_pct: i32,
    pub peso_copa_pct: i32,
    pub peso_classico_pct: i32,
    pub peso_amistoso_pct: i32,
    pub titulo_pontos: i64,
    pub acesso_pontos: i64,
    pub superacao_pontos: i64,
    /// Obsoletos desde o item 27 de 16/12/2026 (o decaimento por ano,
    /// `decaimento_bps`, os substitui); ficam para os packs que ainda os
    /// trazem.
    pub peso_ultimas_duas_temporadas_bp: u32,
    pub peso_anteriores_bp: u32,
    /// Item 27: peso (pontos-base) de cada temporada em relacao a seguinte; a
    /// atual vale `10_000`, a anterior `decaimento_bps`, a de antes o
    /// quadrado, e assim por diante. 6_000: um titulo de tres anos atras vale
    /// pouco mais de um terco do deste ano.
    pub decaimento_bps: u32,
    /// Item 27: nivel da competicao (%) sobre jogos e titulos, por divisao da
    /// liga (`[0]` = elite). O campeao da Serie A vale quase tres vezes o da
    /// Serie D, com o mesmo aproveitamento.
    pub peso_divisao_pct: Vec<i32>,
    /// Estaduais (competicao com `estado`), em %.
    pub peso_estadual_pct: i32,
    /// Copa nacional (nem liga, nem estadual, nem continental), em %.
    pub peso_copa_nacional_pct: i32,
    /// Continentais, em %.
    pub peso_continental_pct: i32,
    /// Obsoleto desde o item 13 da 4.3 (17/12/2026): a reputacao-alvo sai da
    /// posicao no ranking, nao da pontuacao absoluta. Fica para os packs que
    /// ainda o trazem.
    pub pontos_para_reputacao_maxima: i64,
    /// Maximo que a reputacao se move por mes (pontos-base).
    pub passo_reputacao_max: u16,
    /// Salario de mercado anual, em centavos, por ponto-base de reputacao.
    pub salario_por_reputacao: i64,
}

impl Default for CoachRankingWeights {
    fn default() -> Self {
        Self {
            vitoria_pontos: 3_000,
            forca_adversario_divisor_bps: 100,
            forca_adversario_max_pct: 50,
            peso_liga_pct: 100,
            peso_copa_pct: 130,
            peso_classico_pct: 120,
            peso_amistoso_pct: 10,
            titulo_pontos: 30_000,
            acesso_pontos: 15_000,
            superacao_pontos: 10_000,
            peso_ultimas_duas_temporadas_bp: 15_000,
            peso_anteriores_bp: 5_000,
            decaimento_bps: 6_000,
            peso_divisao_pct: vec![100, 70, 50, 35],
            peso_estadual_pct: 30,
            peso_copa_nacional_pct: 90,
            peso_continental_pct: 150,
            pontos_para_reputacao_maxima: 400_000,
            passo_reputacao_max: 100,
            salario_por_reputacao: 20_000,
        }
    }
}

/// Mercado de tecnicos da IA: piso de livres, espera pela proposta ao usuario,
/// compatibilidade e geracao de reposicao. Tudo inteiro.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct IaRules {
    /// Tecnicos livres da IA que o mercado deve manter.
    pub minimo_livres: u16,
    /// Dias que a vaga espera a resposta do usuario antes de a IA contratar.
    pub espera_proposta_dias: u8,
    /// Proximidade minima (pontos-base) entre a reputacao do tecnico e a da
    /// faixa do clube para a IA o considerar compativel.
    pub compat_min_bps: u16,
    /// Reputacao (pontos-base) e atributo Tatica dos tecnicos gerados.
    pub reputacao_gerada_min: u16,
    pub reputacao_gerada_max: u16,
    pub tatica_gerada_min: u8,
    pub tatica_gerada_max: u8,
}

impl Default for IaRules {
    fn default() -> Self {
        Self {
            minimo_livres: 3,
            espera_proposta_dias: 3,
            compat_min_bps: 5_000,
            reputacao_gerada_min: 1_000,
            reputacao_gerada_max: 6_000,
            tatica_gerada_min: 3,
            tatica_gerada_max: 15,
        }
    }
}

/// Perfil da diretoria: a velocidade com que a confianca reage.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum BoardProfile {
    Paciente,
    Exigente,
    Politica,
}

impl BoardProfile {
    /// O perfil do clube, fixo pelo `id` dele.
    // ponytail: derivado do ID; vira dado do pack quando o autor quiser escolher
    pub const fn do_clube(clube: u32) -> Self {
        match clube % 3 {
            0 => Self::Paciente,
            1 => Self::Exigente,
            _ => Self::Politica,
        }
    }
}

/// Calibracao inteira da confianca (marco 0.1: sem financas). Os `*_pct` sao
/// percentuais (`100` = sem ajuste).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ConfiancaRules {
    pub limiar_alerta: u8,
    pub limiar_ultimato: u8,
    pub limiar_demissao: u8,
    /// Jogos do contrato protegidos de ultimato e demissao.
    pub rodadas_protegidas: u8,
    /// Derrota por esta diferenca de gols (ou mais) e goleada.
    pub goleada_margem: u8,
    /// Goleadas sofridas em sequencia que quebram a protecao.
    pub goleadas_para_quebrar: u8,
    /// Meta curta do alerta: pontos em quantos jogos.
    pub alerta_pontos: u8,
    pub alerta_jogos: u8,
    /// Meta do ultimato: pontos nos proximos jogos.
    pub ultimato_pontos: u8,
    pub ultimato_jogos: u8,
    /// Dias que o item da diretoria fica aberto.
    pub prazo_dias: u16,
    pub meta_cumprida_diretoria: i32,
    pub ultimato_cumprido_diretoria: i32,
    pub vitoria_diretoria: i32,
    pub derrota_diretoria: i32,
    pub vitoria_torcida: i32,
    pub derrota_torcida: i32,
    /// Cada ponto-base de diferenca de forca vale `1 / divisor` por cento.
    pub expectativa_divisor_bps: u32,
    pub expectativa_max_pct: i32,
    /// Sequencia (vitorias ou derrotas) a partir da qual pesa mais.
    pub sequencia_min: u8,
    pub sequencia_passo: i32,
    pub sequencia_max: u8,
    pub classico_pct: i32,
    pub paciente_pct: i32,
    pub exigente_pct: i32,
    pub politica_pct: i32,
    /// Alivio das perdas da diretoria apos titulo na temporada anterior.
    pub margem_titulo_pct: i32,
    /// Torcida abaixo disto, no fim da semana, protesta.
    pub protesto_limiar: u8,
    /// Queda do publico por protesto, em pontos-base.
    pub protesto_publico_bps: i32,
    pub protesto_diretoria: i32,
    /// Avaliacao anual da virada.
    pub avaliacao: AvaliacaoRules,
}

impl Default for ConfiancaRules {
    fn default() -> Self {
        Self {
            limiar_alerta: 50,
            limiar_ultimato: 30,
            limiar_demissao: 15,
            rodadas_protegidas: 6,
            goleada_margem: 3,
            goleadas_para_quebrar: 2,
            alerta_pontos: 4,
            alerta_jogos: 3,
            ultimato_pontos: 3,
            ultimato_jogos: 2,
            prazo_dias: 3,
            meta_cumprida_diretoria: 8,
            ultimato_cumprido_diretoria: 15,
            vitoria_diretoria: 4,
            derrota_diretoria: -4,
            vitoria_torcida: 5,
            derrota_torcida: -5,
            expectativa_divisor_bps: 40,
            expectativa_max_pct: 50,
            sequencia_min: 3,
            sequencia_passo: 1,
            sequencia_max: 3,
            classico_pct: 200,
            paciente_pct: 60,
            exigente_pct: 140,
            politica_pct: 100,
            margem_titulo_pct: 30,
            protesto_limiar: 30,
            protesto_publico_bps: 500,
            protesto_diretoria: 3,
            avaliacao: AvaliacaoRules::default(),
        }
    }
}

impl ConfiancaRules {
    pub const fn pct_do_perfil(&self, perfil: BoardProfile) -> i32 {
        match perfil {
            BoardProfile::Paciente => self.paciente_pct,
            BoardProfile::Exigente => self.exigente_pct,
            BoardProfile::Politica => self.politica_pct,
        }
    }
}

/// Avaliacao anual do tecnico (marco 0.1: sem financas). A nota e inteira, em
/// decimos (`0..=100` = `0,0..=10,0`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct AvaliacaoRules {
    /// Pesos relativos do cumprimento da meta e do resultado frente a forca.
    pub peso_meta: u8,
    pub peso_expectativa: u8,
    /// Pontos (de `100`) perdidos por colocacao abaixo da meta.
    pub passo_meta: u8,
    /// Pontos ganhos ou perdidos por colocacao acima ou abaixo da esperada
    /// pela forca do elenco, a partir de `50`.
    pub passo_expectativa: u8,
    /// Nota minima de quem foi campeao.
    pub nota_titulo_min: u8,
    /// Nota a partir da qual a diretoria elogia e endurece a meta.
    pub nota_alta: u8,
    /// Nota abaixo da qual a diretoria reclama e afrouxa a meta.
    pub nota_baixa: u8,
    /// Nota minima para a diretoria querer renovar.
    pub nota_renovacao: u8,
    /// Confianca inicial do novo ciclo para nota `0` e para nota `100`.
    pub confianca_nota_zero: u8,
    pub confianca_nota_maxima: u8,
    /// Bonus de confianca inicial do campeao.
    pub confianca_bonus_titulo: u8,
}

impl Default for AvaliacaoRules {
    fn default() -> Self {
        Self {
            peso_meta: 60,
            peso_expectativa: 40,
            passo_meta: 15,
            passo_expectativa: 10,
            nota_titulo_min: 90,
            nota_alta: 80,
            nota_baixa: 40,
            nota_renovacao: 60,
            confianca_nota_zero: 30,
            confianca_nota_maxima: 80,
            confianca_bonus_titulo: 5,
        }
    }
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
    /// Story 18.3 (AD-20): clube do pais do tecnico e, fora dele, da mesma
    /// confederacao.
    pub bonus_pais_natal: u16,
    pub bonus_continente: u16,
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
    /// Divisoes a partir desta (inclusive) trazem clausula de saida: sem multa
    /// ao pedir demissao.
    pub clausula_saida_a_partir_divisao: u8,
    /// Teto de qualquer multa rescisoria, em pontos-base do salario anual.
    pub multa_teto_bps: u16,
    /// Reputacao de fidelidade (pontos-base) perdida ao trocar de clube
    /// empregado.
    pub fidelidade_reducao_bps: u16,
    /// Reputacao (pontos-base) que o tecnico perde ao pedir demissao (tela
    /// 71). `200` = duas vezes o `passo_reputacao_max` do ranking (100 por
    /// mes): o 1,7 → 1,5 do desenho; o ranking volta a puxa-la para a da
    /// pontuacao no ritmo de sempre.
    pub reputacao_demissao_bps: u16,
    /// Desconto da multa de troca a cada contraproposta.
    pub desconto_multa_bps: u16,
    /// Quanto a reputacao do tecnico pode ficar abaixo da do clube que o
    /// procura, empregado, sem perder a proposta.
    pub empregado_folga_reputacao: u16,
    /// Confianca minima da diretoria para sequer ouvir um pedido de renovacao.
    pub renovacao_confianca_min: u8,
    /// Ruido sorteado (`0..=ruido_escore`) somado ao escore de cada clube na
    /// leva de propostas, por seed e data: sem ele a leva era so a ordem do
    /// escore, e o mesmo punhado de clubes voltava a cada demissao.
    pub ruido_escore: u16,
    /// Item 5 de 16/12/2026: reputacao minima (pontos-base, `10_000` = 10,0)
    /// para a leva do desempregado trazer clubes de outros paises do pack. O
    /// padrao e a reputacao da faixa da divisao 3: quem ja serviria a um clube
    /// de Serie C em casa interessa a um clube de fora.
    pub estrangeiro_reputacao_min: u16,
    /// Fatia maxima da leva (pontos-base) reservada a clubes de fora, na
    /// reputacao `10_000`; cresce em linha reta a partir de uma vaga no
    /// `estrangeiro_reputacao_min`. Sem ela, o bonus de pais natal e os
    /// centenas de clubes da casa tiravam os de fora de toda leva.
    pub estrangeiro_fracao_max_bps: u16,
    /// Item 6 de 16/12/2026: desconto no salario (pontos-base) quando a
    /// diretoria aceita tirar a exclusividade na contraproposta. 10%: o
    /// tecnico que divide o tempo com uma selecao vale menos ao clube, e o
    /// desconto fica abaixo da `tolerancia_salario_bps` (15%) para a troca
    /// nao anular a negociacao.
    pub sem_exclusividade_desconto_bps: u16,
    /// Confianca minima da diretoria (0..=100) para liberar o tecnico da
    /// exclusividade no meio do contrato ou para o convite da selecao. O
    /// padrao fica acima do `limiar_alerta` (50): a
    /// diretoria so cede a quem vai bem.
    pub liberacao_confianca_min: u8,
    /// Quanto a reputacao do tecnico pode ficar abaixo da faixa da divisao do
    /// clube e ainda assim a diretoria ceder (pontos-base). Na contraproposta
    /// a folga e zero: o clube so abre mao de quem ja esta no nivel dele.
    pub liberacao_folga_reputacao: u16,
    /// Dias de espera depois de um pedido de liberacao recusado.
    pub liberacao_intervalo_dias: u16,
    /// Confianca da diretoria perdida a cada pedido de liberacao recusado.
    pub liberacao_queda_confianca: u8,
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
            bonus_pais_natal: 1_000,
            bonus_continente: 400,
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
            clausula_saida_a_partir_divisao: 5,
            multa_teto_bps: 5_000,
            fidelidade_reducao_bps: 1_500,
            reputacao_demissao_bps: 200,
            desconto_multa_bps: 2_000,
            empregado_folga_reputacao: 1_500,
            renovacao_confianca_min: 50,
            // da ordem do bonus de estado natal mais o de pais: embaralha os
            // degraus vizinhos do escore sem trazer a divisao errada
            ruido_escore: 2_000,
            estrangeiro_reputacao_min: 4_000,
            estrangeiro_fracao_max_bps: 5_000,
            sem_exclusividade_desconto_bps: 1_000,
            liberacao_confianca_min: 60,
            liberacao_folga_reputacao: 1_000,
            // um mes: a diretoria nao reabre o assunto toda semana
            liberacao_intervalo_dias: 30,
            liberacao_queda_confianca: 3,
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
