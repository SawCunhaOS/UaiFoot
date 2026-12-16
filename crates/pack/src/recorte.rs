//! Story 18.1 e FR-51: o recorte do pack escolhido no Novo jogo. Os clubes dos
//! paises inativos nao entram no mundo (nem os jogadores e tecnicos deles), e
//! as competicoes desligadas, sem clubes ou que dependem de uma que saiu
//! tambem nao. As selecoes de todos os paises continuam.

use std::collections::{BTreeMap, BTreeSet};

use uaifoot_core::{Arena, ClubId, CoachId, GrupoCompeticao, NationId, PlayerId, Recorte};
use uaifoot_rules::{Calendario, CompetitionDef, Confederation, EntrySource};

use crate::{Pack, PackError};

/// O grupo de FR-51 de uma competicao; `None` = nacional, que nao se desliga.
/// `eh_selecao` diz se um participante e uma selecao.
pub fn grupo_da_competicao(
    def: &CompetitionDef,
    eh_selecao: impl Fn(&str) -> bool,
) -> Option<GrupoCompeticao> {
    if def.continental() {
        Some(GrupoCompeticao::Continentais)
    } else if !def.participantes.is_empty() && def.participantes.iter().all(|p| eh_selecao(p)) {
        Some(GrupoCompeticao::Selecoes)
    } else if def.exclude_continental {
        Some(GrupoCompeticao::CopasRegionais)
    } else if def.estado.is_some() {
        Some(GrupoCompeticao::Estaduais)
    } else {
        None
    }
}

/// As competicoes de que `def` depende: as de `FromOutcome` e a excluida do
/// ranking, nas fases e na renovacao (`id`s ou `id`s logicos).
fn dependencias(def: &CompetitionDef) -> impl Iterator<Item = &str> {
    def.fases
        .iter()
        .map(|f| f.entrada())
        .chain(def.renovacao.as_ref())
        .flat_map(EntrySource::fontes)
        .filter_map(|f| match f {
            EntrySource::FromOutcome { comp_id, .. } => Some(comp_id.as_str()),
            EntrySource::CbfRanking {
                exclude_comp: Some(id),
                ..
            } => Some(id.as_str()),
            _ => None,
        })
}

/// Story 20.1 (frente M2): as vagas que as ligas de elite (`divisao` 1,
/// agendadas, fora da liga da regra Conmebol, uma por serie) da
/// `confederacao` dao nas posicoes `de..=ate`. A liga e da confederacao do
/// primeiro participante, como no core (`ligas_continentais`);
/// `confederacao_do_clube` a da pelo `id` textual do clube.
pub(crate) fn vagas_das_ligas<'a>(
    competicoes: impl Iterator<Item = &'a CompetitionDef>,
    calendario: &Calendario,
    confederacao_do_clube: impl Fn(&str) -> Option<Confederation>,
    confederacao: Confederation,
    (de, ate): (u16, u16),
) -> usize {
    let regra = calendario.continental.as_ref().map(|r| r.liga.as_str());
    let de = usize::from(de.max(1));
    let posicoes = usize::from(ate).saturating_sub(de) + 1;
    let mut series = BTreeSet::new();
    competicoes
        .filter(|d| {
            d.divisao == Some(1) && !d.continental() && calendario.competicoes.contains(&d.id)
        })
        .filter(|d| regra.is_none_or(|r| r != d.id && r != d.serie_id()))
        .filter(|d| {
            d.participantes
                .first()
                .and_then(|c| confederacao_do_clube(c))
                == Some(confederacao)
        })
        .filter(|d| series.insert(d.serie_id()))
        .map(|d| d.participantes.len().saturating_sub(de - 1).min(posicoes))
        .sum()
}

/// Acrescenta a `saem` as series que dependem de uma que saiu, ate parar.
fn fechar(pack: &Pack, saem: &mut BTreeSet<String>) {
    loop {
        let sai = |id: &str| {
            saem.contains(id)
                || pack
                    .competicoes
                    .get(id)
                    .is_some_and(|d| saem.contains(d.serie_id()))
        };
        let novas: Vec<String> = pack
            .competicoes
            .values()
            .filter(|d| !saem.contains(d.serie_id()) && dependencias(d).any(sai))
            .map(|d| d.serie_id().to_owned())
            .collect();
        if novas.is_empty() {
            return;
        }
        saem.extend(novas);
    }
}

/// Aplica o `recorte` ao pack. Recorte vazio devolve o pack intacto.
pub(crate) fn recortar(mut pack: Pack, recorte: &Recorte) -> Result<Pack, PackError> {
    if recorte.paises_ativos.is_empty() && recorte.grupos_desligados.is_empty() {
        return Ok(pack);
    }
    let recusa = |motivo: &str| PackError::InvalidRecord {
        caminho: "novo jogo".to_owned(),
        registro: "paises_ativos".to_owned(),
        motivo: motivo.to_owned(),
    };
    for &n in &recorte.paises_ativos {
        pack.selecoes
            .get(n)
            .map_err(|_| recusa("pais ativo fora do pack"))?;
    }
    let ativo =
        |n: NationId| recorte.paises_ativos.is_empty() || recorte.paises_ativos.contains(&n);
    let desligado = |g: GrupoCompeticao| recorte.grupos_desligados.contains(&g);

    let fora: BTreeSet<String> = pack
        .clubes
        .iter()
        .filter(|(_, c)| !ativo(c.pais))
        .map(|(_, c)| c.id.clone())
        .collect();
    if fora.len() == pack.clubes.len() && !pack.clubes.is_empty() {
        return Err(recusa("nenhum clube nos paises ativos"));
    }
    let selecoes: BTreeSet<&str> = pack.selecoes.iter().map(|(_, s)| s.id.as_str()).collect();

    // a serie inteira sai junto: os formatos de outros anos dependem do mesmo
    let mut saem: BTreeSet<String> = pack
        .competicoes
        .values()
        .filter(|d| {
            grupo_da_competicao(d, |p| selecoes.contains(p)).is_some_and(desligado)
                || d.participantes.iter().any(|p| fora.contains(p))
        })
        .map(|d| d.serie_id().to_owned())
        .collect();
    fechar(&pack, &mut saem);
    // sem a liga ou as copas que apuram as vagas, as continentais nao tem
    // classificados: saem as que os recebem
    let continental_viva = !desligado(GrupoCompeticao::Continentais)
        && pack.calendario.continental.as_ref().is_some_and(|r| {
            let fica = |id: &str| {
                pack.competicoes
                    .values()
                    .any(|d| (d.id == id || d.serie_id() == id) && !saem.contains(d.serie_id()))
            };
            fica(&r.liga) && r.copas.iter().all(|c| fica(&c.comp_id))
        });
    if !continental_viva {
        saem.extend(
            pack.competicoes
                .values()
                .filter(|d| {
                    d.fases
                        .iter()
                        .map(|f| f.entrada())
                        .chain(d.renovacao.as_ref())
                        .flat_map(EntrySource::fontes)
                        .any(|f| matches!(f, EntrySource::ContinentalQualifiers { .. }))
                })
                .map(|d| d.serie_id().to_owned()),
        );
        fechar(&pack, &mut saem);
    }
    // Story 20.1 (frente M2): sem clubes gerados da confederacao, a
    // continental cujas vagas as ligas ativas nao enchem sai (o pack
    // importado so tem as ligas)
    let conf_do_clube: BTreeMap<&str, Confederation> = pack
        .clubes
        .iter()
        .filter(|(_, c)| !fora.contains(&c.id))
        .filter_map(|(_, c)| {
            let s = pack.selecoes.get(c.pais).ok()?;
            let conf = s
                .geracao
                .as_ref()
                .map(|g| g.confederacao)
                .or(s.confederacao)?;
            Some((c.id.as_str(), conf))
        })
        .collect();
    let gera = |conf: Confederation| {
        pack.selecoes
            .iter()
            .any(|(_, s)| s.geracao.as_ref().is_some_and(|g| g.confederacao == conf))
    };
    let sem_vagas: Vec<String> = pack
        .competicoes
        .values()
        .filter(|d| !saem.contains(d.serie_id()))
        .filter(|d| {
            d.fases.iter().flat_map(|f| f.entrada().fontes()).any(|f| {
                let EntrySource::ConfederationQualifiers {
                    confederacao,
                    from_pos,
                    to_pos,
                    count,
                    ..
                } = f
                else {
                    return false;
                };
                let ligas = pack
                    .competicoes
                    .values()
                    .filter(|d| !saem.contains(d.serie_id()));
                !gera(*confederacao)
                    && vagas_das_ligas(
                        ligas,
                        &pack.calendario,
                        |c| conf_do_clube.get(c).copied(),
                        *confederacao,
                        (*from_pos, *to_pos),
                    ) < usize::from(*count)
            })
        })
        .map(|d| d.serie_id().to_owned())
        .collect();
    if !sem_vagas.is_empty() {
        saem.extend(sem_vagas);
        fechar(&pack, &mut saem);
    }
    pack.competicoes.retain(|_, d| !saem.contains(d.serie_id()));
    let ficam = |id: &str| {
        pack.competicoes
            .values()
            .any(|d| d.id == id || d.serie_id() == id)
    };

    let mut cal = std::mem::take(&mut pack.calendario);
    cal.competicoes
        .retain(|id| pack.competicoes.contains_key(id));
    cal.ranking_cbf.retain(|c| !fora.contains(c));
    cal.conmebol.retain(|c| !fora.contains(c));
    if cal
        .cbf
        .as_ref()
        .is_some_and(|s| !ficam(&s.copa) || s.ligas.values().any(|l| !ficam(&l.comp_id)))
    {
        cal.cbf = None;
    }
    if let Some(s) = &mut cal.cbf {
        s.pontos.retain(|c, _| !fora.contains(c));
    }
    if cal
        .continental
        .as_ref()
        .is_some_and(|r| !ficam(&r.liga) || r.copas.iter().any(|c| !ficam(&c.comp_id)))
    {
        cal.continental = None;
    }
    if desligado(GrupoCompeticao::Continentais) {
        cal.continental = None;
        cal.conmebol.clear();
        cal.continental_reserve.clear();
        // sem continentais, os clubes gerados para elas sobram
        for (_, s) in pack.selecoes.iter_mut() {
            if let Some(g) = &mut s.geracao {
                g.clubes = 0;
            }
        }
    }
    if desligado(GrupoCompeticao::Selecoes) {
        cal.fifa_windows.clear();
        cal.world_cup_windows.clear();
    }
    pack.calendario = cal;

    if fora.is_empty() {
        return Ok(pack);
    }
    renumerar(pack, &fora)
}

/// Tira os clubes `fora`, com elencos e tecnicos, e numera o resto de novo na
/// mesma ordem: os IDs continuam densos e na ordem do `id` textual.
fn renumerar(mut pack: Pack, fora: &BTreeSet<String>) -> Result<Pack, PackError> {
    let mut jogadores_novos = BTreeMap::new();
    let mut tecnicos_novos = BTreeMap::new();
    let mut clubes_novos = BTreeMap::new();
    for (id, c) in pack.clubes.iter().filter(|(_, c)| !fora.contains(&c.id)) {
        clubes_novos.insert(id, ClubId(u32::try_from(clubes_novos.len()).unwrap_or(0)));
        tecnicos_novos.insert(c.tecnico, ());
        for &j in c.profissionais.iter().chain(&c.juniores) {
            jogadores_novos.insert(j, ());
        }
    }
    let jogadores: BTreeMap<PlayerId, PlayerId> = jogadores_novos
        .into_keys()
        .zip((0..).map(PlayerId))
        .collect();
    let tecnicos: BTreeMap<CoachId, CoachId> =
        tecnicos_novos.into_keys().zip((0..).map(CoachId)).collect();
    let falta = |motivo: &str| PackError::InvalidRecord {
        caminho: "novo jogo".to_owned(),
        registro: "paises_ativos".to_owned(),
        motivo: motivo.to_owned(),
    };
    let insert = |e: uaifoot_core::CoreError| falta(&e.to_string());

    let mut clubes = Arena::new();
    for (velho, mut c) in std::mem::take(&mut pack.clubes).into_iter() {
        let Some(&novo) = clubes_novos.get(&velho) else {
            continue;
        };
        c.tecnico = *tecnicos.get(&c.tecnico).ok_or_else(|| falta("tecnico"))?;
        for j in c.profissionais.iter_mut().chain(c.juniores.iter_mut()) {
            *j = *jogadores.get(j).ok_or_else(|| falta("jogador"))?;
        }
        c.rivais.retain(|r| !fora.contains(r));
        clubes.insert(novo, c).map_err(insert)?;
    }
    let mut arena_jogadores = Arena::new();
    for (velho, j) in std::mem::take(&mut pack.jogadores).into_iter() {
        if let Some(&novo) = jogadores.get(&velho) {
            arena_jogadores.insert(novo, j).map_err(insert)?;
        }
    }
    let mut arena_tecnicos = Arena::new();
    for (velho, t) in std::mem::take(&mut pack.tecnicos).into_iter() {
        if let Some(&novo) = tecnicos.get(&velho) {
            arena_tecnicos.insert(novo, t).map_err(insert)?;
        }
    }
    pack.amistosos = std::mem::take(&mut pack.amistosos)
        .into_iter()
        .filter_map(|mut a| {
            a.mandante = *clubes_novos.get(&a.mandante)?;
            a.visitante = *clubes_novos.get(&a.visitante)?;
            Some(a)
        })
        .collect();
    pack.clubes = clubes;
    pack.jogadores = arena_jogadores;
    pack.tecnicos = arena_tecnicos;
    Ok(pack)
}
