//! Story 12.4: patrocínio (FR-32). Cotas master, material esportivo,
//! secundária e naming rights, com fixo mensal, bônus por meta de colocação,
//! multa por rescisão e saída automática no rebaixamento.
//!
//! No dia 1, cada cota vaga recebe de 2 a 4 ofertas de marcas diferentes
//! (`RegrasPatrocinio::ofertas`): a líder com o valor da cota e as outras
//! abaixo dela (`variacao_bps`). O clube da IA assina a melhor na hora; o do
//! usuário escolhe qualquer oferta aberta da cota pela marca (decisão de
//! 16/12/2026, item 8) e a aceita, recusa ou negocia valor e duração até o
//! prazo. Aceitar fecha a cota; recusar fecha só a oferta escolhida, e a
//! marca recusada não volta à cota na temporada. No prazo, sem resposta, a
//! diretoria aceita a melhor que sobrou (tela 73). Os pagamentos entram no caixa na categoria
//! `Patrocinio`.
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
/// As ofertas de uma leva: `PROPOSITO_OFERTAS + indice da cota` (5 a 8).
const PROPOSITO_OFERTAS: u32 = 5;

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
    let (p, s) = partes_do_nome(n);
    format!("{} {}", PREFIXOS[p], SUFIXOS[cota.indice()][s])
}

/// O prefixo e o sufixo do nome da marca `n`: duas marcas com as mesmas
/// partes têm o mesmo nome na cota.
fn partes_do_nome(n: u16) -> (usize, usize) {
    (usize::from(n) % PREFIXOS.len(), usize::from(n / 16) % 3)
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

/// Uma marca que o usuário recusou: não volta a propor à cota na temporada.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Recusa {
    pub cota: Cota,
    pub marca: u16,
    pub temporada: u16,
}

/// As cotas de um clube.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Patrocinios {
    pub contratos: Vec<Contrato>,
    /// As ofertas abertas, várias por cota, na ordem em que chegaram.
    pub ofertas: Vec<Oferta>,
    /// As marcas recusadas; só valem as da temporada atual.
    pub recusadas: Vec<Recusa>,
}

impl Patrocinios {
    pub fn contrato(&self, cota: Cota) -> Option<&Contrato> {
        self.contratos.iter().find(|c| c.termos.cota == cota)
    }

    /// A melhor oferta aberta da cota: a que a diretoria aceita no prazo.
    pub fn oferta(&self, cota: Cota) -> Option<&Oferta> {
        melhor(self.ofertas_da_cota(cota))
    }

    /// A oferta aberta da `marca` na cota: a que o
    /// `PedidoClube::ResponderPatrocinio` escolhe.
    pub fn oferta_da_marca(&self, cota: Cota, marca: u16) -> Option<&Oferta> {
        self.ofertas_da_cota(cota).find(|o| o.termos.marca == marca)
    }

    /// As ofertas abertas da cota, na ordem em que chegaram.
    pub fn ofertas_da_cota(&self, cota: Cota) -> impl Iterator<Item = &Oferta> {
        self.ofertas.iter().filter(move |o| o.termos.cota == cota)
    }

    /// A marca `n` foi recusada na cota nesta `temporada`? Compara pelo nome.
    fn recusada(&self, cota: Cota, n: u16, temporada: u16) -> bool {
        self.recusadas.iter().any(|r| {
            r.cota == cota
                && r.temporada == temporada
                && partes_do_nome(r.marca) == partes_do_nome(n)
        })
    }
}

/// O valor de um contrato pelos termos: o fixo do contrato inteiro.
pub fn valor_total(t: &Termos) -> i64 {
    t.mensal.0.saturating_mul(i64::from(t.meses))
}

/// A melhor oferta: o maior [`valor_total`]; no empate, a que chegou antes.
pub fn melhor<'a>(ofertas: impl Iterator<Item = &'a Oferta>) -> Option<&'a Oferta> {
    ofertas.fold(None, |m: Option<&Oferta>, o| match m {
        Some(x) if valor_total(&x.termos) >= valor_total(&o.termos) => Some(x),
        _ => Some(o),
    })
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
    /// A marca retira a oferta (negociação acima da margem).
    RetirarOferta {
        cota: Cota,
        marca: u16,
    },
    /// O usuário recusa a oferta: ela sai e a marca não volta à cota na
    /// temporada. As outras da cota seguem abertas.
    Recusar {
        cota: Cota,
        marca: u16,
    },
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

/// A leva de ofertas que a `cota` vaga do clube recebe hoje, a líder
/// primeiro. A líder tem os [`termos`] da cota; cada outra, de outra marca,
/// sai de `10_000 - variacao_bps` a `10_000` pontos-base dela, com a mesma
/// duração, meta e proporções de bônus e multa. O número vem de
/// `RegrasPatrocinio::ofertas`. Marcas recusadas na temporada ficam de fora.
/// Vazia se a cota não vale nada para o clube.
pub fn ofertas(world: &World, seed: u64, clube: ClubId, cota: Cota) -> Vec<Termos> {
    let r = regras(world);
    let base = termos(world, seed, clube, cota);
    if base.mensal.0 <= 0 {
        return Vec::new();
    }
    let p = do_clube(world, clube);
    let mut rng = SeedTree::stream(
        seed,
        SystemTag::Financas,
        PROPOSITO_OFERTAS + cota.indice() as u32,
        world.data,
        clube.0,
        None,
    );
    let (min, max) = (r.ofertas.0.max(1), r.ofertas.1.max(r.ofertas.0.max(1)));
    let n = min + rng.below(u32::from(max - min) + 1).unwrap_or(0) as u8;
    let mut out: Vec<Termos> = Vec::with_capacity(usize::from(n));
    // as marcas seguem a da líder; cada passo troca o prefixo do nome
    let candidatas = (0..PREFIXOS.len() as u16 * 48).map(|j| base.marca.wrapping_add(j));
    for marca in candidatas {
        if out.len() >= usize::from(n) {
            break;
        }
        let repetida = out
            .iter()
            .any(|t| partes_do_nome(t.marca) == partes_do_nome(marca));
        if repetida || p.recusada(cota, marca, world.season) {
            continue;
        }
        let mensal = if out.is_empty() {
            base.mensal
        } else {
            let corte = i64::from(rng.below(u32::from(r.variacao_bps) + 1).unwrap_or(0));
            Money(base.mensal.0.saturating_mul(10_000 - corte.min(10_000)) / 10_000)
        };
        out.push(com_valores(
            &r,
            cota,
            marca,
            mensal,
            base.meses,
            base.divisao,
        ));
    }
    out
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
        PedidoClube::ResponderPatrocinio {
            cota,
            marca,
            resposta,
            ..
        } => {
            if p.oferta_da_marca(cota, marca).is_none() {
                return invalido("sem proposta dessa marca para a cota");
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
    // as cotas respondidas hoje: a resposta vale mais que o prazo
    let mut respondidas: Vec<(ClubId, Cota)> = Vec::new();
    for p in super::pedidos_de_hoje(world) {
        match *p {
            PedidoClube::ResponderPatrocinio {
                clube,
                cota,
                marca,
                resposta,
            } => {
                respondidas.push((clube, cota));
                responder(world, seed, &r, clube, cota, marca, resposta, out);
            }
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
        // prazo vencido sem resposta: a diretoria aceita a melhor da cota
        for cota in Cota::ALL {
            let vencidas = p.ofertas_da_cota(cota).filter(|o| o.prazo < world.data);
            if let Some(o) = melhor(vencidas)
                && !respondidas.contains(&(clube, cota))
            {
                out.push(cmd(clube, AcaoPatrocinio::Assinar(o.termos)));
            }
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
            let leva = ofertas(world, seed, clube, cota);
            // a líder vem primeiro: é a melhor da leva
            let Some(&lider) = leva.first() else {
                continue;
            };
            if usuario == Some(clube) {
                let Ok(prazo) = world.data.add_days(i32::from(r.prazo_dias)) else {
                    continue;
                };
                for &t in &leva {
                    out.push(cmd(
                        clube,
                        AcaoPatrocinio::Ofertar(Oferta { termos: t, prazo }),
                    ));
                }
                out.push(Command::Emit {
                    priority: crate::EventPriority::Interrompe,
                    kind: GameEventKind::PropostaPatrocinio {
                        clube,
                        cota,
                        mensal: lider.mensal,
                    },
                });
            } else {
                // a IA escolhe a melhor oferta da leva
                out.push(cmd(clube, AcaoPatrocinio::Assinar(lider)));
            }
        }
    }
}

/// A resposta do usuário à oferta da `marca` na cota; sem a oferta (a marca
/// a retirou ou outra resposta do dia fechou a cota), nada.
#[expect(
    clippy::too_many_arguments,
    reason = "o pedido desmontado, sem struct só para isto"
)]
fn responder(
    world: &World,
    seed: u64,
    r: &RegrasPatrocinio,
    clube: ClubId,
    cota: Cota,
    marca: u16,
    resposta: RespostaPatrocinio,
    out: &mut Vec<Command>,
) {
    let Some(o) = do_clube(world, clube).oferta_da_marca(cota, marca).copied() else {
        return;
    };
    let t = o.termos;
    match resposta {
        RespostaPatrocinio::Aceitar => out.push(cmd(clube, AcaoPatrocinio::Assinar(t))),
        RespostaPatrocinio::Recusar => {
            out.push(cmd(clube, AcaoPatrocinio::Recusar { cota, marca }));
        }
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
                out.push(cmd(clube, AcaoPatrocinio::RetirarOferta { cota, marca }));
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
            let (cota, marca) = (o.termos.cota, o.termos.marca);
            p.ofertas
                .retain(|x| (x.termos.cota, x.termos.marca) != (cota, marca));
            p.ofertas.push(o);
        }
        AcaoPatrocinio::RetirarOferta { cota, marca } => {
            p.ofertas
                .retain(|x| (x.termos.cota, x.termos.marca) != (cota, marca));
        }
        AcaoPatrocinio::Recusar { cota, marca } => {
            p.ofertas
                .retain(|x| (x.termos.cota, x.termos.marca) != (cota, marca));
            // as recusas de temporadas passadas já não valem
            p.recusadas.retain(|r| r.temporada == temporada);
            p.recusadas.push(Recusa {
                cota,
                marca,
                temporada,
            });
        }
        AcaoPatrocinio::Assinar(t) => {
            // assinar fecha a cota: as outras ofertas dela saem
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
