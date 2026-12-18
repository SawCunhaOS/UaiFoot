//! Historico de carreira do tecnico do usuario (Story 14.4, FR-34): um resumo
//! por temporada gravado na virada, nunca podado, para rever decadas de
//! trabalho. Puro; so `apply` grava.

use serde::{Deserialize, Serialize};

use super::experiencia::Campanha;
use crate::{Command, CompetitionId, EmployerKind, SeasonSummary, World};

/// O que o tecnico do usuario fez numa temporada.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct TemporadaCarreira {
    pub temporada: u16,
    /// Clubes e selecoes que dirigiu no ano, em ordem de contrato.
    pub vinculos: Vec<EmployerKind>,
    pub jogos: u16,
    pub vitorias: u16,
    pub empates: u16,
    pub derrotas: u16,
    /// Nota media do time, em centesimos; `0` sem notas.
    pub nota_media: u16,
    /// As competicoes que ganhou.
    pub titulos: Vec<CompetitionId>,
    /// Posicao no ranking de tecnicos na virada; `0` sem ranking.
    pub posicao_ranking: u32,
    /// Reputacao na virada, pontos-base.
    pub reputacao: u16,
}

impl TemporadaCarreira {
    /// Aproveitamento em pontos-base.
    pub fn aproveitamento_bps(&self) -> u16 {
        Campanha {
            jogos: self.jogos,
            vitorias: self.vitorias,
            empates: self.empates,
            derrotas: self.derrotas,
            ..Default::default()
        }
        .aproveitamento_bps()
    }
}

/// O resumo da temporada `resumo` do tecnico do usuario, com a `campanha` dele.
pub fn registrar_temporada(
    world: &World,
    resumo: &SeasonSummary,
    campanha: Campanha,
) -> Option<Command> {
    let coach = world.tecnico_do_usuario()?;
    let tecnico = world.tecnicos.get(coach).ok()?;
    let ano = i32::from(resumo.year);
    let mut contratos: Vec<_> = world
        .contratos
        .iter()
        .filter(|(_, k)| {
            k.coach_id == coach
                && k.start_date.year() <= ano
                && k.end_date.year() >= ano
                && k.start_date <= world.data
        })
        .map(|(_, k)| (k.start_date, k.employer))
        .collect();
    contratos.sort_by_key(|(d, _)| *d);
    let mut vinculos: Vec<EmployerKind> = Vec::new();
    for (_, e) in contratos {
        if !vinculos.contains(&e) {
            vinculos.push(e);
        }
    }
    // frente C1: a competicao que acabou antes da virada ja deu o titulo ao
    // tecnico daquele dia; as outras vao para o tecnico do campeao hoje
    let ja_registrado = |id: CompetitionId| {
        tecnico
            .ranking
            .historico
            .iter()
            .filter(|d| d.temporada == resumo.year)
            .any(|d| d.conquistas.iter().any(|t| t.competicao == id))
    };
    let titulos = resumo
        .competitions
        .iter()
        .filter(|&(&id, c)| {
            if world.historico.decidido.encerrada(resumo.year, id) {
                return ja_registrado(id);
            }
            c.campeao
                .and_then(|k| world.clubes.get(k).ok())
                .is_some_and(|k| k.tecnico == coach)
        })
        .map(|(&id, _)| id)
        .collect();
    Some(Command::RegistrarTemporadaCarreira(Box::new(
        TemporadaCarreira {
            temporada: resumo.year,
            vinculos,
            jogos: campanha.jogos,
            vitorias: campanha.vitorias,
            empates: campanha.empates,
            derrotas: campanha.derrotas,
            nota_media: campanha.nota_media_centesimos(),
            titulos,
            posicao_ranking: tecnico.ranking.posicao,
            reputacao: tecnico.reputacao,
        },
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career::experiencia::campanha;
    use crate::career::experiencia::tests::{USUARIO, mundo};
    use crate::{ClubId, CompetitionSummary, CoreError, apply};

    #[test]
    fn a_temporada_entra_no_historico_com_vinculos_titulos_e_campanha() -> Result<(), CoreError> {
        let mut w = mundo()?;
        w.tecnicos.get_mut(USUARIO)?.ranking.posicao = 4;
        let comp = CompetitionId(0);
        let resumo = SeasonSummary {
            year: w.season,
            competitions: [(
                comp,
                CompetitionSummary {
                    campeao: Some(ClubId(0)),
                    ..Default::default()
                },
            )]
            .into(),
        };
        let c = campanha(&w, USUARIO, w.season);
        let cmd = registrar_temporada(&w, &resumo, c).ok_or(CoreError::InvalidRange)?;
        apply(&mut w, cmd)?;
        let t = &w.historico_carreira[0];
        assert_eq!(t.vinculos, vec![EmployerKind::Clube(ClubId(0))]);
        assert_eq!((t.jogos, t.vitorias, t.titulos.clone()), (1, 1, vec![comp]));
        assert_eq!((t.posicao_ranking, t.aproveitamento_bps()), (4, 10_000));
        Ok(())
    }
}
