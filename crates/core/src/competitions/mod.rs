//! Competicoes: calendario de partidas, motores de pontos corridos, grupos e
//! mata-mata e os sistemas do ciclo diario que os ligam ao [`World`].

pub mod calendar;
pub mod cbf_ranking;
pub mod continental;
pub mod groups;
pub mod history;
pub mod knockout;
pub mod league;
pub mod season_rollover;

use uaifoot_rules::StageDef;

pub use calendar::{
    Agenda, CalendarError, FaseAgendada, Fixture, TipoPartida, agenda_do_mundo, agendar,
    partidas_do_dia,
};
pub(crate) use calendar::{barrados, datas_da_fase, fatia};
pub use cbf_ranking::pontos_ponderados;
pub use continental::classificacao_estrangeira;
pub use groups::{Candidato, formar_grupos, gerar_rodadas_de_grupos};
pub(crate) use groups::{conferir_grupos, herdar_campanha, resolver_entrada};
pub use history::{
    ClubStats, CompetitionSummary, FullSeasonHistory, SeasonArchive, SeasonSummary,
    TEMPORADAS_COMPLETAS, plan_compaction,
};
pub use knockout::{
    Chave, Confronto, Desempate, agregado, comandos_da_rodada, desempate_da_partida, resolve_tie,
    sortear_chave,
};
pub(crate) use knockout::{apurar_confronto, check_chave};
pub(crate) use league::check_clubes;
pub use league::{
    Artilheiro, FaseId, LeagueRecord, Liga, Linha, PartidaLiga, Rodada, artilharia, classificar,
    classificar_fase, comandos_de_calendario, gerar_rodadas,
};

pub(crate) use season_rollover::cabem;
pub use season_rollover::{
    ROLLOVER_ORDER, RolloverStep, VagasContinentais, Virada, run_virada, select_def,
};

use crate::{
    Command, CoreError, Date, Stage, Sumula, System, SystemTag, World,
    schedule_fifa_window_fixtures,
};

/// Na primeira etapa do dia, abre cada fase vigente do calendario cuja origem
/// ja terminou: a liga ou os grupos ainda nao abertos no ano e a proxima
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
        let vale = |def: &uaifoot_rules::CompetitionDef| {
            def.vigente(temporada) && world.calendario.competicoes.contains(&def.id)
        };
        // ponytail: recalculada a cada dia, e so se alguma fase nao traz datas;
        // guardar no World se o perfil da Story 3.9 apontar
        let aloca = world
            .competicoes
            .iter()
            .any(|(_, c)| vale(&c.def) && c.def.fases.iter().any(|f| f.datas().is_empty()));
        // o pack validate ja garantiu as datas: um mundo incoerente so deixa as
        // fases sem datas por abrir
        let agenda = if aloca {
            agenda_do_mundo(world, temporada).unwrap_or_default()
        } else {
            Agenda::new()
        };
        let mut commands = Vec::new();
        // as selecoes sem jogo ganham amistosos no primeiro dia de cada janela FIFA
        for &janela in &world.calendario.fifa_windows {
            let abre = Date::new(i32::from(temporada), janela.start.mes, janela.start.dia);
            if abre.is_ok_and(|d| d == world.data) {
                commands.extend(schedule_fifa_window_fixtures(world, janela, self.seed));
            }
        }
        for (id, competicao) in world.competicoes.iter() {
            let def = &competicao.def;
            if !vale(def) {
                continue;
            }
            for (indice, stage) in (0..).zip(&def.fases) {
                let fase = FaseId {
                    competicao: id,
                    fase: indice,
                };
                if stage.eliminatoria().is_some() {
                    // mesma tolerancia da liga: a fase incoerente fica sem abrir
                    if let Ok(rodada) =
                        comandos_da_rodada(world, self.seed, fase, temporada, &agenda)
                    {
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
                if let Ok(abertura) = abrir(world, self.seed, fase, temporada, &agenda) {
                    commands.extend(abertura);
                }
            }
        }
        commands
    }
}

/// Os comandos que abrem `fase` em `temporada`; vazio se a origem ainda nao
/// terminou ou se a primeira rodada ja passou (a fase fica para o ano
/// seguinte).
fn abrir(
    world: &World,
    seed: u64,
    fase: FaseId,
    temporada: u16,
    agenda: &Agenda,
) -> Result<Vec<Command>, CoreError> {
    let def = world.liga_def(fase)?;
    let competicao = &world.competicoes.get(fase.competicao)?.def;
    let datas = datas_da_fase(world, fase, temporada, agenda)?;
    if datas.first().is_none_or(|&primeira| world.data > primeira) {
        return Ok(Vec::new());
    }
    let Some(clubes) = resolver_entrada(world, seed, competicao, &def.entrada, temporada)? else {
        return Ok(Vec::new());
    };
    let (grupos, rodadas) = match world.fase_def(fase)? {
        StageDef::Groups(g) => {
            // `datas` nao e vazia: a primeira foi conferida acima
            let grupos = match datas.first() {
                Some(&data) => groups::sortear_grupos(world, g, &clubes, data, seed, fase)?,
                None => return Ok(Vec::new()),
            };
            let rodadas = gerar_rodadas_de_grupos(g, &grupos, &datas, seed, fase)?;
            (grupos, rodadas)
        }
        _ => (Vec::new(), gerar_rodadas(def, &clubes, &datas, seed, fase)?),
    };
    let mut commands = comandos_de_calendario(&rodadas, &competicao.regras, fase)?;
    commands.push(Command::AbrirFase {
        fase,
        temporada,
        clubes,
        grupos,
    });
    Ok(commands)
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
