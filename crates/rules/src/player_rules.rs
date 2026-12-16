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

/// Tabela inteira de recuperacao diaria, janela de forma recente e deltas de
/// moral por resultado e participacao.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecoveryRules {
    /// Quatro faixas inclusivas `(min, max)` de resistencia cobrindo `1..=99`.
    pub faixas_resistencia: [(u8, u8); 4],
    /// Quatro faixas inclusivas `(min, max)` de idade cobrindo `0..=99`.
    pub faixas_idade: [(u8, u8); 4],
    /// Ganho diario de condicao em dia sem jogo: `[faixa_resistencia][faixa_idade]`.
    pub ganho_condicao: [[u8; 4]; 4],
    /// Quantidade de ultimas notas validas usadas no calculo da forma (`1..=20`).
    pub janela_forma: u8,
    pub delta_moral_vitoria: i8,
    pub delta_moral_derrota: i8,
    pub delta_moral_titular: i8,
    pub delta_moral_banco: i8,
    /// Story 10.3: risco extra de lesão pela sequência de jogos.
    #[serde(default)]
    pub lesao: RegrasLesao,
}

/// Story 10.3: quanto a sequência de jogos e o treino aumentam o risco de lesão.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegrasLesao {
    /// Dois jogos a no máximo este intervalo, em dias, contam como sequência.
    pub janela_dias: u8,
    /// Risco extra por jogo anterior da sequência, em pontos-base sobre a chance base.
    pub acrescimo_por_jogo_bps: u16,
    /// Jogos da sequência que ainda somam risco.
    pub teto_jogos: u8,
}

impl Default for RegrasLesao {
    fn default() -> Self {
        Self {
            janela_dias: 4,
            acrescimo_por_jogo_bps: 2_500,
            teto_jogos: 4,
        }
    }
}

impl RegrasLesao {
    /// Acréscimo em pontos-base para quem chega com `jogos` jogos seguidos.
    pub fn acrescimo_bps(&self, jogos: u8) -> u32 {
        u32::from(jogos.min(self.teto_jogos)) * u32::from(self.acrescimo_por_jogo_bps)
    }
}

impl Default for RecoveryRules {
    fn default() -> Self {
        Self {
            faixas_resistencia: [(1, 49), (50, 69), (70, 84), (85, 99)],
            faixas_idade: [(0, 23), (24, 28), (29, 32), (33, 99)],
            ganho_condicao: [
                [16, 14, 11, 8],
                [19, 17, 14, 10],
                [22, 20, 16, 12],
                [26, 23, 19, 15],
            ],
            janela_forma: 5,
            delta_moral_vitoria: 2,
            delta_moral_derrota: -2,
            delta_moral_titular: 1,
            delta_moral_banco: -1,
            lesao: RegrasLesao::default(),
        }
    }
}

impl RecoveryRules {
    /// Ganho inteiro de condicao para `(resistencia, idade)` na tabela.
    pub fn ganho_condicao_para(&self, resistencia: u8, idade: u8) -> u8 {
        let r_idx = band_index(&self.faixas_resistencia, resistencia);
        let i_idx = band_index(&self.faixas_idade, idade);
        self.ganho_condicao[r_idx][i_idx]
    }
}

fn band_index(faixas: &[(u8, u8); 4], valor: u8) -> usize {
    if let Some(idx) = faixas
        .iter()
        .position(|&(min, max)| (min..=max).contains(&valor))
    {
        return idx;
    }
    if valor < faixas[0].0 { 0 } else { 3 }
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
    /// Tabela de recuperacao diaria, janela de forma e deltas de moral.
    pub recuperacao: RecoveryRules,
    /// Perda, em pontos-base, de quem e natural da posicao da chave externa
    /// jogando na da chave interna (`Docs/regras-posicoes-taticas.md`, 3.1).
    /// Par ausente e proibido fora de emergencia; goleiro so com goleiro.
    /// Vazia: a matriz fica desligada e vale so [`Self::perdas_bps`].
    #[serde(default)]
    pub compatibilidade: BTreeMap<Position, BTreeMap<Position, u16>>,
    /// Perda de quem atravessa a fronteira goleiro/linha (ou um par ausente
    /// da matriz): so para nao deixar o gol vazio.
    #[serde(default = "perda_emergencia_padrao")]
    pub perda_emergencia_bps: u16,
}

/// 60%: jogador de linha no gol ou goleiro na linha (3.1).
fn perda_emergencia_padrao() -> u16 {
    6_000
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

/// Tabela inteira de pontuacao de notas pos-jogo (em centesimos de ponto:
/// `550` = `5,5`, `150` = `+1,5`, `10` = `+0,1`) e efeitos de moral.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RatingTableDef {
    /// Nota base antes dos ajustes por forca e lances (`550` = `5,5`).
    pub base: i16,
    /// Forca de referencia para a base (`72`).
    pub forca_referencia: u8,
    /// Passo de forca para cada ajuste da base (`5` pontos).
    pub passo_forca: u8,
    /// Ajuste na base por passo de forca (`50` = `0,5`).
    pub ajuste_por_passo_forca: i16,
    /// Minutos minimos para receber nota sem lance decisivo (`15`).
    pub min_minutos_avaliacao: u8,
    /// Condicao final abaixo da qual aplica penalidade (`40`).
    pub limiar_condicao_baixa: u8,
    pub gol: i16,
    pub assistencia: i16,
    pub penalti_sofrido: i16,
    pub finalizacao_no_alvo: i16,
    pub desarme: i16,
    pub corte: i16,
    pub passe_chave: i16,
    pub cruzamento: i16,
    pub falta_sofrida: i16,
    pub defesa_goleiro: i16,
    pub gol_sofrido_goleiro: i16,
    pub gol_sofrido_defensor: i16,
    pub penalti_perdido: i16,
    pub falta_cometida: i16,
    pub cartao_amarelo: i16,
    pub expulsao: i16,
    pub gol_contra: i16,
    pub vitoria: i16,
    pub derrota: i16,
    pub condicao_baixa: i16,
    /// Piso da nota em centesimos (`50` = `0,5`).
    pub nota_minima: i16,
    /// Teto da nota em centesimos (`1000` = `10,0`).
    pub nota_maxima: i16,
    /// Nota minima (em meias estrelas: `16` = `8,0`) para subir moral e entrar na selecao da rodada.
    pub moral_nota_alta_limiar_meias: u8,
    /// Delta de moral por nota alta (`+1`).
    pub moral_nota_alta_delta: i8,
    /// Delta de moral por ser eleito craque do jogo (`+1`).
    pub moral_craque_delta: i8,
    /// Nota maxima (em meias estrelas: `8` = `4,0`) para reduzir moral.
    pub moral_nota_baixa_limiar_meias: u8,
    /// Delta de moral por nota baixa (`-1`).
    pub moral_nota_baixa_delta: i8,
    /// Minimo de jogos avaliados para exibir a media da temporada (`10`).
    pub min_jogos_media_temporada: u16,
}

impl Default for RatingTableDef {
    fn default() -> Self {
        Self {
            base: 550,
            forca_referencia: 72,
            passo_forca: 5,
            ajuste_por_passo_forca: 50,
            min_minutos_avaliacao: 15,
            limiar_condicao_baixa: 40,
            gol: 150,
            assistencia: 100,
            penalti_sofrido: 50,
            finalizacao_no_alvo: 25,
            desarme: 25,
            corte: 25,
            passe_chave: 10,
            cruzamento: 10,
            falta_sofrida: 10,
            defesa_goleiro: 50,
            gol_sofrido_goleiro: -50,
            gol_sofrido_defensor: -25,
            penalti_perdido: -100,
            falta_cometida: -10,
            cartao_amarelo: -50,
            expulsao: -200,
            gol_contra: -150,
            vitoria: 50,
            derrota: -50,
            condicao_baixa: -50,
            nota_minima: 50,
            nota_maxima: 1_000,
            moral_nota_alta_limiar_meias: 16,
            moral_nota_alta_delta: 1,
            moral_craque_delta: 1,
            moral_nota_baixa_limiar_meias: 8,
            moral_nota_baixa_delta: -1,
            min_jogos_media_temporada: 10,
        }
    }
}
