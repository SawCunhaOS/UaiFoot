//! Comparar atletas: a borda verde "melhor que o titular na posicao" das
//! listas e de Contratacoes (D6) e o modal Comparar jogadores (tela 80).
//! A forca e sempre [`forca_efetiva_posicao`], com a perda de posicao das
//! regras de `tactics::posicoes`.

use std::collections::{BTreeMap, BTreeSet};

use uaifoot_core::rules::{Attribute, Position};
use uaifoot_core::{Date, Money, PlayerId, World, forca_efetiva_posicao};

use crate::EngineError;
use crate::views::home::contrato_de_clube;
use crate::views::squad::posicao_principal;
use crate::views::tactics::{codigo, percentual, regras_da_tela, tactics_view};

/// Quantos atletas o Comparar aceita lado a lado.
pub const MAX_COMPARADOS: usize = 3;

/// Os titulares do clube do usuario (a escalacao definida ou, sem ela, a
/// automatica da Tatica) e, por posicao da grade, a forca do mais fraco
/// deles nela. Vazio sem clube.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TitularesDoUsuario {
    pub titulares: BTreeSet<PlayerId>,
    /// Forca em pontos-base (`0..=10_000`).
    pub forca_por_posicao: BTreeMap<Position, u16>,
}

/// Monta os [`TitularesDoUsuario`] uma vez para uma lista inteira.
pub fn titulares_do_usuario(world: &World) -> Result<TitularesDoUsuario, EngineError> {
    let Some((clube, _)) = contrato_de_clube(world) else {
        return Ok(TitularesDoUsuario::default());
    };
    let tatica = tactics_view(world, clube, regras_da_tela(world), None)?;
    let mut out = TitularesDoUsuario::default();
    for t in &tatica.titulares {
        let id = t.lugar.jogador;
        out.titulares.insert(id);
        let Some(pos) = t.posicao else { continue };
        let f = forca_efetiva_posicao(world.jogadores.get(id)?, pos, &world.regras_jogadores);
        out.forca_por_posicao
            .entry(pos)
            .and_modify(|m| *m = (*m).min(f))
            .or_insert(f);
    }
    Ok(out)
}

/// D6: o atleta, na sua posicao principal, e mais forte que o titular mais
/// fraco do usuario nela? Falso para os proprios titulares e para posicoes
/// que a formacao do usuario nao usa.
pub fn melhor_que_o_titular(
    world: &World,
    titulares: &TitularesDoUsuario,
    jogador: PlayerId,
) -> Result<bool, EngineError> {
    if titulares.titulares.contains(&jogador) {
        return Ok(false);
    }
    let p = world.jogadores.get(jogador)?;
    let pos = posicao_principal(world, p);
    Ok(titulares
        .forca_por_posicao
        .get(&pos)
        .is_some_and(|&t| forca_efetiva_posicao(p, pos, &world.regras_jogadores) > t))
}

/// D6 para uma lista: quais de `jogadores` levam a borda verde.
pub fn melhores_que_o_titular(
    world: &World,
    jogadores: &[PlayerId],
) -> Result<BTreeSet<PlayerId>, EngineError> {
    let titulares = titulares_do_usuario(world)?;
    let mut out = BTreeSet::new();
    for &id in jogadores {
        if melhor_que_o_titular(world, &titulares, id)? {
            out.insert(id);
        }
    }
    Ok(out)
}

/// Um atleta no Comparar.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JogadorComparado {
    pub jogador: PlayerId,
    pub nome: String,
    /// Codigo da posicao principal.
    pub pos: String,
    pub idade: u8,
    /// Forca na posicao principal, `0..=100`.
    pub forca: u8,
    pub valor: Money,
    /// Salario mensal e fim do contrato; `None` sem contrato (livre).
    pub salario: Option<Money>,
    pub contrato_ate: Option<Date>,
}

/// Uma linha de atributo: um valor (`1..=99`) por atleta, na ordem deles.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LinhaComparacao {
    pub atributo: Attribute,
    pub valores: Vec<u8>,
    /// O indice do unico maior valor; `None` no empate (nenhum leva o ▲).
    pub melhor: Option<usize>,
}

/// O modal Comparar jogadores.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComparacaoView {
    pub jogadores: Vec<JogadorComparado>,
    /// Os atributos que pesam na posicao principal do primeiro atleta, do
    /// maior peso ao menor (empate: a ordem de [`Attribute`]).
    pub linhas: Vec<LinhaComparacao>,
}

/// Compara ate [`MAX_COMPARADOS`] atletas (o resto e ignorado).
pub fn comparar_view(world: &World, ids: &[PlayerId]) -> Result<ComparacaoView, EngineError> {
    let ids = &ids[..ids.len().min(MAX_COMPARADOS)];
    let mut jogadores = Vec::with_capacity(ids.len());
    let mut posicao = None;
    for &id in ids {
        let p = world.jogadores.get(id)?;
        let pos = posicao_principal(world, p);
        posicao.get_or_insert(pos);
        let contrato = world.mercado.contratos.get(&id);
        jogadores.push(JogadorComparado {
            jogador: id,
            nome: world.nomes.get(p.nome)?.to_owned(),
            pos: codigo(pos),
            idade: p.idade_em(world.data),
            forca: percentual(forca_efetiva_posicao(p, pos, &world.regras_jogadores)),
            valor: uaifoot_core::mercado::ofertas::valor_de_mercado(world, id),
            salario: contrato.map(|c| c.salario),
            contrato_ate: contrato.map(|c| c.fim),
        });
    }
    let mut pesos: Vec<(Attribute, u16)> = posicao
        .and_then(|pos| world.regras_jogadores.pesos.get(&pos))
        .map(|m| {
            m.iter()
                .filter(|(_, w)| **w > 0)
                .map(|(&a, &w)| (a, w))
                .collect()
        })
        .unwrap_or_default();
    pesos.sort_by_key(|&(a, w)| (std::cmp::Reverse(w), a));
    let mut linhas = Vec::with_capacity(pesos.len());
    for (atributo, _) in pesos {
        let valores = ids
            .iter()
            .map(|&id| Ok(world.jogadores.get(id)?.atributos.get(atributo)))
            .collect::<Result<Vec<u8>, EngineError>>()?;
        let max = valores.iter().copied().max();
        let mut no_max = valores.iter().enumerate().filter(|(_, v)| Some(**v) == max);
        let melhor = match (no_max.next(), no_max.next()) {
            (Some((i, _)), None) if valores.len() > 1 => Some(i),
            _ => None,
        };
        linhas.push(LinhaComparacao {
            atributo,
            valores,
            melhor,
        });
    }
    Ok(ComparacaoView { jogadores, linhas })
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use uaifoot_core::ClubId;

    use super::*;
    use crate::views::partida_extras::tests::sessao_em_pre_jogo;

    type TestResult = Result<(), Box<dyn Error>>;

    #[test]
    fn starters_never_get_the_better_than_starter_border() -> TestResult {
        let s = sessao_em_pre_jogo(42)?;
        let world = &s.sim_state().world;
        let t = titulares_do_usuario(world)?;
        assert!(!t.titulares.is_empty());
        let ids: Vec<PlayerId> = t.titulares.iter().copied().collect();
        assert!(melhores_que_o_titular(world, &ids)?.is_empty());
        Ok(())
    }

    #[test]
    fn a_stronger_outsider_at_a_used_position_gets_the_border() -> TestResult {
        let s = sessao_em_pre_jogo(42)?;
        let world = &s.sim_state().world;
        let t = titulares_do_usuario(world)?;
        // de fora do clube, o mais forte numa posicao que a formacao usa
        let alvo = world
            .jogadores
            .iter()
            .filter(|(id, _)| !t.titulares.contains(id))
            .filter_map(|(id, p)| {
                let pos = posicao_principal(world, p);
                let f = forca_efetiva_posicao(p, pos, &world.regras_jogadores);
                Some((id, f, *t.forca_por_posicao.get(&pos)?))
            })
            .max_by_key(|&(id, f, _)| (f, std::cmp::Reverse(id)))
            .ok_or("sem candidato")?;
        assert_eq!(melhor_que_o_titular(world, &t, alvo.0)?, alvo.1 > alvo.2);
        Ok(())
    }

    #[test]
    fn compare_marks_the_single_best_and_caps_at_three() -> TestResult {
        let s = sessao_em_pre_jogo(42)?;
        let world = &s.sim_state().world;
        let elenco = &world.clubes.get(ClubId(0))?.profissionais;
        let v = comparar_view(world, elenco)?;
        assert_eq!(v.jogadores.len(), MAX_COMPARADOS.min(elenco.len()));
        assert!(!v.linhas.is_empty());
        for l in &v.linhas {
            if let Some(i) = l.melhor {
                let max = l.valores.iter().max().copied();
                assert_eq!(Some(l.valores[i]), max);
                assert_eq!(l.valores.iter().filter(|&&x| Some(x) == max).count(), 1);
            }
        }
        let so_um = comparar_view(world, &elenco[..1])?;
        assert!(so_um.linhas.iter().all(|l| l.melhor.is_none()));
        Ok(())
    }
}
