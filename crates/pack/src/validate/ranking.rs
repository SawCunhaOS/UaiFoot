//! A formula e as origens do Ranking CBF.

use std::collections::BTreeSet;

use uaifoot_rules::{CbfRankingRules, CompetitionDef, EntrySource};

use super::{CALENDAR_PATH, Records};
use crate::PackError;

fn recusa(caminho: &str, motivo: &'static str) -> PackError {
    PackError::InvalidRankingRules {
        caminho: caminho.to_owned(),
        motivo,
    }
}

fn check_formula(path: &str, formula: &CbfRankingRules) -> Result<(), PackError> {
    let pesos = &formula.window_weights;
    if pesos.is_empty() || pesos.contains(&0) {
        return Err(recusa(path, "pesos da janela vazios ou zerados"));
    }
    if formula.division_points.is_empty() || formula.division_points.values().any(Vec::is_empty) {
        return Err(recusa(path, "sem tabela de pontos por divisao"));
    }
    if formula.cup_stage_points.is_empty() {
        return Err(recusa(path, "sem tabela de pontos da copa"));
    }
    Ok(())
}

/// Os formatos agendados da competicao de `id` logico (ou de uma definicao).
fn formatos<'a>(r: &'a Records, id: &str) -> Vec<&'a CompetitionDef> {
    let agendados = || {
        let ids = r.calendario.competicoes.iter();
        ids.filter_map(|id| r.competicoes.get(id))
    };
    let serie = agendados()
        .find(|d| d.id == id)
        .map_or(id, CompetitionDef::serie_id);
    agendados().filter(|d| d.serie_id() == serie).collect()
}

pub(super) fn check_ranking(r: &Records) -> Result<(), PackError> {
    for (id, regras) in &r.regras {
        if let Some(formula) = &regras.carreira.ranking_cbf {
            check_formula(&format!("regras/{id}.ron"), formula)?;
        }
    }
    let erro = |motivo| recusa(CALENDAR_PATH, motivo);
    let Some(setup) = &r.calendario.cbf else {
        // sem o calculo, o ranking congelaria na primeira virada
        let depende = r
            .calendario
            .competicoes
            .iter()
            .filter_map(|id| r.competicoes.get(id))
            .flat_map(|d| {
                let fases = d.fases.iter().map(|f| f.entrada());
                fases.chain(&d.renovacao)
            })
            .flat_map(EntrySource::fontes)
            .any(|f| matches!(f, EntrySource::CbfRanking { .. }));
        if depende && r.calendario.virada.is_some() {
            return Err(erro("entradas CbfRanking e virada sem `cbf`"));
        }
        return Ok(());
    };
    let formula = r
        .regras
        .get(&setup.regras)
        .and_then(|x| x.carreira.ranking_cbf.as_ref())
        .ok_or_else(|| erro("`cbf.regras` sem a formula do ranking"))?;
    if setup.ligas.is_empty() {
        return Err(erro("nenhuma liga pontua"));
    }
    let mut usadas = BTreeSet::new();
    for (divisao, liga) in &setup.ligas {
        if !formula.division_points.contains_key(divisao) {
            return Err(erro("divisao sem tabela de pontos"));
        }
        let defs = formatos(r, &liga.comp_id);
        let Some(serie) = defs.first().map(|d| d.serie_id()) else {
            return Err(erro("liga inexistente ou fora do calendario"));
        };
        if defs.iter().any(|d| d.fases.is_empty()) {
            return Err(erro("competicao que pontua sem fases"));
        }
        if let Some(fase) = liga.fase
            && !defs.iter().all(|d| {
                d.fases
                    .get(usize::from(fase))
                    .is_some_and(|f| f.liga().is_some())
            })
        {
            return Err(erro("a fase da liga nao e de pontos"));
        }
        if !usadas.insert(serie) {
            return Err(erro("competicao pontuada duas vezes"));
        }
    }
    let defs = formatos(r, &setup.copa);
    let Some(serie) = defs.first().map(|d| d.serie_id()) else {
        return Err(erro("copa inexistente ou fora do calendario"));
    };
    if defs.iter().any(|d| d.fases.is_empty()) {
        return Err(erro("competicao que pontua sem fases"));
    }
    if usadas.contains(serie) {
        return Err(erro("competicao pontuada duas vezes"));
    }
    // o ano-base cobre exatamente os clubes do ranking
    if !setup
        .pontos
        .keys()
        .eq(r.calendario.ranking_cbf.iter().collect::<BTreeSet<_>>())
    {
        return Err(erro("pontos do ano-base nao cobrem o ranking_cbf"));
    }
    let janela = formula.window_weights.len();
    if setup
        .pontos
        .values()
        .any(|p| p.is_empty() || p.len() > janela)
    {
        return Err(erro("pontos do ano-base fora da janela"));
    }
    Ok(())
}
