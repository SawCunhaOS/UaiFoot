//! Frente C1 (itens 4, 25, 26 e 31 de 16/12/2026): o que a temporada decide
//! antes da virada. No dia em que uma competicao acaba, o campeao, o vice, o
//! artilheiro e o melhor tecnico saem num evento, a campanha vai para o
//! historico do clube ([`DecididoNaTemporada::encerradas`]) e o titulo para o
//! do tecnico. Numa fase de pontos, o lider que ja nao pode ser alcancado sai
//! num aviso antes da ultima rodada.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use uaifoot_rules::StageDef;

use super::groups::classificacao_da_competicao;
use super::history::{CompetitionSummary, SeasonSummary, encerrar_temporada_de};
use crate::{
    ClubId, CoachId, Command, CompetitionId, CoreError, EventPriority, FaseId, GameEventKind,
    Linha, Stage, System, SystemTag, World, classificar_fase,
};

/// O que a temporada em curso ja decidiu e a virada ainda nao arquivou.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct DecididoNaTemporada {
    /// As competicoes encerradas, por temporada, com o mesmo resumo que o
    /// arquivo guardara na virada. Saem daqui quando a temporada e arquivada.
    pub encerradas: BTreeMap<u16, SeasonSummary>,
    /// As tabelas cujo lider ja nao pode ser alcancado: `(temporada, fase,
    /// grupo)`. So para o aviso nao repetir.
    pub lideres: BTreeSet<(u16, FaseId, u16)>,
}

impl DecididoNaTemporada {
    /// A competicao ja encerrou na temporada?
    pub fn encerrada(&self, temporada: u16, competicao: CompetitionId) -> bool {
        self.encerradas
            .get(&temporada)
            .is_some_and(|s| s.competitions.contains_key(&competicao))
    }

    /// A virada arquivou `competicoes` da `temporada`: o arquivo passa a
    /// responder por elas. As temporadas anteriores saem por inteiro.
    pub fn arquivar(&mut self, temporada: u16, competicoes: &BTreeSet<CompetitionId>) {
        self.encerradas.retain(|&t, _| t >= temporada);
        if let Some(s) = self.encerradas.get_mut(&temporada) {
            s.competitions.retain(|c, _| !competicoes.contains(c));
            if s.competitions.is_empty() {
                self.encerradas.remove(&temporada);
            }
        }
        self.lideres.retain(|&(t, f, _)| {
            t > temporada || (t == temporada && !competicoes.contains(&f.competicao))
        });
    }
}

/// O melhor tecnico da competicao: o do clube com mais pontos por jogo nela
/// (vitoria 3, empate 1, decisao por penaltis conta como empate), entre os
/// que jogaram ao menos metade dos jogos de quem mais jogou. Desempata a
/// colocacao final. E o tecnico do clube no dia do encerramento.
// ponytail: pontos por jogo nao pesam a forca do elenco; um criterio de
// superacao (campanha contra a expectativa) entra se o usuario pedir
pub fn melhor_tecnico(world: &World, c: &CompetitionSummary) -> Option<(CoachId, ClubId)> {
    let max_jogos = c.clubes.values().map(|s| s.jogos).max()?;
    let posicao = |k: ClubId| c.classificacao.iter().position(|&x| x == k);
    let clube = c
        .clubes
        .iter()
        .filter(|(_, s)| s.jogos > 0 && s.jogos.saturating_mul(2) >= max_jogos)
        .max_by(|(a, x), (b, y)| {
            // pontos/jogos comparados em produto cruzado: sem divisao
            let px = (u64::from(x.vitorias) * 3 + u64::from(x.empates)) * u64::from(y.jogos);
            let py = (u64::from(y.vitorias) * 3 + u64::from(y.empates)) * u64::from(x.jogos);
            // a melhor colocacao (indice menor) ganha o desempate
            px.cmp(&py)
                .then(posicao(**b).cmp(&posicao(**a)))
                .then(b.cmp(a))
        })
        .map(|(&k, _)| k)?;
    let coach = world.clubes.get(clube).ok()?.tecnico;
    world.tecnicos.get(coach).ok()?;
    Some((coach, clube))
}

/// O lider da tabela `tabela` ja nao pode ser alcancado: cada perseguidor,
/// vencendo todos os `restantes` jogos dele, fica abaixo dos pontos de hoje
/// do lider. O empate nao basta (desempate conservador: os criterios ainda
/// podem virar). `restantes` falta = zero jogos.
pub fn lider_garantido(
    tabela: &[Linha],
    restantes: &BTreeMap<ClubId, u32>,
    pontos_vitoria: u8,
) -> Option<ClubId> {
    let (lider, outros) = tabela.split_first()?;
    let alcanca = |l: &Linha| {
        let falta = restantes.get(&l.clube).copied().unwrap_or(0);
        l.pontos
            .saturating_add(falta.saturating_mul(u32::from(pontos_vitoria)))
            >= lider.pontos
    };
    (!outros.is_empty() && !outros.iter().any(alcanca)).then_some(lider.clube)
}

/// O sistema do dia: roda no `Aggregate`, depois do `PostMatch` registrar os
/// resultados e avancar os vencedores. `seed` e a dos sorteios de desempate,
/// a mesma do arquivo da virada.
pub struct EncerramentoDeCompeticoes {
    pub seed: u64,
}

impl System for EncerramentoDeCompeticoes {
    fn stage(&self) -> Stage {
        Stage::Aggregate
    }

    fn tag(&self) -> SystemTag {
        SystemTag::Sorteio
    }

    fn run(&self, world: &World) -> Vec<Command> {
        // um aviso a menos nao derruba o dia: o pack validate ja conferiu as
        // fases, e a virada arquiva de qualquer jeito
        self.calcular(world).unwrap_or_default()
    }
}

impl EncerramentoDeCompeticoes {
    fn calcular(&self, world: &World) -> Result<Vec<Command>, CoreError> {
        // so as fases que jogaram hoje podem ter mudado
        let fases: BTreeSet<FaseId> = world
            .partidas
            .iter()
            .filter(|(_, f)| f.data == world.data && f.resultado.is_some())
            .filter_map(|(_, f)| f.fase)
            .collect();
        if fases.is_empty() {
            return Ok(Vec::new());
        }
        let competicoes: BTreeSet<CompetitionId> = fases.iter().map(|f| f.competicao).collect();
        // as que acabaram hoje, por temporada: o resumo sai de uma chamada so
        // por temporada, nao de uma por competicao (cada chamada indexa os
        // elencos do mundo inteiro: 1,1 s no dia em que dezenas de estaduais
        // acabam juntos com o pack full)
        let mut acabaram: BTreeMap<u16, BTreeSet<CompetitionId>> = BTreeMap::new();
        for &competicao in &competicoes {
            if let Some(temporada) = acabou_hoje(world, self.seed, competicao)? {
                acabaram.entry(temporada).or_default().insert(competicao);
            }
        }
        let mut resumos: BTreeMap<CompetitionId, (u16, CompetitionSummary)> = BTreeMap::new();
        for (temporada, desta) in acabaram {
            let arquivo =
                encerrar_temporada_de(world, self.seed, temporada, |c| desta.contains(&c))?;
            resumos.extend(
                arquivo
                    .summary
                    .competitions
                    .into_iter()
                    .map(|(c, r)| (c, (temporada, r))),
            );
        }
        // na ordem de `CompetitionId`, como antes
        let mut commands = Vec::new();
        for (competicao, (temporada, resumo)) in resumos {
            commands.extend(encerramento(world, competicao, temporada, resumo));
        }
        commands.extend(lideres(world, self.seed, &fases)?);
        Ok(commands)
    }
}

/// A prioridade de um aviso: interrompe o avanco se toca o clube do usuario,
/// senao vai ao feed.
fn prioridade(world: &World, toca: impl Fn(ClubId) -> bool) -> EventPriority {
    match crate::gestao::clube_do_usuario(world) {
        Some(k) if toca(k) => EventPriority::Interrompe,
        _ => EventPriority::Feed,
    }
}

/// A temporada da `competicao` se ela acabou hoje e ainda nao foi
/// encerrada nem arquivada; `None` se segue em curso.
fn acabou_hoje(
    world: &World,
    seed: u64,
    competicao: CompetitionId,
) -> Result<Option<u16>, CoreError> {
    let def = &world.competicoes.get(competicao)?.def;
    let temporada = super::temporada_em(def, world.data);
    let arquivada = world
        .historico
        .recent_seasons
        .get(&temporada)
        .is_some_and(|s| s.summary.competitions.contains_key(&competicao));
    if arquivada || world.historico.decidido.encerrada(temporada, competicao) {
        return Ok(None);
    }
    // barato enquanto alguma fase nao terminou: para na primeira
    Ok(classificacao_da_competicao(world, seed, competicao, temporada)?.map(|_| temporada))
}

/// Os comandos do encerramento de uma competicao que acabou hoje, com o
/// `resumo` da temporada dela.
fn encerramento(
    world: &World,
    competicao: CompetitionId,
    temporada: u16,
    resumo: CompetitionSummary,
) -> Vec<Command> {
    let Some(campeao) = resumo.campeao else {
        // sem um vencedor so (pack sem fase decisiva): a virada arquiva
        return Vec::new();
    };
    let vice = resumo.classificacao.get(1).copied();
    let artilheiro = resumo.artilharia.first().map(|a| (a.jogador, a.gols));
    let melhor = melhor_tecnico(world, &resumo).map(|(k, _)| k);
    let tecnico = world
        .clubes
        .get(campeao)
        .ok()
        .map(|c| c.tecnico)
        .filter(|&k| world.tecnicos.get(k).is_ok());
    let disputou = |k: ClubId| resumo.clubes.contains_key(&k);
    let mut commands = vec![Command::Emit {
        priority: prioridade(world, disputou),
        kind: GameEventKind::CompeticaoEncerrada {
            competicao,
            temporada,
            campeao,
            vice,
            artilheiro: artilheiro.map(|a| a.0),
            gols: artilheiro.map_or(0, |a| a.1),
            melhor_tecnico: melhor,
        },
    }];
    if let Some(coach) = tecnico {
        commands.push(Command::Carreira(
            crate::career::painel::ComandoCarreira::RegistrarTitulo {
                coach,
                temporada,
                titulo: crate::TituloTecnico {
                    competicao,
                    clube: campeao,
                },
            },
        ));
    }
    // item 15 da 4.3: o titulo no historico de cada jogador do campeao
    commands.extend(crate::career::premios::comandos_titulo_jogadores(
        world, temporada, competicao, campeao,
    ));
    commands.push(Command::EncerrarCompeticao {
        temporada,
        competicao,
        resumo: Box::new(resumo),
    });
    commands
}

/// Os avisos de lider garantido das fases de pontos que jogaram hoje.
fn lideres(world: &World, seed: u64, fases: &BTreeSet<FaseId>) -> Result<Vec<Command>, CoreError> {
    let pontos: BTreeSet<FaseId> = fases
        .iter()
        .copied()
        .filter(|&f| {
            matches!(
                world.fase_def(f),
                Ok(StageDef::League(_) | StageDef::Groups(_))
            )
        })
        .collect();
    if pontos.is_empty() {
        return Ok(Vec::new());
    }
    // os jogos que faltam a cada clube em cada fase: uma varredura so
    let mut restantes: BTreeMap<FaseId, BTreeMap<ClubId, u32>> = BTreeMap::new();
    for (_, f) in world.partidas.iter() {
        let Some(fase) = f
            .fase
            .filter(|x| f.resultado.is_none() && pontos.contains(x))
        else {
            continue;
        };
        let m = restantes.entry(fase).or_default();
        for k in [f.mandante, f.visitante] {
            *m.entry(k).or_default() += 1;
        }
    }
    let mut commands = Vec::new();
    for fase in pontos {
        // sem jogo restante a fase acabou: o encerramento (ou a fase
        // seguinte) fala por ela
        let Some(faltam) = restantes.get(&fase) else {
            continue;
        };
        let def = &world.competicoes.get(fase.competicao)?.def;
        let temporada = super::temporada_em(def, world.data);
        let Some(liga) = world.ligas.get(&fase).filter(|l| l.temporada == temporada) else {
            continue;
        };
        let liga_def = world.liga_def(fase)?;
        let decide = usize::from(fase.fase) + 1 == def.fases.len()
            && match world.fase_def(fase)? {
                StageDef::League(_) => true,
                StageDef::Groups(g) => g.grupos == 1,
                _ => false,
            };
        for (grupo, tabela) in (0u16..).zip(classificar_fase(liga_def, liga, seed, fase)?) {
            if world
                .historico
                .decidido
                .lideres
                .contains(&(temporada, fase, grupo))
            {
                continue;
            }
            let Some(clube) = lider_garantido(&tabela, faltam, liga_def.pontos.vitoria) else {
                continue;
            };
            commands.push(Command::Emit {
                priority: prioridade(world, |k| k == clube),
                kind: GameEventKind::LiderGarantido {
                    fase,
                    grupo,
                    clube,
                    titulo: decide,
                },
            });
            commands.push(Command::MarcarLiderGarantido {
                temporada,
                fase,
                grupo,
            });
        }
    }
    Ok(commands)
}

#[cfg(test)]
#[path = "encerramento_tests.rs"]
mod tests;
