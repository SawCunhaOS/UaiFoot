//! Danca das cadeiras: os tecnicos da IA seguem as regras de confianca do
//! usuario, o clube sem tecnico contrata um livre compativel (ou espera a
//! resposta do usuario) e o mercado ganha tecnicos gerados quando escasseia.
//! Puro e inteiro; so `apply` grava.

use std::collections::{BTreeMap, BTreeSet};

use uaifoot_rules::{FaixaDivisao, IaRules, OfertasRules};

use super::confidence::{JogosPorClube, confianca_do_contrato, jogos_por_clube};
use super::offers::{contrato_clube, item_de, proposta_aberta};
use crate::rng::Sampling;
use crate::{
    Club, ClubId, Coach, CoachId, Command, Contract, ContractId, Controle, CoreError, Date,
    EmployerKind, InboxStatus, ModoJogo, Money, NameId, NewEntity, Proposta, Ref, SeedTree,
    SystemTag, TmpRef, World, divisao_do_clube, faixa, par_map_sorted, salario_de, termos_de,
};

const PROPOSITO_REPUTACAO: u32 = 1;
const PROPOSITO_TATICA: u32 = 2;
const PROPOSITO_NOME: u32 = 3;
const PROPOSITO_PAIS: u32 = 4;

/// `TmpRef`s deste modulo, longe dos da `Career` (mesmo emissor no lote).
const TMP_PROPOSTA: u32 = 1_000_000;
const TMP_TECNICO: u32 = 2_000_000;

/// Um clube sem tecnico e desde quando.
struct Vaga {
    clube: ClubId,
    desde: Date,
}

/// Avalia os tecnicos da IA, abre vagas, contrata e repoe o mercado. Os
/// clubes saem em ordem de `ClubId` e os tecnicos em ordem de `CoachId`.
pub fn run_ai_coach_carousel(world: &World, seed: u64) -> Result<Vec<Command>, CoreError> {
    // sem regras de carreira (pack minimo) nao ha mercado a simular
    let Ok(carreira) = world.regras_carreira() else {
        return Ok(Vec::new());
    };
    let (r, ia) = (&carreira.ofertas, &carreira.ia);
    let indice = jogos_por_clube(world);
    // os contratos de cada clube numa passada, em ordem de `ContractId`: o
    // `find`/`max` por clube varria todos os contratos (clubes x contratos)
    let mut por_clube: ContratosPorClube = BTreeMap::new();
    for (id, c) in world.contratos.iter() {
        if let EmployerKind::Clube(k) = c.employer {
            por_clube.entry(k).or_default().push((id, c));
        }
    }
    // a parte por clube nao sorteia: roda em paralelo e sai em ordem de
    // `ClubId`, com os mesmos comandos e vagas da versao serial
    let clubes: Vec<(ClubId, &Club)> = world.clubes.iter().collect();
    let avaliados = par_map_sorted(&clubes, |&(clube_id, clube)| {
        avaliar_clube(world, &indice, &por_clube, r, clube_id, clube)
    });
    let mut comandos = Vec::new();
    let mut vagas = Vec::new();
    for avaliado in avaliados {
        let (c, v) = avaliado?;
        comandos.extend(c);
        vagas.extend(v);
    }

    comandos.extend(preencher_vagas(world, seed, &vagas, r, ia)?);
    Ok(comandos)
}

/// Os contratos de clube de cada clube, em ordem de `ContractId`.
type ContratosPorClube<'a> = BTreeMap<ClubId, Vec<(ContractId, &'a Contract)>>;

/// O carrossel de um clube: as regras de confianca do tecnico da IA com
/// contrato vigente, a vaga aberta (demissao hoje ou fim do ultimo contrato)
/// ou o contrato padrao do tecnico do pack sem contrato. Sem RNG.
fn avaliar_clube(
    world: &World,
    indice: &JogosPorClube,
    por_clube: &ContratosPorClube,
    r: &OfertasRules,
    clube_id: ClubId,
    clube: &Club,
) -> Result<(Vec<Command>, Option<Vaga>), CoreError> {
    let hoje = world.data;
    let nada = Ok((Vec::new(), None));
    // o cargo de selecao e da Story 5.3; os estrangeiros ficam fora do mercado
    if clube.selecao.is_some() || world.clubes_estrangeiros.contains(&clube_id) {
        return nada;
    }
    let Ok(tecnico) = world.tecnicos.get(clube.tecnico) else {
        return nada;
    };
    let contratos = por_clube.get(&clube_id).map_or(&[][..], Vec::as_slice);
    if let Some(&(id, c)) = contratos.iter().find(|(_, c)| c.end_date > hoje) {
        // contrato de posse futura ou de outro tecnico: nao e deste lote
        if c.coach_id != clube.tecnico || c.start_date > hoje || tecnico.controle != Controle::Ia {
            return nada;
        }
        let regras = confianca_do_contrato(world, indice, id, c, clube_id, true)?;
        let vaga = regras
            .iter()
            .any(|c| matches!(c, Command::SackCoach { .. }))
            .then_some(Vaga {
                clube: clube_id,
                desde: hoje,
            });
        return Ok((regras, vaga));
    }
    match contratos.iter().map(|(_, c)| c.end_date).max() {
        Some(desde) => Ok((
            Vec::new(),
            Some(Vaga {
                clube: clube_id,
                desde,
            }),
        )),
        // tecnico do pack sem contrato: passa a ter o contrato padrao
        None if tecnico.controle == Controle::Ia => {
            let divisao = divisao_do_clube(world, clube, r);
            let comandos = faixa(r, divisao)
                .map(|f| Command::ContratarTecnicoIa {
                    tecnico: Ref::Id(clube.tecnico),
                    clube: clube_id,
                    termos: termos_de(
                        r,
                        divisao,
                        salario_de(r, f, tecnico.reputacao),
                        r.duracao_padrao,
                        Money(f.orcamento_transferencias),
                    ),
                })
                .into_iter()
                .collect();
            Ok((comandos, None))
        }
        None => nada,
    }
}

/// Tecnicos da IA sem clube e sem contrato vigente, em ordem de `CoachId`.
fn livres(world: &World) -> Vec<CoachId> {
    let mut empregados: BTreeSet<CoachId> = world.clubes.iter().map(|(_, c)| c.tecnico).collect();
    // com contrato vigente, numa passada (era tecnicos x contratos)
    empregados.extend(
        world
            .contratos
            .iter()
            .filter(|(_, c)| c.end_date > world.data)
            .map(|(_, c)| c.coach_id),
    );
    world
        .tecnicos
        .iter()
        .filter(|(id, t)| t.controle == Controle::Ia && !empregados.contains(id))
        .map(|(id, _)| id)
        .collect()
}

/// Proximidade (pontos-base) entre a reputacao do tecnico e a da faixa, ou
/// `None` se a pretensao salarial da ficha estoura o orcamento do clube.
// ponytail: o estilo so entra com ficha e o clube nao tem estilo proprio; so
// reputacao e salario decidem
fn compatibilidade(coach: &Coach, f: &FaixaDivisao) -> Option<u16> {
    if coach
        .ficha
        .as_ref()
        .is_some_and(|fi| fi.pretensoes.salario.0 > f.orcamento_salarial)
    {
        return None;
    }
    Some(10_000 - coach.reputacao.abs_diff(f.reputacao).min(10_000))
}

/// O usuario e candidato a vaga?
fn usuario_candidato(
    world: &World,
    clube: ClubId,
    divisao: u8,
    f: &FaixaDivisao,
    r: &OfertasRules,
) -> Option<bool> {
    if world.modo != ModoJogo::Carreira {
        return None;
    }
    let id = world.tecnico_do_usuario()?;
    let coach = world.tecnicos.get(id).ok()?;
    let ficha = coach.ficha.as_ref()?;
    let atual = contrato_clube(world, id);
    if atual.is_some_and(|(_, _, c)| c == clube) {
        return None;
    }
    let folga = if atual.is_some() {
        r.empregado_folga_reputacao
    } else {
        0
    };
    (divisao <= ficha.pretensoes.divisao_minima
        && coach.reputacao.saturating_add(folga) >= f.reputacao)
        .then_some(atual.is_some())
}

fn preencher_vagas(
    world: &World,
    seed: u64,
    vagas: &[Vaga],
    r: &OfertasRules,
    ia: &IaRules,
) -> Result<Vec<Command>, CoreError> {
    let hoje = world.data;
    let mut comandos = Vec::new();
    let livres = livres(world);
    let mut usados: BTreeSet<CoachId> = BTreeSet::new();
    let mut gerados = 0usize;
    let mut n_proposta = 0u32;

    for vaga in vagas {
        let clube = world.clubes.get(vaga.clube)?;
        let divisao = divisao_do_clube(world, clube, r);
        let Some(f) = faixa(r, divisao) else {
            continue;
        };
        // o usuario compativel tem a vaga primeiro, por `espera_proposta_dias`
        if let Some(empregado) = usuario_candidato(world, vaga.clube, divisao, f, r) {
            let ofertada = world.inbox.iter().any(|(_, i)| {
                i.proposta.is_some_and(|p| p.clube == vaga.clube) && i.criado_em >= vaga.desde
            });
            // sem emprego, a vaga vira proposta; empregado, a `Career` ja a oferece
            let limite = vaga.desde.add_days(i32::from(ia.espera_proposta_dias))?;
            if !empregado && !ofertada && hoje < limite {
                let proposta = Proposta {
                    clube: vaga.clube,
                    divisao,
                    meta_posicao: f.meta_posicao,
                    termos: termos_de(
                        r,
                        divisao,
                        salario_de(
                            r,
                            f,
                            world
                                .tecnico_do_usuario()
                                .and_then(|u| world.tecnicos.get(u).ok())
                                .map_or(0, |u| u.reputacao),
                        ),
                        r.duracao_padrao,
                        Money(f.orcamento_transferencias),
                    ),
                    rodada: 0,
                    pedido: None,
                    processada: false,
                    multa_troca: None,
                };
                comandos.push(Command::Create {
                    tmp: TmpRef(TMP_PROPOSTA + n_proposta),
                    entity: NewEntity::Inbox(item_de(world, r, proposta)?),
                });
                n_proposta += 1;
            }
            if hoje < limite && (proposta_aberta(world, vaga.clube) || !ofertada) {
                continue;
            }
        }
        // FR-53: a vaga fica aberta a candidatura antes de a IA a preencher
        let espera = world.regras_carreira()?.candidatura.espera_dias;
        if hoje < vaga.desde.add_days(i32::from(espera))? {
            continue;
        }
        let escolhido = livres
            .iter()
            .filter(|id| !usados.contains(id))
            .filter_map(|&id| {
                let score = compatibilidade(world.tecnicos.get(id).ok()?, f)?;
                (score >= ia.compat_min_bps).then_some((score, id))
            })
            // maior score; empate vai ao menor `CoachId`
            .max_by_key(|&(score, id)| (score, std::cmp::Reverse(id)));
        let (tecnico, reputacao) = match escolhido {
            Some((_, id)) => {
                usados.insert(id);
                (Ref::Id(id), world.tecnicos.get(id)?.reputacao)
            }
            None => {
                let g = gerar(world, seed, gerados, ia)?;
                gerados += 1;
                let reputacao = g.1.reputacao;
                comandos.push(Command::Create {
                    tmp: g.0,
                    entity: NewEntity::Coach(g.1),
                });
                // contratado na hora: nunca entra na conta dos livres
                (Ref::Tmp(g.0), reputacao)
            }
        };
        // proposta ainda aberta deste clube: a vaga acabou de ser preenchida
        comandos.extend(
            world
                .inbox
                .iter()
                .filter(|(_, i)| {
                    i.proposta
                        .is_some_and(|p| p.clube == vaga.clube && !p.processada)
                        && matches!(i.estado, InboxStatus::Pendente | InboxStatus::Respondido(_))
                })
                .map(|(item, _)| Command::EncerrarProposta { item }),
        );
        comandos.push(Command::ContratarTecnicoIa {
            tecnico,
            clube: vaga.clube,
            termos: termos_de(
                r,
                divisao,
                salario_de(r, f, reputacao),
                r.duracao_padrao,
                Money(f.orcamento_transferencias),
            ),
        });
    }

    // reposicao: livres que sobraram abaixo do piso
    let sobra = livres.len().saturating_sub(usados.len());
    let faltam = usize::from(ia.minimo_livres).saturating_sub(sobra);
    for _ in 0..faltam {
        let g = gerar(world, seed, gerados, ia)?;
        gerados += 1;
        comandos.push(Command::Create {
            tmp: g.0,
            entity: NewEntity::Coach(g.1),
        });
    }
    Ok(comandos)
}

/// Item 13 da 4.3 (17/12/2026): a reputacao inicial (pontos-base) de um
/// tecnico do pack, que nao a traz. Antes todos nasciam com `0` e o ranking
/// mostrava o 1o com reputacao 0,3. A Tatica `1..=20` cai na mesma faixa dos
/// tecnicos gerados pela IA (`reputacao_gerada_min..=max`), em linha reta.
pub fn reputacao_do_pack(tatica: u8, ia: &IaRules) -> u16 {
    let (min, max) = (
        ia.reputacao_gerada_min.min(ia.reputacao_gerada_max),
        ia.reputacao_gerada_min.max(ia.reputacao_gerada_max),
    );
    let passo = u32::from(tatica.clamp(1, 20) - 1);
    let extra = u32::from(max - min) * passo / 19;
    // `extra <= max - min`: cabe em u16
    min.saturating_add(extra as u16)
}

/// Sorteia um tecnico novo da IA: nome da tabela, reputacao e Tatica nas
/// faixas das regras. `n` distingue os do mesmo dia.
fn gerar(world: &World, seed: u64, n: usize, ia: &IaRules) -> Result<(TmpRef, Coach), CoreError> {
    let n = u32::try_from(n).unwrap_or(u32::MAX);
    let stream =
        |proposito| SeedTree::stream(seed, SystemTag::CarreiraIa, proposito, world.data, n, None);
    let nomes = u32::try_from(world.nomes.len()).map_err(|_| CoreError::NameTableFull)?;
    if nomes == 0 {
        return Err(CoreError::NameTableVazia);
    }
    let faixa_u16 = |a: u16, b: u16| i32::from(a.min(b))..=i32::from(a.max(b));
    let rep = faixa_u16(ia.reputacao_gerada_min, ia.reputacao_gerada_max);
    let tat = faixa_u16(
        u16::from(ia.tatica_gerada_min),
        u16::from(ia.tatica_gerada_max),
    );
    // ponytail: reusa um nome existente da tabela (sem sobrenome novo); gerar
    // nomes compostos exige intern em `apply`
    let nome = NameId(stream(PROPOSITO_NOME).below(nomes)?);
    let clubes = u32::try_from(world.clubes.len()).unwrap_or(u32::MAX).max(1);
    let pais = world
        .clubes
        .iter()
        .nth(usize::try_from(stream(PROPOSITO_PAIS).below(clubes)?).unwrap_or(0))
        .map(|(_, c)| c.pais)
        .ok_or(CoreError::InvalidRange)?;
    let coach = Coach {
        origem: None,
        nome,
        pais,
        // as faixas vem de `u8`/`u16` e o sorteio fica dentro delas
        tatica: stream(PROPOSITO_TATICA).range_inclusive(*tat.start(), *tat.end())? as u8,
        controle: Controle::Ia,
        ficha: None,
        reputacao: stream(PROPOSITO_REPUTACAO).range_inclusive(*rep.start(), *rep.end())? as u16,
        objetivo_selecao: None,
        fidelidade: 10_000,
        salario_mercado: Default::default(),
        ranking: Default::default(),
    };
    Ok((TmpRef(TMP_TECNICO + n), coach))
}

/// Um tecnico novo da IA como comando `Create`; o `CoachId` nasce em `apply`.
pub fn generate_replacement_coach(
    world: &World,
    seed: u64,
    tmp_id: u32,
) -> Result<Command, CoreError> {
    let (_, coach) = gerar(world, seed, tmp_id as usize, &world.regras_carreira()?.ia)?;
    Ok(Command::Create {
        tmp: TmpRef(tmp_id),
        entity: NewEntity::Coach(coach),
    })
}

#[cfg(test)]
#[path = "ai_coaches_tests.rs"]
mod tests;
