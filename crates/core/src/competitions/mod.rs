//! Competicoes: calendario de partidas, motores de pontos corridos e de
//! mata-mata e os sistemas do ciclo diario que os ligam ao [`World`].

pub mod calendar;
pub mod knockout;
pub mod league;

use std::collections::BTreeMap;

use uaifoot_rules::{CompetitionDef, StageDef};

pub use calendar::{Fixture, TipoPartida, partidas_do_dia};
pub use knockout::{
    Chave, Confronto, Desempate, agregado, comandos_da_rodada, desempate_da_partida, resolve_tie,
    sortear_chave,
};
pub(crate) use knockout::{apurar_confronto, check_chave};
pub(crate) use league::check_clubes;
pub use league::{
    Artilheiro, FaseId, LeagueRecord, Liga, Linha, PartidaLiga, Rodada, artilharia, classificar,
    comandos_de_calendario, gerar_rodadas,
};

use crate::{ClubId, Command, CoreError, Date, Stage, Sumula, System, SystemTag, World};

/// Na primeira etapa do dia, abre cada fase vigente do calendario: a liga que
/// ainda nao foi aberta no ano (partidas e classificacao zerada) e a proxima
/// rodada de cada chave eliminatoria cuja anterior ja tem os vencedores. Roda
/// antes do `MatchDay` para que um jogo no proprio dia seja disputado.
pub struct AberturaDeLigas {
    pub seed: u64,
}

impl System for AberturaDeLigas {
    fn stage(&self) -> Stage {
        Stage::ComandosDoUsuario
    }

    fn tag(&self) -> SystemTag {
        SystemTag::Sorteio
    }

    fn run(&self, world: &World) -> Vec<Command> {
        let Ok(temporada) = u16::try_from(world.data.year()) else {
            return Vec::new();
        };
        let mut commands = Vec::new();
        for (id, competicao) in world.competicoes.iter() {
            let def = &competicao.def;
            if !def.vigente(temporada) || !world.calendario.competicoes.contains(&def.id) {
                continue;
            }
            for (indice, stage) in (0..).zip(&def.fases) {
                let fase = FaseId {
                    competicao: id,
                    fase: indice,
                };
                if !matches!(stage, StageDef::League(_)) {
                    // mesma tolerancia da liga: a fase incoerente fica sem abrir
                    if let Ok(rodada) = comandos_da_rodada(world, self.seed, fase, temporada) {
                        commands.extend(rodada);
                    }
                    continue;
                }
                if world
                    .ligas
                    .get(&fase)
                    .is_some_and(|l| l.temporada >= temporada)
                {
                    continue;
                }
                // ponytail: o pack ja foi validado; um mundo incoerente so deixa a
                // fase sem abrir. Vira evento quando houver relatorio de erros.
                if let Ok(abertura) = abrir(world, self.seed, fase, temporada) {
                    commands.extend(abertura);
                }
            }
        }
        commands
    }
}

/// Os comandos que abrem `fase` em `temporada`; vazio se a primeira rodada ja
/// passou (a liga fica para o ano seguinte).
fn abrir(
    world: &World,
    seed: u64,
    fase: FaseId,
    temporada: u16,
) -> Result<Vec<Command>, CoreError> {
    let def = world.liga_def(fase)?;
    let competicao = &world.competicoes.get(fase.competicao)?.def;
    let datas = def
        .datas
        .iter()
        .map(|d| Date::new(i32::from(temporada), d.mes, d.dia))
        .collect::<Result<Vec<_>, _>>()?;
    if datas.first().is_none_or(|&primeira| world.data > primeira) {
        return Ok(Vec::new());
    }
    let clubes = participantes(world, competicao)?;
    let rodadas = gerar_rodadas(def, &clubes, &datas, seed, fase)?;
    let mut commands = comandos_de_calendario(&rodadas, &competicao.regras, fase)?;
    commands.push(Command::AbrirFase {
        fase,
        temporada,
        clubes,
    });
    Ok(commands)
}

/// Os clubes dos `participantes`, na ordem do pack.
fn participantes(world: &World, def: &CompetitionDef) -> Result<Vec<ClubId>, CoreError> {
    let por_origem: BTreeMap<&str, ClubId> = world
        .clubes
        .iter()
        .filter_map(|(id, c)| Some((c.origem.as_ref()?.as_str(), id)))
        .collect();
    def.participantes
        .iter()
        .map(|p| {
            por_origem
                .get(p.as_str())
                .copied()
                .ok_or(CoreError::InvalidCompetition {
                    motivo: "participante sem clube no mundo",
                })
        })
        .collect()
}

/// No `PostMatch`, leva cada jogo de liga encerrado no dia para a classificacao
/// e a artilharia, e avanca o vencedor de cada confronto eliminatorio decidido.
pub struct RegistroDeLigas;

impl System for RegistroDeLigas {
    fn stage(&self) -> Stage {
        Stage::PostMatch
    }

    fn tag(&self) -> SystemTag {
        SystemTag::Sorteio
    }

    fn run(&self, world: &World) -> Vec<Command> {
        world
            .pos_jogo
            .iter()
            .filter_map(|sumula| registro(world, sumula))
            .collect()
    }
}

fn registro(world: &World, sumula: &Sumula) -> Option<Command> {
    let fixture = world.partidas.get(sumula.partida).ok()?;
    let fase = fixture.fase?;
    let resultado = fixture.resultado.as_ref()?;
    if world.chave_def(fase).is_ok() {
        // a ida nao decide: `apurar_confronto` so aceita o jogo decisivo
        let vencedor = apurar_confronto(world, fase, sumula.partida).ok()?;
        return Some(Command::AvancarVencedor {
            fase,
            partida: sumula.partida,
            vencedor,
        });
    }
    let mut jogo = LeagueRecord::default();
    // em erro o registro vai vazio e o `apply` o recusa: nada some em silencio
    let _ = world.liga_def(fase).and_then(|def| {
        let liga = world.ligas.get(&fase).ok_or(CoreError::NotFound {
            kind: "Liga",
            id: fase.competicao.0,
        })?;
        jogo.registrar(
            def,
            &liga.clubes,
            (fixture.mandante, fixture.visitante),
            resultado,
            &sumula.atuacoes,
        )
    });
    Some(Command::RegistrarJogoLiga {
        fase,
        partida: sumula.partida,
        jogo,
    })
}
