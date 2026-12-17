//! K5 (auditoria 16/12, tela 03): as metas da temporada do clube do usuario,
//! uma por competicao, mais a meta da folha, cada uma com o seu estado. As
//! metas de competicao ficam gravadas no inicio da temporada (ou quando a
//! competicao abre para o clube) para nao mudarem com o elenco; a da folha e o
//! teto do orcamento, que ja esta no save. Puro; so `apply` grava.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use uaifoot_rules::StageDef;

use super::painel::ComandoCarreira;
use crate::{ClubId, Command, CompetitionId, FaseId, Money, World};

/// Folha a partir desta fracao do teto (pontos-base) ja fica em risco: margem
/// para um reajuste ou uma contratacao sem estourar.
const FOLHA_EM_RISCO_BPS: i64 = 9_500;

/// O que a diretoria pede numa competicao.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum AlvoMeta {
    /// Competicao de pontos corridos: terminar ate esta colocacao (`1`-based).
    Posicao(u8),
    /// Competicao com mata-mata ou varias fases: passar de tantas fases ou
    /// confrontos (sempre `>= 1`; sem fase a passar nao ha meta).
    Avancos(u8),
}

/// A meta de uma competicao.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MetaCompeticao {
    pub competicao: CompetitionId,
    pub alvo: AlvoMeta,
}

/// As metas de competicao de uma temporada do clube do usuario.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MetasTemporada {
    pub temporada: u16,
    pub clube: ClubId,
    /// Em ordem de [`CompetitionId`]; a principal (a da divisao) e a que a
    /// avaliacao de fim de temporada usa.
    pub metas: Vec<MetaCompeticao>,
}

/// O estado de uma meta hoje.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum EstadoMeta {
    NoCaminho,
    EmRisco,
    Cumprida,
    Falhou,
}

/// Uma meta com o que o clube tem hoje.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Meta {
    Competicao {
        meta: MetaCompeticao,
        /// Colocacao atual (pontos) ou avancos ja feitos (mata-mata).
        atual: Option<u16>,
        /// A competicao da divisao, que a avaliacao da virada usa.
        principal: bool,
    },
    /// A folha mensal contra o teto do orcamento.
    Folha { atual: Money, teto: Money },
}

/// Uma meta e o seu estado.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SituacaoMeta {
    pub meta: Meta,
    pub estado: EstadoMeta,
}

/// Onde o clube esta numa competicao da temporada.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SituacaoCompeticao {
    /// A fase mais adiantada em que o clube entrou.
    pub fase: Option<FaseId>,
    /// Colocacao na liga ou no grupo dessa fase; `None` num mata-mata.
    pub posicao: Option<u16>,
    /// Clubes na liga ou no grupo.
    pub total: u16,
    /// Fases de pontos superadas e confrontos vencidos.
    pub avancos: u16,
    /// Perdeu um confronto ou ficou fora de uma fase seguinte ja aberta.
    pub eliminado: bool,
    /// O clube nao tem mais jogo marcado nessa fase.
    pub sem_jogos: bool,
}

/// As competicoes do clube abertas na temporada: as de alguma liga ou chave
/// em que ele entrou.
pub fn competicoes_do_clube(world: &World, clube: ClubId) -> BTreeSet<CompetitionId> {
    let ligas = world
        .ligas
        .iter()
        .filter(|(_, l)| l.clubes.contains(&clube))
        .map(|(f, _)| f.competicao);
    let chaves = world
        .chaves
        .iter()
        .filter(|(_, c)| c.clubes.contains(&clube))
        .map(|(f, _)| f.competicao);
    ligas.chain(chaves).collect()
}

/// Onde `clube` esta em `competicao`; `seed` e a do save (desempate).
pub fn situacao_na_competicao(
    world: &World,
    seed: u64,
    clube: ClubId,
    competicao: CompetitionId,
) -> SituacaoCompeticao {
    let mut s = SituacaoCompeticao::default();
    // as fases abertas da competicao, em ordem; `true` = o clube esta nela
    let mut fases: BTreeMap<u16, bool> = BTreeMap::new();
    for (f, l) in world
        .ligas
        .iter()
        .filter(|(f, _)| f.competicao == competicao)
    {
        fases.insert(f.fase, l.clubes.contains(&clube));
    }
    for (f, c) in world
        .chaves
        .iter()
        .filter(|(f, _)| f.competicao == competicao)
    {
        fases.insert(f.fase, c.clubes.contains(&clube));
        for k in c
            .rodadas
            .iter()
            .flatten()
            .filter(|k| k.clubes.contains(&clube))
        {
            match k.vencedor {
                Some(v) if v == clube => s.avancos += 1,
                Some(_) => s.eliminado = true,
                None => {}
            }
        }
    }
    let ultima = fases
        .iter()
        .rev()
        .find(|(_, dentro)| **dentro)
        .map(|(f, _)| *f);
    let Some(ultima) = ultima else {
        return s;
    };
    let fase = FaseId {
        competicao,
        fase: ultima,
    };
    s.fase = Some(fase);
    // fases de pontos antes da ultima em que entrou foram superadas
    s.avancos += u16::try_from(
        fases
            .iter()
            .filter(|(f, dentro)| {
                **f < ultima
                    && **dentro
                    && world.ligas.contains_key(&FaseId {
                        competicao,
                        fase: **f,
                    })
            })
            .count(),
    )
    .unwrap_or(u16::MAX);
    // ficou fora de uma fase seguinte ja aberta
    s.eliminado |= fases.range(ultima + 1..).next().is_some();
    if let (Some(liga), Ok(def)) = (world.ligas.get(&fase), world.liga_def(fase))
        && let Ok(tabelas) = crate::classificar_fase(def, liga, seed, fase)
        && let Some(grupo) = tabelas.iter().find(|g| g.iter().any(|l| l.clube == clube))
    {
        s.posicao = grupo.iter().find(|l| l.clube == clube).map(|l| l.posicao);
        s.total = u16::try_from(grupo.len()).unwrap_or(u16::MAX);
    }
    s.sem_jogos = !world.partidas.iter().any(|(_, f)| {
        f.fase == Some(fase)
            && f.resultado.is_none()
            && (f.mandante == clube || f.visitante == clube)
    });
    s
}

/// O clube de um contrato de clube vigente do tecnico do usuario.
fn clube_do_usuario(world: &World) -> Option<ClubId> {
    crate::indices::clube_do_usuario(world)
}

/// Competicao de fase unica de pontos: `Some(1)` numa liga, `Some(grupos)`
/// numa fase de grupos sozinha. Nela nao ha fase a passar, entao a meta e de
/// colocacao (frente PQ: o "passar 0 fase(s)" do pack do Brasfoot).
fn de_pontos(world: &World, competicao: CompetitionId) -> Option<u16> {
    match world.competicoes.get(competicao).ok()?.def.fases.as_slice() {
        [StageDef::League(_)] => Some(1),
        [StageDef::Groups(g)] => Some(g.grupos.max(1)),
        _ => None,
    }
}

/// A divisao da competicao (estadual pela regra), `None` se nao for liga
/// nacional nem estadual.
fn divisao(world: &World, competicao: CompetitionId) -> Option<u8> {
    let r = &world.regras_carreira().ok()?.ofertas;
    let def = &world.competicoes.get(competicao).ok()?.def;
    super::offers::divisao_da_competicao(def, r)
        .or_else(|| def.estado.as_ref().map(|_| r.divisao_estadual))
}

/// A competicao principal do clube: a de melhor divisao (a mesma que a
/// avaliacao da virada usa).
fn principal(world: &World, comps: &BTreeSet<CompetitionId>) -> Option<CompetitionId> {
    comps
        .iter()
        .filter_map(|&c| Some((divisao(world, c)?, c)))
        .min()
        .map(|(_, c)| c)
}

/// A meta de colocacao da competicao principal: a que o relatorio anterior
/// do clube deixou ou, sem ele, a da faixa da divisao. E a regra que a
/// avaliacao da virada ja usava.
pub fn meta_de_posicao(world: &World, clube: ClubId, divisao: u8) -> u8 {
    let coach = world.clubes.get(clube).map(|c| c.tecnico).ok();
    match coach.and_then(|k| world.relatorios_temporada.get(&k)) {
        Some(r) if r.club_id == clube => r.next_season_goal.posicao,
        _ => world
            .regras_carreira()
            .ok()
            .and_then(|r| super::offers::faixa(&r.ofertas, divisao))
            .map_or(1, |f| f.meta_posicao),
    }
}

/// A meta de uma competicao que abriu para o clube. Na principal de pontos,
/// a colocacao de [`meta_de_posicao`]; nas outras de pontos, a que a forca do
/// elenco preve. Com mata-mata, passar de `log2(clubes / ranking)` fases: o
/// `r`-esimo mais forte de `n` chega, em media, ate sobrar `r` clubes.
fn meta_nova(
    world: &World,
    clube: ClubId,
    competicao: CompetitionId,
    principal: bool,
) -> Option<AlvoMeta> {
    let primeira = primeira_fase(world, clube, competicao)?;
    alvo(world, clube, competicao, principal, primeira)
}

/// Os clubes da primeira fase aberta de `competicao` em que `clube` entrou.
fn primeira_fase(world: &World, clube: ClubId, competicao: CompetitionId) -> Option<&[ClubId]> {
    let primeira = world
        .ligas
        .iter()
        .filter(|(f, l)| f.competicao == competicao && l.clubes.contains(&clube))
        .map(|(f, l)| (f.fase, l.clubes.as_slice()))
        .chain(
            world
                .chaves
                .iter()
                .filter(|(f, c)| f.competicao == competicao && c.clubes.contains(&clube))
                .map(|(f, c)| (f.fase, c.clubes.as_slice())),
        )
        .min_by_key(|(f, _)| *f)?
        .1;
    Some(primeira)
}

/// O alvo de [`meta_nova`] contra os clubes da `primeira` fase; `None` quando
/// a previsao e cair na primeira fase (passar 0 fases seria meta cumprida no
/// primeiro dia).
fn alvo(
    world: &World,
    clube: ClubId,
    competicao: CompetitionId,
    principal: bool,
    primeira: &[ClubId],
) -> Option<AlvoMeta> {
    let forca = |k| super::confidence::forca_do_clube(world, k);
    let propria = forca(clube);
    let ranking = 1 + primeira.iter().filter(|&&k| forca(k) > propria).count();
    let n = primeira.len().max(1);
    if let Some(grupos) = de_pontos(world, competicao) {
        let posicao = match divisao(world, competicao).filter(|_| principal) {
            Some(d) => meta_de_posicao(world, clube, d),
            // nos grupos, a colocacao prevista dentro do grupo
            None => u8::try_from(ranking.div_ceil(usize::from(grupos))).unwrap_or(u8::MAX),
        };
        return Some(AlvoMeta::Posicao(posicao));
    }
    // ponytail: sem teto pelo numero de fases do formato; limitar pela
    // estrutura da competicao se uma meta sair impossivel
    let avancos = (n / ranking).max(1).ilog2();
    (avancos > 0).then(|| AlvoMeta::Avancos(u8::try_from(avancos).unwrap_or(u8::MAX)))
}

/// Tela 78: as metas que a diretoria de `clube` pede hoje, uma por
/// competicao da temporada, em ordem de [`CompetitionId`]. As mesmas regras
/// de [`comandos_metas`], sem gravar e para qualquer clube. Uma competicao
/// que ainda nao abriu entra se o pack lista o clube entre os participantes,
/// e a meta sai contra a lista inteira.
// ponytail: a forca de cada adversario e recalculada por competicao; guardar
// por clube se a tela 78 pesar com packs grandes
pub fn metas_do_clube(world: &World, clube: ClubId) -> Vec<MetaCompeticao> {
    let mut comps = competicoes_do_clube(world, clube);
    let origem = |k: ClubId| world.clubes.get(k).ok()?.origem.clone();
    let listadas: BTreeMap<CompetitionId, Vec<ClubId>> = match origem(clube) {
        Some(minha) => world
            .competicoes
            .iter()
            .filter(|(id, c)| {
                !comps.contains(id)
                    && c.def
                        .vigente(crate::competitions::temporada_em(&c.def, world.data))
                    && world.calendario.competicoes.contains(&c.def.id)
                    && c.def.participantes.iter().any(|x| x == minha.as_str())
            })
            .map(|(id, c)| {
                let clubes = world
                    .clubes
                    .iter()
                    .filter(|(_, k)| {
                        k.origem
                            .as_ref()
                            .is_some_and(|o| c.def.participantes.iter().any(|x| x == o.as_str()))
                    })
                    .map(|(k, _)| k)
                    .collect();
                (id, clubes)
            })
            .collect(),
        None => BTreeMap::new(),
    };
    comps.extend(listadas.keys().copied());
    let principal = principal(world, &comps);
    comps
        .iter()
        .filter_map(|&c| {
            let p = Some(c) == principal;
            let alvo = match listadas.get(&c) {
                Some(clubes) => alvo(world, clube, c, p, clubes)?,
                None => meta_nova(world, clube, c, p)?,
            };
            Some(MetaCompeticao {
                competicao: c,
                alvo,
            })
        })
        .collect()
}

/// K5: as metas da temporada para gravar hoje: as de uma temporada ou clube
/// novos, ou as de competicoes que abriram para o clube desde a ultima vez.
/// Metas ja gravadas nao mudam. Roda na etapa `Career`.
pub fn comandos_metas(world: &World) -> Vec<Command> {
    let Some(clube) = clube_do_usuario(world) else {
        return Vec::new();
    };
    let comps = competicoes_do_clube(world, clube);
    let atuais = world
        .patrimonio
        .carreira
        .metas
        .as_ref()
        .filter(|m| m.temporada == world.season && m.clube == clube);
    let mut metas = atuais.map(|m| m.metas.clone()).unwrap_or_default();
    let principal = principal(world, &comps);
    let antes = metas.len();
    for &c in &comps {
        if metas.iter().any(|m| m.competicao == c) {
            continue;
        }
        if let Some(alvo) = meta_nova(world, clube, c, Some(c) == principal) {
            metas.push(MetaCompeticao {
                competicao: c,
                alvo,
            });
        }
    }
    if atuais.is_some() && metas.len() == antes {
        return Vec::new();
    }
    metas.sort_by_key(|m| m.competicao);
    vec![Command::Carreira(ComandoCarreira::DefinirMetas(
        MetasTemporada {
            temporada: world.season,
            clube,
            metas,
        },
    ))]
}

/// A meta de colocacao gravada para `competicao` do `clube` na `temporada`.
pub fn meta_gravada(
    world: &World,
    temporada: u16,
    clube: ClubId,
    competicao: CompetitionId,
) -> Option<u8> {
    let m = world.patrimonio.carreira.metas.as_ref()?;
    if m.temporada != temporada || m.clube != clube {
        return None;
    }
    m.metas.iter().find_map(|x| match x.alvo {
        AlvoMeta::Posicao(p) if x.competicao == competicao => Some(p),
        _ => None,
    })
}

/// O estado da meta de uma competicao pelo que o clube tem hoje.
pub fn estado_da_competicao(alvo: AlvoMeta, s: &SituacaoCompeticao) -> EstadoMeta {
    match alvo {
        AlvoMeta::Posicao(meta) => {
            let dentro = s.posicao.is_some_and(|p| p <= u16::from(meta));
            match (s.sem_jogos && s.posicao.is_some(), dentro) {
                (true, true) => EstadoMeta::Cumprida,
                (true, false) => EstadoMeta::Falhou,
                (false, true) => EstadoMeta::NoCaminho,
                (false, false) => EstadoMeta::EmRisco,
            }
        }
        AlvoMeta::Avancos(meta) if s.avancos >= u16::from(meta) => EstadoMeta::Cumprida,
        AlvoMeta::Avancos(_) if s.eliminado => EstadoMeta::Falhou,
        AlvoMeta::Avancos(_) => EstadoMeta::NoCaminho,
    }
}

/// O estado da meta da folha: estourada falha; perto do teto, em risco.
pub fn estado_da_folha(atual: Money, teto: Money) -> EstadoMeta {
    if atual.0 > teto.0 {
        EstadoMeta::Falhou
    } else if atual.0.saturating_mul(10_000) >= teto.0.saturating_mul(FOLHA_EM_RISCO_BPS) {
        EstadoMeta::EmRisco
    } else {
        EstadoMeta::NoCaminho
    }
}

/// K5: as metas da temporada do clube do usuario com o estado de cada uma; a
/// da competicao principal primeiro, a da folha por ultimo. Vazio sem clube.
pub fn situacao_metas(world: &World, seed: u64) -> Vec<SituacaoMeta> {
    let Some(clube) = clube_do_usuario(world) else {
        return Vec::new();
    };
    let comps = competicoes_do_clube(world, clube);
    let principal = principal(world, &comps);
    let mut out: Vec<SituacaoMeta> = world
        .patrimonio
        .carreira
        .metas
        .iter()
        .filter(|m| m.temporada == world.season && m.clube == clube)
        .flat_map(|m| &m.metas)
        .map(|&meta| {
            let s = situacao_na_competicao(world, seed, clube, meta.competicao);
            let atual = match meta.alvo {
                AlvoMeta::Posicao(_) => s.posicao,
                AlvoMeta::Avancos(_) => Some(s.avancos),
            };
            SituacaoMeta {
                meta: Meta::Competicao {
                    meta,
                    atual,
                    principal: Some(meta.competicao) == principal,
                },
                estado: estado_da_competicao(meta.alvo, &s),
            }
        })
        .collect();
    out.sort_by_key(|s| {
        !matches!(
            s.meta,
            Meta::Competicao {
                principal: true,
                ..
            }
        )
    });
    let financas = crate::gestao::financas::regras(world);
    let atual = crate::gestao::financas::folha(world, &financas, clube);
    let teto = crate::gestao::financas::teto_folha(world, clube);
    out.push(SituacaoMeta {
        meta: Meta::Folha { atual, teto },
        estado: estado_da_folha(atual, teto),
    });
    out
}

#[cfg(test)]
#[path = "metas_tests.rs"]
mod tests;
