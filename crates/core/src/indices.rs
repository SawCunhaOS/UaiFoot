//! Perf item F: dados derivados que várias funções recalculavam varrendo o
//! mundo inteiro, chamadas uma vez por clube (pack full: 8.622 clubes, 1.389
//! competições). Montados uma vez por etapa do dia e lidos pelos sistemas.
//!
//! Por que por etapa, e só durante a leitura: o índice é montado em
//! [`crate::run_stages`] logo antes de os sistemas da etapa lerem o `&World` e
//! apagado logo depois, antes de aplicar os comandos. Enquanto existe, ninguém
//! consegue mudar o mundo (todos só têm `&World`), então ele nunca fica velho:
//! não há ponto de invalidação para esquecer em `apply`, na virada ou na carga
//! do save. Fora dessa janela (telas, `apply`, testes) as funções voltam à
//! varredura de antes. O custo é uma passada linear pelo mundo por etapa, em
//! vez de uma varredura por clube.

use std::collections::BTreeSet;

use crate::{ClubId, CoachId, Competition, CompetitionId, Controle, EmployerKind, NationId, World};

/// Os índices de um instante do mundo. Ver o módulo.
#[derive(Debug, Default)]
pub struct IndicesDoMundo {
    tecnico_do_usuario: Option<CoachId>,
    clube_do_usuario: Option<ClubId>,
    /// As competições vigentes na temporada e, de cada uma, o índice de um
    /// participante (`id` de origem, como em `CompetitionDef::participantes`),
    /// em ordem de `(participante, competição)` e sem par repetido. Fase 4,
    /// item 6: guardar o índice, e não a `String`, evita clonar cada
    /// participante a cada etapa; a busca compara pelo texto no próprio mundo.
    vigentes: Vec<(CompetitionId, u32)>,
    /// Item L: os clubes do mundo "visto" (ver [`roda_hoje`]).
    vistos: BTreeSet<ClubId>,
}

impl IndicesDoMundo {
    /// Monta os índices varrendo o mundo uma vez.
    pub fn de(world: &World) -> Self {
        let tecnico_do_usuario = tecnico_por_varredura(world);
        let clube_do_usuario = tecnico_do_usuario.and_then(|t| clube_por_varredura(world, t));
        let mut pares: Vec<(&str, CompetitionId, u32)> = world
            .competicoes
            .iter()
            .filter(|(_, c)| vigente(world, c))
            .flat_map(|(id, c)| {
                (0..)
                    .zip(&c.def.participantes)
                    .map(move |(i, p)| (p.as_str(), id, i))
            })
            .collect();
        // o mesmo participante, nas competições em ordem de id; repetido na
        // mesma competição conta uma vez só
        pares.sort_unstable();
        pares.dedup_by_key(|&mut (p, id, _)| (p, id));
        let vigentes = pares.into_iter().map(|(_, id, i)| (id, i)).collect();
        let vistos = vistos_por_varredura(world, tecnico_do_usuario);
        Self {
            tecnico_do_usuario,
            clube_do_usuario,
            vigentes,
            vistos,
        }
    }
}

/// O índice guardado no [`World`]: vazio fora da leitura de uma etapa. Fica
/// fora do save (`#[serde(skip)]`, logo fora do `content_hash`), a cópia sai
/// vazia (um clone mudado depois não herda índice velho) e a igualdade o
/// ignora (dois mundos iguais seguem iguais com ou sem índice).
#[derive(Debug, Default)]
pub struct CacheDeIndices(Option<IndicesDoMundo>);

impl CacheDeIndices {
    /// Os índices, se o mundo está na leitura de uma etapa.
    pub fn get(&self) -> Option<&IndicesDoMundo> {
        self.0.as_ref()
    }
}

impl Clone for CacheDeIndices {
    fn clone(&self) -> Self {
        Self(None)
    }
}

impl PartialEq for CacheDeIndices {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for CacheDeIndices {}

/// Monta o índice antes da leitura de uma etapa ([`crate::run_stages`]).
pub(crate) fn montar(world: &mut World) {
    world.indices = CacheDeIndices(Some(IndicesDoMundo::de(world)));
}

/// Apaga o índice depois da leitura, antes de qualquer mudança no mundo.
pub(crate) fn apagar(world: &mut World) {
    world.indices = CacheDeIndices(None);
}

/// Testes: monta o índice com o mundo todo visto (o fixture não tem técnico
/// do usuário, e sem ele ninguém é visto). O índice fica até a próxima
/// etapa; o teste que muda clubes, ligas ou competições monta de novo.
#[cfg(test)]
pub(crate) fn ver_todos(world: &mut World) {
    let mut i = IndicesDoMundo::de(world);
    i.vistos = world.clubes.iter().map(|(id, _)| id).collect();
    world.indices = CacheDeIndices(Some(i));
}

/// O técnico do usuário: do índice, ou varrendo os técnicos.
pub(crate) fn tecnico_do_usuario(world: &World) -> Option<CoachId> {
    match world.indices.get() {
        Some(i) => i.tecnico_do_usuario,
        None => tecnico_por_varredura(world),
    }
}

/// O clube do contrato ativo do técnico do usuário: do índice, ou varrendo
/// os contratos.
pub(crate) fn clube_do_usuario(world: &World) -> Option<ClubId> {
    match world.indices.get() {
        Some(i) => i.clube_do_usuario,
        None => clube_por_varredura(world, tecnico_por_varredura(world)?),
    }
}

/// Chama `f` em cada competição vigente que lista `origem`, em ordem de id:
/// pelo índice, ou varrendo todas as competições.
pub(crate) fn para_cada_vigente(
    world: &World,
    origem: &str,
    mut f: impl FnMut(CompetitionId, &Competition),
) {
    match world.indices.get() {
        Some(i) => {
            // o participante de um par, lido no mundo (vazio se sumiu)
            let nome = |&(id, p): &(CompetitionId, u32)| {
                world.competicoes.get(id).ok().and_then(|c| {
                    let p = usize::try_from(p).ok()?;
                    c.def.participantes.get(p).map(String::as_str)
                })
            };
            let inicio = i
                .vigentes
                .partition_point(|par| nome(par).is_some_and(|n| n < origem));
            for par in &i.vigentes[inicio..] {
                if nome(par) != Some(origem) {
                    break;
                }
                if let Ok(c) = world.competicoes.get(par.0) {
                    f(par.0, c);
                }
            }
        }
        None => {
            for (id, c) in world.competicoes.iter() {
                if vigente(world, c) && c.def.participantes.iter().any(|p| p == origem) {
                    f(id, c);
                }
            }
        }
    }
}

/// Item L do `Docs/plano-perf-pack-full.md`: o clube roda hoje os sistemas
/// semanais do mundo "não visto" (mercado da IA, patrocínio e treino). O
/// clube visto (do país do usuário ou de uma competição em que o time dele
/// joga) roda todo dia; o resto, só no seu [`dia_do_clube`]. Sem técnico do
/// usuário ninguém é visto, e o mundo todo fica semanal.
pub(crate) fn roda_hoje(world: &World, clube: ClubId) -> bool {
    world.data.weekday() as usize == dia_do_clube(clube) || visto(world, clube)
}

/// O dia da semana (`0` = segunda, como [`crate::Weekday`]) em que o clube
/// não visto roda. Função fixa do `ClubId` (SplitMix64, nunca o hasher do
/// std): o mesmo em toda execução, e espalha os clubes pelos 7 dias.
pub(crate) fn dia_do_clube(clube: ClubId) -> usize {
    (crate::rng::splitmix64(u64::from(clube.0)) % 7) as usize
}

/// O clube é do mundo visto: do índice, ou varrendo o mundo (fora da leitura
/// de uma etapa, como nos testes).
pub(crate) fn visto(world: &World, clube: ClubId) -> bool {
    match world.indices.get() {
        Some(i) => i.vistos.contains(&clube),
        None => vistos_por_varredura(world, tecnico_por_varredura(world)).contains(&clube),
    }
}

/// Os times do técnico do usuário (clube e seleção dos contratos ativos), os
/// clubes dos países deles e os das competições em que eles estão nas ligas
/// ou chaves abertas. Uma competição ainda sem sorteio entra quando a fase
/// abre.
fn vistos_por_varredura(world: &World, tecnico: Option<CoachId>) -> BTreeSet<ClubId> {
    let Some(tecnico) = tecnico else {
        return BTreeSet::new();
    };
    let mut times: BTreeSet<ClubId> = BTreeSet::new();
    let mut paises: BTreeSet<NationId> = BTreeSet::new();
    for (_, c) in world.contratos.iter() {
        if c.coach_id != tecnico || !c.ativo(world.data) {
            continue;
        }
        match c.employer {
            EmployerKind::Clube(clube) => {
                times.insert(clube);
            }
            EmployerKind::Selecao(n) => {
                paises.insert(n);
                times.extend(
                    world
                        .clubes
                        .iter()
                        .filter(|(_, k)| k.selecao == Some(n))
                        .map(|(id, _)| id),
                );
            }
        }
    }
    paises.extend(
        times
            .iter()
            .filter_map(|&t| world.clubes.get(t).ok().map(|k| k.pais)),
    );
    let fases = world
        .ligas
        .iter()
        .map(|(f, l)| (f.competicao, &l.clubes))
        .chain(world.chaves.iter().map(|(f, c)| (f.competicao, &c.clubes)));
    let competicoes: BTreeSet<CompetitionId> = fases
        .clone()
        .filter(|(_, clubes)| clubes.iter().any(|c| times.contains(c)))
        .map(|(id, _)| id)
        .collect();
    let mut vistos = times;
    for (comp, clubes) in fases {
        if competicoes.contains(&comp) {
            vistos.extend(clubes.iter().copied());
        }
    }
    vistos.extend(
        world
            .clubes
            .iter()
            .filter(|(_, k)| paises.contains(&k.pais))
            .map(|(id, _)| id),
    );
    vistos
}

/// A competição vale na temporada do mundo.
fn vigente(world: &World, c: &Competition) -> bool {
    let d = &c.def;
    d.valid_from <= world.season && d.valid_until.is_none_or(|u| world.season <= u)
}

fn tecnico_por_varredura(world: &World) -> Option<CoachId> {
    world
        .tecnicos
        .iter()
        .find(|(_, c)| c.controle == Controle::Usuario)
        .map(|(id, _)| id)
}

fn clube_por_varredura(world: &World, tecnico: CoachId) -> Option<ClubId> {
    // o contrato ativo de clube, como a tela Início
    world.contratos.iter().find_map(|(_, c)| match c.employer {
        EmployerKind::Clube(clube) if c.coach_id == tecnico && c.ativo(world.data) => Some(clube),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career::experiencia::tests::{USUARIO, contrato, tecnico};
    use crate::match_sim::tests::world;
    use crate::{CoreError, FaseId, LeagueRecord, Liga};

    type TestResult = Result<(), CoreError>;

    /// Os clubes de 0 a 7 que rodam hoje.
    fn rodam(w: &World) -> Vec<u32> {
        (0..8).filter(|&c| roda_hoje(w, ClubId(c))).collect()
    }

    #[test]
    fn the_weekday_of_a_club_is_fixed_and_spreads_over_the_week() {
        // valores fixos: mudar a função muda o resultado de todo save
        let dias: Vec<usize> = (0..8).map(|c| dia_do_clube(ClubId(c))).collect();
        assert_eq!(dias, [2, 2, 4, 2, 6, 3, 3, 2]);
        let usados: BTreeSet<usize> = (0..100).map(|c| dia_do_clube(ClubId(c))).collect();
        assert_eq!(usados.len(), 7);
    }

    #[test]
    fn without_a_user_each_club_runs_once_a_week_on_its_day() -> TestResult {
        let mut w = world()?;
        for c in 0..8 {
            let mut dias = Vec::new();
            for k in 0..7 {
                let mut d = w.clone();
                d.data = w.data.add_days(k)?;
                if roda_hoje(&d, ClubId(c)) {
                    dias.push(d.data.weekday() as usize);
                }
            }
            assert_eq!(dias, [dia_do_clube(ClubId(c))], "clube {c}");
        }
        // o visto roda todo dia
        ver_todos(&mut w);
        for k in 0..7 {
            w.data = w.data.add_days(1)?;
            assert_eq!(rodam(&w).len(), 8, "dia {k}");
        }
        Ok(())
    }

    #[test]
    fn the_user_country_and_competitions_are_seen_and_follow_the_user() -> TestResult {
        let mut w = world()?;
        w.tecnicos.insert(USUARIO, tecnico(true))?;
        contrato(&mut w, USUARIO, EmployerKind::Clube(ClubId(0)))?;
        // 5 e 6 no país 1; o 6 joga uma liga com o 0
        for c in [5, 6] {
            w.clubes.get_mut(ClubId(c))?.pais = NationId(1);
        }
        let fase = FaseId {
            competicao: CompetitionId(0),
            fase: 0,
        };
        let liga = Liga {
            temporada: w.season,
            clubes: vec![ClubId(0), ClubId(6)],
            registro: LeagueRecord::default(),
            grupos: Vec::new(),
            herdado: Vec::new(),
        };
        w.ligas.insert(fase, liga);
        let esperado: BTreeSet<ClubId> = [0, 1, 2, 3, 4, 6, 7].map(ClubId).into();
        assert_eq!(vistos_por_varredura(&w, Some(USUARIO)), esperado);
        // pelo índice da etapa, o mesmo
        montar(&mut w);
        assert!((0..8).all(|c| visto(&w, ClubId(c)) == esperado.contains(&ClubId(c))));
        apagar(&mut w);

        // o usuário vai para o 5: no dia seguinte o país 1 é o visto
        for (_, c) in w.contratos.iter_mut() {
            c.end_date = w.data;
        }
        w.data = w.data.add_days(1)?;
        contrato(&mut w, USUARIO, EmployerKind::Clube(ClubId(5)))?;
        montar(&mut w);
        let vistos: Vec<u32> = (0..8).filter(|&c| visto(&w, ClubId(c))).collect();
        assert_eq!(vistos, [5, 6]);
        Ok(())
    }

    /// Fase 4, item 6: o índice e a varredura dão as mesmas competições, na
    /// mesma ordem, para cada origem (com participante repetido e uma
    /// competição encerrada no meio).
    #[test]
    fn the_index_lists_the_same_competitions_as_the_scan() -> TestResult {
        let mut w = world()?;
        w.season = 2027;
        crate::career::offers::tests::com_competicoes(&mut w)?;
        w.competicoes
            .get_mut(CompetitionId(1))?
            .def
            .participantes
            .push("a".to_owned());
        let lista = |w: &World, o: &str| {
            let mut v = Vec::new();
            para_cada_vigente(w, o, |id, _| v.push(id));
            v
        };
        for o in ["a", "b", "c", "d", "e", "", "zz"] {
            let varredura = lista(&w, o);
            montar(&mut w);
            assert_eq!(lista(&w, o), varredura, "origem {o:?}");
            apagar(&mut w);
        }
        assert_eq!(lista(&w, "a"), [CompetitionId(0), CompetitionId(1)]);
        Ok(())
    }
}
