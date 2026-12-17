//! Historico de temporadas: as 2 ultimas encerradas ficam completas (partidas,
//! ligas e chaves); as anteriores viram [`SeasonSummary`] e os registros brutos
//! sao podados, para o save nao crescer com os anos (NFR-4).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uaifoot_rules::StageDef;

use super::groups::{classificacao_da_competicao, classificacao_da_fase};
use crate::{
    Artilheiro, Chave, ClubId, Command, CompetitionId, CoreError, FaseId, Liga, Linha, PlayerId,
    RatingItemKind, World, artilharia, classificar_fase,
};

/// Temporadas encerradas que seguem com os registros brutos.
pub const TEMPORADAS_COMPLETAS: u16 = 2;

/// O arquivo historico do mundo. Uma temporada esta em um so dos dois mapas.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct SeasonArchive {
    /// No maximo [`TEMPORADAS_COMPLETAS`] temporadas encerradas.
    pub recent_seasons: BTreeMap<u16, FullSeasonHistory>,
    pub archived_seasons: BTreeMap<u16, SeasonSummary>,
    /// K7 (auditoria 16/12, telas 31 e 45): o que o pack conta de cada clube
    /// antes do inicio do save. Imutavel depois da criacao; a compactacao nao
    /// o toca. So os clubes com algum dado entram.
    #[serde(default)]
    pub anteriores: BTreeMap<ClubId, HistoricoAnterior>,
    /// Frente C1: as competicoes que ja acabaram na temporada em curso, antes
    /// da virada arquiva-las, e os lideres ja garantidos.
    #[serde(default)]
    pub decidido: super::DecididoNaTemporada,
}

/// K7: fundacao e titulos de um clube anteriores ao save, vindos do pack.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct HistoricoAnterior {
    /// Ano de fundacao.
    pub fundacao: Option<u16>,
    /// Um por titulo, em ordem de `(temporada, competicao)`.
    pub titulos: Vec<TituloAnterior>,
}

/// K7: um titulo anterior ao save.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct TituloAnterior {
    pub temporada: u16,
    /// O `id` da competicao no pack, quando ela existe nele; senao, o nome
    /// que o pack deu (torneios extintos).
    pub competicao: String,
}

/// Uma temporada completa: o resumo ja apurado no encerramento, mais as ligas e
/// chaves dela (o mundo as sobrescreve no ano seguinte). As partidas seguem em
/// [`World::partidas`] ate a compactacao.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FullSeasonHistory {
    pub summary: SeasonSummary,
    pub ligas: BTreeMap<FaseId, Liga>,
    pub chaves: BTreeMap<FaseId, Chave>,
}

/// O que sobra de uma temporada depois da compactacao.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SeasonSummary {
    pub year: u16,
    /// As competicoes disputadas no ano.
    pub competitions: BTreeMap<CompetitionId, CompetitionSummary>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompetitionSummary {
    /// `None` se a competicao nao terminou ou nao aponta um unico vencedor.
    pub campeao: Option<ClubId>,
    /// A classificacao final, do melhor para o pior, o campeao (se ha um) a
    /// frente; vazia se alguma fase nao terminou.
    pub classificacao: Vec<ClubId>,
    /// As tabelas finais de cada fase de pontos (uma por grupo), pela posicao da
    /// fase na definicao.
    pub tabelas: BTreeMap<u16, Vec<Vec<Linha>>>,
    /// Todos os goleadores, somadas as fases.
    pub artilharia: Vec<Artilheiro>,
    /// A campanha de cada clube, somadas as fases.
    pub clubes: BTreeMap<ClubId, ClubStats>,
}

/// Jogos de um clube numa competicao; decisao por penaltis conta como empate.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClubStats {
    pub jogos: u16,
    pub vitorias: u16,
    pub empates: u16,
    pub derrotas: u16,
    pub gols_pro: u32,
    pub gols_contra: u32,
    /// A soma do público nos jogos em casa com público gravado
    /// ([`Fixture::publico`](crate::Fixture)).
    #[serde(default)]
    pub publico_casa: u64,
    /// Os jogos em casa que entram em `publico_casa`.
    #[serde(default)]
    pub jogos_com_publico: u16,
}

impl ClubStats {
    /// A média de público nos jogos em casa com público gravado; `None` sem
    /// nenhum.
    pub fn media_publico(&self) -> Option<u64> {
        (self.jogos_com_publico > 0).then(|| self.publico_casa / u64::from(self.jogos_com_publico))
    }

    fn somar(&mut self, pro: u8, contra: u8) {
        self.jogos = self.jogos.saturating_add(1);
        self.gols_pro = self.gols_pro.saturating_add(u32::from(pro));
        self.gols_contra = self.gols_contra.saturating_add(u32::from(contra));
        let contador = match pro.cmp(&contra) {
            std::cmp::Ordering::Greater => &mut self.vitorias,
            std::cmp::Ordering::Equal => &mut self.empates,
            std::cmp::Ordering::Less => &mut self.derrotas,
        };
        *contador = contador.saturating_add(1);
    }
}

/// As compactacoes devidas ao fim da temporada `completed_year`: ficam completas
/// ela e a anterior.
pub fn plan_compaction(history: &SeasonArchive, completed_year: u16) -> Vec<Command> {
    history
        .recent_seasons
        .keys()
        .filter(|&&t| t.saturating_add(TEMPORADAS_COMPLETAS) <= completed_year)
        .map(|&temporada| Command::CompactarTemporada { temporada })
        .collect()
}

/// A temporada que termina, como entra no arquivo. `seed` e a dos sorteios de
/// desempate.
pub(crate) fn encerrar_temporada(
    world: &World,
    seed: u64,
    temporada: u16,
) -> Result<FullSeasonHistory, CoreError> {
    encerrar_temporada_de(world, seed, temporada, |_| true)
}

/// [`encerrar_temporada`] so das competicoes que `desta` aceita (Story 18.2).
pub(crate) fn encerrar_temporada_de(
    world: &World,
    seed: u64,
    temporada: u16,
    desta: impl Fn(CompetitionId) -> bool,
) -> Result<FullSeasonHistory, CoreError> {
    let ligas: BTreeMap<FaseId, Liga> = world
        .ligas
        .iter()
        .filter(|(f, l)| l.temporada == temporada && desta(f.competicao))
        .map(|(&f, l)| (f, l.clone()))
        .collect();
    let chaves: BTreeMap<FaseId, Chave> = world
        .chaves
        .iter()
        .filter(|(f, c)| c.temporada == temporada && desta(f.competicao))
        .map(|(&f, c)| (f, c.clone()))
        .collect();

    let mut competitions: BTreeMap<CompetitionId, CompetitionSummary> = BTreeMap::new();
    for fase in ligas.keys().chain(chaves.keys()) {
        competitions.entry(fase.competicao).or_default();
    }
    // gols por (competicao, jogador)
    let mut gols: BTreeMap<(CompetitionId, PlayerId), (ClubId, u32)> = BTreeMap::new();
    let mut somar_gols = |competicao, jogador, clube, n: u32| {
        let total = &mut gols.entry((competicao, jogador)).or_insert((clube, 0)).1;
        *total = total.saturating_add(n);
    };

    for (&fase, liga) in &ligas {
        let tabelas = classificar_fase(world.liga_def(fase)?, liga, seed, fase)?;
        if let Some(c) = competitions.get_mut(&fase.competicao) {
            c.tabelas.insert(fase.fase, tabelas);
        }
        for a in artilharia(&liga.registro) {
            somar_gols(fase.competicao, a.jogador, a.clube, a.gols);
        }
    }

    // o mata-mata nao tem registro de gols: saem do extrato das notas
    // ponytail: o clube e o do elenco atual, certo enquanto os elencos sao
    // estaticos (0.1); com transferencias, gravar o clube na nota
    let elencos: BTreeMap<PlayerId, ClubId> = world
        .clubes
        .iter()
        .flat_map(|(id, c)| {
            c.profissionais
                .iter()
                .chain(&c.juniores)
                .map(move |&j| (j, id))
        })
        .collect();
    for (_, f) in world.partidas.iter() {
        let (Some(fase), Some(r)) = (f.fase, &f.resultado) else {
            continue;
        };
        let da_temporada = world
            .competicoes
            .get(fase.competicao)
            .is_ok_and(|c| super::temporada_em(&c.def, f.data) == temporada);
        if !da_temporada {
            continue;
        }
        let Some(c) = competitions.get_mut(&fase.competicao) else {
            continue;
        };
        for (clube, pro, contra) in [
            (f.mandante, r.gols_mandante, r.gols_visitante),
            (f.visitante, r.gols_visitante, r.gols_mandante),
        ] {
            c.clubes.entry(clube).or_default().somar(pro, contra);
        }
        if f.publico > 0 {
            let s = c.clubes.entry(f.mandante).or_default();
            s.publico_casa = s.publico_casa.saturating_add(u64::from(f.publico));
            s.jogos_com_publico = s.jogos_com_publico.saturating_add(1);
        }
        if !chaves.contains_key(&fase) {
            continue;
        }
        for nota in &f.notas {
            let marcados = nota.items.iter().filter(|i| i.kind == RatingItemKind::Gol);
            let n: u32 = marcados.map(|i| u32::from(i.count)).sum();
            if let Some(&clube) = elencos.get(&nota.player_id).filter(|_| n > 0) {
                somar_gols(fase.competicao, nota.player_id, clube, n);
            }
        }
    }

    for ((competicao, jogador), (clube, gols)) in gols {
        if let Some(c) = competitions.get_mut(&competicao) {
            c.artilharia.push(Artilheiro {
                jogador,
                clube,
                gols,
            });
        }
    }
    for (&id, c) in &mut competitions {
        c.artilharia
            .sort_by(|a, b| b.gols.cmp(&a.gols).then(a.jogador.cmp(&b.jogador)));
        if let Some(ordem) = classificacao_da_competicao(world, seed, id, temporada)? {
            c.classificacao = ordem;
            c.campeao = campeao(world, seed, id, temporada)?;
            // um playoff depois da liga decisiva nao passa a frente do campeao
            // (a ordenacao e estavel)
            c.classificacao.sort_by_key(|&x| Some(x) != c.campeao);
        }
    }

    Ok(FullSeasonHistory {
        summary: SeasonSummary {
            year: temporada,
            competitions,
        },
        ligas,
        chaves,
    })
}

/// O vencedor da fase mais adiante que aponta um so: a liga, o grupo unico ou a
/// final. Um playoff de acesso (varios vencedores) cede a fase anterior.
// ponytail: um mata-mata de um confronto que nao valha o titulo (descenso) daria
// o campeao errado; o pack precisaria marcar a fase decisiva
fn campeao(
    world: &World,
    seed: u64,
    id: CompetitionId,
    temporada: u16,
) -> Result<Option<ClubId>, CoreError> {
    let fases = &world.competicoes.get(id)?.def.fases;
    let indexadas: Vec<_> = (0u16..).zip(fases).collect();
    for (indice, stage) in indexadas.into_iter().rev() {
        let fase = FaseId {
            competicao: id,
            fase: indice,
        };
        let unico = match stage {
            StageDef::League(_) => true,
            StageDef::Groups(g) => g.grupos == 1,
            StageDef::Knockout(_) | StageDef::Playoff(_) | StageDef::Final(_) => world
                .chaves
                .get(&fase)
                .and_then(|c| c.rodadas.last())
                .is_some_and(|r| r.len() == 1),
        };
        if unico {
            let ordem = classificacao_da_fase(world, seed, fase, temporada)?;
            return Ok(ordem.and_then(|o| o.first().copied()));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
