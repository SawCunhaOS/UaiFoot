//! Candidatura a vagas abertas de clube e selecao (FR-53, estende a FR-3): a
//! lista dos cargos sem tecnico e a resposta, que depende da reputacao, da
//! licenca e do historico (titulos e premios). Aceita, vira a proposta (ou o
//! convite) de sempre na Caixa de entrada; recusada, um aviso. Puro; so
//! `apply` grava.

use std::collections::BTreeMap;

use crate::{
    ClubId, CoachId, Command, CoreError, Date, EmployerKind, InboxItem, InboxItemId, InboxKind,
    InboxOption, InboxStatus, Money, NewEntity, Premiado, Proposta, TmpRef, World,
    divisao_do_clube, faixa, salario_de, termos_de, validar_vinculo,
};

/// `TmpRef` da candidatura, longe dos demais produtores do lote.
const TMP_CANDIDATURA: u32 = 5_000_000;

/// Um cargo sem tecnico.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VagaAberta {
    pub cargo: EmployerKind,
    /// O clube (ou o time da selecao).
    pub clube: ClubId,
    pub desde: Date,
}

/// Os cargos vagos hoje, clubes e depois selecoes, em ordem de `ClubId`; o do
/// proprio tecnico do usuario fica de fora.
pub fn vagas_abertas(world: &World) -> Vec<VagaAberta> {
    let hoje = world.data;
    let usuario = world.tecnico_do_usuario();
    // por clube empregador, uma passada so nos contratos: (algum vigente,
    // maior fim); varrer os contratos por clube custava O(clubes x contratos)
    let mut por_clube: BTreeMap<ClubId, (bool, Date)> = BTreeMap::new();
    for (_, k) in world.contratos.iter() {
        if let EmployerKind::Clube(id) = k.employer {
            let e = por_clube.entry(id).or_insert((false, k.end_date));
            e.0 |= k.end_date > hoje;
            e.1 = e.1.max(k.end_date);
        }
    }
    let mut vagas = Vec::new();
    for (clube, c) in world.clubes.iter() {
        let (cargo, desde) = match c.selecao {
            None => match por_clube.get(&clube) {
                // sem contrato nenhum: tecnico do pack, a IA o efetiva hoje
                None | Some((true, _)) => continue,
                Some(&(false, desde)) => (EmployerKind::Clube(clube), desde),
            },
            Some(n) => match world.selecoes.get(n).ok().and_then(|s| s.vaga) {
                Some(v) => (EmployerKind::Selecao(n), v.desde),
                None => continue,
            },
        };
        if Some(c.tecnico) == usuario
            && world.contratos.iter().any(|(_, k)| {
                k.employer == cargo && Some(k.coach_id) == usuario && k.end_date > hoje
            })
        {
            continue;
        }
        vagas.push(VagaAberta {
            cargo,
            clube,
            desde,
        });
    }
    vagas.sort_by_key(|v| (matches!(v.cargo, EmployerKind::Selecao(_)), v.clube));
    vagas
}

/// Pontos de reputacao que o historico do tecnico soma: titulos e premios.
fn bonus_historico(world: &World, coach: CoachId) -> u16 {
    let Ok(r) = world.regras_carreira() else {
        return 0;
    };
    let titulos: u32 = world.tecnicos.get(coach).map_or(0, |t| {
        t.ranking
            .historico
            .iter()
            .map(|d| u32::from(d.titulos))
            .sum()
    });
    let premios = world.premiacoes.de(Premiado::Tecnico(coach)).count();
    let total = titulos
        .saturating_mul(u32::from(r.candidatura.bonus_por_titulo))
        .saturating_add(
            u32::try_from(premios)
                .unwrap_or(u32::MAX)
                .saturating_mul(u32::from(r.candidatura.bonus_por_premio)),
        );
    u16::try_from(total).unwrap_or(u16::MAX)
}

/// A resposta a candidatura do usuario ao `cargo`: os comandos do item da
/// Caixa de entrada (proposta, convite ou recusa). Cargo que nao esta vago,
/// sem tecnico do usuario ou sem ficha e erro.
pub fn candidatura(world: &World, cargo: EmployerKind) -> Result<Vec<Command>, CoreError> {
    let invalida = |motivo| CoreError::AcaoInvalida { motivo };
    let coach = world
        .tecnico_do_usuario()
        .ok_or(invalida("sem tecnico do usuario"))?;
    let tecnico = world.tecnicos.get(coach)?;
    let ficha = tecnico
        .ficha
        .as_ref()
        .ok_or(invalida("tecnico sem ficha"))?;
    let vaga = vagas_abertas(world)
        .into_iter()
        .find(|v| v.cargo == cargo)
        .ok_or(invalida("cargo nao esta vago"))?;
    let regras = world.regras_carreira()?;
    let r = &regras.ofertas;
    let pontos = tecnico
        .reputacao
        .saturating_add(bonus_historico(world, coach));
    let empregado = super::offers::contrato_clube(world, coach);
    // a troca de clube substitui o contrato atual
    let troca = match cargo {
        EmployerKind::Clube(_) => empregado.map(|(id, _, _)| id),
        EmployerKind::Selecao(_) => None,
    };
    // item 10 da 4.3: selecao e clube de outro pais pedem o curso
    let vinculo_ok = validar_vinculo(world, coach, cargo, false, troca).is_ok()
        && super::cursos::habilitado(world, coach, cargo);
    let (tipo_aceita, proposta, aceita) = match cargo {
        EmployerKind::Clube(clube) => {
            let divisao = divisao_do_clube(world, world.clubes.get(clube)?, r);
            let f = faixa(r, divisao).ok_or(invalida("divisao sem faixa"))?;
            let folga = if empregado.is_some() {
                r.empregado_folga_reputacao
            } else {
                0
            };
            let aceita = vinculo_ok
                && divisao <= ficha.pretensoes.divisao_minima
                && pontos.saturating_add(folga) >= f.reputacao
                && super::patrimonio::licenca_basta(world, coach, divisao);
            let multa = empregado
                .map(|(_, k, _)| k.multa_proporcional(k.club_buyout, world.data, r.multa_teto_bps));
            let proposta = Proposta {
                clube,
                divisao,
                meta_posicao: f.meta_posicao,
                termos: termos_de(
                    r,
                    divisao,
                    salario_de(r, f, tecnico.reputacao),
                    r.duracao_padrao,
                    Money(f.orcamento_transferencias),
                ),
                rodada: 0,
                pedido: None,
                processada: false,
                multa_troca: multa,
            };
            (InboxKind::Proposta, proposta, aceita)
        }
        EmployerKind::Selecao(nacao) => {
            let s = &regras.selecao;
            let n = world.selecoes.get(nacao)?;
            let resfriada = n.resfriamento.is_some_and(|c| c.until > world.data);
            let aceita = vinculo_ok
                && !resfriada
                && pontos.saturating_add(s.nation_affinity_bonus(tecnico.pais == nacao))
                    >= s.required_reputation(n.forca);
            let proposta =
                crate::national::appointment::proposta_da_selecao(world, s, vaga.clube, n.forca)?;
            (InboxKind::ConviteSelecao, proposta, aceita)
        }
    };
    let prazo_dias = if aceita {
        r.prazo_dias
    } else {
        regras.candidatura.aviso_prazo_dias
    };
    let item = InboxItem {
        id: InboxItemId(0),
        tipo: if aceita {
            tipo_aceita
        } else {
            InboxKind::CandidaturaRecusada
        },
        criado_em: world.data,
        prazo: world.data.add_days(i32::from(prazo_dias))?,
        urgente: false,
        estado: InboxStatus::Pendente,
        opcoes: if aceita {
            crate::opcoes_da_proposta(
                tipo_aceita == InboxKind::Proposta && proposta.rodada < r.rodadas_negociacao,
            )
        } else {
            vec![InboxOption {
                id: super::confidence::OPCAO_CIENTE,
                padrao: true,
            }]
        },
        // a recusa leva o clube, ja processada: nunca vira proposta aberta
        proposta: Some(Proposta {
            processada: !aceita,
            ..proposta
        }),
    };
    Ok(vec![Command::Create {
        tmp: TmpRef(TMP_CANDIDATURA + vaga.clube.0),
        entity: NewEntity::Inbox(item),
    }])
}

#[cfg(test)]
#[path = "candidatura_tests.rs"]
mod tests;
