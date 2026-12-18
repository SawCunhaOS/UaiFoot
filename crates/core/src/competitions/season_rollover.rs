//! A virada de temporada: uma sequencia fixa de sub-etapas, cada uma lendo o
//! mesmo `&World` e devolvendo comandos (o calendario novo passa de uma a
//! outra). Quem sobe, quem cai, as Supercopas, o ranking e os formatos de cada
//! ano vem do pack ([`CompetitionDef::renovacao`],
//! [`ContinentalSlotRule`] e as vigencias); nada nominal de campeonato.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use uaifoot_rules::{
    Calendario, CompetitionDef, ContinentalSlotRule, DiaDoAno, EntrySource, TabelaContinental,
    ZoneKind,
};

use super::groups::{classificacao_da_competicao, classificacao_da_fase, resolver_com_calendario};
use super::{cbf_ranking, history};
use crate::career::confidence::forca_do_clube;
use crate::{
    ClubId, Command, CompetitionId, CoreError, Desempenho, EmployerKind, EventPriority, FaseId,
    GameEventKind, RolloverError, Stage, System, SystemTag, World, avaliar, comandos_do_contrato,
    faixa,
};

/// Uma sub-etapa da virada.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RolloverStep {
    AcessoRebaixamento,
    RankingCbf,
    /// Story 4.6.
    RelatoriosMetas,
    /// Story 10.2.
    AposentadoriaRegens,
    NovasCompetitionDef,
    /// Story 3.8.
    CompactacaoHistorico,
}

/// A ordem de execucao; uma sub-etapa se preenche sem reordenar.
pub const ROLLOVER_ORDER: [RolloverStep; 6] = [
    RolloverStep::AcessoRebaixamento,
    RolloverStep::RankingCbf,
    RolloverStep::RelatoriosMetas,
    RolloverStep::AposentadoriaRegens,
    RolloverStep::NovasCompetitionDef,
    RolloverStep::CompactacaoHistorico,
];

/// Os classificados continentais, em ordem de vaga.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct VagasContinentais {
    pub libertadores_grupos: Vec<ClubId>,
    pub libertadores_previa: Vec<ClubId>,
    pub sul_americana: Vec<ClubId>,
}

impl VagasContinentais {
    /// Todos os classificados, a Libertadores antes.
    pub fn todos(&self) -> impl Iterator<Item = ClubId> {
        [
            &self.libertadores_grupos,
            &self.libertadores_previa,
            &self.sul_americana,
        ]
        .into_iter()
        .flatten()
        .copied()
    }
}

/// `n` participantes servem a toda fase de entrada [`EntrySource::Fixed`] ou
/// [`EntrySource::Participants`]?
pub(crate) fn cabem(def: &CompetitionDef, n: usize) -> bool {
    def.fases
        .iter()
        .flat_map(|f| f.entrada().fontes())
        .all(|f| match f {
            EntrySource::Fixed(v) => usize::from(*v) == n,
            EntrySource::Participants { to_pos, .. } => usize::from(*to_pos) <= n,
            _ => true,
        })
}

/// O formato de uma competicao no `ano`, entre as definicoes de uma mesma serie:
/// a de inicio mais recente que ja comecou. Depois do ultimo formato conhecido
/// ele se repete.
pub fn select_def<'a>(
    defs: impl IntoIterator<Item = &'a CompetitionDef>,
    ano: u16,
) -> Option<&'a CompetitionDef> {
    defs.into_iter()
        .filter(|d| d.valid_from <= ano)
        .max_by_key(|d| d.valid_from)
}

/// O que as sub-etapas compartilham.
struct Contexto<'a> {
    world: &'a World,
    seed: u64,
    /// Story 18.2: `None` na virada do calendario; a virada propria das
    /// competicoes que viram hoje.
    propria: Option<DiaDoAno>,
    /// A temporada que termina e a que comeca.
    atual: u16,
    nova: u16,
    /// O formato de cada serie do calendario na temporada nova.
    novos: Vec<(CompetitionId, &'a CompetitionDef)>,
}

fn agendadas(world: &World) -> impl Iterator<Item = (CompetitionId, &CompetitionDef)> {
    world
        .competicoes
        .iter()
        .map(|(id, c)| (id, &c.def))
        .filter(|(_, d)| world.calendario.competicoes.contains(&d.id))
}

fn sem_origem(competicao: &str, motivo: impl ToString) -> RolloverError {
    RolloverError::UnresolvedEntry {
        competicao: competicao.to_owned(),
        motivo: motivo.to_string(),
    }
}

/// As competicoes da virada `propria` (`None` = as sem virada propria).
fn desta(world: &World, propria: Option<DiaDoAno>, def: &CompetitionDef) -> bool {
    super::virada_propria(def, &world.calendario) == propria
}

/// Recusa a virada com jogo marcado sem resultado ou chave sem campeao.
fn conferir_encerradas(
    world: &World,
    atual: u16,
    propria: Option<DiaDoAno>,
) -> Result<(), RolloverError> {
    let def = |fase: FaseId| {
        world
            .competicoes
            .get(fase.competicao)
            .ok()
            .map(|c| &c.def)
            .filter(|d| desta(world, propria, d))
    };
    let jogo = world.partidas.iter().find_map(|(_, f)| {
        let fase = f.fase?;
        let d = def(fase)?;
        (f.resultado.is_none() && super::temporada_em(d, f.data) >= atual).then_some(fase)
    });
    let chave = world
        .chaves
        .iter()
        .filter(|(f, _)| def(**f).is_some())
        .find_map(|(&fase, c)| {
            let completa = world
                .chave_def(fase)
                .is_ok_and(|(_, n)| c.rodadas.len() == n)
                && c.rodadas
                    .last()
                    .is_some_and(|r| r.iter().all(|c| c.vencedor.is_some()));
            (c.temporada == atual && !completa).then_some(fase)
        });
    match jogo.or(chave) {
        None => Ok(()),
        Some(fase) => Err(RolloverError::CompetitionNotFinished {
            competicao: world
                .competicoes
                .get(fase.competicao)
                .map_or_else(|_| String::new(), |c| c.def.id.clone()),
        }),
    }
}

impl<'a> Contexto<'a> {
    fn new(world: &'a World, seed: u64, propria: Option<DiaDoAno>) -> Result<Self, RolloverError> {
        // a virada propria cai no ultimo dia da temporada que termina
        let atual = match propria {
            None => world.season,
            Some(_) => u16::try_from(world.data.year())
                .map_err(|_| sem_origem("", "temporada fora da faixa"))?,
        };
        let nova = atual
            .checked_add(1)
            .ok_or_else(|| sem_origem("", "temporada fora da faixa"))?;
        let mut series: BTreeMap<&str, Vec<&CompetitionDef>> = BTreeMap::new();
        for (_, def) in agendadas(world).filter(|(_, d)| desta(world, propria, d)) {
            series.entry(def.serie_id()).or_default().push(def);
        }
        let escolhidas: BTreeSet<&str> = series
            .into_values()
            .filter_map(|defs| select_def(defs, nova).map(|d| d.id.as_str()))
            .collect();
        let novos = agendadas(world)
            .filter(|(_, d)| escolhidas.contains(d.id.as_str()))
            .collect();
        Ok(Self {
            world,
            seed,
            propria,
            atual,
            nova,
            novos,
        })
    }

    /// A competicao da serie de `id` disputada na temporada que termina.
    fn disputada(&self, id: &str) -> Option<(CompetitionId, &'a CompetitionDef)> {
        let serie = agendadas(self.world)
            .find(|(_, d)| d.id == id)
            .map_or(id, |(_, d)| d.serie_id());
        agendadas(self.world).find(|(_, d)| d.serie_id() == serie && d.vigente(self.atual))
    }

    /// `fonte` com os `id`s logicos trocados pelos da temporada que termina.
    fn traduzir(&self, fonte: &EntrySource) -> Result<EntrySource, CoreError> {
        let id = |id: &str| {
            self.disputada(id)
                .map(|(_, d)| d.id.clone())
                .ok_or(CoreError::InvalidCompetition {
                    motivo: "origem nao disputada na temporada que termina",
                })
        };
        Ok(match fonte {
            EntrySource::FromOutcome {
                comp_id,
                stage_idx,
                from_rank,
                to_rank,
            } => EntrySource::FromOutcome {
                comp_id: id(comp_id)?,
                stage_idx: *stage_idx,
                from_rank: *from_rank,
                to_rank: *to_rank,
            },
            EntrySource::CbfRanking {
                from_rank,
                count,
                exclude_comp,
            } => EntrySource::CbfRanking {
                from_rank: *from_rank,
                count: *count,
                exclude_comp: exclude_comp.as_deref().map(id).transpose()?,
            },
            EntrySource::Combined(fontes) => EntrySource::Combined(
                fontes
                    .iter()
                    .map(|f| self.traduzir(f))
                    .collect::<Result<_, _>>()?,
            ),
            EntrySource::Fixed(_)
            | EntrySource::Participants { .. }
            | EntrySource::StateQualifiers { .. }
            | EntrySource::ContinentalQualifiers { .. }
            | EntrySource::ForeignDraw { .. }
            | EntrySource::ConfederationQualifiers { .. } => fonte.clone(),
        })
    }

    /// Quem disputa `def` na temporada nova.
    fn participantes(
        &self,
        calendario: &Calendario,
        def: &CompetitionDef,
        renovacao: &EntrySource,
    ) -> Result<Vec<ClubId>, CoreError> {
        let entrada = self.traduzir(renovacao)?;
        let clubes =
            resolver_com_calendario(self.world, calendario, self.seed, def, &entrada, self.atual)?
                .ok_or(CoreError::InvalidCompetition {
                    motivo: "a origem nao terminou na temporada",
                })?;
        if !cabem(def, clubes.len()) {
            return Err(CoreError::InvalidCompetition {
                motivo: "a renovacao difere da entrada Fixed",
            });
        }
        Ok(clubes)
    }

    /// As vagas Conmebol pela `regra`, com repasse pela tabela.
    fn vagas(&self, regra: &ContinentalSlotRule) -> Result<VagasContinentais, CoreError> {
        let falta = |motivo| CoreError::InvalidCompetition { motivo };
        let (liga, _) = self
            .disputada(&regra.liga)
            .ok_or(falta("liga continental nao disputada"))?;
        let fase = FaseId {
            competicao: liga,
            fase: u16::from(regra.fase),
        };
        let zonas = &self.world.liga_def(fase)?.zonas;
        let tabela = classificacao_da_fase(self.world, self.seed, fase, self.atual)?
            .ok_or(falta("a liga continental nao terminou"))?;
        let rebaixados: BTreeSet<ClubId> = (1u16..)
            .zip(&tabela)
            .filter(|(p, _)| {
                zonas
                    .iter()
                    .any(|z| z.kind == ZoneKind::Relegation && (z.from_pos..=z.to_pos).contains(p))
            })
            .map(|(_, &c)| c)
            .collect();
        let mut vagas = VagasContinentais::default();
        let mut com_vaga = BTreeSet::new();
        // o que sobra para a tabela
        let mut grupos = usize::from(regra.libertadores_grupos);
        let mut previa = usize::from(regra.libertadores_previa);
        for copa in &regra.copas {
            let (id, _) = self
                .disputada(&copa.comp_id)
                .ok_or(falta("copa continental nao disputada"))?;
            let ordem = classificacao_da_competicao(self.world, self.seed, id, self.atual)?
                .ok_or(falta("a copa continental nao terminou"))?;
            let n = usize::from(copa.grupos) + usize::from(copa.previa);
            if ordem.len() < n {
                return Err(falta("a copa nao tem clubes para as vagas"));
            }
            for (i, &clube) in ordem.iter().take(n).enumerate() {
                let (lista, resto) = if i < usize::from(copa.grupos) {
                    (&mut vagas.libertadores_grupos, &mut grupos)
                } else {
                    (&mut vagas.libertadores_previa, &mut previa)
                };
                if !rebaixados.contains(&clube) && com_vaga.insert(clube) {
                    lista.push(clube);
                } else {
                    *resto += 1;
                }
            }
        }
        let mut livres = tabela
            .into_iter()
            .filter(|c| !rebaixados.contains(c) && !com_vaga.contains(c));
        for (lista, n) in [
            (&mut vagas.libertadores_grupos, grupos),
            (&mut vagas.libertadores_previa, previa),
            (&mut vagas.sul_americana, usize::from(regra.sul_americana)),
        ] {
            let antes = lista.len();
            lista.extend(livres.by_ref().take(n));
            if lista.len() - antes != n {
                return Err(falta("a tabela nao tem clubes para as vagas"));
            }
        }
        Ok(vagas)
    }
}

/// Os rebaixamentos pesam nas vagas continentais, que passam a barrar no
/// `calendario` novo.
fn acesso_rebaixamento(
    ctx: &Contexto,
    calendario: &mut Calendario,
) -> Result<Vec<Command>, RolloverError> {
    let Some(regra) = &ctx.world.calendario.continental else {
        return Ok(Vec::new());
    };
    let vagas = ctx.vagas(regra).map_err(|e| sem_origem(&regra.liga, e))?;
    calendario.conmebol = vagas
        .todos()
        .filter_map(|c| Some(ctx.world.clubes.get(c).ok()?.origem.as_ref()?.as_str()))
        .map(str::to_owned)
        .collect();
    Ok(vec![Command::SetContinentalSlots(vagas)])
}

/// Recalcula o Ranking CBF, que passa a valer no `calendario` novo.
fn ranking_cbf(ctx: &Contexto, calendario: &mut Calendario) -> Result<Vec<Command>, RolloverError> {
    let falha = |e: CoreError| sem_origem("ranking_cbf", e);
    let disputada = |id: &str| ctx.disputada(id);
    let Some(ranking) =
        cbf_ranking::recalcular(ctx.world, ctx.seed, ctx.atual, disputada).map_err(falha)?
    else {
        return Ok(Vec::new());
    };
    calendario.ranking_cbf = ranking
        .iter()
        .filter_map(|&(c, _)| Some(ctx.world.clubes.get(c).ok()?.origem.as_ref()?.as_str()))
        .map(str::to_owned)
        .collect();
    Ok(vec![Command::SetCbfRanking(ranking)])
}

/// Story 20.1: a tabela final de cada liga que da vagas na confederacao e vira
/// agora; a que nao terminou (o jogo comecou no meio dela) fica com a anterior.
fn tabelas_continentais(ctx: &Contexto) -> Result<Vec<Command>, RolloverError> {
    let mut tabelas = BTreeMap::new();
    for (id, def, confederacao) in super::ligas_continentais(ctx.world, ctx.atual) {
        if !desta(ctx.world, ctx.propria, def) {
            continue;
        }
        let ordem = classificacao_da_competicao(ctx.world, ctx.seed, id, ctx.atual)
            .map_err(|e| sem_origem(&def.id, e))?;
        let Some(ordem) = ordem.filter(|o| !o.is_empty()) else {
            continue;
        };
        let clubes = ordem
            .iter()
            .filter_map(|&c| {
                Some(
                    ctx.world
                        .clubes
                        .get(c)
                        .ok()?
                        .origem
                        .as_ref()?
                        .as_str()
                        .to_owned(),
                )
            })
            .collect();
        let tabela = TabelaContinental {
            confederacao,
            clubes,
        };
        tabelas.insert(def.serie_id().to_owned(), tabela);
    }
    Ok(if tabelas.is_empty() {
        Vec::new()
    } else {
        vec![Command::SetTabelasContinentais(tabelas)]
    })
}

/// A avaliacao anual de cada tecnico empregado em clube: a colocacao na melhor
/// divisao do clube (a do `divisao_do_clube`) frente a meta e a forca. Sem
/// classificacao final apurada ou sem `origem`, o clube fica sem relatorio.
// ponytail: a divisao e a de antes do acesso/rebaixamento; a meta seguinte nao a
// reflete ate a 4.7 trocar a faixa
fn relatorios_metas(ctx: &Contexto) -> Result<Vec<Command>, RolloverError> {
    let world = ctx.world;
    let falha = |e: CoreError| sem_origem("relatorios", e);
    let r = &world.regras_carreira().map_err(falha)?.clone();
    // a melhor divisao (e competicao) de cada participante numa passada: o
    // filtro por contrato varria competicoes x participantes
    let mut melhor_de: BTreeMap<&str, (u8, CompetitionId)> = BTreeMap::new();
    for (comp, def) in agendadas(world).filter(|(_, d)| d.vigente(ctx.atual)) {
        let Some(divisao) = crate::career::offers::divisao_da_competicao(def, &r.ofertas)
            .or_else(|| def.estado.as_ref().map(|_| r.ofertas.divisao_estadual))
        else {
            continue;
        };
        for p in &def.participantes {
            let atual = melhor_de.entry(p.as_str()).or_insert((divisao, comp));
            *atual = (*atual).min((divisao, comp));
        }
    }
    // 1a passada (serial, a mesma ordem de erros): o contrato, a divisao e a
    // posicao de cada clube avaliado; a classificacao, uma vez por competicao
    let mut tabelas: BTreeMap<CompetitionId, Option<Vec<ClubId>>> = BTreeMap::new();
    let mut avaliados = Vec::new();
    for (id, c) in world.contratos.iter() {
        let EmployerKind::Clube(clube) = c.employer else {
            continue;
        };
        if c.start_date > world.data || c.end_date <= world.data {
            continue;
        }
        let Some(origem) = world.clubes.get(clube).ok().and_then(|k| k.origem.as_ref()) else {
            continue;
        };
        // a melhor divisao decide; sem classificacao dela ainda, sem relatorio
        let Some(&(divisao, comp)) = melhor_de.get(origem.as_str()) else {
            continue;
        };
        let ordem = match tabelas.entry(comp) {
            std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::btree_map::Entry::Vacant(e) => e.insert(
                classificacao_da_competicao(world, ctx.seed, comp, ctx.atual).map_err(falha)?,
            ),
        };
        let Some(ordem) = ordem.as_ref() else {
            continue;
        };
        let Some(posicao) = ordem.iter().position(|&k| k == clube) else {
            continue;
        };
        avaliados.push((id, c, clube, divisao, comp, posicao));
    }
    // a forca de cada clube classificado uma vez so e em paralelo (era
    // contratos x clubes da tabela, serial, na trava do dia da virada)
    let clubes: Vec<ClubId> = tabelas
        .values()
        .flatten()
        .flatten()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let forcas: BTreeMap<ClubId, i64> = clubes
        .iter()
        .copied()
        .zip(crate::par_map_sorted(&clubes, |&k| {
            forca_do_clube(world, k)
        }))
        .collect();
    let forca = |k: ClubId| forcas.get(&k).copied().unwrap_or(0);
    let mut commands = Vec::new();
    for (id, c, clube, divisao, comp, posicao) in avaliados {
        let ordem = tabelas
            .get(&comp)
            .and_then(Option::as_ref)
            .map_or(&[][..], Vec::as_slice);
        let propria = forca(clube);
        let esperada = 1 + ordem.iter().filter(|&&k| forca(k) > propria).count();
        // K5: a meta gravada no inicio da temporada (a que o Inicio mostrou)
        // vale; senao, a que o relatorio anterior deste clube deixou ou a da faixa
        let gravada = (Some(c.coach_id) == world.tecnico_do_usuario())
            .then(|| crate::career::metas::meta_gravada(world, ctx.atual, clube, comp))
            .flatten();
        let meta = match (gravada, world.relatorios_temporada.get(&c.coach_id)) {
            (Some(m), _) => m,
            (None, Some(anterior)) if anterior.club_id == clube => {
                anterior.next_season_goal.posicao
            }
            _ => faixa(&r.ofertas, divisao).map_or(1, |f| f.meta_posicao),
        };
        let desempenho = Desempenho {
            posicao: u16::try_from(posicao + 1).unwrap_or(u16::MAX),
            clubes: u16::try_from(ordem.len()).unwrap_or(u16::MAX),
            esperada: u16::try_from(esperada).unwrap_or(u16::MAX),
            meta,
        };
        let mut relatorio = avaliar(&r.confianca.avaliacao, ctx.atual, clube, &desempenho);
        // story 10.9: finanças e base pesam na nota
        let (ajuste, comentarios) = crate::gestao::financas::ajuste_da_nota(world, clube);
        let nota = (i32::from(relatorio.grade_tenths) + ajuste).clamp(0, 100);
        relatorio.grade_tenths = u8::try_from(nota).unwrap_or(0);
        relatorio.renewal_willingness =
            relatorio.grade_tenths >= r.confianca.avaliacao.nota_renovacao;
        relatorio.comments.extend(comentarios);
        commands.extend(comandos_do_contrato(&r.confianca, id, c, relatorio));
    }
    Ok(commands)
}

/// Torneio internacional de clubes: continental (alguma fonte continental) ou
/// disputado so por quem veio de uma continental, como a Recopa.
pub fn internacional(world: &World, def: &CompetitionDef) -> bool {
    let continental = |id: &str| {
        world
            .competicoes
            .iter()
            .any(|(_, c)| (c.def.id == id || c.def.serie_id() == id) && c.def.continental())
    };
    def.continental()
        || def.renovacao.as_ref().is_some_and(|r| {
            !r.fontes().is_empty()
                && r.fontes().iter().all(|f| {
                    matches!(f, EntrySource::FromOutcome { comp_id, .. } if continental(comp_id))
                })
        })
}

/// Story 13.5: cada torneio [`internacional`] encerrado (a Recopa inclusive)
/// credita um titulo ao tecnico do campeao no ranking.
fn titulos_continentais(ctx: &Contexto) -> Result<Vec<Command>, RolloverError> {
    let mut commands = Vec::new();
    for (id, def) in agendadas(ctx.world) {
        if !def.vigente(ctx.atual) || !internacional(ctx.world, def) {
            continue;
        }
        let ordem = classificacao_da_competicao(ctx.world, ctx.seed, id, ctx.atual)
            .map_err(|e| sem_origem(&def.id, e))?;
        let Some(&campeao) = ordem.as_ref().and_then(|o| o.first()) else {
            continue;
        };
        if let Ok(clube) = ctx.world.clubes.get(campeao) {
            commands.push(Command::CreditarTitulo {
                coach: clube.tecnico,
                temporada: ctx.atual,
            });
        }
    }
    Ok(commands)
}

/// Define quem disputa (com o ranking e os barrados do `calendario` novo), poe
/// em vigor o formato de cada serie e passa a temporada.
fn novas_competition_def(
    ctx: &Contexto,
    calendario: &Calendario,
) -> Result<Vec<Command>, RolloverError> {
    let temporada = ctx.nova;
    let mut commands = Vec::new();
    for &(competicao, def) in &ctx.novos {
        let Some(renovacao) = &def.renovacao else {
            continue;
        };
        // Story 18.2: a liga de virada propria que nao jogou a temporada (o
        // jogo comecou no meio dela) segue com os mesmos clubes
        if ctx.propria.is_some() && !jogou(ctx, def) {
            continue;
        }
        let participantes = ctx
            .participantes(calendario, def, renovacao)
            .map_err(|e| sem_origem(&def.id, e))?;
        commands.push(Command::SetSeasonParticipants {
            competicao,
            participantes,
        });
    }
    commands.extend(
        ctx.novos
            .iter()
            .map(|&(competicao, _)| Command::ActivateCompetitionDef {
                competicao,
                temporada,
            }),
    );
    if ctx.propria.is_none() {
        commands.push(Command::AdvanceSeason { temporada });
    }
    Ok(commands)
}

/// Alguma competicao da serie de `def` teve fase na temporada que termina?
fn jogou(ctx: &Contexto, def: &CompetitionDef) -> bool {
    let da_serie = |fase: &FaseId| {
        ctx.world
            .competicoes
            .get(fase.competicao)
            .is_ok_and(|c| c.def.serie_id() == def.serie_id())
    };
    ctx.world
        .ligas
        .iter()
        .any(|(f, l)| l.temporada == ctx.atual && da_serie(f))
        || ctx
            .world
            .chaves
            .iter()
            .any(|(f, c)| c.temporada == ctx.atual && da_serie(f))
}

/// Arquiva a temporada que termina e compacta as que passaram da retencao.
fn compactacao_historico(ctx: &Contexto) -> Result<Vec<Command>, RolloverError> {
    let desta_id = |id: CompetitionId| {
        ctx.world
            .competicoes
            .get(id)
            .is_ok_and(|c| desta(ctx.world, ctx.propria, &c.def))
    };
    let arquivo = history::encerrar_temporada_de(ctx.world, ctx.seed, ctx.atual, desta_id)
        .map_err(|e| sem_origem("historico", e))?;
    let mut commands = Vec::new();
    // Story 18.2: a virada propria arquiva so as suas competicoes, e a do
    // calendario as junta no mesmo ano; a compactacao e so a do calendario
    if ctx.propria.is_some() {
        if !arquivo.summary.competitions.is_empty() {
            commands.push(Command::ArquivarTemporada(Box::new(arquivo)));
        }
        return Ok(commands);
    }
    commands.push(Command::ArquivarTemporada(Box::new(arquivo)));
    // a que acaba de ser arquivada nunca esta entre as vencidas
    commands.extend(history::plan_compaction(&ctx.world.historico, ctx.atual));
    Ok(commands)
}

/// Os comandos da virada da temporada [`World::season`], na ordem de
/// [`ROLLOVER_ORDER`]. `seed` e a dos sorteios de desempate.
pub fn run_virada(world: &World, seed: u64) -> Result<Vec<Command>, RolloverError> {
    conferir_encerradas(world, world.season, None)?;
    let ctx = Contexto::new(world, seed, None)?;
    let mut calendario = world.calendario.clone();
    let mut commands = Vec::new();
    for step in ROLLOVER_ORDER {
        commands.extend(match step {
            RolloverStep::AcessoRebaixamento => acesso_rebaixamento(&ctx, &mut calendario)?,
            RolloverStep::RankingCbf => {
                let mut c = ranking_cbf(&ctx, &mut calendario)?;
                c.extend(tabelas_continentais(&ctx)?);
                c
            }
            RolloverStep::NovasCompetitionDef => novas_competition_def(&ctx, &calendario)?,
            RolloverStep::CompactacaoHistorico => compactacao_historico(&ctx)?,
            RolloverStep::RelatoriosMetas => {
                let mut c = relatorios_metas(&ctx)?;
                c.extend(titulos_continentais(&ctx)?);
                c
            }
            RolloverStep::AposentadoriaRegens => {
                crate::living_world::aging::envelhecer(world, seed)
                    .map_err(|e| sem_origem("aposentadoria", e))?
            }
        });
    }
    Ok(commands)
}

/// Story 18.2: a virada das competicoes com a virada propria `v` (ligas
/// europeias): so quem disputa a temporada nova, o formato dela e o arquivo da
/// que termina. A temporada do mundo, o ranking, as vagas, os relatorios e a
/// aposentadoria seguem a virada do calendario.
pub fn run_virada_propria(
    world: &World,
    seed: u64,
    v: DiaDoAno,
) -> Result<Vec<Command>, RolloverError> {
    let ctx = Contexto::new(world, seed, Some(v))?;
    conferir_encerradas(world, ctx.atual, Some(v))?;
    let calendario = world.calendario.clone();
    let mut commands = tabelas_continentais(&ctx)?;
    commands.extend(novas_competition_def(&ctx, &calendario)?);
    commands.extend(compactacao_historico(&ctx)?);
    Ok(commands)
}

/// O sistema da [`Stage::Virada`]: anuncia a virada e roda [`run_virada`]. Uma
/// recusa interrompe o dia.
pub struct Virada {
    pub seed: u64,
}

impl System for Virada {
    fn stage(&self) -> Stage {
        Stage::Virada
    }

    fn tag(&self) -> SystemTag {
        SystemTag::CicloDiario
    }

    fn run(&self, world: &World) -> Vec<Command> {
        self.try_run(world).unwrap_or_default()
    }

    fn try_run(&self, world: &World) -> Result<Vec<Command>, CoreError> {
        let mut commands = Vec::new();
        let hoje = (world.data.month(), world.data.day());
        if world
            .calendario
            .virada
            .is_some_and(|v| (v.mes, v.dia) == hoje)
        {
            commands.push(Command::Emit {
                priority: EventPriority::Feed,
                kind: GameEventKind::ViradaDeTemporada,
            });
            commands.extend(run_virada(world, self.seed)?);
            // Epico 14: evolucao, premios e historico do tecnico
            commands.extend(crate::career::experiencia::comandos_da_virada(
                world, self.seed,
            )?);
        }
        if let Some(v) = super::virada_propria_hoje(world) {
            commands.extend(run_virada_propria(world, self.seed, v)?);
        }
        Ok(commands)
    }
}

#[cfg(test)]
pub(super) mod tests;
