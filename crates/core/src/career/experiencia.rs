//! Experiencia do tecnico (Story 14.1, FR-34): a campanha de cada temporada
//! (jogos, resultados e nota media do time) e a evolucao anual dos atributos
//! pelos jogos e titulos, para o usuario e para a IA. Puro; so `apply` grava.

use std::collections::BTreeMap;

use crate::{ClubId, CoachId, Command, CoreError, Date, EmployerKind, World};

/// O que um tecnico fez numa temporada, somados os clubes e a selecao.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Campanha {
    pub jogos: u16,
    pub vitorias: u16,
    pub empates: u16,
    pub derrotas: u16,
    /// Soma das notas (meias estrelas) dos atletas do time nos jogos.
    pub soma_notas: u32,
    pub notas: u32,
}

impl Campanha {
    /// Aproveitamento em pontos-base (`10_000` = so vitorias).
    pub fn aproveitamento_bps(&self) -> u16 {
        let possiveis = u32::from(self.jogos) * 3;
        if possiveis == 0 {
            return 0;
        }
        let pontos = u32::from(self.vitorias) * 3 + u32::from(self.empates);
        // pontos <= possiveis: cabe em u16
        (pontos * 10_000 / possiveis) as u16
    }

    /// Nota media do time em centesimos (`650` = `6,50`); `0` sem notas.
    pub fn nota_media_centesimos(&self) -> u16 {
        if self.notas == 0 {
            return 0;
        }
        u16::try_from(self.soma_notas * 50 / self.notas).unwrap_or(u16::MAX)
    }
}

/// O clube (ou o time da selecao) de um vinculo.
pub(crate) fn clube_do_vinculo(world: &World, e: EmployerKind) -> Option<ClubId> {
    match e {
        EmployerKind::Clube(k) => Some(k),
        EmployerKind::Selecao(n) => world
            .clubes
            .iter()
            .find_map(|(k, c)| (c.selecao == Some(n)).then_some(k)),
    }
}

/// A campanha do tecnico na `temporada`: os jogos de cada contrato dele, dentro
/// da vigencia.
pub fn campanha(world: &World, coach: CoachId, temporada: u16) -> Campanha {
    campanhas(world, |d| d.year() == i32::from(temporada))
        .remove(&coach)
        .unwrap_or_default()
}

/// A campanha de cada tecnico nos jogos cuja data passa em `no_periodo`, numa
/// so varredura das partidas: cada lado vale para o tecnico com contrato no
/// dia.
// ponytail: so as partidas ainda no mundo; a virada a calcula antes da poda
pub fn campanhas(world: &World, no_periodo: impl Fn(Date) -> bool) -> BTreeMap<CoachId, Campanha> {
    let mut vinculos: BTreeMap<ClubId, Vec<(CoachId, Date, Date)>> = BTreeMap::new();
    for (_, k) in world.contratos.iter() {
        if let Some(clube) = clube_do_vinculo(world, k.employer) {
            vinculos
                .entry(clube)
                .or_default()
                .push((k.coach_id, k.start_date, k.end_date));
        }
    }
    let mut out: BTreeMap<CoachId, Campanha> = BTreeMap::new();
    for (_, f) in world.partidas.iter() {
        let Some(r) = &f.resultado else { continue };
        if !no_periodo(f.data) {
            continue;
        }
        for (clube, pro, contra) in [
            (f.mandante, r.gols_mandante, r.gols_visitante),
            (f.visitante, r.gols_visitante, r.gols_mandante),
        ] {
            let Some(&(coach, _, _)) = vinculos.get(&clube).and_then(|v| {
                v.iter()
                    .find(|(_, de, ate)| *de <= f.data && f.data <= *ate)
            }) else {
                continue;
            };
            let c = out.entry(coach).or_default();
            c.jogos = c.jogos.saturating_add(1);
            let n = match pro.cmp(&contra) {
                std::cmp::Ordering::Greater => &mut c.vitorias,
                std::cmp::Ordering::Equal => &mut c.empates,
                std::cmp::Ordering::Less => &mut c.derrotas,
            };
            *n = n.saturating_add(1);
            // ponytail: o time pelo elenco atual; gravar o clube na nota se
            // as transferencias distorcerem a media
            let Ok(elenco) = world.clubes.get(clube) else {
                continue;
            };
            for nota in &f.notas {
                let do_time = elenco.profissionais.contains(&nota.player_id)
                    || elenco.juniores.contains(&nota.player_id);
                if let (true, Some(hs)) = (do_time, nota.half_stars) {
                    c.soma_notas = c.soma_notas.saturating_add(u32::from(hs));
                    c.notas = c.notas.saturating_add(1);
                }
            }
        }
    }
    out
}

/// Os titulos da temporada de cada tecnico, pelos campeoes de `campeoes`: vale
/// o tecnico do clube na virada.
pub(crate) fn titulos_por_tecnico(
    world: &World,
    campeoes: impl IntoIterator<Item = ClubId>,
) -> BTreeMap<CoachId, u16> {
    let mut t = BTreeMap::new();
    for clube in campeoes {
        if let Ok(c) = world.clubes.get(clube) {
            let n: &mut u16 = t.entry(c.tecnico).or_default();
            *n = n.saturating_add(1);
        }
    }
    t
}

/// K6: cada titulo da temporada `resumo` no historico do tecnico do campeao
/// na virada, com o clube e a competicao.
pub(crate) fn comandos_conquistas(
    world: &World,
    resumo: &crate::competitions::SeasonSummary,
) -> Vec<Command> {
    resumo
        .competitions
        .iter()
        // frente C1: a que acabou antes da virada ja registrou o titulo, com o
        // tecnico daquele dia
        .filter(|&(&competicao, _)| !world.historico.decidido.encerrada(resumo.year, competicao))
        .flat_map(|(&competicao, c)| {
            let Some(clube) = c.campeao else {
                return Vec::new();
            };
            // item 15 da 4.3: o titulo tambem no historico dos jogadores
            let mut out: Vec<Command> =
                super::premios::comandos_titulo_jogadores(world, resumo.year, competicao, clube)
                    .into_iter()
                    .collect();
            let coach = world.clubes.get(clube).map(|k| k.tecnico);
            if let Ok(coach) = coach
                && world.tecnicos.get(coach).is_ok()
            {
                out.push(Command::Carreira(
                    super::painel::ComandoCarreira::RegistrarTitulo {
                        coach,
                        temporada: resumo.year,
                        titulo: crate::TituloTecnico { competicao, clube },
                    },
                ));
            }
            out
        })
        .collect()
}

/// Os pontos de atributo de cada tecnico na virada: jogos e titulos da
/// temporada pelas regras. Tecnico sem ponto fica de fora. Os do tecnico do
/// usuario com ficha vao para o saldo livre (K3), que ele distribui na tela de
/// Carreira; os da IA sobem sozinhos.
pub fn comandos_evolucao(world: &World, titulos: &BTreeMap<CoachId, u16>) -> Vec<Command> {
    let Ok(r) = world.regras_carreira() else {
        return Vec::new();
    };
    let temporada = campanhas(world, |d| d.year() == i32::from(world.season));
    let usuario = world
        .tecnico_do_usuario()
        .filter(|&k| world.tecnicos.get(k).is_ok_and(|t| t.ficha.is_some()));
    world
        .tecnicos
        .iter()
        .filter_map(|(coach, _)| {
            let jogos = temporada.get(&coach).map_or(0, |c| c.jogos);
            let t = titulos.get(&coach).copied().unwrap_or(0);
            let pontos = r.evolucao.pontos(jogos, t);
            (pontos > 0).then(|| {
                if Some(coach) == usuario {
                    Command::Carreira(super::painel::ComandoCarreira::GanharPontos { pontos })
                } else {
                    Command::EvoluirTecnico { coach, pontos }
                }
            })
        })
        .collect()
}

/// O que a carreira faz na virada da temporada [`World::season`]: a evolucao
/// dos tecnicos e os premios do ano. `seed` e a dos sorteios de desempate.
pub fn comandos_da_virada(world: &World, seed: u64) -> Result<Vec<Command>, CoreError> {
    let resumo = crate::competitions::history::encerrar_temporada(world, seed, world.season)?;
    let campeoes = resumo
        .summary
        .competitions
        .values()
        .filter_map(|c| c.campeao);
    let titulos = titulos_por_tecnico(world, campeoes);
    let mut comandos = comandos_evolucao(world, &titulos);
    comandos.extend(comandos_conquistas(world, &resumo.summary));
    let usuario = world
        .tecnico_do_usuario()
        .map(|k| campanhas(world, |d| d.year() == i32::from(world.season)).remove(&k));
    if let Some(c) = usuario {
        comandos.extend(super::historico::registrar_temporada(
            world,
            &resumo.summary,
            c.unwrap_or_default(),
        ));
    }
    comandos.extend(super::premios::premios_anuais(
        world,
        &resumo.summary,
        &titulos,
    ));
    Ok(comandos)
}

#[cfg(test)]
#[path = "experiencia_tests.rs"]
pub(crate) mod tests;
