//! Presets de dificuldade (FR-43, AD-24): multiplicadores inteiros em
//! pontos-base aplicados ao [`RuleSet`](crate::RuleSet) embutido no `new_game`.

use serde::{Deserialize, Serialize};

/// `10_000` = sem efeito.
pub const NEUTRO_BPS: u16 = 10_000;

/// Os multiplicadores, em pontos-base (`10_000` = `1,0x`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Dificuldade {
    /// Queda de condicao por minuto jogado.
    pub fadiga_bps: u16,
    /// Dias fora das lesoes incapacitantes.
    pub lesao_bps: u16,
    /// Pressa da IA do mercado de tecnicos em ocupar a vaga.
    pub ia_mercado_bps: u16,
    /// Peso das derrotas (e alivio das vitorias) na confianca da diretoria.
    pub diretoria_bps: u16,
}

impl Default for Dificuldade {
    fn default() -> Self {
        Self {
            fadiga_bps: NEUTRO_BPS,
            lesao_bps: NEUTRO_BPS,
            ia_mercado_bps: NEUTRO_BPS,
            diretoria_bps: NEUTRO_BPS,
        }
    }
}

/// O preset escolhido no assistente de Novo jogo.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum DifficultyPreset {
    /// Identico a `1.0.0`.
    Classico,
    /// O "Modo Overhaul".
    Desafiador,
    Personalizado(Dificuldade),
}

impl DifficultyPreset {
    pub fn dificuldade(self) -> Dificuldade {
        match self {
            Self::Classico => Dificuldade::default(),
            Self::Desafiador => Dificuldade {
                fadiga_bps: 12_500,
                lesao_bps: 13_000,
                ia_mercado_bps: 15_000,
                diretoria_bps: 15_000,
            },
            Self::Personalizado(d) => d,
        }
    }
}

/// `valor * bps / 10_000`, truncado para zero.
pub fn escala_bps(valor: i64, bps: u16) -> i64 {
    valor * i64::from(bps) / i64::from(NEUTRO_BPS)
}

impl crate::RuleSet {
    /// Grava os multiplicadores e ajusta o que ja e parametro do conjunto. Com
    /// [`Dificuldade::default`] nada muda.
    pub fn aplicar_dificuldade(&mut self, d: Dificuldade) {
        let c = &mut self.carreira.confianca;
        c.derrota_diretoria = escala_bps(i64::from(c.derrota_diretoria), d.diretoria_bps)
            .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        // diretoria mais rigida comemora menos
        c.vitoria_diretoria = (i64::from(c.vitoria_diretoria) * i64::from(NEUTRO_BPS)
            / i64::from(d.diretoria_bps.max(1)))
        .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        // IA mais agressiva espera menos pela resposta do usuario
        let ia = &mut self.carreira.ia;
        ia.espera_proposta_dias = (i64::from(ia.espera_proposta_dias) * i64::from(NEUTRO_BPS)
            / i64::from(d.ia_mercado_bps.max(1)))
        .clamp(
            i64::from(ia.espera_proposta_dias.min(1)),
            i64::from(u8::MAX),
        ) as u8;
        self.dificuldade = d;
    }
}
