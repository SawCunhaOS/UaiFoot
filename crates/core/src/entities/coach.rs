use serde::{Deserialize, Serialize};
use uaifoot_rules::{FormationId, PlayStyle, Position};

use crate::{Money, NameId, NationId, Slug};

/// Quem comanda o tecnico.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Controle {
    Usuario,
    Ia,
}

/// Licenca CBF.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Licenca {
    C,
    B,
    A,
    Pro,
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

/// Os seis atributos do tecnico, cada um em `1..=20`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AtributosTecnico {
    pub tatica: u8,
    pub leitura_de_jogo: u8,
    pub motivacao: u8,
    pub gestao_de_elenco: u8,
    pub desenvolvimento: u8,
    pub negociacao: u8,
}

impl AtributosTecnico {
    /// Nome e valor de cada atributo, em ordem fixa.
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
}
