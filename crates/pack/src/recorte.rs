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

/// A continental `def` (primeira fase das [`EntrySource::ConfederationQualifiers`])
/// so com as `vagas` que as ligas ativas enchem: comeca na primeira fase que
/// recebe ate `vagas` clubes da anterior (32 -> 16 -> 8 -> 4 -> 2), com elas vindas
/// das ligas. Devolve quantas fases sairam e a definicao nova; `None` quando
/// nem a final enche ou o formato nao e o de `copa_continental` do
/// `data-builder` (cada fase recebe os primeiros da anterior).
fn encolher(def: &CompetitionDef, vagas: usize) -> Option<(u8, CompetitionDef)> {
    let EntrySource::ConfederationQualifiers {
        confederacao,
        from_pos,
        to_pos,
        from_rank,
        ..
    } = *def.fases.first()?.entrada()
    else {
        return None;
    };
    let (k, n) = def.fases.iter().enumerate().skip(1).find_map(|(k, f)| {
        let EntrySource::FromOutcome {
            comp_id,
            stage_idx,
            from_rank: 1,
            to_rank,
        } = f.entrada()
        else {
            return None;
        };
        (*comp_id == def.id && usize::from(*stage_idx) + 1 == k && usize::from(*to_rank) <= vagas)
            .then_some((k, *to_rank))
    })?;
    let k = u8::try_from(k).ok()?;
    let mut nova = def.clone();
    nova.fases.drain(..usize::from(k));
    *nova.fases.first_mut()?.entrada_mut() = EntrySource::ConfederationQualifiers {
        confederacao,
        from_pos,
        to_pos,
        from_rank,
        count: n,
    };
    for f in &mut nova.fases {
        deslocar(f.entrada_mut(), &def.id, k);
    }
    Some((k, nova))
}

/// As fases de `comp_id` que `e` cita voltam `k` posicoes: as `k` primeiras
/// sairam em [`encolher`].
fn deslocar(e: &mut EntrySource, comp_id: &str, k: u8) {
    match e {
        EntrySource::FromOutcome {
            comp_id: c,
            stage_idx,
            ..
        } if c == comp_id => *stage_idx = stage_idx.saturating_sub(k),
        EntrySource::Combined(fontes) => {
            for f in fontes {
                deslocar(f, comp_id, k);
            }
        }
        _ => {}
    }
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

    // frente SD: o clube so das continentais fica com o pais inativo, como
    // os gerados, e sai com as continentais desligadas
    let fora: BTreeSet<String> = pack
        .clubes
        .iter()
        .filter(|(_, c)| {
            if c.so_continental {
                desligado(GrupoCompeticao::Continentais)
            } else {
                !ativo(c.pais)
            }
        })
        .map(|(_, c)| c.id.clone())
        .collect();
    let de_liga = || pack.clubes.iter().filter(|(_, c)| !c.so_continental);
    if de_liga().next().is_some() && de_liga().all(|(_, c)| fora.contains(&c.id)) {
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
    // gera clubes a confederacao com uma selecao de `clubes` > 0 (a geracao
    // so de atletas, do pack importado, nao conta) ou com clube real so das
    // continentais (frente SD)
    let gera = |conf: Confederation| {
        pack.selecoes.iter().any(|(_, s)| {
            s.geracao
                .as_ref()
                .is_some_and(|g| g.confederacao == conf && g.clubes > 0)
        }) || pack.clubes.iter().any(|(_, c)| {
            c.so_continental
                && !fora.contains(&c.id)
                && conf_do_clube.get(c.id.as_str()) == Some(&conf)
        })
    };
    // (id, vagas que as ligas ativas enchem) de cada continental sem as
    // vagas todas
    let sem_vagas: Vec<(String, Confederation, usize, u16)> = pack
        .competicoes
        .values()
        .filter(|d| !saem.contains(d.serie_id()))
        .filter_map(|d| {
            d.fases
                .iter()
                .flat_map(|f| f.entrada().fontes())
                .find_map(|f| {
                    let EntrySource::ConfederationQualifiers {
                        confederacao,
                        from_pos,
                        to_pos,
                        count,
                        ..
                    } = f
                    else {
                        return None;
                    };
                    if gera(*confederacao) {
                        return None;
                    }
                    let ligas = pack
                        .competicoes
                        .values()
                        .filter(|d| !saem.contains(d.serie_id()));
                    let vagas = vagas_das_ligas(
                        ligas,
                        &pack.calendario,
                        |c| conf_do_clube.get(c).copied(),
                        *confederacao,
                        (*from_pos, *to_pos),
                    );
                    (vagas < usize::from(*count))
                        .then(|| (d.id.clone(), *confederacao, vagas, *count))
                })
        })
        .collect();
    // frente LB: a confederacao com selecao que gera atletas (o pack
    // importado so com o Brasil ativo) passa a gerar os clubes que faltam, em
    // vez de encolher a copa: a Libertadores fica com 8 grupos de 4
    let sem_vagas = gerar_os_que_faltam(&mut pack, sem_vagas, &ativo);
    // a que da para encolher fica, do tamanho que as ligas enchem (so o
    // Brasil ativo no pack completo: a Libertadores de 16 vira de 4); a que
    // nem a final enche sai
    for (id, vagas) in sem_vagas {
        let Some((k, nova)) = pack.competicoes.get(&id).and_then(|d| encolher(d, vagas)) else {
            if let Some(d) = pack.competicoes.get(&id) {
                saem.insert(d.serie_id().to_owned());
            }
            continue;
        };
        for d in pack.competicoes.values_mut() {
            for f in &mut d.fases {
                deslocar(f.entrada_mut(), &id, k);
            }
            if let Some(r) = &mut d.renovacao {
                deslocar(r, &id, k);
            }
        }
        pack.competicoes.insert(id, nova);
    }
    fechar(&pack, &mut saem);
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

/// Frente LB: as continentais da Conmebol de `sem_vagas` com alguma vaga das
/// ligas ativas, se a confederacao tem selecao com geracao, ganham os clubes
/// gerados que faltam, como o `brasfoot --countries` faz no pack (a
/// Libertadores e a Sul-Americana tem sempre 8 grupos de 4; as das outras
/// confederacoes seguem encolhendo): cada copa tira os gerados de uma faixa propria
/// (`from_rank`, na ordem do calendario), e as selecoes da confederacao fora
/// dos `ativo`s (todas, se nenhuma) geram, da mais forte para a mais fraca em
/// rodizio, o pior caso que o core pede (`from_rank - 1 + count`). Devolve as
/// que sobram, sem selecao que gere, para encolher.
fn gerar_os_que_faltam(
    pack: &mut Pack,
    sem_vagas: Vec<(String, Confederation, usize, u16)>,
    ativo: &impl Fn(NationId) -> bool,
) -> Vec<(String, usize)> {
    let geram = |pack: &Pack, conf: Confederation| -> Vec<NationId> {
        let mut todas: Vec<(NationId, bool, u8)> = pack
            .selecoes
            .iter()
            .filter_map(|(n, s)| {
                let g = s.geracao.as_ref().filter(|g| g.confederacao == conf)?;
                Some((n, ativo(n), g.forca))
            })
            .collect();
        if todas.iter().any(|&(_, a, _)| !a) {
            todas.retain(|&(_, a, _)| !a);
        }
        todas.sort_by_key(|&(n, _, forca)| (std::cmp::Reverse(forca), n));
        todas.into_iter().map(|(n, ..)| n).collect()
    };
    let ordem = |id: &str| pack.calendario.competicoes.iter().position(|c| c == id);
    let mut sem_vagas = sem_vagas;
    sem_vagas.sort_by_key(|(id, ..)| (ordem(id), id.clone()));
    let mut sobram = Vec::new();
    // confederacao -> (gerados ja distribuidos, pior caso pedido)
    let mut demanda: BTreeMap<Confederation, (u16, u16)> = BTreeMap::new();
    for (id, conf, vagas, count) in sem_vagas {
        if conf != Confederation::Conmebol || vagas == 0 || geram(pack, conf).is_empty() {
            sobram.push((id, vagas));
            continue;
        }
        let falta = count.saturating_sub(u16::try_from(vagas).unwrap_or(count));
        let (ja, pior) = demanda.entry(conf).or_default();
        let from = *ja + 1;
        if let Some(EntrySource::ConfederationQualifiers { from_rank, .. }) = pack
            .competicoes
            .get_mut(&id)
            .and_then(|d| d.fases.first_mut())
            .map(|f| f.entrada_mut())
        {
            *from_rank = from;
        }
        *ja += falta;
        *pior = (*pior).max(from - 1 + count);
    }
    for (conf, (_, pior)) in demanda {
        let nacoes = geram(pack, conf);
        for k in 0..usize::from(pior) {
            let Some(&n) = nacoes.get(k % nacoes.len().max(1)) else {
                break;
            };
            if let Ok(s) = pack.selecoes.get_mut(n)
                && let Some(g) = &mut s.geracao
            {
                g.clubes += 1;
            }
        }
    }
    sobram
}

/// Tira os clubes `fora`, com elencos e tecnicos, e numera o resto de novo na
/// mesma ordem: os IDs continuam densos e na ordem do `id` textual.
fn renumerar(mut pack: Pack, fora: &BTreeSet<String>) -> Result<Pack, PackError> {
    // so as chaves importam: o conjunto da a ordem dos novos IDs
    let mut jogadores_novos = BTreeSet::new();
    let mut tecnicos_novos = BTreeSet::new();
    let mut clubes_novos = BTreeMap::new();
    for (id, c) in pack.clubes.iter().filter(|(_, c)| !fora.contains(&c.id)) {
        clubes_novos.insert(id, ClubId(u32::try_from(clubes_novos.len()).unwrap_or(0)));
        tecnicos_novos.insert(c.tecnico);
        for &j in c.profissionais.iter().chain(&c.juniores) {
            jogadores_novos.insert(j);
        }
    }
    let jogadores: BTreeMap<PlayerId, PlayerId> = jogadores_novos
        .into_iter()
        .zip((0..).map(PlayerId))
        .collect();
    let tecnicos: BTreeMap<CoachId, CoachId> =
        tecnicos_novos.into_iter().zip((0..).map(CoachId)).collect();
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

#[cfg(test)]
mod tests {
    use uaifoot_rules::{DrawConstraint, EliminationDef, HomeRule, LegMode, StageDef};

    use super::*;

    fn de(stage_idx: u8, to_rank: u16) -> EntrySource {
        EntrySource::FromOutcome {
            comp_id: "libertadores".into(),
            stage_idx,
            from_rank: 1,
            to_rank,
        }
    }

    fn chave(entrada: EntrySource) -> EliminationDef {
        EliminationDef {
            entrada,
            jogos: LegMode::TwoLegs,
            mando: HomeRule::BetterSeed,
            sorteio: DrawConstraint::Open,
            datas: Vec::new(),
        }
    }

    /// Quartas (8 das ligas), semifinal e final, como a `copa_continental`.
    fn libertadores() -> CompetitionDef {
        CompetitionDef {
            id: "libertadores".into(),
            nome: "Copa Libertadores".into(),
            regras: "padrao".into(),
            participantes: Vec::new(),
            estado: None,
            serie: None,
            renovacao: None,
            valid_from: 2026,
            valid_until: None,
            var_disponivel: false,
            var_padrao_ativo: false,
            impedimento_semiautomatico: false,
            var_revisa_escanteio: false,
            window: None,
            world_cup_pause: false,
            exclude_continental: false,
            virada: None,
            divisao: None,
            fases: vec![
                StageDef::Playoff(chave(EntrySource::ConfederationQualifiers {
                    confederacao: Confederation::Conmebol,
                    from_pos: 1,
                    to_pos: 4,
                    from_rank: 1,
                    count: 8,
                })),
                StageDef::Playoff(chave(de(0, 4))),
                StageDef::Final(chave(de(1, 2))),
            ],
        }
    }

    /// So o Brasil ativo (4 vagas): a copa comeca na semifinal, com os 4
    /// vindos das ligas, e a final e quem cita a fase de fora passam a
    /// apontar para a fase nova. Com 1 vaga nem a final enche.
    #[test]
    fn continental_sem_vagas_encolhe() -> Result<(), &'static str> {
        let (k, nova) = encolher(&libertadores(), 5).ok_or("nao encolheu")?;
        assert_eq!(k, 1);
        assert_eq!(nova.fases.len(), 2);
        assert!(matches!(
            nova.fases[0].entrada(),
            EntrySource::ConfederationQualifiers { count: 4, .. }
        ));
        assert_eq!(nova.fases[1].entrada(), &de(0, 2));
        let mut recopa = EntrySource::Combined(vec![de(2, 1)]);
        deslocar(&mut recopa, "libertadores", k);
        assert_eq!(recopa, EntrySource::Combined(vec![de(1, 1)]));
        assert!(encolher(&libertadores(), 1).is_none());
        Ok(())
    }
}
