use super::*;
use crate::career::experiencia::tests::{IA, USUARIO, contrato, mundo};
use crate::{DesempenhoTemporada, apply};

type TestResult = Result<(), CoreError>;

/// O tecnico da IA do clube 2 saiu ontem: a vaga esta aberta.
fn com_vaga() -> Result<World, CoreError> {
    let mut w = mundo()?;
    let ontem = w.data.add_days(-1)?;
    let ids: Vec<_> = w
        .contratos
        .iter()
        .filter(|(_, k)| k.coach_id == IA)
        .map(|(id, _)| id)
        .collect();
    for id in ids {
        w.contratos.get_mut(id)?.end_date = ontem;
    }
    Ok(w)
}

fn item(c: &[Command]) -> Option<&InboxItem> {
    c.iter().find_map(|c| match c {
        Command::Create {
            entity: NewEntity::Inbox(i),
            ..
        } => Some(i),
        _ => None,
    })
}

#[test]
fn lista_so_os_cargos_sem_contrato_vigente() -> TestResult {
    let w = com_vaga()?;
    let vagas = vagas_abertas(&w);
    assert_eq!(
        vagas,
        vec![VagaAberta {
            cargo: EmployerKind::Clube(ClubId(2)),
            clube: ClubId(2),
            desde: w.data.add_days(-1)?,
        }]
    );
    // cargo ocupado: erro
    assert!(matches!(
        candidatura(&w, EmployerKind::Clube(ClubId(0))),
        Err(crate::CoreError::AcaoInvalida {
            motivo: "cargo nao esta vago"
        })
    ));
    Ok(())
}

#[test]
fn reputacao_licenca_e_historico_decidem_a_resposta() -> TestResult {
    let mut w = com_vaga()?;
    let cargo = EmployerKind::Clube(ClubId(2));
    // reputacao alta: vira proposta, com a multa do clube atual
    let c = candidatura(&w, cargo)?;
    let i = item(&c).ok_or(CoreError::InvalidRange)?;
    assert_eq!(i.tipo, InboxKind::Proposta);
    let p = i.proposta.ok_or(CoreError::InvalidRange)?;
    assert!(!p.processada && p.multa_troca.is_some());

    // sem reputacao: recusa, ja processada
    w.tecnicos.get_mut(USUARIO)?.reputacao = 0;
    let c = candidatura(&w, cargo)?;
    let i = item(&c).ok_or(CoreError::InvalidRange)?;
    assert_eq!(i.tipo, InboxKind::CandidaturaRecusada);
    assert!(i.proposta.is_some_and(|p| p.processada));

    // o historico compensa: 5 titulos
    w.tecnicos
        .get_mut(USUARIO)?
        .ranking
        .historico
        .push(DesempenhoTemporada {
            temporada: 2026,
            titulos: 5,
            ..Default::default()
        });
    let c = candidatura(&w, cargo)?;
    assert_eq!(item(&c).map(|i| i.tipo), Some(InboxKind::Proposta));

    // a licenca minima da divisao barra
    for r in w.regras.values_mut() {
        r.carreira.licenca.minima_por_divisao.insert(4, 3);
    }
    let c = candidatura(&w, cargo)?;
    assert_eq!(
        item(&c).map(|i| i.tipo),
        Some(InboxKind::CandidaturaRecusada)
    );
    Ok(())
}

#[test]
fn a_candidatura_entra_pela_fila_do_usuario() -> TestResult {
    let mut w = com_vaga()?;
    let cargo = EmployerKind::Clube(ClubId(2));
    apply(
        &mut w,
        Command::Enqueue(crate::UserCommand::Candidatar(cargo)),
    )?;
    crate::run_day(&mut w, &[&crate::cycle::UserCommands])?;
    assert!(
        w.inbox.iter().any(|(_, i)| i.tipo == InboxKind::Proposta
            && i.proposta.is_some_and(|p| p.clube == ClubId(2)))
    );
    // cargo ocupado e recusado ja na fila
    contrato(&mut w, IA, cargo)?;
    assert!(matches!(
        apply(
            &mut w,
            Command::Enqueue(crate::UserCommand::Candidatar(cargo))
        ),
        Err(crate::CoreError::AcaoInvalida {
            motivo: "cargo nao esta vago"
        })
    ));
    Ok(())
}

#[test]
fn a_ia_espera_a_janela_de_candidatura() -> TestResult {
    let mut w = com_vaga()?;
    // o usuario nao serve a vaga: sem a janela, a IA contrata no dia
    w.tecnicos.get_mut(USUARIO)?.reputacao = 0;
    let contrata = |w: &World| -> Result<bool, CoreError> {
        Ok(crate::career::run_ai_coach_carousel(w, 7)?
            .iter()
            .any(|c| matches!(c, Command::ContratarTecnicoIa { clube, .. } if clube.0 == 2)))
    };
    assert!(contrata(&w)?);
    for r in w.regras.values_mut() {
        r.carreira.candidatura.espera_dias = 3;
    }
    assert!(!contrata(&w)?);
    w.data = w.data.add_days(2)?;
    assert!(contrata(&w)?);
    Ok(())
}

/// A versao antiga de [`vagas_abertas`], que varria os contratos por clube:
/// referencia para a indexada dar o mesmo resultado.
fn vagas_abertas_antiga(world: &World) -> Vec<VagaAberta> {
    let hoje = world.data;
    let usuario = world.tecnico_do_usuario();
    let mut vagas = Vec::new();
    for (clube, c) in world.clubes.iter() {
        let (cargo, desde) = match c.selecao {
            None => {
                let cargo = EmployerKind::Clube(clube);
                let do_cargo = || {
                    world
                        .contratos
                        .iter()
                        .filter(move |(_, k)| k.employer == cargo)
                };
                if do_cargo().any(|(_, k)| k.end_date > hoje) {
                    continue;
                }
                let Some(desde) = do_cargo().map(|(_, k)| k.end_date).max() else {
                    continue;
                };
                (cargo, desde)
            }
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

#[test]
fn vagas_abertas_indexada_bate_com_a_varredura_antiga() -> TestResult {
    let ocupado = mundo()?;
    let uma_vaga = com_vaga()?;
    // daqui a 20 anos todo contrato venceu: todos os clubes com contrato vagam
    let mut todas = com_vaga()?;
    todas.data = todas.data.add_days(20 * 365)?;
    for w in [&ocupado, &uma_vaga, &todas] {
        assert_eq!(vagas_abertas(w), vagas_abertas_antiga(w));
    }
    assert!(vagas_abertas(&todas).len() > 1);
    Ok(())
}
