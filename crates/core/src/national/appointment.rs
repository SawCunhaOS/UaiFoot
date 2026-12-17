//! Cargo vago de selecao: a `Career` detecta a vacancia, avalia os tecnicos
//! pela reputacao exigida da nacao (com bonus de nacionalidade), convida o
//! usuario qualificado ou nomeia um tecnico da IA, e aplica o resfriamento
//! apos a recusa. Puro e inteiro; so `apply` grava.

use std::cmp::Reverse;

use uaifoot_rules::SelecaoRules;

use crate::career::generate_replacement_coach;
use crate::rng::Sampling;
use crate::{
    Club, ClubId, CoachId, Command, Controle, CoreError, EmployerKind, EventPriority,
    GameEventKind, InboxItem, InboxItemId, InboxKind, InboxStatus, Money, NationId,
    NationalVacancy, NewEntity, OPCAO_ACEITAR, Proposta, Ref, SeedTree, SystemTag, Termos, TmpRef,
    VacancyReason, World, opcoes_da_proposta, termos_de, validar_vinculo,
};

const PROPOSITO_RESFRIAMENTO: u32 = 30;
/// `TmpRef`s deste modulo, longe dos da `Career` e da danca das cadeiras.
const TMP_CONVITE: u32 = 3_000_000;
const TMP_TECNICO: u32 = 4_000_000;

/// Abre as vagas do dia (demissao, saida, fim de ciclo de Copa) e resolve cada
/// cargo vago: convite ao usuario qualificado ou tecnico da IA, as nacoes em
/// ordem de `ClubId`.
pub fn run_national_appointments(world: &World, seed: u64) -> Result<Vec<Command>, CoreError> {
    // sem regras de carreira (pack minimo) nao ha selecao a prover
    let Ok(carreira) = world.regras_carreira() else {
        return Ok(Vec::new());
    };
    let mut comandos = Vec::new();
    // tecnicos ja nomeados hoje: duas nacoes nao disputam o mesmo
    let mut nomeados = std::collections::BTreeSet::new();
    for (clube_id, clube) in world.clubes.iter() {
        let Some(nacao) = clube.selecao else {
            continue;
        };
        let vaga = match world.selecoes.get(nacao)?.vaga {
            Some(vaga) => vaga,
            None => {
                let Some(motivo) = detectar_vaga(world, clube, nacao) else {
                    continue;
                };
                comandos.push(Command::AbrirVagaSelecao { nacao, motivo });
                NationalVacancy {
                    desde: world.data,
                    motivo,
                }
            }
        };
        comandos.extend(resolver_vaga(
            world,
            &mut nomeados,
            seed,
            &carreira.selecao,
            clube_id,
            clube,
            nacao,
            vaga,
        )?);
    }
    Ok(comandos)
}

/// O contrato de selecao do tecnico que ainda comanda acabou e nenhum outro o
/// substitui: por que vagou.
fn detectar_vaga(world: &World, clube: &Club, nacao: NationId) -> Option<VacancyReason> {
    let hoje = world.data;
    let employer = EmployerKind::Selecao(nacao);
    let do_cargo = || {
        world
            .contratos
            .iter()
            .filter(|(_, c)| c.employer == employer)
    };
    if do_cargo().any(|(_, c)| c.end_date > hoje) {
        return None;
    }
    let (_, ultimo) = do_cargo()
        .filter(|(_, c)| c.coach_id == clube.tecnico)
        .max_by_key(|(_, c)| c.end_date)?;
    Some(if ultimo.severance_due.0 > 0 {
        VacancyReason::Demissao
    } else if ultimo.buyout_charged.0 > 0 {
        VacancyReason::Saida
    } else {
        VacancyReason::FimDeCiclo
    })
}

/// O contrato de selecao: salario pela forca, o ciclo de Copa e sem
/// exclusividade nem clausula de saida.
fn termos_da_selecao(world: &World, r: &SelecaoRules, forca: u8) -> Result<Termos, CoreError> {
    let salario = Money(r.salario_por_forca.saturating_mul(i64::from(forca.max(1))));
    Ok(Termos {
        exclusividade: false,
        clausula_saida: false,
        ..termos_de(
            &world.regras_carreira()?.ofertas,
            1,
            salario,
            r.duracao_anos,
            Money(0),
        )
    })
}

/// A proposta do cargo da selecao de `forca`, cujo time e `clube_id`.
pub(crate) fn proposta_da_selecao(
    world: &World,
    r: &SelecaoRules,
    clube_id: ClubId,
    forca: u8,
) -> Result<Proposta, CoreError> {
    Ok(Proposta {
        clube: clube_id,
        divisao: 0,
        meta_posicao: 0,
        termos: termos_da_selecao(world, r, forca)?,
        rodada: 0,
        pedido: None,
        processada: false,
        multa_troca: None,
    })
}

/// Reputacao do tecnico somada ao bonus de nacionalidade.
fn pontuacao(world: &World, r: &SelecaoRules, coach: CoachId, nacao: NationId) -> Option<u16> {
    let c = world.tecnicos.get(coach).ok()?;
    Some(
        c.reputacao
            .saturating_add(r.nation_affinity_bonus(c.pais == nacao)),
    )
}

#[expect(clippy::too_many_arguments)]
fn resolver_vaga(
    world: &World,
    nomeados: &mut std::collections::BTreeSet<CoachId>,
    seed: u64,
    r: &SelecaoRules,
    clube_id: ClubId,
    clube: &Club,
    nacao: NationId,
    vaga: NationalVacancy,
) -> Result<Vec<Command>, CoreError> {
    let hoje = world.data;
    let convite = world.inbox.iter().find(|(_, i)| {
        i.tipo == InboxKind::ConviteSelecao
            && i.criado_em >= vaga.desde
            && i.proposta.is_some_and(|p| p.clube == clube_id)
    });
    let mut comandos = Vec::new();
    match convite {
        Some((item, i)) if i.proposta.is_some_and(|p| !p.processada) => match i.estado {
            InboxStatus::Pendente => return Ok(comandos),
            // item 6: aceito, mas ainda exclusivo (a diretoria recusou a
            // liberacao): conta como recusa em vez de falhar no `apply`
            InboxStatus::Respondido(opcao)
                if opcao == OPCAO_ACEITAR
                    && world.tecnico_do_usuario().is_some_and(|u| {
                        validar_vinculo(world, u, EmployerKind::Selecao(nacao), false, None).is_ok()
                    }) =>
            {
                return Ok(vec![Command::AceitarProposta { item }]);
            }
            // recusa ou prazo vencido: resfriamento e a vaga passa a IA
            InboxStatus::Respondido(_) | InboxStatus::Expirado(_) => {
                comandos.push(Command::EncerrarProposta { item });
                comandos.push(Command::RegistrarResfriamento {
                    nacao,
                    ate: hoje.add_days(i32::from(r.resfriamento_dias))?,
                    penalty_bps: r.penalidade_bps,
                });
            }
        },
        // convite ja tratado: a vaga e da IA
        Some(_) => {}
        None => {
            if let Some(convite) = convidar(world, seed, r, clube_id, clube, nacao)? {
                return Ok(convite);
            }
            // FR-53: a vaga fica aberta a candidatura antes de a IA assumir
            let espera = world.regras_carreira()?.candidatura.espera_dias;
            if hoje < vaga.desde.add_days(i32::from(espera))? {
                return Ok(comandos);
            }
        }
    }
    comandos.extend(nomear_ia(world, nomeados, seed, r, clube, nacao)?);
    Ok(comandos)
}

/// O convite ao usuario, se ele passa na reputacao exigida, nao e o tecnico que
/// saiu, pode somar o vinculo e vence o fator do resfriamento.
fn convidar(
    world: &World,
    seed: u64,
    r: &SelecaoRules,
    clube_id: ClubId,
    clube: &Club,
    nacao: NationId,
) -> Result<Option<Vec<Command>>, CoreError> {
    let Some(usuario) = world.tecnico_do_usuario().filter(|&u| u != clube.tecnico) else {
        return Ok(None);
    };
    let n = world.selecoes.get(nacao)?;
    // item 6: o contrato exclusivo nao impede o convite; a tela oferece pedir
    // a liberacao a diretoria. So outra selecao ja assumida impede
    let vinculo = validar_vinculo(world, usuario, EmployerKind::Selecao(nacao), false, None);
    // item 10 da 4.3: sem o curso de selecoes nao ha convite
    let qualificado =
        crate::career::cursos::habilitado(world, usuario, EmployerKind::Selecao(nacao))
            && pontuacao(world, r, usuario, nacao)
                .is_some_and(|p| p >= r.required_reputation(n.forca))
            && matches!(vinculo, Ok(()) | Err(CoreError::ExclusividadeAtiva));
    if !qualificado {
        return Ok(None);
    }
    if let Some(c) = n.resfriamento.filter(|c| c.until > world.data) {
        let chance = 10_000 - c.penalty_bps.min(10_000);
        let passou = SeedTree::stream(
            seed,
            SystemTag::Carreira,
            PROPOSITO_RESFRIAMENTO,
            world.data,
            nacao.0,
            None,
        )
        .chance_bps(chance)?;
        if !passou {
            return Ok(None);
        }
    }
    let proposta = proposta_da_selecao(world, r, clube_id, n.forca)?;
    let item = InboxItem {
        id: InboxItemId(0),
        tipo: InboxKind::ConviteSelecao,
        criado_em: world.data,
        prazo: world.data.add_days(i32::from(r.prazo_dias))?,
        urgente: true,
        estado: InboxStatus::Pendente,
        opcoes: opcoes_da_proposta(false),
        proposta: Some(proposta),
    };
    Ok(Some(vec![
        Command::Create {
            tmp: TmpRef(TMP_CONVITE + nacao.0),
            entity: NewEntity::Inbox(item),
        },
        Command::Emit {
            priority: EventPriority::Interrompe,
            kind: GameEventKind::ConviteDeSelecao { selecao: clube_id },
        },
    ]))
}

/// O melhor tecnico da IA assume: maior pontuacao entre os que atingem a
/// reputacao exigida (empate: ranking mensal, depois `CoachId`); sem nenhum
/// qualificado, o de maior pontuacao; sem candidato, um gerado.
// ponytail: so tecnico da IA com contrato de clube nao exclusivo e candidato;
// os livres sao da danca das cadeiras, e ceder um a selecao no mesmo dia
// colidiria com a contratacao de clube
fn nomear_ia(
    world: &World,
    nomeados: &mut std::collections::BTreeSet<CoachId>,
    seed: u64,
    r: &SelecaoRules,
    clube: &Club,
    nacao: NationId,
) -> Result<Vec<Command>, CoreError> {
    let n = world.selecoes.get(nacao)?;
    let exigida = r.required_reputation(n.forca);
    let candidatos = world.tecnicos.iter().filter_map(|(id, t)| {
        let empregado = world.contratos.iter().any(|(_, c)| {
            c.coach_id == id && c.ativo(world.data) && matches!(c.employer, EmployerKind::Clube(_))
        });
        let de_selecao = world
            .clubes
            .iter()
            .any(|(_, k)| k.selecao.is_some() && k.tecnico == id);
        if t.controle != Controle::Ia
            || id == clube.tecnico
            || de_selecao
            || nomeados.contains(&id)
            || !empregado
            || validar_vinculo(world, id, EmployerKind::Selecao(nacao), false, None).is_err()
        {
            return None;
        }
        let posicao = if t.ranking.posicao == 0 {
            u32::MAX
        } else {
            t.ranking.posicao
        };
        let pontos = pontuacao(world, r, id, nacao)?;
        Some((pontos >= exigida, pontos, Reverse(posicao), Reverse(id)))
    });
    let termos = termos_da_selecao(world, r, n.forca)?;
    // qualificado vem antes; depois, a pontuacao
    let (tecnico, gerar) = match candidatos.max() {
        Some((.., Reverse(id))) => {
            nomeados.insert(id);
            (Ref::Id(id), None)
        }
        None => {
            let tmp = TMP_TECNICO + nacao.0;
            (
                Ref::Tmp(TmpRef(tmp)),
                Some(generate_replacement_coach(world, seed, tmp)?),
            )
        }
    };
    let mut comandos: Vec<Command> = gerar.into_iter().collect();
    comandos.push(Command::ContratarTecnicoSelecao {
        tecnico,
        nacao,
        termos,
    });
    Ok(comandos)
}

#[cfg(test)]
#[path = "appointment_tests.rs"]
mod tests;
