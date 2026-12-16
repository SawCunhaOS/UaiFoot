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
