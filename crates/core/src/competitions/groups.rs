//! Fase de grupos (formacao com teto por UF, pareamento intragrupo ou cruzado)
//! e as entradas por origem que encadeiam fases e competicoes. Tudo dirigido
//! pelo pack; nada nominal de campeonato.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use uaifoot_rules::{
    Calendario, CompetitionDef, EntrySource, GroupsDef, LeagueDef, Pairing, StageDef,
};

use super::knockout::embaralhar;
use super::league::{PROP_MANDOS, campanha, invalida, rodadas_com};
use crate::competitions::{barrados, classificacao_estrangeira, fatia};
use crate::{
    ClubId, CompetitionId, CoreError, Date, FaseId, Linha, NationId, Rodada, Sampling, SeedTree,
    SystemTag, World, classificar_fase,
};

/// `proposito` do sorteio dos grupos (1 a 4 sao da liga e do mata-mata).
const PROP_GRUPOS: u32 = 5;
/// Mandos do cruzamento; os de cada grupo usam `PROP_MANDOS | grupo << 8`.
const PROP_CRUZAMENTO: u32 = 6;

/// Um clube a distribuir.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Candidato<'a> {
    pub clube: ClubId,
    pub regiao: Option<&'a str>,
    pub estado: Option<&'a str>,
    /// Pais do clube: no sorteio sem teto por UF, clubes do mesmo pais caem
    /// em grupos diferentes quando ha como (Uefa e Conmebol).
    pub pais: Option<NationId>,
    /// Posicao no ranking, menor e melhor; `u32::MAX` fora dele.
    pub rank: u32,
}

/// Distribui os clubes nos grupos. Com `regional`, na ordem `(regiao, estado,
/// rank, ClubId)`; sem, por sorteio. Cada grupo recebe primeiro os clubes que
/// os grupos seguintes nao comportariam sob o teto da UF e completa na ordem:
/// havendo solucao (nenhuma UF com mais de `grupos * max_per_state` clubes),
/// ela e encontrada sem retrocesso. Sem teto por UF e sem `regional`, cada
/// pais tem o teto de `ceil(clubes do pais / grupos)` por grupo: dois clubes
/// do mesmo pais so dividem um grupo quando ha mais clubes dele que grupos.
pub fn formar_grupos(
    def: &GroupsDef,
    candidatos: &[Candidato],
    seed: u64,
    fase: FaseId,
    data: Date,
) -> Result<Vec<Vec<ClubId>>, CoreError> {
    def.validate()
        .map_err(|motivo| CoreError::InvalidCompetition { motivo })?;
    let por_id: BTreeMap<ClubId, Candidato> = candidatos.iter().map(|&c| (c.clube, c)).collect();
    if por_id.len() != candidatos.len() || por_id.len() != usize::from(def.liga.clubes()) {
        return invalida("clubes repetidos ou em numero diferente das vagas");
    }
    let mut livres: Vec<Candidato> = por_id.values().copied().collect();
    if def.restricao.regional {
        livres.sort_by_key(|c| (c.regiao, c.estado, c.rank, c.clube));
    } else {
        let ids: Vec<ClubId> = por_id.keys().copied().collect();
        livres = sorteados(&ids, seed, fase, data)?
            .iter()
            .filter_map(|id| por_id.get(id).copied())
            .collect();
    }
    distribuir(def, livres)
}

/// `clubes` embaralhados pelo sorteio dos grupos da fase.
fn sorteados(
    clubes: &[ClubId],
    seed: u64,
    fase: FaseId,
    data: Date,
) -> Result<Vec<ClubId>, CoreError> {
    let mut ids = clubes.to_vec();
    let mut rng = SeedTree::stream(
        seed,
        SystemTag::Sorteio,
        PROP_GRUPOS,
        data,
        fase.competicao.0,
        Some(fase.fase),
    );
    embaralhar(&mut ids, &mut rng)?;
    Ok(ids)
}

/// FR-59: grupos por potes. `ranking` vem do melhor ao pior; o pote `k` e a
/// `k`-esima leva de `grupos` clubes, sorteada por dentro, e o grupo `g` recebe
/// o `g`-esimo de cada pote.
pub fn grupos_por_potes(
    def: &GroupsDef,
    ranking: &[ClubId],
    seed: u64,
    fase: FaseId,
    data: Date,
) -> Result<Vec<Vec<ClubId>>, CoreError> {
    let grupos = usize::from(def.grupos).max(1);
    if ranking.len() != usize::from(def.liga.clubes()) {
        return invalida("clubes em numero diferente das vagas");
    }
    let potes = ranking
        .chunks(grupos)
        .map(|pote| sorteados(pote, seed, fase, data))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((0..grupos)
        .map(|g| potes.iter().filter_map(|p| p.get(g).copied()).collect())
        .collect())
}

/// `GroupConstraint::potes`: o `k`-esimo clube da entrada vai ao grupo
/// `k mod grupos`, sem sorteio (o Brasfoot em `f.s.j`, que recebe os clubes
/// do mais forte ao mais fraco).
pub fn grupos_pela_ordem(
    def: &GroupsDef,
    clubes: &[ClubId],
) -> Result<Vec<Vec<ClubId>>, CoreError> {
    let grupos = usize::from(def.grupos).max(1);
    if clubes.len() != usize::from(def.liga.clubes()) {
        return invalida("clubes em numero diferente das vagas");
    }
    Ok((0..grupos)
        .map(|g| clubes.iter().skip(g).step_by(grupos).copied().collect())
        .collect())
}

/// Enche os grupos na ordem de `livres`, respeitando o teto por UF ou, sem
/// ele (e fora do `regional`), o teto por pais.
fn distribuir(def: &GroupsDef, livres: Vec<Candidato>) -> Result<Vec<Vec<ClubId>>, CoreError> {
    let (grupos, tamanho) = (usize::from(def.grupos), usize::from(def.tamanho()));
    if let Some(teto) = def.restricao.max_per_state.map(usize::from) {
        let mut por_uf: BTreeMap<&str, usize> = BTreeMap::new();
        for c in &livres {
            let Some(uf) = c.estado else {
                return invalida("clube sem UF numa fase com teto por estado");
            };
            *por_uf.entry(uf).or_default() += 1;
        }
        if por_uf.values().any(|&n| n > grupos * teto) {
            return invalida("clubes demais de uma UF para o teto por grupo");
        }
        let livres = livres.into_iter().map(|c| (c.clube, c.estado)).collect();
        return encher(grupos, tamanho, livres, |_| Some(teto));
    }
    if def.restricao.regional {
        let livres = livres.into_iter().map(|c| (c.clube, None)).collect();
        return encher(grupos, tamanho, livres, |_: Option<NationId>| None);
    }
    // o menor teto viavel de cada pais; com um pais so, o teto e o tamanho
    // do grupo e a distribuicao e a mesma de sem teto
    let mut por_pais: BTreeMap<Option<NationId>, usize> = BTreeMap::new();
    for c in &livres {
        *por_pais.entry(c.pais).or_default() += 1;
    }
    let livres = livres.into_iter().map(|c| (c.clube, c.pais)).collect();
    encher(grupos, tamanho, livres, |pais| {
        // clube sem pais conhecido nao tem teto
        pais?;
        Some(por_pais.get(&pais).map_or(1, |n| n.div_ceil(grupos.max(1))))
    })
}

/// Enche `grupos` grupos de `tamanho` na ordem de `livres`, com no maximo
/// `teto(chave)` clubes de cada chave por grupo (`None` = sem teto). Cada
/// grupo recebe primeiro o excedente que os grupos seguintes nao comportam;
/// havendo solucao (nenhuma chave com mais de `grupos * teto`), ela e
/// encontrada sem retrocesso.
fn encher<K: Ord + Copy>(
    grupos: usize,
    tamanho: usize,
    mut livres: Vec<(ClubId, K)>,
    teto: impl Fn(K) -> Option<usize>,
) -> Result<Vec<Vec<ClubId>>, CoreError> {
    let mut formados = Vec::with_capacity(grupos);
    for depois in (0..grupos).rev() {
        let mut escolhidos = vec![false; livres.len()];
        let mut no_grupo: BTreeMap<K, usize> = BTreeMap::new();
        // o excedente que os `depois` grupos seguintes nao comportam
        let mut restantes: BTreeMap<K, usize> = BTreeMap::new();
        for &(_, k) in &livres {
            *restantes.entry(k).or_default() += 1;
        }
        for (&(_, k), escolhido) in livres.iter().zip(&mut escolhidos) {
            let Some(t) = teto(k) else { continue };
            let forcados = restantes
                .get(&k)
                .map_or(0, |n| n.saturating_sub(depois * t));
            let n = no_grupo.entry(k).or_default();
            if *n < forcados {
                *n += 1;
                *escolhido = true;
            }
        }
        let mut total = escolhidos.iter().filter(|&&e| e).count();
        for (&(_, k), escolhido) in livres.iter().zip(&mut escolhidos) {
            let n = no_grupo.entry(k).or_default();
            if total < tamanho && !*escolhido && teto(k).is_none_or(|t| *n < t) {
                *n += 1;
                *escolhido = true;
                total += 1;
            }
        }
        let mut grupo = Vec::with_capacity(tamanho);
        let mut marcas = escolhidos.into_iter();
        livres.retain(|&(clube, _)| {
            let escolhido = marcas.next() == Some(true);
            if escolhido {
                grupo.push(clube);
            }
            !escolhido
        });
        if grupo.len() != tamanho {
            return invalida("nao foi possivel completar um grupo sob o teto por estado");
        }
        formados.push(grupo);
    }
    Ok(formados)
}

/// Os `ClubId`s do mundo pelo `id` textual do pack.
pub(crate) type Origens<'a> = BTreeMap<&'a str, ClubId>;

/// Monta as [`Origens`] varrendo os clubes. Fase 4, item 5: quem resolve
/// muitas entradas de uma vez (a abertura do dia) monta uma vez só e passa
/// adiante, em vez de ordenar os clubes do mundo a cada entrada.
pub(crate) fn por_origem(world: &World) -> Origens<'_> {
    world
        .clubes
        .iter()
        .filter_map(|(id, c)| Some((c.origem.as_ref()?.as_str(), id)))
        .collect()
}

/// [`formar_grupos`] com os dados dos clubes do mundo; `data` (a da primeira
/// rodada) ancora o sorteio. A fase de grupos continental (entrada com fonte
/// continental, sem teto por UF nem `regional`) sai por potes:
/// [`potes_continentais`] e [`grupos_dos_potes`].
pub(super) fn sortear_grupos(
    world: &World,
    competicao: &CompetitionDef,
    def: &GroupsDef,
    clubes: &[ClubId],
    (data, temporada): (Date, u16),
    seed: u64,
    fase: FaseId,
) -> Result<Vec<Vec<ClubId>>, CoreError> {
    if def.restricao.potes {
        return grupos_pela_ordem(def, &ordem_dos_potes(world, competicao, clubes));
    }
    let continental = def
        .liga
        .entrada
        .fontes()
        .iter()
        .any(EntrySource::continental);
    if continental && !def.restricao.regional && def.restricao.max_per_state.is_none() {
        let ranking = super::continental::coeficiente_de_clubes(world, temporada);
        let pais = |c: ClubId| world.clubes.get(c).ok().map(|k| k.pais);
        let potes = potes_continentais(competicao, def, clubes, &ranking);
        return Ok(grupos_dos_potes(def, &potes, pais, seed, fase, data));
    }
    let selecoes = clubes
        .iter()
        .all(|&c| world.clubes.get(c).is_ok_and(|k| k.selecao.is_some()));
    if selecoes && !def.restricao.regional {
        let ordem: Vec<ClubId> = crate::ranking_selecoes(world)
            .into_iter()
            .map(|r| r.selecao)
            .filter(|s| clubes.contains(s))
            .collect();
        return grupos_por_potes(def, &ordem, seed, fase, data);
    }
    let ids = por_origem(world);
    let ranking: BTreeMap<ClubId, u32> = (1..)
        .zip(&world.calendario.ranking_cbf)
        .filter_map(|(rank, id)| Some((*ids.get(id.as_str())?, rank)))
        .collect();
    let candidatos = clubes
        .iter()
        .map(|&clube| {
            let c = world.clubes.get(clube)?;
            Ok(Candidato {
                clube,
                regiao: c.regiao.as_deref(),
                estado: c.estado.as_deref(),
                pais: Some(c.pais),
                rank: ranking.get(&clube).copied().unwrap_or(u32::MAX),
            })
        })
        .collect::<Result<Vec<_>, CoreError>>()?;
    formar_grupos(def, &candidatos, seed, fase, data)
}

/// A ordem dos potes de [`grupos_pela_ordem`] (frente PQ). Com os mesmos
/// clubes da lista do pack, a ordem dela: a 1a temporada e os grupos padrao
/// do Paulista, que o Brasfoot usa enquanto os 16 estao na divisao. Com
/// outros clubes (acesso e rebaixamento), do mais forte ao mais fraco pela
/// forca do elenco, como o `f.s.j` do Brasfoot, que remonta os grupos todo
/// ano; o empate fica na ordem da entrada.
fn ordem_dos_potes(world: &World, competicao: &CompetitionDef, clubes: &[ClubId]) -> Vec<ClubId> {
    let origens = por_origem(world);
    let da_lista: Option<Vec<ClubId>> = competicao
        .participantes
        .iter()
        .map(|o| {
            origens
                .get(o.as_str())
                .copied()
                .filter(|k| clubes.contains(k))
        })
        .collect();
    match da_lista {
        Some(lista) if lista.len() == clubes.len() => lista,
        _ => {
            let mut ordem: Vec<(i64, ClubId)> = clubes
                .iter()
                .map(|&k| (crate::career::confidence::forca_do_clube(world, k), k))
                .collect();
            ordem.sort_by_key(|&(f, _)| std::cmp::Reverse(f));
            ordem.into_iter().map(|(_, k)| k).collect()
        }
    }
}

/// Frente LB (regulamento da Conmebol de 2026, art. 2.3): os potes da fase
/// de grupos continental, cada um com `grupos` clubes. Os clubes diretos vao
/// pelo ranking internacional de clubes (`ranking`, de
/// [`coeficiente_de_clubes`](super::continental::coeficiente_de_clubes); sem
/// pontos, pela ordem de entrada, que ja traz os de cada liga do melhor para o
/// pior) e os que vem de uma fase anterior da mesma competicao (a 3a fase da
/// Libertadores) vao ao ultimo pote. O 2o elemento de cada clube diz se ele
/// pode dividir o grupo com um do mesmo pais (so os da fase anterior).
pub(crate) fn potes_continentais(
    competicao: &CompetitionDef,
    def: &GroupsDef,
    clubes: &[ClubId],
    ranking: &[(ClubId, u64)],
) -> Vec<Vec<(ClubId, bool)>> {
    // os da fase anterior: as fatias da entrada que citam a propria competicao
    let mut da_previa = BTreeSet::new();
    let mut inicio = 0usize;
    for f in def.liga.entrada.fontes() {
        let n = usize::from(f.vagas());
        if matches!(f, EntrySource::FromOutcome { comp_id, .. } if *comp_id == competicao.id) {
            da_previa.extend(clubes.iter().skip(inicio).take(n).copied());
        }
        inicio += n;
    }
    let pontos: BTreeMap<ClubId, u64> = ranking.iter().copied().collect();
    let mut diretos: Vec<(usize, ClubId)> = clubes
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, c)| !da_previa.contains(c))
        .collect();
    diretos.sort_by_key(|&(i, c)| (Reverse(pontos.get(&c).copied().unwrap_or(0)), i));
    let ordem: Vec<(ClubId, bool)> = diretos
        .into_iter()
        .map(|(_, c)| (c, false))
        .chain(
            clubes
                .iter()
                .filter(|c| da_previa.contains(c))
                .map(|&c| (c, true)),
        )
        .collect();
    ordem
        .chunks(usize::from(def.grupos).max(1))
        .map(<[_]>::to_vec)
        .collect()
}

/// Frente LB: sorteia os `potes` nos grupos, um clube de cada pote por grupo,
/// sem dois do mesmo `pais` no grupo (o clube marcado nos potes, vindo da
/// fase anterior, fica livre dessa regra). Cada pote e embaralhado e casado
/// com os grupos por caminho aumentante (Kuhn), em ordem de grupo: havendo
/// como, ninguem divide grupo com um compatriota; o clube que nao cabe sob a
/// regra vai ao primeiro grupo livre.
pub(crate) fn grupos_dos_potes(
    def: &GroupsDef,
    potes: &[Vec<(ClubId, bool)>],
    pais: impl Fn(ClubId) -> Option<NationId>,
    seed: u64,
    fase: FaseId,
    data: Date,
) -> Vec<Vec<ClubId>> {
    let g = usize::from(def.grupos).max(1);
    let mut grupos: Vec<Vec<ClubId>> = vec![Vec::new(); g];
    let mut paises: Vec<BTreeSet<NationId>> = vec![BTreeSet::new(); g];
    for pote in potes {
        let ids: Vec<ClubId> = pote.iter().map(|&(c, _)| c).collect();
        let livre: BTreeMap<ClubId, bool> = pote.iter().copied().collect();
        let ordem = sorteados(&ids, seed, fase, data).unwrap_or(ids);
        let pode = |c: ClubId, k: usize| {
            livre.get(&c).copied().unwrap_or(false)
                || pais(c).is_none_or(|p| !paises[k].contains(&p))
        };
        // `dono[k]`: o clube do pote no grupo `k`
        let mut dono: Vec<Option<ClubId>> = vec![None; g];
        let mut sem_lugar = Vec::new();
        for &c in &ordem {
            let mut visto = vec![false; g];
            if !aumentar(c, &pode, &mut dono, &mut visto) {
                sem_lugar.push(c);
            }
        }
        for c in sem_lugar {
            if let Some(k) = dono.iter().position(Option::is_none) {
                dono[k] = Some(c);
            }
        }
        for (k, c) in dono.into_iter().enumerate() {
            if let Some(c) = c {
                grupos[k].push(c);
                if let Some(p) = pais(c) {
                    paises[k].insert(p);
                }
            }
        }
    }
    grupos
}

/// Caminho aumentante de Kuhn: poe `c` num grupo que `pode` recebe-lo,
/// tirando o dono para outro grupo se preciso.
fn aumentar(
    c: ClubId,
    pode: &impl Fn(ClubId, usize) -> bool,
    dono: &mut [Option<ClubId>],
    visto: &mut [bool],
) -> bool {
    for k in 0..dono.len() {
        if visto[k] || !pode(c, k) {
            continue;
        }
        visto[k] = true;
        if dono[k].is_none_or(|d| aumentar(d, pode, dono, visto)) {
            dono[k] = Some(c);
            return true;
        }
    }
    false
}

/// Recusa, antes de abrir a fase, grupos que nao particionam os clubes ou que
/// estouram o teto por UF; uma liga nao tem grupos.
pub(crate) fn conferir_grupos(
    world: &World,
    stage: &StageDef,
    clubes: &[ClubId],
    grupos: &[Vec<ClubId>],
) -> Result<(), CoreError> {
    let StageDef::Groups(def) = stage else {
        if grupos.is_empty() {
            return Ok(());
        }
        return invalida("uma liga nao tem grupos");
    };
    let juntos: BTreeSet<ClubId> = grupos.iter().flatten().copied().collect();
    if grupos.len() != usize::from(def.grupos)
        || grupos.iter().any(|g| g.len() != usize::from(def.tamanho()))
        || juntos.len() != clubes.len()
        || !clubes.iter().all(|c| juntos.contains(c))
    {
        return invalida("os grupos nao dividem os clubes da fase");
    }
    let Some(teto) = def.restricao.max_per_state else {
        return Ok(());
    };
    for grupo in grupos {
        let mut por_uf: BTreeMap<&str, u16> = BTreeMap::new();
        for &clube in grupo {
            let Some(uf) = world.clubes.get(clube)?.estado.as_deref() else {
                return invalida("clube sem UF numa fase com teto por estado");
            };
            let n = por_uf.entry(uf).or_default();
            *n = n.saturating_add(1);
            if *n > teto {
                return invalida("grupo acima do teto por estado");
            }
        }
    }
    Ok(())
}

/// As rodadas de uma fase de grupos, cada uma com os jogos de todos os grupos
/// na mesma data.
pub fn gerar_rodadas_de_grupos(
    def: &GroupsDef,
    grupos: &[Vec<ClubId>],
    datas: &[Date],
    seed: u64,
    fase: FaseId,
) -> Result<Vec<Rodada>, CoreError> {
    def.validate()
        .map_err(|motivo| CoreError::InvalidCompetition { motivo })?;
    let tamanho = usize::from(def.tamanho());
    if grupos.len() != usize::from(def.grupos) || grupos.iter().any(|g| g.len() != tamanho) {
        return invalida("os grupos nao dividem os clubes da fase");
    }
    let Some(&primeira) = datas.first() else {
        return invalida("sem datas");
    };
    if datas.len() != def.rodadas() || !datas.is_sorted_by(|a, b| a < b) {
        return invalida("datas insuficientes ou fora de ordem");
    }
    let mut rodadas: Vec<Rodada> = datas
        .iter()
        .map(|&data| Rodada {
            data,
            jogos: Vec::new(),
        })
        .collect();
    match def.pareamento {
        Pairing::IntraGroup => {
            let do_grupo = LeagueDef {
                entrada: EntrySource::Fixed(def.tamanho()),
                ..def.liga.clone()
            };
            for (indice, grupo) in (0u32..).zip(grupos) {
                let proposito = PROP_MANDOS | indice << 8;
                let proprias = rodadas_com(&do_grupo, grupo, datas, seed, fase, proposito)?;
                for (rodada, propria) in rodadas.iter_mut().zip(proprias) {
                    rodada.jogos.extend(propria.jogos);
                }
            }
        }
        Pairing::CrossGroup => {
            let inverte = SeedTree::stream(
                seed,
                SystemTag::Sorteio,
                PROP_CRUZAMENTO,
                primeira,
                fase.competicao.0,
                Some(fase.fase),
            )
            .below(2)?
                == 1;
            for (r, rodada) in rodadas.iter_mut().enumerate() {
                // o lado que manda troca a cada rodada; o returno repete o turno
                // com os mandos invertidos
                let (returno, r) = (r >= tamanho, r % tamanho);
                let primeiro_manda = r.is_multiple_of(2) != (inverte != returno);
                for [a, b] in grupos.as_chunks().0 {
                    for (i, &x) in a.iter().enumerate() {
                        let Some(&y) = b.get((i + r) % tamanho) else {
                            return invalida("grupos de tamanhos diferentes");
                        };
                        rodada
                            .jogos
                            .push(if primeiro_manda { (x, y) } else { (y, x) });
                    }
                }
            }
        }
        Pairing::OtherGroups => {
            let inverte = SeedTree::stream(
                seed,
                SystemTag::Sorteio,
                PROP_CRUZAMENTO,
                primeira,
                fase.competicao.0,
                Some(fase.fase),
            )
            .below(2)?
                == 1;
            let turno = contra_outros_grupos(grupos, inverte);
            if rodadas.len() != turno.len() * def.liga.turnos.vezes() {
                return invalida("rodadas do cruzamento fora da conta");
            }
            // o returno repete o turno com os mandos invertidos
            let returno = turno
                .iter()
                .map(|jogos| jogos.iter().map(|&(a, b)| (b, a)).collect::<Vec<_>>());
            for (rodada, jogos) in rodadas.iter_mut().zip(turno.iter().cloned().chain(returno)) {
                rodada.jogos = jogos;
            }
        }
    }
    Ok(rodadas)
}

/// Um turno de [`Pairing::OtherGroups`]: cada clube contra todos os clubes
/// dos outros grupos, uma vez, e nenhum do proprio.
///
/// Os grupos (ou, com numero impar de grupos e tamanho par, as metades deles)
/// sao as unidades de um rodizio pelo metodo do circulo; cada encontro de duas
/// unidades de `m` clubes vira `m` rodadas em que o `i`-esimo de uma enfrenta
/// o `(i + s)`-esimo da outra. Assim ninguem folga, exceto com grupos e
/// tamanho impares (a unidade fantasma do circulo). O mando alterna a cada
/// rodada dentro do encontro e o lado da unidade troca a cada bloco; `inverte`
/// (do sorteio) troca todos.
fn contra_outros_grupos(grupos: &[Vec<ClubId>], inverte: bool) -> Vec<Vec<(ClubId, ClubId)>> {
    let tamanho = grupos.first().map_or(0, Vec::len);
    // grupos impares de tamanho par: as metades, e a 1a rodada do circulo
    // (a que junta as metades do mesmo grupo) sai
    let metades = !grupos.len().is_multiple_of(2) && tamanho.is_multiple_of(2);
    let unidades: Vec<&[ClubId]> = if metades {
        grupos.iter().flat_map(|g| g.chunks(tamanho / 2)).collect()
    } else {
        grupos.iter().map(Vec::as_slice).collect()
    };
    let k = unidades.len() + unidades.len() % 2;
    // posicao no circulo -> unidade; `None` e a fantasma. Com metades, a
    // rodada 0 do circulo (`k-1 x 0`, `1 x k-2`, `2 x k-3`...) junta as duas
    // metades de cada grupo
    let mut na_posicao: Vec<Option<usize>> = vec![None; k];
    if metades {
        for g in 0..k / 2 {
            let (a, b) = if g == 0 { (k - 1, 0) } else { (g, k - 1 - g) };
            na_posicao[a] = Some(2 * g);
            na_posicao[b] = Some(2 * g + 1);
        }
    } else {
        for (u, p) in na_posicao.iter_mut().enumerate().take(unidades.len()) {
            *p = Some(u);
        }
    }
    let mut turno = Vec::new();
    for r in usize::from(metades)..k - 1 {
        // a rodada `r` do circulo: `k-1` fixo contra `r`, e `r+i` contra `r-i`
        let pares = std::iter::once((k - 1, r))
            .chain((1..k / 2).map(|i| ((r + i) % (k - 1), (r + k - 1 - i) % (k - 1))));
        let pares: Vec<(&[ClubId], &[ClubId])> = pares
            .filter_map(|(a, b)| {
                let unidade = |p: usize| unidades.get((*na_posicao.get(p)?)?).copied();
                let (a, b) = (unidade(a)?, unidade(b)?);
                Some(if r % 2 == 1 { (b, a) } else { (a, b) })
            })
            .collect();
        let m = pares.first().map_or(0, |p| p.0.len());
        for s in 0..m {
            let primeiro_manda = s.is_multiple_of(2) != inverte;
            let jogos = pares
                .iter()
                .flat_map(|&(a, b)| {
                    a.iter().enumerate().filter_map(move |(i, &x)| {
                        let &y = b.get((i + s) % m)?;
                        Some(if primeiro_manda { (x, y) } else { (y, x) })
                    })
                })
                .collect();
            turno.push(jogos);
        }
    }
    turno
}

/// A primeira competicao do calendario, vigente na `temporada`, que `aceita`.
fn competicao(
    world: &World,
    temporada: u16,
    aceita: impl Fn(&CompetitionDef) -> bool,
) -> Result<(CompetitionId, &CompetitionDef), CoreError> {
    world
        .competicoes
        .iter()
        .map(|(id, c)| (id, &c.def))
        .find(|(_, d)| {
            d.vigente(temporada) && world.calendario.competicoes.contains(&d.id) && aceita(d)
        })
        .ok_or(CoreError::InvalidCompetition {
            motivo: "entrada sem competicao de origem no calendario",
        })
}

/// A classificacao de uma fase encerrada na `temporada`, do melhor para o pior;
/// `None` enquanto ela nao termina.
pub(super) fn classificacao_da_fase(
    world: &World,
    seed: u64,
    fase: FaseId,
    temporada: u16,
) -> Result<Option<Vec<ClubId>>, CoreError> {
    let stage = world.fase_def(fase)?;
    let jogos = match stage {
        StageDef::League(l) => l.jogos(),
        StageDef::Groups(g) => g.jogos(),
        StageDef::Knockout(_) | StageDef::Playoff(_) | StageDef::Final(_) => {
            return classificacao_da_chave(world, fase, temporada);
        }
    };
    let Some(liga) = world
        .ligas
        .get(&fase)
        .filter(|l| l.temporada == temporada && l.registro.partidas.len() >= jogos)
    else {
        return Ok(None);
    };
    let tabelas = classificar_fase(world.liga_def(fase)?, liga, seed, fase)?;
    let campanha = |l: &&Linha| Reverse((l.pontos, l.vitorias, l.saldo(), l.gols_pro));
    if matches!(stage, StageDef::Groups(g) if g.classificacao_geral) {
        // a tabela geral: todos por campanha; o empate fica na ordem dos
        // grupos e da posicao (a ordenacao e estavel)
        let mut geral: Vec<&Linha> = tabelas.iter().flatten().collect();
        geral.sort_by_key(campanha);
        return Ok(Some(geral.iter().map(|l| l.clube).collect()));
    }
    let posicoes = tabelas.iter().map(Vec::len).max().unwrap_or(0);
    let mut ordem = Vec::with_capacity(liga.clubes.len());
    for p in 0..posicoes {
        // mesma posicao em grupos diferentes: decide a campanha e, por fim, a
        // ordem dos grupos (a ordenacao e estavel)
        let mut leva: Vec<&Linha> = tabelas.iter().filter_map(|t| t.get(p)).collect();
        leva.sort_by_key(campanha);
        ordem.extend(leva.iter().map(|l| l.clube));
    }
    Ok(Some(ordem))
}

/// Campeao (ou vencedores) e depois os eliminados, da ultima rodada para a
/// primeira, cada leva na ordem de campanha.
fn classificacao_da_chave(
    world: &World,
    fase: FaseId,
    temporada: u16,
) -> Result<Option<Vec<ClubId>>, CoreError> {
    let (_, rodadas) = world.chave_def(fase)?;
    let Some(chave) = world
        .chaves
        .get(&fase)
        .filter(|c| c.temporada == temporada && c.rodadas.len() == rodadas)
    else {
        return Ok(None);
    };
    let Some(ultima) = chave
        .rodadas
        .last()
        .filter(|r| r.iter().all(|c| c.vencedor.is_some()))
    else {
        return Ok(None);
    };
    let vencedores: Vec<ClubId> = ultima.iter().filter_map(|c| c.vencedor).collect();
    let eliminados = chave.rodadas.iter().rev().map(|r| {
        r.iter()
            .flat_map(|c| c.clubes.into_iter().filter(|&x| c.vencedor != Some(x)))
            .collect()
    });
    let mut ordem = Vec::with_capacity(chave.clubes.len());
    for mut leva in std::iter::once(vencedores).chain(eliminados) {
        leva.sort_by_key(|c| chave.clubes.iter().position(|x| x == c));
        ordem.extend(leva);
    }
    Ok(Some(ordem))
}

/// A classificacao final de uma competicao: a da ultima fase e, depois, quem
/// caiu nas anteriores. `None` enquanto alguma fase nao termina.
pub(super) fn classificacao_da_competicao(
    world: &World,
    seed: u64,
    id: CompetitionId,
    temporada: u16,
) -> Result<Option<Vec<ClubId>>, CoreError> {
    // o pack limita a 16 fases
    let fases = world.competicoes.get(id)?.def.fases.len().min(16) as u16;
    let mut vistos = BTreeSet::new();
    let mut ordem = Vec::new();
    for fase in (0..fases).rev() {
        let fase = FaseId {
            competicao: id,
            fase,
        };
        let Some(parcial) = classificacao_da_fase(world, seed, fase, temporada)? else {
            return Ok(None);
        };
        ordem.extend(parcial.into_iter().filter(|&c| vistos.insert(c)));
    }
    Ok(Some(ordem))
}

/// Testes: [`resolver_entrada_com`] montando as origens na hora.
#[cfg(test)]
pub(crate) fn resolver_entrada(
    world: &World,
    seed: u64,
    def: &CompetitionDef,
    entrada: &EntrySource,
    temporada: u16,
) -> Result<Option<Vec<ClubId>>, CoreError> {
    resolver_entrada_com(world, &por_origem(world), seed, def, entrada, temporada)
}

/// Os clubes de uma entrada, em ordem de campanha; `None` enquanto alguma
/// origem nao termina na `temporada`. `ids` são as [`Origens`] já montadas
/// (iguais às de [`por_origem`] do mesmo mundo).
pub(crate) fn resolver_entrada_com(
    world: &World,
    ids: &Origens<'_>,
    seed: u64,
    def: &CompetitionDef,
    entrada: &EntrySource,
    temporada: u16,
) -> Result<Option<Vec<ClubId>>, CoreError> {
    resolver(
        world,
        &world.calendario,
        ids,
        seed,
        def,
        entrada,
        temporada,
        true,
    )
}

/// [`resolver_entrada_com`] com o ranking e os barrados de `calendario`: na virada
/// o ranking e as vagas novas ainda nao estao no mundo.
pub(super) fn resolver_com_calendario(
    world: &World,
    calendario: &Calendario,
    seed: u64,
    def: &CompetitionDef,
    entrada: &EntrySource,
    temporada: u16,
) -> Result<Option<Vec<ClubId>>, CoreError> {
    let ids = por_origem(world);
    resolver(world, calendario, &ids, seed, def, entrada, temporada, true)
}

/// FR-59: selecoes entram na ordem do ranking mundial (a campanha que o
/// sorteio da chave usa); clubes ficam na ordem do pack.
fn por_ranking_de_selecoes(world: &World, clubes: Vec<ClubId>) -> Vec<ClubId> {
    let selecoes = !clubes.is_empty()
        && clubes
            .iter()
            .all(|&c| world.clubes.get(c).is_ok_and(|k| k.selecao.is_some()));
    if !selecoes {
        return clubes;
    }
    crate::ranking_selecoes(world)
        .into_iter()
        .map(|r| r.selecao)
        .filter(|s| clubes.contains(s))
        .collect()
}

/// `exclui`: ainda se pode olhar os clubes de outra competicao. O `pack
/// validate` recusa exclusoes encadeadas, o que limita a recursao a um nivel.
#[expect(
    clippy::too_many_arguments,
    reason = "as origens vêm de fora para não serem remontadas a cada entrada"
)]
fn resolver(
    world: &World,
    calendario: &Calendario,
    ids: &Origens<'_>,
    seed: u64,
    def: &CompetitionDef,
    entrada: &EntrySource,
    temporada: u16,
    exclui: bool,
) -> Result<Option<Vec<ClubId>>, CoreError> {
    let clube = |id: &String| {
        ids.get(id.as_str())
            .copied()
            .ok_or(CoreError::InvalidCompetition {
                motivo: "participante sem clube no mundo",
            })
    };
    // classificados continentais cedem a vaga ao seguinte
    let barrados: BTreeSet<ClubId> = barrados(calendario, def)
        .into_iter()
        .filter_map(|id| ids.get(id).copied())
        .collect();
    let mut clubes: Vec<ClubId> = Vec::new();
    for fonte in entrada.fontes() {
        let vagas = usize::from(fonte.vagas());
        let novos: Vec<ClubId> = match fonte {
            EntrySource::Fixed(_) => {
                let v: Vec<ClubId> = def
                    .participantes
                    .iter()
                    .map(clube)
                    .collect::<Result<_, _>>()?;
                por_ranking_de_selecoes(world, v)
            }
            EntrySource::Participants { from_pos, to_pos } => {
                fatia(&def.participantes, *from_pos, *to_pos)
                    .iter()
                    .map(clube)
                    .collect::<Result<_, _>>()?
            }
            EntrySource::FromOutcome {
                comp_id,
                stage_idx,
                from_rank,
                ..
            } => {
                let (competicao, _) = competicao(world, temporada, |d| &d.id == comp_id)?;
                let fase = FaseId {
                    competicao,
                    fase: u16::from(*stage_idx),
                };
                let Some(ordem) = classificacao_da_fase(world, seed, fase, temporada)? else {
                    return Ok(None);
                };
                ordem
                    .into_iter()
                    .skip(usize::from(*from_rank).saturating_sub(1))
                    // quem ja entrou cede a vaga ao seguinte
                    .filter(|c| !clubes.contains(c) && !barrados.contains(c))
                    .take(vagas)
                    .collect()
            }
            EntrySource::StateQualifiers { state, .. } => {
                let ordem = match competicao(world, temporada, |d| d.estado.as_ref() == Some(state))
                {
                    Ok((id, _)) => match classificacao_da_competicao(world, seed, id, temporada)? {
                        Some(ordem) => ordem,
                        None => return Ok(None),
                    },
                    // FR-51: estadual desligado, a vaga vai aos melhores do estado
                    // no ranking
                    Err(_) => redistribuicao_estadual(world, calendario, state),
                };
                ordem
                    .into_iter()
                    .filter(|c| !clubes.contains(c) && !barrados.contains(c))
                    .take(vagas)
                    .collect()
            }
            EntrySource::CbfRanking {
                from_rank,
                exclude_comp,
                ..
            } => {
                let mut fora = barrados.clone();
                if let Some(excluida) = exclude_comp {
                    if !exclui {
                        return invalida("exclusao encadeada no ranking");
                    }
                    let (_, outra) = competicao(world, temporada, |d| &d.id == excluida)?;
                    for stage in &outra.fases {
                        // so quem entra de fora (as fases internas repetem
                        // clubes), na mesma lista para o ranking saltar quem a
                        // fase ja tomou
                        let de_fora = stage
                            .entrada()
                            .fontes()
                            .iter()
                            .filter(|f| {
                                !matches!(f, EntrySource::FromOutcome { comp_id, .. }
                                    if comp_id == excluida)
                            })
                            .cloned()
                            .collect();
                        let de_fora = EntrySource::Combined(de_fora);
                        let Some(v) = resolver(
                            world, calendario, ids, seed, outra, &de_fora, temporada, false,
                        )?
                        else {
                            return Ok(None);
                        };
                        fora.extend(v);
                    }
                }
                calendario
                    .ranking_cbf
                    .iter()
                    .skip(usize::from(*from_rank).saturating_sub(1))
                    .map(clube)
                    .filter(|c| {
                        c.as_ref()
                            .map_or(true, |c| !fora.contains(c) && !clubes.contains(c))
                    })
                    .take(vagas)
                    .collect::<Result<_, _>>()?
            }
            EntrySource::ContinentalQualifiers { from_pos, to_pos } => {
                fatia(&calendario.conmebol, *from_pos, *to_pos)
                    .iter()
                    .map(clube)
                    .collect::<Result<_, _>>()?
            }
            EntrySource::ForeignDraw {
                confederacao,
                from_rank,
                ..
            } => classificacao_estrangeira(world, seed, *confederacao, temporada)?
                .into_iter()
                .skip(usize::from(*from_rank).saturating_sub(1))
                .take(vagas)
                .collect(),
            EntrySource::ConfederationQualifiers {
                confederacao,
                from_pos,
                to_pos,
                from_rank,
                ..
            } => {
                // um clube que saiu do mundo nao ocupa a vaga
                let mut novos: Vec<ClubId> = super::continental::classificados_por_coeficiente(
                    world,
                    calendario,
                    ids,
                    *confederacao,
                    (*from_pos, *to_pos),
                    temporada,
                )
                .into_iter()
                .filter_map(|id| ids.get(id).copied())
                .filter(|c| !clubes.contains(c))
                .take(vagas)
                .collect();
                let gerados = classificacao_estrangeira(world, seed, *confederacao, temporada)?;
                let falta = vagas.saturating_sub(novos.len());
                novos.extend(
                    gerados
                        .into_iter()
                        .skip(usize::from(*from_rank).saturating_sub(1))
                        .filter(|c| !clubes.contains(c) && !novos.contains(c))
                        .take(falta)
                        .collect::<Vec<_>>(),
                );
                novos
            }
            EntrySource::Combined(_) => return invalida("entrada combinada aninhada"),
        };
        if novos.len() != vagas {
            return invalida("a origem nao tem clubes para todas as vagas");
        }
        clubes.extend(novos);
    }
    Ok(Some(clubes))
}

/// FR-51: sem o estadual no calendario, os clubes do estado na ordem do
/// ranking; os de fora dele depois, por ID.
fn redistribuicao_estadual(world: &World, calendario: &Calendario, uf: &str) -> Vec<ClubId> {
    let ids = por_origem(world);
    let do_estado = |c: &ClubId| {
        world
            .clubes
            .get(*c)
            .is_ok_and(|k| k.estado.as_deref() == Some(uf))
    };
    let mut ordem: Vec<ClubId> = calendario
        .ranking_cbf
        .iter()
        .filter_map(|id| ids.get(id.as_str()).copied())
        .filter(do_estado)
        .collect();
    let resto: Vec<ClubId> = world
        .clubes
        .iter()
        .map(|(id, _)| id)
        .filter(|c| do_estado(c) && !ordem.contains(c) && !world.clubes_estrangeiros.contains(c))
        .collect();
    ordem.extend(resto);
    ordem
}

/// A campanha que `clubes` trazem das fases de origem; vazia se a fase zera os
/// pontos.
pub(crate) fn herdar_campanha(
    world: &World,
    fase: FaseId,
    temporada: u16,
    clubes: &[ClubId],
) -> Result<Vec<Linha>, CoreError> {
    let def = world.liga_def(fase)?;
    if def.zera_pontos {
        return Ok(Vec::new());
    }
    let propria = &world.competicoes.get(fase.competicao)?.def.id;
    let mut fases = BTreeSet::new();
    for fonte in def.entrada.fontes() {
        let EntrySource::FromOutcome {
            comp_id, stage_idx, ..
        } = fonte
        else {
            return invalida("so se herdam pontos de uma fase anterior");
        };
        if comp_id != propria {
            return invalida("so se herdam pontos da mesma competicao");
        }
        fases.insert(u16::from(*stage_idx));
    }
    // em ordem de fase: quem jogou mais de uma leva a campanha da mais adiante,
    // qualquer que seja a ordem das fontes
    let mut herdado = BTreeMap::new();
    for origem in fases {
        let origem = FaseId {
            fase: origem,
            ..fase
        };
        let liga = world
            .ligas
            .get(&origem)
            .filter(|l| l.temporada == temporada)
            .ok_or(CoreError::InvalidCompetition {
                motivo: "fase de origem sem classificacao na temporada",
            })?;
        let todos: BTreeSet<ClubId> = liga.clubes.iter().copied().collect();
        let linhas = campanha(
            world.liga_def(origem)?,
            &todos,
            &liga.registro.partidas,
            &liga.herdado,
        );
        herdado.extend(linhas.into_iter().filter(|(c, _)| clubes.contains(c)));
    }
    if herdado.len() != clubes.len() {
        return invalida("clube sem campanha na fase de origem");
    }
    Ok(herdado.into_values().collect())
}

#[cfg(test)]
mod tests;
