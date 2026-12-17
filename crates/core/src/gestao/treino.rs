//! Story 10.4: plano semanal de treino, treinos individuais e o efeito diário.
//!
//! O treino roda na etapa `PostMatch`, dona da condição e da lesão (AD-2): nos
//! dias em que o clube não joga, cada atleta apto treina a atividade do dia.
//!
//! ponytail: efeitos e chances fixos aqui; vão para o `RuleSet` quando o
//! balanceamento pedir.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::rng::{Sampling, SeedTree};
use crate::{
    AjusteJogador, ClubId, Command, Date, GameEventKind, Player, PlayerId, Ref, Stage, System,
    SystemTag, World, apto, par_map_sorted,
};

#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Intensidade {
    Leve,
    #[default]
    Normal,
    Forte,
}

/// O que o elenco faz num dia sem jogo.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Atividade {
    Fisico,
    Tatico,
    Tecnico,
    BolasParadas,
    Recuperacao,
    Folga,
}

/// Grupo de atributos que o treino desenvolve.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum GrupoTreino {
    Fisico,
    Tecnico,
    Mental,
}

impl GrupoTreino {
    pub const ALL: [Self; 3] = [Self::Fisico, Self::Tecnico, Self::Mental];

    fn indice(self) -> usize {
        self as usize
    }
}

/// O plano do clube; o dia de jogo é sempre fixo (não se treina).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PlanoTreino {
    pub intensidade: Intensidade,
    /// De segunda a domingo.
    pub semana: [Atividade; 7],
    /// Foco individual de cada atleta, somado ao treino do dia.
    pub individuais: BTreeMap<PlayerId, GrupoTreino>,
}

impl Default for PlanoTreino {
    /// A política padrão: um plano equilibrado.
    fn default() -> Self {
        use Atividade::*;
        Self {
            intensidade: Intensidade::Normal,
            semana: [
                Recuperacao,
                Fisico,
                Tatico,
                Tecnico,
                BolasParadas,
                Tatico,
                Folga,
            ],
            individuais: BTreeMap::new(),
        }
    }
}

/// Pontos de treino de um atleta na temporada, por [`GrupoTreino`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct PontosTreino {
    pub temporada: u16,
    pub pontos: [u16; 3],
}

/// Pontos de um grupo na temporada que valem +1 nos atributos dele na virada.
pub const PONTOS_POR_EVOLUCAO: u16 = 250;

/// Efeito de um dia de treino num atleta.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct EfeitoDia {
    pub condicao: i64,
    pub moral: i64,
    pub pontos: [u16; 3],
    /// Chance de lesão no treino, em pontos-base com condição cheia.
    pub risco_bps: u32,
}

/// O efeito de `atividade` em `intensidade`, sem o foco individual.
pub fn efeito(atividade: Atividade, intensidade: Intensidade) -> EfeitoDia {
    let k = match intensidade {
        Intensidade::Leve => 1,
        Intensidade::Normal => 2,
        Intensidade::Forte => 3,
    };
    let mut e = EfeitoDia::default();
    match atividade {
        Atividade::Fisico => {
            e.condicao = -2 * k - i64::from(k == 3);
            e.pontos[GrupoTreino::Fisico.indice()] = 2 * k as u16;
            e.risco_bps = [0, 0, 4, 25][k as usize];
        }
        Atividade::Tatico => {
            e.condicao = -k;
            e.pontos[GrupoTreino::Mental.indice()] = 2 * k as u16;
        }
        Atividade::Tecnico => {
            e.condicao = -k;
            e.pontos[GrupoTreino::Tecnico.indice()] = 2 * k as u16;
        }
        Atividade::BolasParadas => {
            e.condicao = -1;
            e.pontos[GrupoTreino::Tecnico.indice()] = k as u16;
            e.pontos[GrupoTreino::Mental.indice()] = k as u16;
        }
        Atividade::Recuperacao => e.condicao = 2 + k,
        Atividade::Folga => {
            e.condicao = 4;
            e.moral = 1;
        }
    }
    e
}

/// O plano em vigor do clube: o do auxiliar (delegado), o definido ou o padrão.
pub fn plano_do_clube(world: &World, clube: ClubId) -> PlanoTreino {
    if world.gestao.treino_delegado.contains(&clube) {
        return plano_do_auxiliar(world, clube);
    }
    world
        .gestao
        .treinos
        .get(&clube)
        .cloned()
        .unwrap_or_default()
}

/// Abaixo desta condição média o auxiliar alivia a carga.
const AUXILIAR_CONDICAO_LEVE: u32 = 80;

/// FR-56: o plano que o auxiliar monta para os próximos sete dias a partir do
/// padrão: recuperação no dia seguinte a um jogo, bolas paradas na véspera e
/// intensidade leve com o elenco cansado.
// ponytail: regra fixa e curta; pesos no `RuleSet` quando o balanceamento pedir
pub fn plano_do_auxiliar(world: &World, clube: ClubId) -> PlanoTreino {
    let mut plano = PlanoTreino::default();
    let jogos: BTreeSet<Date> = world
        .partidas
        .iter()
        .filter(|(_, f)| f.mandante == clube || f.visitante == clube)
        .map(|(_, f)| f.data)
        .collect();
    let joga = |d: Result<Date, _>| d.is_ok_and(|d| jogos.contains(&d));
    for n in 0..7 {
        let Ok(d) = world.data.add_days(n) else {
            continue;
        };
        let dia = &mut plano.semana[d.weekday() as usize];
        if joga(d.add_days(-1)) {
            *dia = Atividade::Recuperacao;
        } else if joga(d.add_days(1)) {
            *dia = Atividade::BolasParadas;
        }
    }
    let condicoes: Vec<u32> = world
        .clubes
        .get(clube)
        .map(|c| {
            c.profissionais
                .iter()
                .filter_map(|&id| world.jogadores.get(id).ok())
                .map(|p| u32::from(p.estado.condicao))
                .collect()
        })
        .unwrap_or_default();
    let media = condicoes.iter().sum::<u32>() / condicoes.len().max(1) as u32;
    if !condicoes.is_empty() && media < AUXILIAR_CONDICAO_LEVE {
        plano.intensidade = Intensidade::Leve;
    }
    plano
}

/// A atividade do plano na `data`.
pub fn atividade_em(plano: &PlanoTreino, data: Date) -> Atividade {
    plano.semana[data.weekday() as usize]
}

/// Os pares `(clube, data)` com partida de `inicio` a `fim`.
fn jogos_entre(world: &World, inicio: Date, fim: Date) -> BTreeSet<(ClubId, Date)> {
    world
        .partidas
        .iter()
        .filter(|(_, f)| (inicio..=fim).contains(&f.data))
        .flat_map(|(_, f)| [(f.mandante, f.data), (f.visitante, f.data)])
        .collect()
}

/// O treino do dia. A seed vem de fora do [`World`].
pub struct Treinos {
    pub seed: u64,
}

const PROPOSITO_LESAO_TREINO: u32 = 1;

impl System for Treinos {
    fn stage(&self) -> Stage {
        Stage::PostMatch
    }

    fn tag(&self) -> SystemTag {
        SystemTag::Treino
    }

    fn run(&self, world: &World) -> Vec<Command> {
        let (Ok(desde), Ok(semana)) = (world.data.add_days(1), world.data.add_days(-6)) else {
            return Vec::new();
        };
        let jogos = jogos_entre(world, semana, world.data);
        // item L: o clube não visto treina só no seu dia da semana
        let clubes: Vec<ClubId> = world
            .clubes
            .iter()
            .filter(|&(id, c)| c.selecao.is_none() && crate::indices::roda_hoje(world, id))
            .map(|(id, _)| id)
            .collect();
        // um clube por vez em paralelo (AD-10), em ordem de ID: a saida
        // concatenada e a mesma da serial. Perf item M: o elenco sai num
        // `AjustarJogadores` so; lesoes e eventos seguem avulsos (sao raros)
        par_map_sorted(&clubes, |&clube_id| {
            let mut out = Vec::new();
            let Ok(clube) = world.clubes.get(clube_id) else {
                return out;
            };
            let mut lote = Vec::new();
            let plano = plano_do_clube(world, clube_id);
            // story 12.2: o CT soma pontos em cada grupo treinado
            let ct = super::estadio::estadio(world, clube_id).ct;
            let extra = u16::from(ct) * super::estadio::regras(world).ct_pontos;
            // item L: o visto treina o dia; o não visto, de uma vez, os 7 dias
            // até hoje, somando pontos e moral de cada dia sem jogo (o que
            // daria treinando dia a dia). O risco de lesão também soma: a
            // chance de 7 dias com `p` pequeno (no máximo 25 bps) é ~`7p`. A
            // condição não soma: a recuperação diária (até 100) devolve o
            // gasto de cada dia, então só o treino de hoje pesa nela.
            let dias = if crate::indices::visto(world, clube_id) {
                0
            } else {
                6
            };
            let mut base = EfeitoDia::default();
            let mut treinados = 0u16;
            for d in (0..=dias).filter_map(|k| world.data.add_days(-k).ok()) {
                if jogos.contains(&(clube_id, d)) {
                    continue;
                }
                let mut e = efeito(atividade_em(&plano, d), plano.intensidade);
                for p in e.pontos.iter_mut().filter(|p| **p > 0) {
                    *p = p.saturating_add(extra);
                }
                if d == world.data {
                    base.condicao = e.condicao;
                }
                base.moral += e.moral;
                for (b, p) in base.pontos.iter_mut().zip(e.pontos) {
                    *b = b.saturating_add(p);
                }
                base.risco_bps += e.risco_bps;
                treinados += 1;
            }
            if treinados == 0 {
                return out;
            }
            for &id in clube.profissionais.iter().chain(&clube.juniores) {
                let Ok(p) = world.jogadores.get(id) else {
                    continue;
                };
                if !apto(p, world.data) {
                    continue;
                }
                let mut e = base;
                if let Some(g) = plano.individuais.get(&id) {
                    e.pontos[g.indice()] = e.pontos[g.indice()].saturating_add(treinados);
                }
                let ajuste = treinar(world, self.seed, clube_id, id, p, e, desde, &mut out);
                if !ajuste.vazio() {
                    lote.push((id, ajuste));
                }
            }
            // a ordem entre o lote e as lesoes nao importa: a chave de
            // ordenacao separa os tipos de comando
            if !lote.is_empty() {
                out.push(Command::AjustarJogadores(lote));
            }
            out
        })
        .into_iter()
        .flatten()
        .collect()
    }
}

/// O treino de um atleta: o ajuste do dia vai para o lote do clube; a lesao
/// no treino e o evento dela saem em `out`.
#[expect(clippy::too_many_arguments)]
fn treinar(
    world: &World,
    seed: u64,
    clube: ClubId,
    id: PlayerId,
    p: &Player,
    e: EfeitoDia,
    desde: Date,
    out: &mut Vec<Command>,
) -> AjusteJogador {
    let ajuste = AjusteJogador {
        moral: e.moral,
        condicao: e.condicao,
        pontos: e.pontos,
        ..AjusteJogador::default()
    };
    if e.risco_bps == 0 {
        return ajuste;
    }
    // cansado treina pior: o risco dobra com a condição zerada
    let cansaco = u32::from(100u8.saturating_sub(p.estado.condicao));
    let chance = (e.risco_bps * (100 + cansaco) / 100).min(10_000) as u16;
    let mut rng = SeedTree::stream(
        seed,
        SystemTag::Treino,
        PROPOSITO_LESAO_TREINO,
        world.data,
        id.0,
        None,
    );
    let dias = match rng.chance_bps(chance) {
        Ok(true) => rng
            .range_inclusive(3, 30)
            .map_or(0, |d| d.unsigned_abs() as u16),
        _ => 0,
    };
    if dias > 0 {
        out.push(Command::Lesionar {
            jogador: Ref::Id(id),
            dias,
            desde,
        });
        out.push(Command::Emit {
            priority: super::prioridade_do_clube(world, clube),
            kind: GameEventKind::LesaoEmTreino {
                clube,
                jogador: id,
                dias,
            },
        });
    }
    ajuste
}

/// Até esta idade o treino soma ao ano (story 10.10): depois o atleta já
/// formado só mantém. Antes todo o elenco subia +1 por grupo ao ano até o
/// potencial, e o nível das divisões crescia sem parar.
pub const IDADE_MAX_BONUS: u8 = 23;

/// Os atributos de `p` com o bônus do treino da temporada: +1 em cada grupo
/// que juntou [`PONTOS_POR_EVOLUCAO`], sem passar do potencial, até os
/// [`IDADE_MAX_BONUS`] anos.
pub fn bonus_de_treino(
    world: &World,
    id: PlayerId,
    p: &Player,
    mut a: crate::Attributes,
) -> crate::Attributes {
    let Some(t) = world.gestao.treino_pontos.get(&id) else {
        return a;
    };
    if t.temporada != world.season || p.idade_em(world.data) > IDADE_MAX_BONUS {
        return a;
    }
    let teto = p.potencial.max(1);
    let sobe = |v: &mut u8| {
        if *v < teto {
            *v += 1;
        }
    };
    for g in GrupoTreino::ALL {
        if t.pontos[g.indice()] < PONTOS_POR_EVOLUCAO {
            continue;
        }
        match g {
            GrupoTreino::Fisico => {
                let f = &mut a.fisicos;
                [&mut f.velocidade, &mut f.resistencia, &mut f.forca]
                    .into_iter()
                    .for_each(sobe);
            }
            GrupoTreino::Tecnico => {
                let t = &mut a.tecnicos;
                [
                    &mut t.finalizacao,
                    &mut t.passe,
                    &mut t.drible,
                    &mut t.cruzamento,
                    &mut t.desarme,
                    &mut t.cabeceio,
                ]
                .into_iter()
                .for_each(sobe);
            }
            GrupoTreino::Mental => {
                let m = &mut a.mentais;
                [&mut m.posicionamento, &mut m.decisao]
                    .into_iter()
                    .for_each(sobe);
            }
        }
    }
    a
}

/// Um aviso do plano para o próximo jogo.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum AvisoTreino {
    /// Físico na véspera do jogo.
    FisicoNaVespera,
    /// Nenhum dia tático na semana.
    SemTatico,
    /// Intensidade forte com o time desgastado.
    ForteComTimeDesgastado,
}

/// O efeito previsto do plano até o próximo jogo do clube.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Previsao {
    pub proximo_jogo: Option<Date>,
    /// Condição média prevista dos profissionais aptos no dia do jogo.
    pub condicao_prevista: u8,
    pub condicao_atual: u8,
    pub avisos: Vec<AvisoTreino>,
}

/// Condição média dos profissionais aptos abaixo da qual o forte é arriscado.
pub const CONDICAO_DESGASTE: u8 = 80;

/// Prevê a condição média no próximo jogo com `plano`, dia a dia: ganho de
/// recuperação mais o efeito do treino.
pub fn prever(world: &World, clube: ClubId, plano: &PlanoTreino) -> Previsao {
    let proximo = world
        .partidas
        .iter()
        .filter(|(_, f)| {
            f.resultado.is_none()
                && f.data >= world.data
                && (f.mandante == clube || f.visitante == clube)
        })
        .map(|(_, f)| f.data)
        .min();
    let rules = &world.regras_jogadores.recuperacao;
    let elenco: Vec<&Player> = world.clubes.get(clube).map_or(Vec::new(), |c| {
        c.profissionais
            .iter()
            .filter_map(|&id| world.jogadores.get(id).ok())
            .filter(|p| apto(p, world.data))
            .collect()
    });
    let media = |cond: &[i64]| -> u8 {
        if cond.is_empty() {
            return 0;
        }
        (cond.iter().sum::<i64>() / cond.len() as i64).clamp(0, 100) as u8
    };
    let mut cond: Vec<i64> = elenco
        .iter()
        .map(|p| i64::from(p.estado.condicao))
        .collect();
    let atual = media(&cond);
    if let Some(jogo) = proximo {
        let mut dia = world.data;
        while dia < jogo {
            let e = efeito(atividade_em(plano, dia), plano.intensidade);
            for (c, p) in cond.iter_mut().zip(&elenco) {
                let idade = p.idade_em(world.data);
                let ganho = rules.ganho_condicao_para(p.atributos.fisicos.resistencia, idade);
                *c = (*c + i64::from(ganho) + e.condicao).clamp(0, 100);
            }
            let Ok(d) = dia.add_days(1) else { break };
            dia = d;
        }
    }
    let mut avisos = Vec::new();
    if let Some(vespera) = proximo.and_then(|j| j.add_days(-1).ok())
        && vespera >= world.data
        && atividade_em(plano, vespera) == Atividade::Fisico
    {
        avisos.push(AvisoTreino::FisicoNaVespera);
    }
    if !plano.semana.contains(&Atividade::Tatico) {
        avisos.push(AvisoTreino::SemTatico);
    }
    if plano.intensidade == Intensidade::Forte && atual < CONDICAO_DESGASTE {
        avisos.push(AvisoTreino::ForteComTimeDesgastado);
    }
    Previsao {
        proximo_jogo: proximo,
        condicao_prevista: media(&cond),
        condicao_atual: atual,
        avisos,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::match_sim::tests::world;
    use crate::{CoreError, apply};

    type TestResult = Result<(), CoreError>;

    fn semana(a: Atividade, intensidade: Intensidade) -> PlanoTreino {
        PlanoTreino {
            intensidade,
            semana: [a; 7],
            individuais: BTreeMap::new(),
        }
    }

    /// O mundo de teste sem as partidas de hoje: todos treinam.
    fn sem_jogos() -> Result<World, CoreError> {
        let mut w = world()?;
        w.partidas = Default::default();
        Ok(w)
    }

    #[test]
    fn the_default_plan_is_balanced_and_trains_everyone_without_a_match() -> TestResult {
        let mut w = sem_jogos()?;
        crate::indices::ver_todos(&mut w);
        let padrao = PlanoTreino::default();
        assert!(padrao.semana.contains(&Atividade::Tatico));
        assert!(padrao.semana.contains(&Atividade::Folga));
        let cmds = Treinos { seed: 1 }.run(&w);
        let treinaram: usize = cmds
            .iter()
            .map(|c| match c {
                Command::AjustarJogadores(lote) => {
                    lote.iter().filter(|(_, a)| a.pontos != [0; 3]).count()
                }
                _ => 0,
            })
            .sum();
        // a quinta-feira (16/01/2027) do plano padrão é técnico: 88 atletas pontuam
        assert_eq!(w.data.weekday(), crate::Weekday::Sabado);
        assert_eq!(treinaram, 88);
        // quem joga hoje não treina
        let mut w = world()?;
        crate::indices::ver_todos(&mut w);
        assert!(Treinos { seed: 1 }.run(&w).is_empty());
        Ok(())
    }

    #[test]
    fn heavy_physical_training_hurts_more_and_points_add_up() -> TestResult {
        let lesoes = |intensidade| -> Result<usize, CoreError> {
            let mut w = sem_jogos()?;
            w.gestao
                .treinos
                .insert(ClubId(0), semana(Atividade::Fisico, intensidade));
            let mut n = 0;
            for _ in 0..200 {
                n += Treinos { seed: 9 }
                    .run(&w)
                    .iter()
                    .filter(
                        |c| matches!(c, Command::Lesionar { jogador: Ref::Id(j), .. } if j.0 < 11),
                    )
                    .count();
                w.data = w.data.add_days(1)?;
            }
            Ok(n)
        };
        assert_eq!(lesoes(Intensidade::Leve)?, 0);
        assert!(lesoes(Intensidade::Forte)? > lesoes(Intensidade::Normal)?);

        let mut w = sem_jogos()?;
        for _ in 0..2 {
            apply(
                &mut w,
                Command::Gestao(super::super::ComandoGestao::Treinar {
                    jogador: PlayerId(0),
                    pontos: [PONTOS_POR_EVOLUCAO / 2, 1, 0],
                }),
            )?;
        }
        let p = w.jogadores.get(PlayerId(0))?.clone();
        let a = bonus_de_treino(&w, PlayerId(0), &p, p.atributos);
        // potencial 60 e atributos 60: o teto segura
        assert_eq!(a, p.atributos);
        let mut jovem = p.clone();
        jovem.potencial = 90;
        jovem.nascimento = Date::new(w.data.year() - 20, 1, 1)?;
        let a = bonus_de_treino(&w, PlayerId(0), &jovem, p.atributos);
        assert_eq!(a.fisicos.velocidade, 61);
        assert_eq!(a.tecnicos.passe, 60);
        // o formado só mantém
        let mut formado = jovem.clone();
        formado.nascimento = Date::new(w.data.year() - 27, 1, 1)?;
        let a = bonus_de_treino(&w, PlayerId(0), &formado, p.atributos);
        assert_eq!(a, p.atributos);
        Ok(())
    }

    #[test]
    fn the_forecast_warns_about_the_eve_and_a_tired_squad() -> TestResult {
        let mut w = world()?;
        // o jogo de hoje vira o de daqui a dois dias
        let depois = w.data.add_days(2)?;
        for n in 0..4 {
            w.partidas.get_mut(crate::MatchId(n))?.data = depois;
        }
        let plano = semana(Atividade::Fisico, Intensidade::Forte);
        let p = prever(&w, ClubId(0), &plano);
        assert_eq!(p.condicao_atual, 100);
        assert!(p.avisos.contains(&AvisoTreino::FisicoNaVespera));
        assert!(p.avisos.contains(&AvisoTreino::SemTatico));
        assert!(!p.avisos.contains(&AvisoTreino::ForteComTimeDesgastado));
        let leve = prever(
            &w,
            ClubId(0),
            &semana(Atividade::Recuperacao, Intensidade::Leve),
        );
        assert!(leve.condicao_prevista >= p.condicao_prevista);
        Ok(())
    }
}
