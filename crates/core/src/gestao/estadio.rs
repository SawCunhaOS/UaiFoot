//! Épico 12: o estádio do clube. Setores, preços e público (12.1).
//!
//! O estado de cada clube fica em [`EstadioClube`] (etapa `Club`) e as
//! escolhas do usuário em [`ConfigEstadio`] (etapa `ComandosDoUsuario`). Clube
//! sem registro usa o derivado da capacidade do pack.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uaifoot_rules::{RegrasEstadio, RegrasFinancas};

use super::financas;
use crate::{ClubId, CompetitionId, CoreError, Fixture, Money, TipoPartida, World};

/// Os setores do estádio, na ordem das tabelas de [`RegrasEstadio`].
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum SetorEstadio {
    Arquibancada,
    Cadeiras,
    Camarotes,
    Visitante,
}

impl SetorEstadio {
    pub const ALL: [Self; 4] = [
        Self::Arquibancada,
        Self::Cadeiras,
        Self::Camarotes,
        Self::Visitante,
    ];
}

/// O estádio de um clube: lugares por setor (a capacidade é a soma).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct EstadioClube {
    pub lugares: [u32; 4],
}

impl EstadioClube {
    pub fn capacidade(&self) -> u32 {
        self.lugares.iter().sum()
    }
}

/// As escolhas do usuário para o estádio; ausente = padrão.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ConfigEstadio {
    /// Preço por setor em centavos; `None` = o de referência da divisão.
    pub precos: Option<[i64; 4]>,
    /// Preços próprios de uma competição.
    pub por_competicao: BTreeMap<CompetitionId, [i64; 4]>,
}

/// O público de um jogo em casa.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Publico {
    /// Presentes por setor, sócios inclusos.
    pub setores: [u32; 4],
    pub socios: u32,
    pub capacidade: u32,
    pub renda: Money,
}

impl Publico {
    pub fn total(&self) -> u32 {
        self.setores.iter().sum()
    }

    /// Lotação em pontos-base da capacidade.
    pub fn lotacao_bps(&self) -> u32 {
        if self.capacidade == 0 {
            return 0;
        }
        (u64::from(self.total()) * 10_000 / u64::from(self.capacidade)) as u32
    }
}

/// As regras do estádio do mundo (as do `RuleSet` de menor `id`).
pub fn regras(world: &World) -> RegrasEstadio {
    world
        .regras
        .values()
        .next()
        .map(|r| r.clubes.estadio.clone())
        .unwrap_or_default()
}

/// O estádio do clube: o registrado ou o derivado da capacidade do pack.
pub fn estadio(world: &World, clube: ClubId) -> EstadioClube {
    if let Some(e) = world.gestao.estadios.get(&clube) {
        return e.clone();
    }
    let capacidade = world
        .clubes
        .get(clube)
        .ok()
        .and_then(|c| world.estadios.get(c.estadio).ok())
        .map_or(0, |e| e.capacidade);
    let r = regras(world);
    let mut lugares = r
        .setores_bps
        .map(|bps| (u64::from(capacidade) * u64::from(bps) / 10_000) as u32);
    // o arredondamento fica na arquibancada
    lugares[0] += capacidade.saturating_sub(lugares.iter().sum());
    EstadioClube { lugares }
}

/// As escolhas gravadas para o estádio do clube.
pub fn config(world: &World, clube: ClubId) -> ConfigEstadio {
    world
        .gestao
        .config_estadio
        .get(&clube)
        .cloned()
        .unwrap_or_default()
}

/// Para as telas: as escolhas já com o pedido na fila (vale no próximo avanço).
pub fn config_pendente(world: &World, clube: ClubId) -> ConfigEstadio {
    world
        .comandos_do_usuario
        .iter()
        .rev()
        .find_map(|c| match c {
            crate::UserCommand::Clube(super::PedidoClube::DefinirEstadio { clube: k, config })
                if *k == clube =>
            {
                Some(config.clone())
            }
            _ => None,
        })
        .or_else(|| world.gestao.config_estadio.get(&clube).cloned())
        .unwrap_or_default()
}

/// O preço de referência de cada setor na divisão.
pub fn referencia(world: &World, clube: ClubId) -> [i64; 4] {
    let (r, rf) = (regras(world), financas::regras(world));
    let ingresso = RegrasFinancas::por_divisao(&rf.ingresso, financas::divisao(world, clube));
    r.preco_setor_pct.map(|pct| ingresso * i64::from(pct) / 100)
}

/// Os preços que valem num jogo da `competicao` (`None` = amistoso).
pub fn precos(world: &World, clube: ClubId, competicao: Option<CompetitionId>) -> [i64; 4] {
    precos_de(world, &config(world, clube), clube, competicao)
}

/// Os preços de `c` num jogo da `competicao`.
pub fn precos_de(
    world: &World,
    c: &ConfigEstadio,
    clube: ClubId,
    competicao: Option<CompetitionId>,
) -> [i64; 4] {
    competicao
        .and_then(|k| c.por_competicao.get(&k).copied())
        .or(c.precos)
        .unwrap_or_else(|| referencia(world, clube))
}

/// Confere preços pedidos: nenhum negativo nem acima do teto da regra.
pub fn validar_config(world: &World, clube: ClubId, c: &ConfigEstadio) -> Result<(), CoreError> {
    if super::clube_do_usuario(world) != Some(clube) {
        return Err(CoreError::AcaoInvalida {
            motivo: "estádio só do clube do técnico",
        });
    }
    let teto = referencia(world, clube).map(|p| p * i64::from(regras(world).preco_max_pct) / 100);
    let fora = c
        .precos
        .iter()
        .chain(c.por_competicao.values())
        .any(|p| p.iter().zip(teto).any(|(&v, t)| v < 0 || v > t));
    if fora {
        return Err(CoreError::AcaoInvalida {
            motivo: "preço fora da faixa",
        });
    }
    Ok(())
}

/// Demanda em pontos-base por um preço `p` perto da referência `r`.
fn fator_preco(r: &RegrasEstadio, preco: i64, referencia: i64) -> i64 {
    if referencia <= 0 {
        return 10_000;
    }
    (10_000 + i64::from(r.elasticidade_bps) * (referencia - preco) / referencia).clamp(500, 20_000)
}

/// Fase do time antes de `f`: pontos dos últimos jogos com resultado, contra a
/// média de 1,4 por jogo, em pontos-base de demanda.
pub fn fase_bps(world: &World, r: &RegrasEstadio, clube: ClubId, f: &Fixture) -> i64 {
    let mut jogos: Vec<_> = world
        .partidas
        .iter()
        .filter(|(_, p)| {
            p.data < f.data
                && p.tipo != TipoPartida::Amistoso
                && (p.mandante == clube || p.visitante == clube)
        })
        .filter_map(|(_, p)| p.resultado.map(|res| (p.data, p.mandante == clube, res)))
        .collect();
    jogos.sort_by_key(|j| std::cmp::Reverse(j.0));
    jogos.truncate(usize::from(r.jogos_fase));
    let pontos: i64 = jogos
        .iter()
        .map(|&(_, casa, res)| {
            let (pro, contra) = if casa {
                (res.gols_mandante, res.gols_visitante)
            } else {
                (res.gols_visitante, res.gols_mandante)
            };
            match pro.cmp(&contra) {
                std::cmp::Ordering::Greater => 3,
                std::cmp::Ordering::Equal => 1,
                std::cmp::Ordering::Less => 0,
            }
        })
        .sum();
    // em décimos de ponto: média de 1,4 por jogo
    let desvio = pontos * 10 - 14 * jogos.len() as i64;
    (10_000 + desvio * i64::from(r.fase_por_ponto_bps) / 10).clamp(5_000, 15_000)
}

/// O público e a renda de `f` no estádio do mandante: a ocupação da divisão,
/// a fase, o clássico e o protesto da torcida, com a demanda de cada setor
/// pelo preço; sócios vêm sempre e pagam com desconto.
pub fn publico(world: &World, f: &Fixture) -> Publico {
    let Ok(clube) = world.clubes.get(f.mandante) else {
        return Publico::default();
    };
    let (r, rf) = (regras(world), financas::regras(world));
    let d = financas::divisao(world, f.mandante);
    let lugares = estadio(world, f.mandante).lugares;
    let precos = precos(world, f.mandante, f.fase.map(|x| x.competicao));
    let referencia = referencia(world, f.mandante);
    let classico = world.classico(f);
    let mut base = i64::from(RegrasFinancas::por_divisao(&rf.ocupacao_bps, d))
        + i64::from(clube.fator_publico_bps);
    if classico {
        base += i64::from(world.regras_classico(f).publico_extra_bps);
    }
    base = base * fase_bps(world, &r, f.mandante, f) / 10_000;
    if f.tipo == TipoPartida::Amistoso {
        base = base * i64::from(r.amistoso_bps) / 10_000;
    }
    let socios_total = u64::from(lugares[0] + lugares[1])
        * u64::from(RegrasFinancas::por_divisao(&r.socios_bps, d))
        / 10_000;
    let mut out = Publico {
        capacidade: lugares.iter().sum(),
        ..Publico::default()
    };
    let mut renda = 0i64;
    for s in 0..4 {
        let cap = i64::from(lugares[s]);
        let socios = match s {
            0 | 1 if lugares[0] + lugares[1] > 0 => {
                (socios_total * u64::from(lugares[s]) / u64::from(lugares[0] + lugares[1])) as i64
            }
            _ => 0,
        };
        let base_setor = if s == 3 {
            i64::from(r.visitante_bps) * if classico { 2 } else { 1 }
        } else {
            base
        };
        let demanda =
            (base_setor * fator_preco(&r, precos[s], referencia[s]) / 10_000).clamp(0, 10_000);
        let pagantes = (cap - socios) * demanda / 10_000;
        out.setores[s] = (socios + pagantes) as u32;
        out.socios += socios as u32;
        renda = renda
            .saturating_add(pagantes.saturating_mul(precos[s]))
            .saturating_add(
                socios.saturating_mul(precos[s]) * (10_000 - i64::from(r.desconto_socio_bps))
                    / 10_000,
            );
    }
    out.renda = Money(renda);
    out
}

/// O fator casa do mandante de `f` em pontos-base: cresce com a lotação e
/// com o tamanho do público. `None` sem estádio.
pub fn fator_casa_bps(world: &World, f: &Fixture) -> Option<u32> {
    let r = regras(world);
    let p = publico(world, f);
    if p.capacidade == 0 {
        return None;
    }
    let tamanho = u64::from(p.total().min(r.casa_publico_ref)) * u64::from(r.casa_publico_bps)
        / u64::from(r.casa_publico_ref.max(1));
    Some(
        10_000
            + u32::from(r.casa_base_bps)
            + p.lotacao_bps() * u32::from(r.casa_lotacao_bps) / 10_000
            + tamanho as u32,
    )
}

/// Story 12.1: o preço do ingresso na torcida, no dia 1: o preço médio
/// ponderado pelos lugares contra o de referência.
pub fn delta_torcida(world: &World, clube: ClubId) -> i32 {
    let r = regras(world);
    let lugares = estadio(world, clube).lugares;
    let precos = precos(world, clube, None);
    let referencia = referencia(world, clube);
    let pesar = |v: [i64; 4]| -> i64 {
        v.iter()
            .zip(lugares)
            .map(|(&p, l)| p.saturating_mul(i64::from(l)))
            .sum()
    };
    let (pago, base) = (pesar(precos), pesar(referencia));
    if base <= 0 {
        return 0;
    }
    let pct = pago * 100 / base;
    if pct > i64::from(r.caro_pct) {
        r.torcida_caro
    } else if pct < i64::from(r.barato_pct) {
        r.torcida_barato
    } else {
        0
    }
}

#[cfg(test)]
#[path = "estadio_tests.rs"]
mod tests;
