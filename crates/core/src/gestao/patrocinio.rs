//! Story 12.4: patrocínio (FR-32). Cotas master, material esportivo,
//! secundária e naming rights, com fixo mensal, bônus por meta de colocação,
//! multa por rescisão e saída automática no rebaixamento.
//!
//! Propostas chegam no dia 1 para cada cota vaga: o clube da IA assina na
//! hora; o do usuário responde (aceita, recusa ou negocia valor e duração)
//! até o prazo. Os pagamentos entram no caixa na categoria `Patrocinio`.
//!
//! As marcas são fictícias, montadas de partes neutras.

use serde::{Deserialize, Serialize};
use uaifoot_rules::{RegrasFinancas, RegrasPatrocinio};

use super::{ComandoGestao, PedidoClube, financas};
use crate::rng::{Sampling, SeedTree};
use crate::{ClubId, Command, CoreError, Date, GameEventKind, Money, SystemTag, World};

/// Sorteios do patrocínio sob `SystemTag::Financas`, com id = `ClubId`.
const PROPOSITO_MARCA: u32 = 3;
const PROPOSITO_NEGOCIACAO: u32 = 4;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Cota {
    Master,
    Material,
    Secundaria,
    NamingRights,
}

impl Cota {
    pub const ALL: [Self; 4] = [
        Self::Master,
        Self::Material,
        Self::Secundaria,
        Self::NamingRights,
    ];

    pub fn indice(self) -> usize {
        self as usize
    }
}

const PREFIXOS: [&str; 12] = [
    "Aurora",
    "Serra Azul",
    "Vale Verde",
    "Ipê",
    "Cerrado",
    "Horizonte",
    "Jequitibá",
    "Rio Claro",
    "Mantiqueira",
    "Sabiá",
    "Alvorada",
    "Pequi",
];
const SUFIXOS: [[&str; 3]; 4] = [
    ["Seguros", "Crédito", "Telecom"],
    ["Sports", "Esporte", "Fut"],
    ["Alimentos", "Logística", "Energia"],
    ["Arena", "Parque", "Center"],
];

/// O nome fictício da marca `n` de uma cota.
pub fn nome_marca(cota: Cota, n: u16) -> String {
    let p = PREFIXOS[usize::from(n) % PREFIXOS.len()];
    let s = SUFIXOS[cota.indice()][usize::from(n / 16) % 3];
    format!("{p} {s}")
}

/// Os termos de um patrocínio, na proposta e no contrato.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Termos {
    pub cota: Cota,
    pub marca: u16,
    pub mensal: Money,
    pub meses: u8,
    /// Terminar a liga até esta colocação rende o `bonus`.
    pub meta_posicao: u8,
    pub bonus: Money,
    /// Paga pelo clube que rescinde.
    pub multa: Money,
    /// A divisão na assinatura: cair dela encerra o contrato.
    pub divisao: u8,
}

/// Uma proposta à espera da resposta do usuário até `prazo`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Oferta {
    pub termos: Termos,
    pub prazo: Date,
}

/// Um contrato em vigor.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Contrato {
    pub termos: Termos,
    pub meses_restantes: u8,
    /// A temporada cuja meta vale; avaliada quando ela termina.
    pub temporada: u16,
    /// Fixo e bônus já pagos.
    pub pago: Money,
}

/// As cotas de um clube.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Patrocinios {
    pub contratos: Vec<Contrato>,
    pub ofertas: Vec<Oferta>,
}

impl Patrocinios {
    pub fn contrato(&self, cota: Cota) -> Option<&Contrato> {
        self.contratos.iter().find(|c| c.termos.cota == cota)
    }

    pub fn oferta(&self, cota: Cota) -> Option<&Oferta> {
        self.ofertas.iter().find(|o| o.termos.cota == cota)
    }
}

/// A resposta do usuário a uma proposta.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum RespostaPatrocinio {
    Aceitar,
    Recusar,
    /// Pede outro fixo mensal e outra duração; a marca aceita dentro da
    /// margem dela ou retira a proposta.
    Negociar {
        mensal: Money,
        meses: u8,
    },
}

/// Escritas do patrocínio, dentro de [`ComandoGestao::Patrocinio`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AcaoPatrocinio {
    Ofertar(Oferta),
    RetirarOferta(Cota),
    Assinar(Termos),
    /// O fixo do mês entra no caixa.
    Pagar(Cota),
    /// A meta da temporada foi avaliada: `bonus` (zero se falhou) entra no
    /// caixa e a meta passa à temporada atual.
    Meta {
        cota: Cota,
        bonus: Money,
    },
    /// O contrato acaba; `multa` sai do caixa (rescisão do usuário).
    Encerrar {
        cota: Cota,
        multa: Money,
    },
}

pub fn regras(world: &World) -> RegrasPatrocinio {
    world
        .regras
        .values()
        .next()
        .map(|r| r.clubes.patrocinio.clone())
        .unwrap_or_default()
}

pub fn do_clube(world: &World, clube: ClubId) -> Patrocinios {
    world
        .gestao
        .patrocinios
        .get(&clube)
        .cloned()
        .unwrap_or_default()
}

/// A colocação final do clube na liga da melhor divisão da `temporada`
/// arquivada, e quantos clubes ela tinha.
pub fn posicao_final(world: &World, clube: ClubId, temporada: u16) -> Option<(usize, usize)> {
    let r = world.regras_carreira().ok()?;
    let s = &world.historico.recent_seasons.get(&temporada)?.summary;
    s.competitions
        .iter()
        .filter_map(|(id, c)| {
            let def = &world.competicoes.get(*id).ok()?.def;
            let d = crate::career::offers::divisao_da_competicao(def, &r.ofertas)?;
            let pos = c.classificacao.iter().position(|&k| k == clube)?;
            Some((d, pos + 1, c.classificacao.len()))
        })
        .min()
        .map(|(_, p, n)| (p, n))
}

/// Os termos que uma marca oferece hoje ao clube pela `cota`: valor pela
/// divisão, reputação e campanha da última temporada.
pub fn termos(world: &World, seed: u64, clube: ClubId, cota: Cota) -> Termos {
    let r = regras(world);
    let d = financas::divisao(world, clube);
    let i = cota.indice();
    let mut v = i128::from(r.mensal[i])
        * i128::from(RegrasFinancas::por_divisao(&r.divisao_bps, d))
        / 10_000;
    let rep = world.reputacao.get(&clube).copied().unwrap_or(0);
    let rep_bps = (u64::from(rep) * u64::from(r.reputacao_bps_por_ponto))
        .min(u64::from(r.reputacao_teto_bps));
    v = v * (10_000 + i128::from(rep_bps)) / 10_000;
    let campanha = world
        .season
        .checked_sub(1)
        .and_then(|t| posicao_final(world, clube, t));
    if let Some((p, n)) = campanha {
        let quarto = (n / 4).max(1);
        if p <= quarto {
            v = v * (10_000 + i128::from(r.campanha_bps)) / 10_000;
        } else if p > n - quarto {
            v = v * (10_000 - i128::from(r.campanha_bps)) / 10_000;
        }
    }
    let mensal = Money(i64::try_from(v).unwrap_or(i64::MAX));
    let mut rng = SeedTree::stream(
        seed,
        SystemTag::Financas,
        PROPOSITO_MARCA,
        world.data,
        clube.0,
        None,
    );
    let marca = rng.below(PREFIXOS.len() as u32 * 48).unwrap_or(0) as u16;
    com_valores(&r, cota, marca, mensal, r.meses[i], d)
}

fn com_valores(
    r: &RegrasPatrocinio,
    cota: Cota,
    marca: u16,
    mensal: Money,
    meses: u8,
    d: u8,
) -> Termos {
    Termos {
        cota,
        marca,
        mensal,
        meses,
        meta_posicao: RegrasFinancas::por_divisao(&r.meta_posicao, d),
        bonus: Money(mensal.0.saturating_mul(i64::from(r.bonus_meses))),
        multa: Money(mensal.0.saturating_mul(i64::from(r.multa_meses))),
        divisao: d,
    }
}

/// Confere o pedido do usuário ao entrar na fila.
pub fn validar(world: &World, pedido: &PedidoClube) -> Result<(), CoreError> {
    let invalido = |motivo| Err(CoreError::AcaoInvalida { motivo });
    let clube = pedido.clube();
    if super::clube_do_usuario(world) != Some(clube) {
        return invalido("patrocínio só do clube do técnico");
    }
    let p = do_clube(world, clube);
    match *pedido {
        PedidoClube::ResponderPatrocinio { cota, resposta, .. } => {
            if p.oferta(cota).is_none() {
                return invalido("sem proposta para a cota");
            }
            let r = regras(world);
            if let RespostaPatrocinio::Negociar { mensal, meses } = resposta
                && (mensal.0 <= 0 || !(r.meses_min..=r.meses_max).contains(&meses))
            {
                return invalido("valor ou duração fora da faixa");
            }
            Ok(())
        }
        PedidoClube::RescindirPatrocinio { cota, .. } => {
            let Some(c) = p.contrato(cota) else {
                return invalido("sem contrato na cota");
            };
            let caixa = world
                .gestao
                .financas
                .get(&clube)
                .map_or(Money::ZERO, |f| f.caixa);
            if caixa < c.termos.multa {
                return invalido("caixa insuficiente para a multa");
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn cmd(clube: ClubId, acao: AcaoPatrocinio) -> Command {
    Command::Gestao(ComandoGestao::Patrocinio { clube, acao })
}

/// O dia do patrocínio, na etapa `Club`.
pub(crate) fn diario(world: &World, seed: u64, out: &mut Vec<Command>) {
    let r = regras(world);
    let usuario = super::clube_do_usuario(world);
    for p in super::pedidos_de_hoje(world) {
        match *p {
            PedidoClube::ResponderPatrocinio {
                clube,
                cota,
                resposta,
            } => responder(world, seed, &r, clube, cota, resposta, out),
            PedidoClube::RescindirPatrocinio { clube, cota } => {
                if let Some(c) = do_clube(world, clube).contrato(cota) {
                    let multa = c.termos.multa;
                    out.push(cmd(clube, AcaoPatrocinio::Encerrar { cota, multa }));
                }
            }
            _ => {}
        }
    }
    for &clube in world.gestao.financas.keys() {
        let p = do_clube(world, clube);
        // o mesmo que `prioridade_do_clube`, sem varrer tecnicos e contratos por clube
        let prioridade = if usuario == Some(clube) {
            crate::EventPriority::Feed
        } else {
            crate::EventPriority::Silencioso
        };
        for o in p.ofertas.iter().filter(|o| o.prazo < world.data) {
            out.push(cmd(clube, AcaoPatrocinio::RetirarOferta(o.termos.cota)));
        }
        // a meta da temporada que terminou
        for c in p.contratos.iter().filter(|c| c.temporada < world.season) {
            let bateu = posicao_final(world, clube, c.temporada)
                .is_some_and(|(pos, _)| pos <= usize::from(c.termos.meta_posicao));
            let bonus = if bateu { c.termos.bonus } else { Money::ZERO };
            let cota = c.termos.cota;
            out.push(cmd(clube, AcaoPatrocinio::Meta { cota, bonus }));
            if bateu {
                out.push(Command::Emit {
                    priority: prioridade,
                    kind: GameEventKind::MetaDePatrocinio { clube, cota, bonus },
                });
            }
        }
        if world.data.day() != 1 {
            continue;
        }
        let d = financas::divisao(world, clube);
        for c in &p.contratos {
            let cota = c.termos.cota;
            if d > c.termos.divisao {
                // rebaixado: a marca sai sem multa
                out.push(cmd(
                    clube,
                    AcaoPatrocinio::Encerrar {
                        cota,
                        multa: Money::ZERO,
                    },
                ));
                out.push(Command::Emit {
                    priority: prioridade,
                    kind: GameEventKind::PatrocinioEncerrado { clube, cota },
                });
            } else {
                out.push(cmd(clube, AcaoPatrocinio::Pagar(cota)));
            }
        }
        for cota in Cota::ALL {
            if p.contrato(cota).is_some() || p.oferta(cota).is_some() {
                continue;
            }
            let t = termos(world, seed, clube, cota);
            if t.mensal.0 <= 0 {
                continue;
            }
            if usuario == Some(clube) {
                let Ok(prazo) = world.data.add_days(i32::from(r.prazo_dias)) else {
                    continue;
                };
                out.push(cmd(
                    clube,
                    AcaoPatrocinio::Ofertar(Oferta { termos: t, prazo }),
                ));
                out.push(Command::Emit {
                    priority: crate::EventPriority::Interrompe,
                    kind: GameEventKind::PropostaPatrocinio {
                        clube,
                        cota,
                        mensal: t.mensal,
                    },
                });
            } else {
                out.push(cmd(clube, AcaoPatrocinio::Assinar(t)));
            }
        }
    }
}

fn responder(
    world: &World,
    seed: u64,
    r: &RegrasPatrocinio,
    clube: ClubId,
    cota: Cota,
    resposta: RespostaPatrocinio,
    out: &mut Vec<Command>,
) {
    let Some(o) = do_clube(world, clube).oferta(cota).copied() else {
        return;
    };
    let t = o.termos;
    match resposta {
        RespostaPatrocinio::Aceitar => out.push(cmd(clube, AcaoPatrocinio::Assinar(t))),
        RespostaPatrocinio::Recusar => out.push(cmd(clube, AcaoPatrocinio::RetirarOferta(cota))),
        RespostaPatrocinio::Negociar { mensal, meses } => {
            let mut rng = SeedTree::stream(
                seed,
                SystemTag::Financas,
                PROPOSITO_NEGOCIACAO,
                world.data,
                clube.0,
                None,
            );
            let margem = i64::from(rng.below(u32::from(r.margem_bps) + 1).unwrap_or(0));
            // contrato mais longo vale um pouco mais para a marca
            let teto = t.mensal.0 * (10_000 + margem) / 10_000;
            if mensal.0 <= teto {
                let novo = com_valores(r, cota, t.marca, mensal, meses, t.divisao);
                out.push(cmd(clube, AcaoPatrocinio::Assinar(novo)));
            } else {
                out.push(cmd(clube, AcaoPatrocinio::RetirarOferta(cota)));
            }
        }
    }
}

/// A única escrita em `gestao.patrocinios` (e o caixa que o acompanha).
pub(crate) fn aplicar(
    world: &mut World,
    clube: ClubId,
    acao: AcaoPatrocinio,
) -> Result<(), CoreError> {
    let temporada = world.season;
    let mut p = do_clube(world, clube);
    let mut caixa = Money::ZERO;
    match acao {
        AcaoPatrocinio::Ofertar(o) => {
            p.ofertas.retain(|x| x.termos.cota != o.termos.cota);
            p.ofertas.push(o);
        }
        AcaoPatrocinio::RetirarOferta(cota) => {
            p.ofertas.retain(|x| x.termos.cota != cota);
        }
        AcaoPatrocinio::Assinar(t) => {
            p.ofertas.retain(|x| x.termos.cota != t.cota);
            if p.contrato(t.cota).is_none() {
                p.contratos.push(Contrato {
                    termos: t,
                    meses_restantes: t.meses,
                    temporada,
                    pago: Money::ZERO,
                });
            }
        }
        AcaoPatrocinio::Pagar(cota) => {
            if let Some(c) = p.contratos.iter_mut().find(|c| c.termos.cota == cota) {
                caixa = c.termos.mensal;
                c.pago = c.pago.saturating_add(caixa);
                c.meses_restantes = c.meses_restantes.saturating_sub(1);
            }
            p.contratos.retain(|c| c.meses_restantes > 0);
        }
        AcaoPatrocinio::Meta { cota, bonus } => {
            if let Some(c) = p.contratos.iter_mut().find(|c| c.termos.cota == cota) {
                caixa = bonus;
                c.pago = c.pago.saturating_add(bonus);
                c.temporada = temporada;
            }
        }
        AcaoPatrocinio::Encerrar { cota, multa } => {
            if p.contrato(cota).is_some() {
                caixa = Money(-multa.0);
            }
            p.contratos.retain(|x| x.termos.cota != cota);
        }
    }
    if caixa != Money::ZERO {
        financas::de(world, clube)?.lancar(financas::Categoria::Patrocinio, caixa)?;
    }
    world.gestao.patrocinios.insert(clube, p);
    Ok(())
}

#[cfg(test)]
#[path = "patrocinio_tests.rs"]
mod tests;
