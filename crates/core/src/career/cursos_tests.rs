use super::*;
use crate::career::experiencia::tests::{IA, USUARIO, mundo};
use crate::{NationId, System, UserCommand, apply};

type TestResult = Result<(), CoreError>;

fn com_saldo(valor: i64) -> Result<World, CoreError> {
    let mut w = mundo()?;
    w.patrimonio.saldo = Money(valor);
    Ok(w)
}

fn recusa(r: Result<impl Sized, CoreError>) -> Option<RecusaCurso> {
    match r {
        Err(CoreError::CursoRecusado(r)) => Some(r),
        _ => None,
    }
}

/// Roda a fila do usuario e os comandos do dia ate `dias` depois.
fn fila_e_dias(w: &mut World, dias: i32) -> TestResult {
    for c in crate::cycle::UserCommands.run(w) {
        apply(w, c)?;
    }
    w.data = w.data.add_days(dias)?;
    for c in comandos_conclusao(w) {
        apply(w, c)?;
    }
    Ok(())
}

#[test]
fn inscricao_diz_por_que_foi_recusada() -> TestResult {
    let custo = crate::rules::CursosRules::default().exterior_custo;
    let w = com_saldo(custo - 1)?;
    let exterior = CursoTecnico::Exterior;
    assert_eq!(
        recusa(checar_curso(&w, exterior, Money::ZERO)),
        Some(RecusaCurso::SemDinheiro { falta: Money(1) })
    );
    // licenca B nao basta para o de selecoes (exige A)
    assert_eq!(
        recusa(checar_curso(&w, CursoTecnico::Selecoes, Money::ZERO)),
        Some(RecusaCurso::RequisitoFaltando(Requisito::Licenca(
            Licenca::A
        )))
    );
    assert_eq!(
        recusa(checar_curso(&w, CursoTecnico::Auxiliar, Money::ZERO)),
        Some(RecusaCurso::RequisitoFaltando(Requisito::Auxiliar))
    );
    let w = com_saldo(custo)?;
    assert!(checar_curso(&w, exterior, Money::ZERO).is_ok());
    // a despesa ja na fila gasta o mesmo saldo
    assert!(recusa(checar_curso(&w, exterior, Money(1))).is_some());
    Ok(())
}

#[test]
fn curso_pago_pelo_tecnico_habilita_o_exterior_e_nao_repete() -> TestResult {
    let r = crate::rules::CursosRules::default();
    let mut w = com_saldo(r.exterior_custo)?;
    let caixa_antes = w.gestao.financas.clone();
    // um clube de outro pais: sem o curso, o usuario nao pode assumi-lo
    w.clubes.get_mut(ClubId(2))?.pais = NationId(1);
    let fora = EmployerKind::Clube(ClubId(2));
    assert!(!habilitado(&w, USUARIO, fora));
    assert!(habilitado(&w, IA, fora));
    assert!(habilitado(&w, USUARIO, EmployerKind::Clube(ClubId(0))));
    apply(
        &mut w,
        Command::Enqueue(UserCommand::Curso(CursoTecnico::Exterior)),
    )?;
    // o mesmo curso duas vezes na fila
    assert!(
        apply(
            &mut w,
            Command::Enqueue(UserCommand::Curso(CursoTecnico::Exterior))
        )
        .is_err()
    );
    fila_e_dias(&mut w, i32::from(r.exterior_dias))?;
    assert_eq!(w.patrimonio.saldo, Money::ZERO);
    assert_eq!(w.gestao.financas, caixa_antes);
    assert!(habilitado(&w, USUARIO, fora));
    assert_eq!(
        recusa(checar_curso(&w, CursoTecnico::Exterior, Money::ZERO)),
        Some(RecusaCurso::JaFeito)
    );
    Ok(())
}

#[test]
fn sem_o_curso_de_selecoes_nao_ha_selecao() -> TestResult {
    let w = mundo()?;
    assert!(!habilitado(&w, USUARIO, EmployerKind::Selecao(NationId(0))));
    let mut w = w;
    w.patrimonio.cursos.concluidos.push(CursoTecnico::Selecoes);
    assert!(habilitado(&w, USUARIO, EmployerKind::Selecao(NationId(0))));
    Ok(())
}

#[test]
fn curso_de_atributo_soma_pontos_e_mais_de_um_corre_junto() -> TestResult {
    let r = crate::rules::CursosRules::default();
    let mut w = com_saldo(2 * r.atributo_custo)?;
    for a in [AtributoTecnico::Lideranca, AtributoTecnico::Tatica] {
        apply(
            &mut w,
            Command::Enqueue(UserCommand::Curso(CursoTecnico::Atributo(a))),
        )?;
    }
    fila_e_dias(&mut w, i32::from(r.atributo_dias))?;
    let t = w.tecnicos.get(USUARIO)?;
    let a = t.ficha.as_ref().ok_or(CoreError::InvalidRange)?.atributos;
    assert_eq!((a.lideranca, a.tatica, t.tatica), (7, 7, 7));
    assert!(w.patrimonio.cursos.em_andamento.is_empty());
    Ok(())
}

#[test]
fn auxiliar_escolhido_tem_forte_e_fraco_e_sobe_com_curso() -> TestResult {
    let r = crate::rules::CursosRules::default();
    let mut w = com_saldo(r.auxiliar_contratacao + 2 * r.auxiliar_curso_custo_por_nivel)?;
    apply(
        &mut w,
        Command::Enqueue(UserCommand::EscolherAuxiliar(PerfilAuxiliar::Estrategista)),
    )?;
    fila_e_dias(&mut w, 0)?;
    assert_eq!(
        w.patrimonio.auxiliar,
        Some(Auxiliar {
            perfil: PerfilAuxiliar::Estrategista,
            nivel: 1
        })
    );
    let e = efeito_no_time(&w, ClubId(0));
    // forte: entrosamento mais rapido; fraco: a derrota pesa mais
    assert_eq!((e.entrosamento_pct, e.moral_derrota), (115, -1));
    // o time da IA nao ganha nada
    assert_eq!(efeito_no_time(&w, ClubId(2)), EfeitoNoTime::NEUTRO);
    apply(
        &mut w,
        Command::Enqueue(UserCommand::Curso(CursoTecnico::Auxiliar)),
    )?;
    fila_e_dias(&mut w, i32::from(r.auxiliar_curso_dias))?;
    assert_eq!(w.patrimonio.auxiliar.map(|a| a.nivel), Some(2));
    assert_eq!(efeito_no_time(&w, ClubId(0)).entrosamento_pct, 120);
    // o mesmo perfil de novo e "ja feito"
    assert_eq!(
        recusa(checar_auxiliar(
            &w,
            PerfilAuxiliar::Estrategista,
            Money::ZERO
        )),
        Some(RecusaCurso::JaFeito)
    );
    Ok(())
}

#[test]
fn lideranca_amortece_a_derrota_a_cada_sete_pontos() -> TestResult {
    let mut w = mundo()?;
    assert_eq!(efeito_no_time(&w, ClubId(0)).moral_derrota, 0);
    let t = w.tecnicos.get_mut(USUARIO)?;
    if let Some(f) = t.ficha.as_mut() {
        f.atributos.lideranca = 14;
    }
    assert_eq!(efeito_no_time(&w, ClubId(0)).moral_derrota, 2);
    Ok(())
}

#[test]
fn licenca_recusa_com_motivo_para_a_tela() -> TestResult {
    let w = com_saldo(0)?;
    assert!(matches!(
        recusa(checar_curso(&w, CursoTecnico::Licenca, Money::ZERO)),
        Some(RecusaCurso::SemDinheiro { .. })
    ));
    Ok(())
}
