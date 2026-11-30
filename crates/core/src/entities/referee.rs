use serde::{Deserialize, Serialize};

use crate::{
    CompetitionId, CoreError, Date, MatchId, NameId, NationId, RefereeId, Rng, Sampling, SeedTree,
    Slug, SystemTag, World,
};

/// Arbitro. Os atributos vao de `1` a `99`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Referee {
    pub origem: Option<Slug>,
    pub nome: NameId,
    /// Nacionalidade.
    pub pais: NationId,
    pub precisao: u8,
    pub rigor_cartoes: u8,
    pub condicionamento: u8,
}

/// `proposito`s de [`SystemTag::Partida`] usados na escalacao; o `id` do
/// primeiro e um [`CompetitionId`], o do segundo um [`MatchId`].
const PROPOSITO_ESCALA_COMPETICAO: u32 = 1;
const PROPOSITO_ESCALA_PARTIDA: u32 = 2;
/// `id` do stream de uma partida sem competicao.
const SEM_COMPETICAO: u32 = u32::MAX;

/// Sorteia o arbitro de uma partida. Hoje todo o quadro e elegivel em toda
/// competicao; o resultado so depende dos argumentos e do quadro.
// ponytail: sorteio independente por partida; o mesmo arbitro pode sair em
// jogos simultaneos e `valid_from`/`valid_until` nao sao conferidos. O motor de
// competicoes deve escalar o dia em lote e filtrar a vigencia.
pub fn escalar_arbitro(
    world: &World,
    seed: u64,
    comp: Option<CompetitionId>,
    data: Date,
    partida: MatchId,
) -> Result<RefereeId, CoreError> {
    if let Some(comp) = comp {
        world.competicoes.get(comp)?;
    }
    let comp = comp.map_or(SEM_COMPETICAO, |c| c.0);
    let quadro: Vec<RefereeId> = world.arbitros.iter().map(|(id, _)| id).collect();
    let sem_arbitro = CoreError::NoEligibleReferee { competicao: comp };
    let total = match u32::try_from(quadro.len()) {
        Ok(total) if total > 0 => total,
        _ => return Err(sem_arbitro),
    };
    // dois niveis: o stream aceita um id so, e a escala depende de dois
    let mut por_competicao = SeedTree::stream(
        seed,
        SystemTag::Partida,
        PROPOSITO_ESCALA_COMPETICAO,
        data,
        comp,
        None,
    );
    let sorteado = SeedTree::stream(
        por_competicao.next_u64(),
        SystemTag::Partida,
        PROPOSITO_ESCALA_PARTIDA,
        data,
        partida.0,
        None,
    )
    .below(total)?;
    quadro.get(sorteado as usize).copied().ok_or(sem_arbitro)
}

/// Estado do VAR em uma competicao.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VarEfetivo {
    Ligado,
    Desligado,
}

/// Onde o VAR esta disponivel vale a opcao do save, ou o padrao do pack; onde
/// nao esta, e sempre [`VarEfetivo::Desligado`].
pub fn var_efetivo(world: &World, comp: CompetitionId) -> Result<VarEfetivo, CoreError> {
    let def = &world.competicoes.get(comp)?.def;
    let ativo = def.var_disponivel
        && world
            .opcoes
            .var_por_competicao
            .get(&comp)
            .copied()
            .unwrap_or(def.var_padrao_ativo);
    Ok(if ativo {
        VarEfetivo::Ligado
    } else {
        VarEfetivo::Desligado
    })
}
