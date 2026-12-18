use serde::{Deserialize, Serialize};
use uaifoot_rules::{FormationId, PlayStyle, Position};

use crate::{ClubId, CompetitionId, Money, NameId, NationId, Slug};

/// Quem comanda o tecnico.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Controle {
    Usuario,
    Ia,
}

/// Licenca CBF, em ordem crescente.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Licenca {
    C,
    B,
    A,
    Pro,
}

impl Licenca {
    /// `0` (C) a `3` (Pro), o indice das regras de licenca.
    pub const fn nivel(self) -> u8 {
        self as u8
    }

    /// O nivel acima; `None` em Pro.
    pub const fn proxima(self) -> Option<Self> {
        match self {
            Self::C => Some(Self::B),
            Self::B => Some(Self::A),
            Self::A => Some(Self::Pro),
            Self::Pro => None,
        }
    }

    /// O nivel abaixo; C fica em C.
    pub const fn anterior(self) -> Self {
        match self {
            Self::C | Self::B => Self::C,
            Self::A => Self::B,
            Self::Pro => Self::A,
        }
    }
}

/// Nivel que o tecnico alcancou como atleta.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum NivelPassado {
    Amador,
    Profissional,
    Internacional,
}

/// Passado como atleta e a posicao em que jogava.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PassadoAtleta {
    pub posicao: Position,
    pub nivel: NivelPassado,
}

/// Os atributos do tecnico, cada um em `1..=20`: os seis da ficha e a
/// lideranca (item 11 da 4.3).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AtributosTecnico {
    pub tatica: u8,
    pub leitura_de_jogo: u8,
    pub motivacao: u8,
    pub gestao_de_elenco: u8,
    pub desenvolvimento: u8,
    pub negociacao: u8,
    /// Item 11 da 4.3 (17/12/2026): segura a moral do elenco nas derrotas
    /// ([`crate::career::cursos::efeito_no_time`]). Fora da soma da ficha:
    /// nasce em [`LIDERANCA_INICIAL`] e sobe com pontos livres e cursos.
    #[serde(default = "lideranca_inicial")]
    pub lideranca: u8,
}

/// Item 11: a lideranca de um tecnico novo, fora dos pontos da ficha.
pub const LIDERANCA_INICIAL: u8 = 5;

fn lideranca_inicial() -> u8 {
    LIDERANCA_INICIAL
}

impl AtributosTecnico {
    /// Os sete atributos, mutaveis, na ordem de [`Self::todos`].
    pub fn todos_mut(&mut self) -> [&mut u8; 7] {
        [
            &mut self.tatica,
            &mut self.leitura_de_jogo,
            &mut self.motivacao,
            &mut self.gestao_de_elenco,
            &mut self.desenvolvimento,
            &mut self.negociacao,
            &mut self.lideranca,
        ]
    }

    /// Nome e valor dos sete atributos: os da [`Self::lista`] e a lideranca
    /// no fim. E a ordem dos pontos de `PedidoCarreira`.
    pub fn todos(&self) -> [(&'static str, u8); 7] {
        let [a, b, c, d, e, f] = self.lista();
        [a, b, c, d, e, f, ("lideranca", self.lideranca)]
    }

    /// Nome e valor dos seis atributos da ficha (os que somam os pontos da
    /// criacao), em ordem fixa.
    pub fn lista(&self) -> [(&'static str, u8); 6] {
        [
            ("tatica", self.tatica),
            ("leitura_de_jogo", self.leitura_de_jogo),
            ("motivacao", self.motivacao),
            ("gestao_de_elenco", self.gestao_de_elenco),
            ("desenvolvimento", self.desenvolvimento),
            ("negociacao", self.negociacao),
        ]
    }
}

/// O que o tecnico pede de um clube.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Pretensoes {
    /// Salario anual minimo.
    pub salario: Money,
    /// Pior divisao que aceita (`1` = so a elite).
    pub divisao_minima: u8,
}

/// Ficha criada pelo usuario. `apresentacao` e so texto: nenhum calculo a le.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Ficha {
    pub nome: String,
    pub idade: u8,
    pub nacionalidade: NationId,
    /// UF de nascimento.
    pub estado_natal: String,
    pub passado: Option<PassadoAtleta>,
    pub licenca: Licenca,
    pub estilo: PlayStyle,
    pub formacao_preferida: FormationId,
    pub pretensoes: Pretensoes,
    pub apresentacao: String,
    pub selecao_alvo: Option<NationId>,
    pub atributos: AtributosTecnico,
}

/// Tecnico, do usuario ou da IA.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Coach {
    pub origem: Option<Slug>,
    pub nome: NameId,
    /// Nacionalidade.
    pub pais: NationId,
    /// Atributo Tatica, `1..=20`: amplia o bonus de encaixe das formacoes.
    pub tatica: u8,
    pub controle: Controle,
    /// So os tecnicos criados por ficha a tem; os do pack ficam sem.
    pub ficha: Option<Ficha>,
    /// Pontos-base, `0..=10_000`.
    pub reputacao: u16,
    /// Selecao-alvo da ficha, registrada como objetivo.
    pub objetivo_selecao: Option<NationId>,
    /// Reputacao de fidelidade, pontos-base `0..=10_000`; cai ao trocar de
    /// clube empregado.
    pub fidelidade: u16,
    /// Salario anual de mercado, em centavos; so deltas do ranking o movem.
    pub salario_mercado: Money,
    pub ranking: RankingTecnico,
}

/// O que o tecnico fez numa temporada, insumo do ranking mensal.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct DesempenhoTemporada {
    pub temporada: u16,
    /// Vitorias ponderadas por forca do adversario e competicao, em milesimos.
    pub vitorias_ponderadas: i64,
    pub titulos: u16,
    pub acessos: u16,
    pub superacoes: u16,
    /// K6 (auditoria 16/12, tela 46): cada competicao ganha na temporada e o
    /// clube que o tecnico dirigia na virada, para usuario e IA. Em ordem de
    /// competicao. `titulos` segue a contagem do ranking.
    #[serde(default)]
    pub conquistas: Vec<TituloTecnico>,
}

/// K6: um titulo do tecnico.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct TituloTecnico {
    pub competicao: CompetitionId,
    pub clube: ClubId,
}

/// Posicao no ranking nacional de tecnicos e historico por temporada.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct RankingTecnico {
    /// Pontuacao do ultimo calculo, em milesimos.
    pub pontos: i64,
    /// `1`-based; `0` ate o primeiro calculo.
    pub posicao: u32,
    pub posicao_anterior: u32,
    /// Em ordem crescente de temporada.
    pub historico: Vec<DesempenhoTemporada>,
}

impl RankingTecnico {
    /// A linha da temporada, criada se faltar.
    pub fn temporada_mut(&mut self, temporada: u16) -> &mut DesempenhoTemporada {
        let i = match self.historico.iter().position(|d| d.temporada >= temporada) {
            Some(i) if self.historico[i].temporada == temporada => i,
            Some(i) => {
                self.historico.insert(
                    i,
                    DesempenhoTemporada {
                        temporada,
                        ..Default::default()
                    },
                );
                i
            }
            None => {
                self.historico.push(DesempenhoTemporada {
                    temporada,
                    ..Default::default()
                });
                self.historico.len() - 1
            }
        };
        &mut self.historico[i]
    }
}
