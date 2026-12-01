//! Propostas ativas e contrato do tecnico do usuario.

use uaifoot_core::{
    BoardCommentCode, ClubGoal, ClubId, CoachId, Contract, Date, InboxItemId, InboxStatus, Termos,
    World,
};

use crate::EngineError;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PropostaView {
    pub item: InboxItemId,
    pub clube: ClubId,
    pub divisao: u8,
    pub meta_posicao: u8,
    pub termos: Termos,
    /// `0` na oferta original; cada contraproposta soma um.
    pub rodada: u8,
    pub prazo: Date,
    /// A diretoria ainda aceita um pedido de ajuste.
    pub negociavel: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CarreiraView {
    /// Propostas pendentes, em ordem de ID.
    pub propostas: Vec<PropostaView>,
    /// O contrato do tecnico do usuario, firmado ou aguardando a posse.
    pub contrato: Option<Contract>,
}

/// Projecao pura do `World`; sem RNG nem mutacao.
pub fn carreira_view(world: &World) -> CarreiraView {
    let coach = world.tecnico_do_usuario();
    let propostas = world
        .inbox
        .iter()
        .filter(|(_, i)| i.estado == InboxStatus::Pendente)
        .filter_map(|(id, i)| {
            let p = i.proposta?;
            Some(PropostaView {
                item: id,
                clube: p.clube,
                divisao: p.divisao,
                meta_posicao: p.meta_posicao,
                termos: p.termos,
                rodada: p.rodada,
                prazo: i.prazo,
                negociavel: i
                    .opcoes
                    .iter()
                    .any(|o| o.id == uaifoot_core::OPCAO_NEGOCIAR),
            })
        })
        .collect();
    let contrato = world
        .contratos
        .iter()
        .find(|(_, c)| Some(c.coach_id) == coach)
        .map(|(_, c)| *c);
    CarreiraView {
        propostas,
        contrato,
    }
}

/// `ViewRequest::RelatorioTemporada`: o ultimo relatorio de fim de temporada,
/// pronto para a UI (a nota sai em inteiro e decimo, sem ponto flutuante).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeasonReportView {
    pub season_year: u16,
    pub club_id: ClubId,
    pub grade_tenths: u8,
    /// `grade_tenths / 10`.
    pub grade_whole: u8,
    /// `grade_tenths % 10`.
    pub grade_decimal: u8,
    pub goal_achieved: bool,
    pub comments: Vec<BoardCommentCode>,
    pub next_season_goal: ClubGoal,
    pub renewal_willingness: bool,
}

/// `None` antes da primeira `Virada` do tecnico; `coach` inexistente e erro.
pub fn relatorio_temporada_view(
    world: &World,
    coach: CoachId,
) -> Result<Option<SeasonReportView>, EngineError> {
    world.tecnicos.get(coach)?;
    Ok(world
        .relatorios_temporada
        .get(&coach)
        .map(|r| SeasonReportView {
            season_year: r.season_year,
            club_id: r.club_id,
            grade_tenths: r.grade_tenths,
            grade_whole: r.grade_tenths / 10,
            grade_decimal: r.grade_tenths % 10,
            goal_achieved: r.goal_achieved,
            comments: r.comments.clone(),
            next_season_goal: r.next_season_goal,
            renewal_willingness: r.renewal_willingness,
        }))
}
