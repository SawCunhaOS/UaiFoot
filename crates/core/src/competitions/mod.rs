//! Competicoes: calendario de partidas, motor de pontos corridos e os sistemas
//! do ciclo diario que o ligam ao [`World`].

pub mod calendar;
pub mod league;

use std::collections::BTreeMap;

use uaifoot_rules::StageDef;

pub use calendar::{Fixture, TipoPartida, partidas_do_dia};
pub(crate) use league::check_clubes;
pub use league::{
    Artilheiro, FaseId, LeagueRecord, Liga, Linha, PartidaLiga, Rodada, artilharia, classificar,
    comandos_de_calendario, gerar_rodadas,
};

use crate::{ClubId, Command, CoreError, Date, Stage, Sumula, System, SystemTag, World};

/// Na primeira etapa do dia, abre cada fase de liga vigente do calendario que
/// ainda nao foi aberta no ano: cria as partidas e a classificacao zerada. Roda
/// antes do `MatchDay` para que uma rodada no proprio dia seja jogada.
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
            for (indice, StageDef::League(_)) in (0..).zip(&def.fases) {
                let fase = FaseId {
                    competicao: id,
                    fase: indice,
                };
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
    let por_origem: BTreeMap<&str, ClubId> = world
        .clubes
        .iter()
        .filter_map(|(id, c)| Some((c.origem.as_ref()?.as_str(), id)))
        .collect();
    let clubes = competicao
        .participantes
        .iter()
        .map(|p| {
            por_origem
                .get(p.as_str())
                .copied()
                .ok_or(CoreError::InvalidCompetition {
                    motivo: "participante sem clube no mundo",
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let rodadas = gerar_rodadas(def, &clubes, &datas, seed, fase)?;
    let mut commands = comandos_de_calendario(&rodadas, &competicao.regras, fase)?;
    commands.push(Command::AbrirFase {
        fase,
        temporada,
        clubes,
    });
    Ok(commands)
}

/// No `PostMatch`, leva cada jogo de liga encerrado no dia para a classificacao
/// e a artilharia.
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
