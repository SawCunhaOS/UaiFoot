//! Frente SB (decisao do usuario, 17/12/2026): os clubes estrangeiros sem
//! liga (os gerados no `new_game`, story 13.1, e os reais so das
//! continentais, `so_continental` da frente SD) ganham uma liga propria.
//!
//! Antes eles so jogavam as continentais: sem bilheteria de liga, com a
//! receita quase toda em cota continental. A liga e criada no `new_game`,
//! depois dos clubes gerados, e vale para todo pack (o de exemplo, o do
//! Brasfoot e o dos dados reais), porque esses clubes so existem no core.
//! Deterministica: os paises em ordem de [`NationId`] e os clubes em ordem de
//! [`ClubId`].

use std::collections::BTreeMap;

use uaifoot_rules::{
    CompetitionDef, Confederation, DiaDoAno, EntrySource, LeagueDef, PointsDef, PreferredWeekday,
    ScheduleWindow, StageDef, Tiebreaker, Turnos,
};

use crate::{ClubId, Competition, CompetitionId, CoreError, NationId, Slug, World};

/// Um pais com ao menos tantos clubes sem liga tem a liga so dele; os de
/// menos se juntam numa liga da confederacao. Com 4, o turno e returno da
/// 6 rodadas, o minimo para a liga valer como campeonato.
pub const MIN_CLUBES_LIGA_PROPRIA: usize = 4;

/// A divisao das ligas criadas: a de baixo (5), fora da piramide nacional.
/// Nao da vaga continental (`ligas_continentais` so le a divisao 1), nem
/// meta de acesso ou de queda no patrocinio (so da 2 a 4), e paga a
/// premiacao por colocacao da divisao 5.
pub const DIVISAO_LIGA_PROPRIA: u8 = 5;

/// Ate tantas rodadas, so no fim de semana (como a Serie D do pack de
/// exemplo); acima, qualquer dia, com 2 dias entre elas.
const RODADAS_FIM_DE_SEMANA: usize = 36;

/// O `id` da liga propria dos avulsos da `confederacao`
/// (`liga-ext-<confederacao>`) e o prefixo das ligas dos paises dela
/// (`liga-ext-<confederacao>-<pais>`).
fn id_da_liga_propria(confederacao: Confederation) -> String {
    format!("{PREFIXO}{confederacao:?}").to_lowercase()
}

/// O comeco do `id` de toda liga propria.
const PREFIXO: &str = "liga-ext-";

/// A `def` e uma liga propria de estrangeiros? O calendario a agenda por
/// ultimo e fora das datas continentais.
pub fn eh_liga_propria(def: &CompetitionDef) -> bool {
    def.id.starts_with(PREFIXO)
}

/// Cria as ligas dos clubes estrangeiros sem liga e as poe no calendario.
/// Um pais com [`MIN_CLUBES_LIGA_PROPRIA`] ou mais tem a sua
/// (`liga-ext-<confederacao>-<pais>`, "Liga <pais>"); os outros de cada
/// confederacao jogam juntos (`liga-ext-<confederacao>`), se forem ao menos
/// 2. Um clube sozinho na confederacao fica sem liga.
pub fn criar_ligas_estrangeiras(world: &mut World) -> Result<(), CoreError> {
    let mut por_pais: BTreeMap<NationId, Vec<ClubId>> = BTreeMap::new();
    for &id in &world.clubes_estrangeiros {
        let clube = world.clubes.get(id)?;
        if clube.origem.is_some() {
            por_pais.entry(clube.pais).or_default().push(id);
        }
    }
    let mut avulsos: BTreeMap<Confederation, Vec<ClubId>> = BTreeMap::new();
    let mut ligas: Vec<(String, String, Vec<ClubId>)> = Vec::new();
    for (pais, mut clubes) in por_pais {
        clubes.sort_unstable();
        let selecao = world.selecoes.get(pais)?;
        let Some(conf) = selecao.confederacao else {
            continue;
        };
        if clubes.len() >= MIN_CLUBES_LIGA_PROPRIA {
            let slug = selecao.origem.as_ref().ok_or(CoreError::InvalidRange)?;
            let nome = world.nomes.get(selecao.nome)?;
            ligas.push((
                format!("{}-{}", id_da_liga_propria(conf), slug.as_str()),
                format!("Liga {nome}"),
                clubes,
            ));
        } else {
            avulsos.entry(conf).or_default().extend(clubes);
        }
    }
    // ponytail: o clube sozinho na confederacao fica so com as continentais;
    // juntar confederacoes daria liga de outro continente
    for (conf, mut clubes) in avulsos.into_iter().filter(|(_, c)| c.len() >= 2) {
        clubes.sort_unstable();
        ligas.push((id_da_liga_propria(conf), format!("Liga {conf:?}"), clubes));
    }
    for (id, nome, clubes) in ligas {
        let participantes = clubes
            .iter()
            .map(|&c| {
                let clube = world.clubes.get(c)?;
                let origem = clube.origem.as_ref().ok_or(CoreError::InvalidRange)?;
                Ok(origem.as_str().to_owned())
            })
            .collect::<Result<Vec<_>, CoreError>>()?;
        let def = definicao(&id, nome, world.season, participantes);
        let competicao = CompetitionId(world.ids.competition);
        world.competicoes.insert(
            competicao,
            Competition {
                origem: Some(Slug::try_from(id.clone())?),
                def,
            },
        )?;
        world.ids.competition = world
            .ids
            .competition
            .checked_add(1)
            .ok_or(CoreError::InvalidRange)?;
        world.calendario.competicoes.push(id);
    }
    Ok(())
}

/// A liga de pontos corridos em turno e returno dos `participantes`, de
/// abril a dezembro, sem zonas: os mesmos clubes todo ano (`renovacao`
/// vazia, como os estaduais do pack).
fn definicao(id: &str, nome: String, temporada: u16, participantes: Vec<String>) -> CompetitionDef {
    let n = participantes.len();
    let rodadas = 2 * (n + n % 2 - 1);
    let fim_de_semana = rodadas <= RODADAS_FIM_DE_SEMANA;
    let liga = LeagueDef {
        entrada: EntrySource::Fixed(u16::try_from(n).unwrap_or(u16::MAX)),
        turnos: Turnos::TurnoEReturno,
        datas: Vec::new(),
        pontos: PointsDef::default(),
        desempates: vec![
            Tiebreaker::Points,
            Tiebreaker::Wins,
            Tiebreaker::GoalDiff,
            Tiebreaker::GoalsFor,
            Tiebreaker::DrawLot,
        ],
        zonas: Vec::new(),
        premios: Vec::new(),
        folga_prevista: n % 2 == 1,
        zera_pontos: true,
    };
    CompetitionDef {
        id: id.to_owned(),
        nome,
        regras: "padrao".to_owned(),
        participantes,
        estado: None,
        serie: None,
        renovacao: None,
        valid_from: temporada,
        valid_until: None,
        var_disponivel: false,
        var_padrao_ativo: false,
        impedimento_semiautomatico: false,
        var_revisa_escanteio: false,
        // as continentais jogam no meio da semana; a liga, no fim dela
        window: Some(ScheduleWindow {
            start: DiaDoAno { mes: 4, dia: 5 },
            end: DiaDoAno { mes: 12, dia: 13 },
            preferred: if fim_de_semana {
                PreferredWeekday::Weekend
            } else {
                PreferredWeekday::Any
            },
            min_gap_days: if fim_de_semana { 3 } else { 2 },
        }),
        world_cup_pause: false,
        exclude_continental: false,
        virada: None,
        divisao: Some(DIVISAO_LIGA_PROPRIA),
        fases: vec![StageDef::League(liga)],
    }
}
