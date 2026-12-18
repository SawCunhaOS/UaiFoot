//! Itens 9 a 12 e 14 da 4.3 (17/12/2026): o contrato da tela de cursos, do
//! auxiliar e do entrosamento (frente UM). A inscricao vai por
//! `UserCommand::Curso` / `UserCommand::EscolherAuxiliar`; a recusa volta como
//! `CoreError::CursoRecusado` com o [`RecusaCurso`], o mesmo que esta view
//! mostra antes do clique.

use uaifoot_core::career::cursos::{
    AtributoTecnico, Auxiliar, CursoTecnico, EfeitoNoTime, PerfilAuxiliar, RecusaCurso,
    checar_auxiliar, checar_curso, custo_e_duracao, efeito_do_auxiliar,
};
use uaifoot_core::{CoreError, Date, Money, World};

/// Um curso na lista da tela.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CursoView {
    pub curso: CursoTecnico,
    /// Custo cheio, em centavos, pago do patrimonio do tecnico.
    pub custo: Money,
    pub dias: u16,
    /// O dia em que o curso em andamento acaba.
    pub em_andamento: Option<Date>,
    /// Quantas vezes foi concluido (os de atributo repetem).
    pub concluido: u16,
    /// `None` = a inscricao passa hoje; senao, o motivo que a tela mostra.
    pub recusa: Option<RecusaCurso>,
}

/// Um perfil de auxiliar para escolher.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuxiliarOpcaoView {
    pub perfil: PerfilAuxiliar,
    pub custo: Money,
    /// Ponto forte e fraco no nivel 1.
    pub efeito: EfeitoNoTime,
    pub recusa: Option<RecusaCurso>,
}

/// A tela de cursos e auxiliar do tecnico do usuario.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CursosView {
    /// O patrimonio do tecnico, que paga tudo.
    pub saldo: Money,
    /// Licenca, selecoes, exterior, os sete de atributo e o do auxiliar.
    pub cursos: Vec<CursoView>,
    pub auxiliar: Option<Auxiliar>,
    /// O efeito do auxiliar atual, ja com o nivel.
    pub efeito_auxiliar: Option<EfeitoNoTime>,
    pub opcoes_auxiliar: Vec<AuxiliarOpcaoView>,
    /// Item 14: o entrosamento do clube do usuario (`0..=100`, `50` neutro).
    pub entrosamento: Option<u8>,
}

/// O codigo estavel de um curso para o extrato e as telas: licenca `0`,
/// selecoes `1`, exterior `2`, auxiliar `3` e atributo `10 + indice`.
pub fn codigo_curso(c: CursoTecnico) -> u32 {
    match c {
        CursoTecnico::Licenca => 0,
        CursoTecnico::Selecoes => 1,
        CursoTecnico::Exterior => 2,
        CursoTecnico::Auxiliar => 3,
        CursoTecnico::Atributo(a) => 10 + a.indice() as u32,
    }
}

fn recusa(r: Result<impl Sized, CoreError>) -> Option<RecusaCurso> {
    match r {
        Ok(_) => None,
        Err(CoreError::CursoRecusado(r)) => Some(r),
        Err(CoreError::SaldoInsuficiente { falta }) => Some(RecusaCurso::SemDinheiro { falta }),
        // regras ausentes ou data fora da faixa: sem tecnico para a tela
        Err(_) => Some(RecusaCurso::SemTecnico),
    }
}

/// Projecao pura do `World`: cada curso com custo, andamento e o motivo de
/// recusa de hoje, e as opcoes de auxiliar.
pub fn cursos_view(world: &World) -> CursosView {
    let p = &world.patrimonio;
    let todos = [
        CursoTecnico::Licenca,
        CursoTecnico::Selecoes,
        CursoTecnico::Exterior,
    ]
    .into_iter()
    .chain(AtributoTecnico::TODOS.map(CursoTecnico::Atributo))
    .chain([CursoTecnico::Auxiliar]);
    let cursos = todos
        .map(|curso| {
            let (custo, dias) = custo_e_duracao(world, curso).unwrap_or((Money::ZERO, 0));
            let em_andamento = match curso {
                CursoTecnico::Licenca => p.curso.map(|c| c.conclusao),
                _ => p
                    .cursos
                    .em_andamento
                    .iter()
                    .find(|c| c.curso == curso)
                    .map(|c| c.conclusao),
            };
            let concluido = p.cursos.concluidos.iter().filter(|&&c| c == curso).count();
            CursoView {
                curso,
                custo,
                dias,
                em_andamento,
                concluido: u16::try_from(concluido).unwrap_or(u16::MAX),
                recusa: recusa(checar_curso(world, curso, Money::ZERO)),
            }
        })
        .collect();
    let opcoes_auxiliar = PerfilAuxiliar::TODOS
        .into_iter()
        .map(|perfil| AuxiliarOpcaoView {
            perfil,
            custo: world
                .regras_carreira()
                .map_or(Money::ZERO, |r| Money(r.cursos.auxiliar_contratacao)),
            efeito: efeito_do_auxiliar(Auxiliar { perfil, nivel: 1 }),
            recusa: recusa(checar_auxiliar(world, perfil, Money::ZERO)),
        })
        .collect();
    let entrosamento = world
        .tecnico_do_usuario()
        .and_then(|k| {
            world
                .clubes
                .iter()
                .find(|(_, c)| c.tecnico == k && c.selecao.is_none())
        })
        .map(|(id, _)| uaifoot_core::gestao::entrosamento::valor(world, id));
    CursosView {
        saldo: p.saldo,
        cursos,
        auxiliar: p.auxiliar,
        efeito_auxiliar: p.auxiliar.map(efeito_do_auxiliar),
        opcoes_auxiliar,
        entrosamento,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::{ModoJogoDto, NewGameRequest};
    use crate::novo_jogo::{AtributosTecnicoDto, CoachDraftDto, new_game_from_request};
    use crate::{EngineError, UserCommand};

    fn carreira() -> Result<crate::GameSession, Box<dyn std::error::Error>> {
        let (pack, _) = crate::build_pack(&crate::tests::sample_files()?)?;
        let atributos = AtributosTecnicoDto {
            tatica: 5,
            leitura_de_jogo: 5,
            motivacao: 5,
            gestao_de_elenco: 5,
            desenvolvimento: 5,
            negociacao: 5,
        };
        Ok(new_game_from_request(
            &pack,
            &NewGameRequest {
                pack_id: "mini".to_owned(),
                seed: 7,
                modo: ModoJogoDto::Carreira,
                coach: Some(CoachDraftDto {
                    nome: "Tite".to_owned(),
                    atributos,
                }),
                options: None,
            },
        )?)
    }

    /// Item 9 da 4.3: a view e o envio dao o mesmo motivo de recusa.
    #[test]
    fn view_e_envio_dizem_o_mesmo_motivo() -> Result<(), Box<dyn std::error::Error>> {
        let mut s = carreira()?;
        let v = cursos_view(&s.sim_state().world);
        assert_eq!(v.cursos.len(), 11);
        assert_eq!(v.opcoes_auxiliar.len(), 3);
        let selecoes = v
            .cursos
            .iter()
            .find(|c| c.curso == CursoTecnico::Selecoes)
            .ok_or("sem curso de selecoes")?;
        assert!(matches!(
            selecoes.recusa,
            Some(RecusaCurso::RequisitoFaltando(_))
        ));
        let exterior = v
            .cursos
            .iter()
            .find(|c| c.curso == CursoTecnico::Exterior)
            .ok_or("sem curso do exterior")?;
        let r = s.send(UserCommand::Curso(CursoTecnico::Exterior));
        match (r, exterior.recusa) {
            (Err(EngineError::Core(CoreError::CursoRecusado(a))), Some(b)) => assert_eq!(a, b),
            (r, b) => return Err(format!("{r:?} / {b:?}").into()),
        }
        Ok(())
    }
}
