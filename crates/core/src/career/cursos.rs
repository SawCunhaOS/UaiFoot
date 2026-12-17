//! Itens 9 a 12 da 4.3 (17/12/2026): os cursos do tecnico do usuario alem
//! da licenca (habilitacao para selecoes e para o exterior, pontos de
//! atributo), a escolha do auxiliar e os cursos dele, e o efeito do tecnico e
//! do auxiliar no time.
//!
//! Regra da secao: tudo e pago com o patrimonio do tecnico, nunca com o caixa
//! do clube. A inscricao devolve [`RecusaCurso`] para a tela dizer por que nao
//! deu (item 9). Puro; so `apply` grava (pelos [`ComandoCarreira`]).

use serde::{Deserialize, Serialize};

use super::painel::ComandoCarreira;
use crate::{ClubId, CoachId, Command, CoreError, Date, EmployerKind, Licenca, Money, World};

/// Um atributo do tecnico, na ordem de
/// [`AtributosTecnico::todos`](crate::AtributosTecnico::todos).
///
/// O `postcard` grava o indice da variante: so acrescente no fim.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum AtributoTecnico {
    Tatica,
    LeituraDeJogo,
    Motivacao,
    GestaoDeElenco,
    Desenvolvimento,
    Negociacao,
    Lideranca,
}

impl AtributoTecnico {
    /// Os sete, na ordem de `AtributosTecnico::todos`.
    pub const TODOS: [Self; 7] = [
        Self::Tatica,
        Self::LeituraDeJogo,
        Self::Motivacao,
        Self::GestaoDeElenco,
        Self::Desenvolvimento,
        Self::Negociacao,
        Self::Lideranca,
    ];

    /// O indice em `AtributosTecnico::todos`.
    pub const fn indice(self) -> usize {
        self as usize
    }
}

/// Um curso que o tecnico do usuario pode fazer. Pode fazer mais de um, ao
/// mesmo tempo, desde que nao repita um em andamento.
///
/// O `postcard` grava o indice da variante: so acrescente no fim.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum CursoTecnico {
    /// A proxima licenca (Story 14.2; o andamento fica em
    /// `Patrimonio::curso`).
    Licenca,
    /// Habilita a treinar selecoes; sem ele nao ha convite nem candidatura.
    Selecoes,
    /// Habilita a treinar clubes de outro pais que o do tecnico.
    Exterior,
    /// Soma `atributo_pontos` ao atributo, ate o teto. Repetivel.
    Atributo(AtributoTecnico),
    /// Sobe um nivel do auxiliar; exige um contratado.
    Auxiliar,
}

/// Um curso em andamento e o dia em que acaba.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CursoEmAndamento {
    pub curso: CursoTecnico,
    pub conclusao: Date,
}

/// Os cursos do tecnico do usuario fora o de licenca.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CursosTecnico {
    /// Os concluidos, em ordem de conclusao (os de atributo podem repetir).
    pub concluidos: Vec<CursoTecnico>,
    /// Os em andamento, em ordem de inscricao; no maximo um de cada.
    pub em_andamento: Vec<CursoEmAndamento>,
}

impl CursosTecnico {
    /// O curso ja foi concluido alguma vez?
    pub fn concluiu(&self, curso: CursoTecnico) -> bool {
        self.concluidos.contains(&curso)
    }
}

/// Item 12: o perfil do auxiliar, com um ponto forte e um fraco no controle
/// do time ([`efeito_do_auxiliar`]).
///
/// O `postcard` grava o indice da variante: so acrescente no fim.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum PerfilAuxiliar {
    /// Forte: levanta a moral na vitoria (e, do nivel 3, na derrota). Fraco:
    /// o entrosamento cresce mais devagar.
    Motivador,
    /// Forte: o entrosamento cresce mais rapido, mais a cada nivel. Fraco: a
    /// derrota pesa mais na moral.
    Estrategista,
    /// Forte: a derrota pesa menos na moral e o entrosamento cresce um pouco
    /// mais. Fraco: a vitoria anima menos (cobra mesmo vencendo).
    Disciplinador,
}

impl PerfilAuxiliar {
    /// Os perfis, em ordem fixa.
    pub const TODOS: [Self; 3] = [Self::Motivador, Self::Estrategista, Self::Disciplinador];
}

/// Item 12: o auxiliar escolhido pelo tecnico do usuario.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Auxiliar {
    pub perfil: PerfilAuxiliar,
    /// `1..=auxiliar_nivel_max`; cada curso sobe um.
    pub nivel: u8,
}

/// O que falta para cumprir um curso.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Requisito {
    /// Licenca minima para se inscrever.
    Licenca(Licenca),
    /// Um auxiliar contratado.
    Auxiliar,
}

/// Item 9: por que a inscricao num curso (ou a contratacao do auxiliar) foi
/// recusada. A tela mostra o motivo em vez de ficar no mesmo estado.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum RecusaCurso {
    /// Sem tecnico do usuario com ficha (modo livre).
    SemTecnico,
    /// O patrimonio nao cobre o custo mais as despesas ja na fila.
    SemDinheiro {
        falta: Money,
    },
    /// Habilitacao ja feita, licenca no topo ou auxiliar do mesmo perfil.
    JaFeito,
    /// O mesmo curso ja esta em andamento.
    EmAndamento,
    /// O atributo (ou o nivel do auxiliar) ja esta no teto.
    NoTeto,
    RequisitoFaltando(Requisito),
}

impl From<RecusaCurso> for CoreError {
    fn from(r: RecusaCurso) -> Self {
        Self::CursoRecusado(r)
    }
}

/// A ficha e o id do tecnico do usuario.
fn usuario(world: &World) -> Result<(CoachId, &crate::Ficha), RecusaCurso> {
    let coach = world.tecnico_do_usuario().ok_or(RecusaCurso::SemTecnico)?;
    let ficha = world
        .tecnicos
        .get(coach)
        .ok()
        .and_then(|t| t.ficha.as_ref())
        .ok_or(RecusaCurso::SemTecnico)?;
    Ok((coach, ficha))
}

/// Recusa a despesa que o patrimonio nao cobre.
fn cobrir(world: &World, custo: Money, outras: Money) -> Result<(), RecusaCurso> {
    let falta = custo
        .saturating_add(outras)
        .0
        .saturating_sub(world.patrimonio.saldo.0);
    if falta > 0 {
        return Err(RecusaCurso::SemDinheiro {
            falta: Money(falta),
        });
    }
    Ok(())
}

/// O nivel de licenca `n` (`0` = C a `3` = Pro); acima, Pro.
fn licenca_do_nivel(n: u8) -> Licenca {
    match n {
        0 => Licenca::C,
        1 => Licenca::B,
        2 => Licenca::A,
        _ => Licenca::Pro,
    }
}

/// O custo cheio e a duracao (dias) do `curso` pelas regras, sem conferir
/// nada. A licenca usa a proxima licenca da ficha.
pub fn custo_e_duracao(world: &World, curso: CursoTecnico) -> Result<(Money, u16), CoreError> {
    let regras = world.regras_carreira()?;
    let r = &regras.cursos;
    Ok(match curso {
        CursoTecnico::Licenca => {
            let destino = usuario(world)
                .ok()
                .and_then(|(_, f)| f.licenca.proxima())
                .unwrap_or(Licenca::Pro);
            let l = &regras.licenca;
            (
                Money(l.curso_custo.do_nivel(destino.nivel())),
                u16::try_from(l.curso_meses.do_nivel(destino.nivel()).saturating_mul(30))
                    .unwrap_or(u16::MAX),
            )
        }
        CursoTecnico::Selecoes => (Money(r.selecoes_custo), r.selecoes_dias),
        CursoTecnico::Exterior => (Money(r.exterior_custo), r.exterior_dias),
        CursoTecnico::Atributo(_) => (Money(r.atributo_custo), r.atributo_dias),
        CursoTecnico::Auxiliar => {
            let destino = world.patrimonio.auxiliar.map_or(1, |a| a.nivel + 1);
            (
                Money(
                    r.auxiliar_curso_custo_por_nivel
                        .saturating_mul(i64::from(destino)),
                ),
                r.auxiliar_curso_dias,
            )
        }
    })
}

/// Item 9: o curso cabe hoje? Devolve o custo e o dia da conclusao, ou o
/// motivo da recusa. `outras` sao as despesas do usuario ja na fila do dia.
/// A licenca segue [`super::patrimonio::curso_disponivel`].
pub fn checar_curso(
    world: &World,
    curso: CursoTecnico,
    outras: Money,
) -> Result<(Money, Date), CoreError> {
    if curso == CursoTecnico::Licenca {
        let (_, custo) = super::patrimonio::curso_disponivel(world, outras)?;
        let (_, dias) = custo_e_duracao(world, curso)?;
        return Ok((custo, world.data.add_days(i32::from(dias))?));
    }
    let (_, ficha) = usuario(world)?;
    let p = &world.patrimonio;
    if p.cursos.em_andamento.iter().any(|c| c.curso == curso) {
        return Err(RecusaCurso::EmAndamento.into());
    }
    let regras = world.regras_carreira()?;
    let r = &regras.cursos;
    let exige = |minima: u8| {
        let l = licenca_do_nivel(minima);
        if ficha.licenca < l {
            Err(RecusaCurso::RequisitoFaltando(Requisito::Licenca(l)))
        } else {
            Ok(())
        }
    };
    match curso {
        CursoTecnico::Licenca => {}
        CursoTecnico::Selecoes | CursoTecnico::Exterior if p.cursos.concluiu(curso) => {
            return Err(RecusaCurso::JaFeito.into());
        }
        CursoTecnico::Selecoes => exige(r.selecoes_licenca_minima)?,
        CursoTecnico::Exterior => exige(r.exterior_licenca_minima)?,
        CursoTecnico::Atributo(a) => {
            let valor = ficha.atributos.todos()[a.indice()].1;
            if valor >= regras.evolucao.teto {
                return Err(RecusaCurso::NoTeto.into());
            }
        }
        CursoTecnico::Auxiliar => {
            let aux = p
                .auxiliar
                .ok_or(RecusaCurso::RequisitoFaltando(Requisito::Auxiliar))?;
            if aux.nivel >= r.auxiliar_nivel_max {
                return Err(RecusaCurso::NoTeto.into());
            }
        }
    }
    let (custo, dias) = custo_e_duracao(world, curso)?;
    cobrir(world, custo, outras)?;
    Ok((custo, world.data.add_days(i32::from(dias))?))
}

/// Item 12: a contratacao (ou troca) do auxiliar cabe hoje? Devolve o custo.
/// Trocar recusa com um curso do auxiliar em andamento.
pub fn checar_auxiliar(
    world: &World,
    perfil: PerfilAuxiliar,
    outras: Money,
) -> Result<Money, CoreError> {
    usuario(world)?;
    let p = &world.patrimonio;
    if p.auxiliar.is_some_and(|a| a.perfil == perfil) {
        return Err(RecusaCurso::JaFeito.into());
    }
    if p.cursos
        .em_andamento
        .iter()
        .any(|c| c.curso == CursoTecnico::Auxiliar)
    {
        return Err(RecusaCurso::EmAndamento.into());
    }
    let custo = Money(world.regras_carreira()?.cursos.auxiliar_contratacao);
    cobrir(world, custo, outras)?;
    Ok(custo)
}

/// Item 10: o tecnico pode assumir o `cargo`? Selecao exige o curso de
/// selecoes; clube de outro pais que o do tecnico, o do exterior. So o
/// tecnico do usuario com ficha passa pela regra: a IA e livre.
pub fn habilitado(world: &World, coach: CoachId, cargo: EmployerKind) -> bool {
    let Ok((usuario, ficha)) = usuario(world) else {
        return true;
    };
    if usuario != coach {
        return true;
    }
    let cursos = &world.patrimonio.cursos;
    match cargo {
        EmployerKind::Selecao(_) => cursos.concluiu(CursoTecnico::Selecoes),
        EmployerKind::Clube(k) => {
            world
                .clubes
                .get(k)
                .is_ok_and(|c| c.pais == ficha.nacionalidade)
                || cursos.concluiu(CursoTecnico::Exterior)
        }
    }
}

/// Itens 11 e 12: o que o tecnico e o auxiliar somam a moral de cada atleta
/// do time depois de um jogo, e o peso (%) no ganho de entrosamento.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EfeitoNoTime {
    /// Somado ao delta de moral da vitoria.
    pub moral_vitoria: i64,
    /// Somado ao delta de moral da derrota (positivo amortece).
    pub moral_derrota: i64,
    /// Peso sobre o ganho de entrosamento por jogo; `100` = sem ajuste.
    pub entrosamento_pct: i64,
}

impl EfeitoNoTime {
    /// Sem efeito: o time da IA.
    pub const NEUTRO: Self = Self {
        moral_vitoria: 0,
        moral_derrota: 0,
        entrosamento_pct: 100,
    };
}

/// Item 12: o ponto forte e o fraco do `auxiliar`, ja com o nivel.
/// Calibrado com moderacao: a vitoria e a derrota valem `+2`/`-2` de moral
/// (`RecoveryRules`), e o auxiliar move no maximo um ponto ou dois.
pub fn efeito_do_auxiliar(auxiliar: Auxiliar) -> EfeitoNoTime {
    let nivel = i64::from(auxiliar.nivel.max(1));
    let mut e = EfeitoNoTime::NEUTRO;
    match auxiliar.perfil {
        PerfilAuxiliar::Motivador => {
            e.moral_vitoria = 1;
            e.moral_derrota = i64::from(nivel >= 3);
            e.entrosamento_pct = 80;
        }
        PerfilAuxiliar::Estrategista => {
            e.entrosamento_pct = 110 + 5 * nivel;
            e.moral_derrota = -1;
        }
        PerfilAuxiliar::Disciplinador => {
            e.moral_derrota = 1;
            e.entrosamento_pct = 100 + 3 * nivel;
            e.moral_vitoria = -1;
        }
    }
    e
}

/// Itens 11 e 12: o efeito do tecnico do usuario e do auxiliar dele no time
/// do `clube`; [`EfeitoNoTime::NEUTRO`] nos times da IA. A lideranca amortece
/// a derrota em um ponto a cada 7 (`5` inicial: nada; `7`: 1; `14`: 2).
pub fn efeito_no_time(world: &World, clube: ClubId) -> EfeitoNoTime {
    let Ok((coach, ficha)) = usuario(world) else {
        return EfeitoNoTime::NEUTRO;
    };
    if world.clubes.get(clube).map(|c| c.tecnico) != Ok(coach) {
        return EfeitoNoTime::NEUTRO;
    }
    let mut e = world
        .patrimonio
        .auxiliar
        .map_or(EfeitoNoTime::NEUTRO, efeito_do_auxiliar);
    e.moral_derrota += i64::from(ficha.atributos.lideranca / 7);
    e
}

/// Os cursos que acabam hoje (ou antes, num dia pulado).
pub fn comandos_conclusao(world: &World) -> Vec<Command> {
    world
        .patrimonio
        .cursos
        .em_andamento
        .iter()
        .filter(|c| c.conclusao <= world.data)
        .map(|c| Command::Carreira(ComandoCarreira::ConcluirCursoTecnico(c.curso)))
        .collect()
}

/// O custo cheio que um pedido do usuario tira do patrimonio, mesmo que o
/// saldo nao cubra; `None` se o pedido nao e de curso nem de auxiliar.
pub fn despesa_do_pedido(world: &World, comando: &crate::UserCommand) -> Option<Money> {
    match comando {
        crate::UserCommand::Curso(curso) => custo_e_duracao(world, *curso).ok().map(|c| c.0),
        crate::UserCommand::EscolherAuxiliar(_) => world
            .regras_carreira()
            .ok()
            .map(|r| Money(r.cursos.auxiliar_contratacao)),
        _ => None,
    }
}

/// Os comandos de um pedido de curso ja conferido ao entrar na fila; o que
/// deixou de caber some sem efeito.
pub fn comandos_do_curso(world: &World, curso: CursoTecnico) -> Vec<Command> {
    if curso == CursoTecnico::Licenca {
        return super::patrimonio::curso_disponivel(world, Money::ZERO)
            .map(|_| vec![Command::IniciarCurso])
            .unwrap_or_default();
    }
    checar_curso(world, curso, Money::ZERO)
        .map(|(custo, conclusao)| {
            vec![Command::Carreira(ComandoCarreira::IniciarCursoTecnico {
                curso,
                custo,
                conclusao,
            })]
        })
        .unwrap_or_default()
}

/// Os comandos de um pedido de auxiliar ja conferido ao entrar na fila.
pub fn comandos_do_auxiliar(world: &World, perfil: PerfilAuxiliar) -> Vec<Command> {
    checar_auxiliar(world, perfil, Money::ZERO)
        .map(|custo| {
            vec![Command::Carreira(ComandoCarreira::ContratarAuxiliar {
                perfil,
                custo,
            })]
        })
        .unwrap_or_default()
}

/// Grava o inicio de um curso: debita o patrimonio e o poe em andamento.
pub(crate) fn iniciar(
    world: &mut World,
    curso: CursoTecnico,
    custo: Money,
    conclusao: Date,
) -> Result<(), CoreError> {
    if world
        .patrimonio
        .cursos
        .em_andamento
        .iter()
        .any(|c| c.curso == curso)
    {
        return Err(RecusaCurso::EmAndamento.into());
    }
    crate::apply::lancar(
        world,
        super::patrimonio::OrigemLancamento::Curso(curso),
        Money(custo.0.saturating_neg()),
    )?;
    world
        .patrimonio
        .cursos
        .em_andamento
        .push(CursoEmAndamento { curso, conclusao });
    Ok(())
}

/// Grava a conclusao: a habilitacao, os pontos do atributo ou o nivel do
/// auxiliar.
pub(crate) fn concluir(world: &mut World, curso: CursoTecnico) -> Result<(), CoreError> {
    let cursos = &mut world.patrimonio.cursos;
    let i = cursos
        .em_andamento
        .iter()
        .position(|c| c.curso == curso)
        .ok_or(CoreError::AcaoInvalida {
            motivo: "curso nao esta em andamento",
        })?;
    cursos.em_andamento.remove(i);
    cursos.concluidos.push(curso);
    let regras = world.regras_carreira()?;
    let (pontos, teto, nivel_max) = (
        regras.cursos.atributo_pontos,
        regras.evolucao.teto,
        regras.cursos.auxiliar_nivel_max,
    );
    match curso {
        CursoTecnico::Atributo(a) => {
            let coach = world.tecnico_do_usuario().ok_or(RecusaCurso::SemTecnico)?;
            let t = world.tecnicos.get_mut(coach)?;
            let ficha = t.ficha.as_mut().ok_or(RecusaCurso::SemTecnico)?;
            if let Some(v) = ficha.atributos.todos_mut().into_iter().nth(a.indice()) {
                *v = v.saturating_add(pontos).min(teto).max(*v);
            }
            t.tatica = ficha.atributos.tatica;
        }
        CursoTecnico::Auxiliar => {
            if let Some(aux) = world.patrimonio.auxiliar.as_mut() {
                aux.nivel = aux.nivel.saturating_add(1).min(nivel_max);
            }
        }
        CursoTecnico::Licenca | CursoTecnico::Selecoes | CursoTecnico::Exterior => {}
    }
    Ok(())
}

/// Grava a contratacao do auxiliar: debita o patrimonio; ele comeca no nivel 1.
pub(crate) fn contratar_auxiliar(
    world: &mut World,
    perfil: PerfilAuxiliar,
    custo: Money,
) -> Result<(), CoreError> {
    crate::apply::lancar(
        world,
        super::patrimonio::OrigemLancamento::Auxiliar(perfil),
        Money(custo.0.saturating_neg()),
    )?;
    world.patrimonio.auxiliar = Some(Auxiliar { perfil, nivel: 1 });
    Ok(())
}

#[cfg(test)]
#[path = "cursos_tests.rs"]
mod tests;
