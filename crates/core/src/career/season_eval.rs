//! Avaliacao anual do tecnico na `Virada`: nota inteira em decimos, comentarios
//! estruturados da diretoria e meta do ano seguinte (marco 0.1: sem financas).
//! Puro; so `apply` grava.

use serde::{Deserialize, Serialize};
use uaifoot_rules::{AvaliacaoRules, BoardProfile, ConfiancaRules};

use crate::{BoardPressureState, ClubId, CoachId, Command, Contract, ContractId};

/// Meta da diretoria para a temporada: colocacao final esperada.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClubGoal {
    pub posicao: u8,
}

/// Codigo do comentario da diretoria; o texto e da UI.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum BoardCommentCode {
    Campeao,
    MetaCumprida,
    MetaNaoCumprida,
    SuperouExpectativa,
    DentroDoEsperado,
    AbaixoDoEsperado,
    TemporadaExcelente,
    TemporadaInsatisfatoria,
    /// Story 10.9: o ano fechou com superávit e caixa positivo.
    FinancasSaudaveis,
    /// Story 10.9: o clube termina o ano no vermelho.
    FinancasEmCrise,
    /// Story 10.9: jovens da base firmados no elenco profissional.
    BaseRevelada,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SeasonReport {
    pub season_year: u16,
    pub club_id: ClubId,
    /// Nota em decimos, `0..=100` (`0,0` a `10,0`).
    pub grade_tenths: u8,
    pub goal_achieved: bool,
    pub comments: Vec<BoardCommentCode>,
    pub next_season_goal: ClubGoal,
    /// A diretoria quer renovar o contrato (insumo da Story 4.7).
    pub renewal_willingness: bool,
}

/// O que o clube fez na temporada.
#[derive(Clone, Copy, Debug)]
pub struct Desempenho {
    /// Colocacao final, `1`-based.
    pub posicao: u16,
    pub clubes: u16,
    /// Colocacao que a forca do elenco previa.
    pub esperada: u16,
    pub meta: u8,
}

/// Nota, comentarios e meta seguinte da temporada de `club`.
pub fn avaliar(r: &AvaliacaoRules, season_year: u16, club: ClubId, d: &Desempenho) -> SeasonReport {
    let pos = i32::from(d.posicao);
    let meta = i32::from(d.meta);
    let atingida = pos <= meta;
    let nota_meta = (100 - (pos - meta).max(0) * i32::from(r.passo_meta)).clamp(0, 100);
    let nota_exp =
        (50 + (i32::from(d.esperada) - pos) * i32::from(r.passo_expectativa)).clamp(0, 100);
    let pesos = i32::from(r.peso_meta) + i32::from(r.peso_expectativa);
    let mut nota = (nota_meta * i32::from(r.peso_meta) + nota_exp * i32::from(r.peso_expectativa))
        / pesos.max(1);
    let campeao = d.posicao == 1;
    if campeao {
        nota = nota.max(i32::from(r.nota_titulo_min));
    }
    // o clamp garante que cabe em u8
    let nota = nota.clamp(0, 100) as u8;

    let mut comments = Vec::new();
    if campeao {
        comments.push(BoardCommentCode::Campeao);
    }
    comments.push(if atingida {
        BoardCommentCode::MetaCumprida
    } else {
        BoardCommentCode::MetaNaoCumprida
    });
    comments.push(match d.posicao.cmp(&d.esperada) {
        std::cmp::Ordering::Less => BoardCommentCode::SuperouExpectativa,
        std::cmp::Ordering::Equal => BoardCommentCode::DentroDoEsperado,
        std::cmp::Ordering::Greater => BoardCommentCode::AbaixoDoEsperado,
    });
    if nota >= r.nota_alta {
        comments.push(BoardCommentCode::TemporadaExcelente);
    } else if nota < r.nota_baixa {
        comments.push(BoardCommentCode::TemporadaInsatisfatoria);
    }

    let teto = u8::try_from(d.clubes).unwrap_or(u8::MAX).max(1);
    let proxima = if nota >= r.nota_alta {
        d.meta.saturating_sub(1)
    } else if nota < r.nota_baixa {
        d.meta.saturating_add(1)
    } else {
        d.meta
    }
    .min(teto)
    .max(1);
    SeasonReport {
        season_year,
        club_id: club,
        grade_tenths: nota,
        goal_achieved: atingida,
        comments,
        next_season_goal: ClubGoal { posicao: proxima },
        renewal_willingness: nota >= r.nota_renovacao,
    }
}

/// Confianca inicial da diretoria no novo ciclo: interpola pela nota, premia o
/// titulo e amplia ou suaviza o desvio do neutro (`50`) pelo perfil.
pub fn confianca_inicial(r: &ConfiancaRules, perfil: BoardProfile, rel: &SeasonReport) -> u8 {
    let a = &r.avaliacao;
    let (zero, max) = (
        i32::from(a.confianca_nota_zero),
        i32::from(a.confianca_nota_maxima),
    );
    let mut base = zero + i32::from(rel.grade_tenths) * (max - zero) / 100;
    if rel.comments.contains(&BoardCommentCode::Campeao) {
        base += i32::from(a.confianca_bonus_titulo);
    }
    let ajustada = 50 + (base - 50) * r.pct_do_perfil(perfil) / 100;
    // o clamp garante que cabe em u8
    ajustada.clamp(0, 100) as u8
}

/// Os comandos do contrato ativo na virada: relatorio, confianca inicial e
/// pressao zerada.
pub fn comandos_do_contrato(
    r: &ConfiancaRules,
    contrato: ContractId,
    c: &Contract,
    relatorio: SeasonReport,
) -> Vec<Command> {
    let perfil = BoardProfile::do_clube(relatorio.club_id.0);
    let mut comandos = vec![Command::DefinirConfiancaDiretoria {
        contrato,
        valor: confianca_inicial(r, perfil, &relatorio),
    }];
    if c.pressure != BoardPressureState::Normal {
        comandos.push(Command::SetBoardPressure {
            contrato,
            estado: BoardPressureState::Normal,
        });
    }
    comandos.push(registrar(c.coach_id, relatorio));
    comandos
}

fn registrar(coach: CoachId, relatorio: SeasonReport) -> Command {
    Command::RegistrarRelatorioTemporada { coach, relatorio }
}

#[cfg(test)]
#[path = "season_eval_tests.rs"]
mod tests;
