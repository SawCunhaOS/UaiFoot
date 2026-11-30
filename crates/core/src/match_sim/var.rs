//! Arbitragem: a verdade do lance ([`PlayTruth`]), o apito de campo
//! ([`PlayCall`]), que pode errar, e o protocolo do VAR sobre ele.
//!
//! O apito e a revisao tem streams proprios: ligar o VAR nao muda o que o
//! arbitro marca em campo.

use serde::{Deserialize, Serialize};
use uaifoot_rules::{FaixaSegundos, ReviewablePlay, VarConfig};

use super::{ARBITRAGEM, MatchPhase, MatchState, REVISAO_VAR, stream, tique_atual};
use crate::{ChaCha8Rng, CoreError, GameEventKind, Lance, PlayerId, Referee, Sampling};

// Pesos em pontos-base; a calibragem fina e da Story 2.10.
/// Chance de erro de um arbitro de precisao 100 descansado.
const ERRO_MINIMO: u32 = 100;
/// Acrescimo na chance de erro por ponto de precisao que falta.
const ERRO_POR_PONTO: u32 = 10;
/// Acrescimo aos 90 minutos de um arbitro de condicionamento 0.
const ERRO_DE_CANSACO: u32 = 600;

/// Uma marcacao: o que o lance foi, ou o que se apitou dele.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PlayCall {
    Gol,
    Impedimento,
    SemImpedimento,
    /// A bola saiu na origem do gol.
    BolaFora,
    /// Falta do ataque na origem do gol.
    FaltaNoAtaque,
    Penalti,
    SemPenalti,
    Escanteio,
    TiroDeMeta,
    SemCartao,
    Amarelo(PlayerId),
    /// Vermelho direto.
    Vermelho(PlayerId),
}

impl PlayCall {
    /// Linha, bola fora e escanteio nao sao interpretacao.
    fn factual(self) -> bool {
        self.de_impedimento() || matches!(self, Self::BolaFora | Self::Escanteio | Self::TiroDeMeta)
    }

    fn de_impedimento(self) -> bool {
        matches!(self, Self::Impedimento | Self::SemImpedimento)
    }

    pub(super) fn cartao_de(self) -> Option<PlayerId> {
        match self {
            Self::Amarelo(id) | Self::Vermelho(id) => Some(id),
            _ => None,
        }
    }
}

/// A verdade do lance.
pub type PlayTruth = PlayCall;

/// O desfecho da checagem do VAR.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum VarReviewMode {
    /// Checagem silenciosa sem mudanca.
    SilentConfirm,
    /// Erro factual corrigido sem ida ao monitor.
    FactualOverride,
    /// Erro subjetivo claro revisto no monitor.
    OnFieldMonitor,
}

/// As chaves da competicao numa partida com o VAR efetivo ligado.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VarAtivo {
    pub semiautomatico: bool,
    pub escanteio: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AdjudicationResult {
    pub truth: PlayTruth,
    pub field_call: PlayCall,
    pub final_call: PlayCall,
    /// O modo e os segundos gastos; `None` = o VAR nao checa o lance.
    pub review: Option<(VarReviewMode, u16)>,
}

/// O protocolo do VAR sobre um apito de campo. `var` e `None` com o VAR efetivo
/// desligado.
pub fn adjudicate_play(
    config: &VarConfig,
    var: Option<VarAtivo>,
    tipo: ReviewablePlay,
    truth: PlayTruth,
    field_call: PlayCall,
    rng: &mut ChaCha8Rng,
) -> Result<AdjudicationResult, CoreError> {
    let mut resultado = AdjudicationResult {
        truth,
        field_call,
        final_call: field_call,
        review: None,
    };
    let Some(var) = var.filter(|v| {
        config.lances_revisaveis.contains(&tipo)
            && (tipo != ReviewablePlay::Escanteio || v.escanteio)
    }) else {
        return Ok(resultado);
    };
    let factual = truth.factual() || field_call.factual();
    let (modo, faixa) = if truth == field_call {
        (VarReviewMode::SilentConfirm, config.checagem_silenciosa_s)
    } else if factual {
        let impedimento = truth.de_impedimento() || field_call.de_impedimento();
        let faixa = if impedimento && var.semiautomatico {
            config.semiautomatico_s
        } else if tipo == ReviewablePlay::Escanteio {
            config.escanteio_s
        } else {
            config.correcao_factual_s
        };
        (VarReviewMode::FactualOverride, faixa)
    } else if tipo == ReviewablePlay::IdentidadeErrada || rng.chance_bps(config.erro_claro_bps)? {
        // identidade trocada e sempre um erro claro
        (VarReviewMode::OnFieldMonitor, config.monitor_s)
    } else {
        (VarReviewMode::SilentConfirm, config.checagem_silenciosa_s)
    };
    if modo != VarReviewMode::SilentConfirm {
        resultado.final_call = truth;
    }
    resultado.review = Some((modo, segundos(faixa, rng)?));
    Ok(resultado)
}

fn segundos(faixa: FaixaSegundos, rng: &mut ChaCha8Rng) -> Result<u16, CoreError> {
    let largura = u32::from(faixa.max.saturating_sub(faixa.min)) + 1;
    // `below` devolve menos que `largura`, que cabe em u16 + 1
    Ok(faixa.min.saturating_add(rng.below(largura)? as u16))
}

/// Para que lado o erro pende: o rigor do arbitro favorece punir.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Vies {
    Nenhum,
    Punir,
    Aliviar,
}

/// Os atributos do arbitro escalado.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Arbitro {
    pub precisao: u8,
    pub rigor_cartoes: u8,
    pub condicionamento: u8,
}

impl From<&Referee> for Arbitro {
    fn from(r: &Referee) -> Self {
        Self {
            precisao: r.precisao,
            rigor_cartoes: r.rigor_cartoes,
            condicionamento: r.condicionamento,
        }
    }
}

impl Arbitro {
    /// Chance de errar um lance aos `minuto` minutos jogados, em pontos-base.
    fn chance_de_erro(self, minuto: u8, vies: Vies) -> u16 {
        let falta = |atributo: u8| u32::from(100u8.saturating_sub(atributo));
        let cansaco =
            ERRO_DE_CANSACO * falta(self.condicionamento) * u32::from(minuto.min(90)) / 9_000;
        let base = ERRO_MINIMO + ERRO_POR_PONTO * falta(self.precisao) + cansaco;
        let rigor = u32::from(self.rigor_cartoes.min(100));
        let peso = match vies {
            Vies::Nenhum => 100,
            Vies::Punir => 50 + rigor,
            Vies::Aliviar => 150 - rigor,
        };
        (base * peso / 100).min(10_000) as u16
    }
}

/// O apito de um minuto: julga em campo, passa pelo VAR e soma o tempo gasto.
pub(super) struct Apito {
    arbitro: Option<Arbitro>,
    var: Option<VarAtivo>,
    minuto: u8,
    /// Sorteios da jogada que so existem por causa da arbitragem.
    pub(super) campo: ChaCha8Rng,
    revisao: ChaCha8Rng,
    pub(super) segundos: u16,
}

impl Apito {
    pub(super) fn new(state: &MatchState, seed: u64) -> Self {
        let tique = Some(tique_atual(state));
        let antes = if state.fase == MatchPhase::SegundoTempo {
            45
        } else {
            0
        };
        Self {
            arbitro: state.arbitro,
            var: state.var,
            minuto: state.minuto_do_tempo.saturating_add(antes),
            campo: stream(state, seed, ARBITRAGEM, tique),
            revisao: stream(state, seed, REVISAO_VAR, tique),
            segundos: 0,
        }
    }

    /// Sem arbitro escalado o apito e a verdade, e nada e sorteado.
    pub(super) fn ativo(&self) -> bool {
        self.arbitro.is_some()
    }

    /// A decisao de campo: a verdade ou, se o arbitro errar, `erro`.
    pub(super) fn apitar(
        &mut self,
        truth: PlayTruth,
        erro: PlayCall,
        vies: Vies,
    ) -> Result<PlayCall, CoreError> {
        let Some(arbitro) = self.arbitro else {
            return Ok(truth);
        };
        let errou = self
            .campo
            .chance_bps(arbitro.chance_de_erro(self.minuto, vies))?;
        Ok(if errou { erro } else { truth })
    }

    /// Passa o apito pelo VAR e, se ele mudar algo, emite o evento. Devolve a
    /// decisao que vale.
    pub(super) fn revisar(
        &mut self,
        config: &VarConfig,
        tipo: ReviewablePlay,
        (truth, campo): (PlayTruth, PlayCall),
        lance: Lance,
        eventos: &mut Vec<GameEventKind>,
    ) -> Result<PlayCall, CoreError> {
        if !self.ativo() {
            return Ok(campo);
        }
        let r = adjudicate_play(config, self.var, tipo, truth, campo, &mut self.revisao)?;
        if let Some((modo, segundos)) = r.review {
            self.segundos = self.segundos.saturating_add(segundos);
            if modo != VarReviewMode::SilentConfirm {
                eventos.push(GameEventKind::DecisaoRevisada {
                    lance,
                    tipo,
                    modo,
                    segundos,
                    campo,
                    decisao: r.final_call,
                });
            }
        }
        Ok(r.final_call)
    }
}

#[cfg(test)]
mod tests;
