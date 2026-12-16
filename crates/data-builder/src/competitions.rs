//! Regulamentos das competicoes importadas do Brasfoot (I1 e I2): traduz os
//! campos do `.cfg` e do `.ces` em fases de [`CompetitionDef`]. O que nao tem
//! equivalente vira nota de "formato simplificado" no resumo.
//!
//! Interpretacao propria do UaiFoot: a semantica exata de `formula` e
//! `desempate` nao e documentada, e os codigos que nao se reconhecem viram o
//! formato padrao, com nota.

use std::collections::BTreeMap;

use uaifoot_pack::rules::{
    CompetitionDef, DiaDoAno, DrawConstraint, EliminationDef, EntrySource, GroupConstraint,
    GroupsDef, HomeRule, LeagueDef, LegMode, Pairing, PointsDef, PreferredWeekday, ScheduleWindow,
    StageDef, Tiebreaker, Turnos, ZoneDef, ZoneKind,
};

use crate::brasfoot::{BfLeagueConfig, BfStateDivision};

/// Motivo -> `id`s das competicoes simplificadas.
pub type Simplified = BTreeMap<String, Vec<String>>;

/// Datas que cabem com folga numa janela: com 3 dias entre rodadas (uma no
/// fim de semana e outra no meio) e, nas competicoes grandes, com 2 dias
/// (segunda, quarta e sexta, por exemplo).
const CAPACIDADE_NACIONAL: usize = 80;
const CAPACIDADE_NACIONAL_DENSA: usize = 125;
const CAPACIDADE_ESTADUAL: usize = 24;
const CAPACIDADE_ESTADUAL_DENSA: usize = 36;
/// Clubes por divisao de estadual.
pub const CLUBES_ESTADUAL: usize = 12;
/// Menor estadual gerado.
pub const MIN_ESTADUAL: usize = 4;

fn note(out: &mut Simplified, comp: &str, why: String) {
    out.entry(why).or_default().push(comp.to_owned());
}

const fn dia(mes: u8, dia: u8) -> DiaDoAno {
    DiaDoAno { mes, dia }
}

/// Janela da temporada nacional (abril a dezembro). Fim de semana so quando
/// todas as datas cabem neles: a alocacao e gulosa e o mata-mata precisa de
/// espaco depois da primeira fase.
pub fn janela_nacional(fases: &[StageDef]) -> ScheduleWindow {
    let n = datas(fases);
    janela((4, 1), (12, 20), n <= 36, n > CAPACIDADE_NACIONAL)
}

/// Story 20.1: a temporada europeia, de agosto a maio, com a virada em 30/06.
pub const VIRADA_EUROPEIA: DiaDoAno = dia(6, 30);

/// Janela das ligas no calendario europeu (agosto a maio), com a
/// [`VIRADA_EUROPEIA`].
pub fn janela_europeia(fases: &[StageDef]) -> ScheduleWindow {
    let n = datas(fases);
    janela((8, 10), (5, 25), n <= 36, n > CAPACIDADE_NACIONAL)
}

/// Janela dos estaduais (janeiro a marco), antes da temporada nacional.
pub fn janela_estadual(fases: &[StageDef]) -> ScheduleWindow {
    let n = datas(fases);
    janela((1, 15), (3, 29), n <= 10, n > CAPACIDADE_ESTADUAL)
}

/// `densa`: rodadas a cada 2 dias em vez de 3, antes de cortar fases.
fn janela(inicio: (u8, u8), fim: (u8, u8), fim_de_semana: bool, densa: bool) -> ScheduleWindow {
    ScheduleWindow {
        start: dia(inicio.0, inicio.1),
        end: dia(fim.0, fim.1),
        preferred: if fim_de_semana {
            PreferredWeekday::Weekend
        } else {
            PreferredWeekday::Any
        },
        min_gap_days: if densa { 2 } else { 3 },
    }
}

/// `desempate` 0: vitorias antes do saldo; 1: saldo antes das vitorias.
fn desempates(codigo: i32, comp: &str, out: &mut Simplified) -> Vec<Tiebreaker> {
    use Tiebreaker::{DrawLot, GoalDiff, GoalsFor, HeadToHead, Points, Wins};
    match codigo {
        1 => vec![Points, GoalDiff, Wins, GoalsFor, HeadToHead, DrawLot],
        0 => vec![Points, Wins, GoalDiff, GoalsFor, HeadToHead, DrawLot],
        outro => {
            note(
                out,
                comp,
                format!("desempate {outro} desconhecido: criterio padrao"),
            );
            vec![Points, Wins, GoalDiff, GoalsFor, HeadToHead, DrawLot]
        }
    }
}

fn zona(from_pos: u16, to_pos: u16, label: &str, kind: ZoneKind) -> ZoneDef {
    ZoneDef {
        from_pos,
        to_pos,
        label: label.to_owned(),
        kind,
    }
}

/// Acrescenta a zona se ela cabe em `1..=linhas` sem sobrepor as outras.
fn push_zona(zonas: &mut Vec<ZoneDef>, z: ZoneDef, linhas: u16) -> bool {
    let cabe = z.from_pos >= 1 && z.from_pos <= z.to_pos && z.to_pos <= linhas;
    let livre = zonas
        .iter()
        .all(|o| o.to_pos < z.from_pos || z.to_pos < o.from_pos);
    if cabe && livre {
        zonas.push(z);
    }
    cabe && livre
}

fn liga(n: u16, turnos: Turnos, desempates: Vec<Tiebreaker>) -> LeagueDef {
    LeagueDef {
        entrada: EntrySource::Fixed(n),
        turnos,
        datas: Vec::new(),
        pontos: PointsDef::default(),
        desempates,
        zonas: Vec::new(),
        premios: Vec::new(),
        folga_prevista: !n.is_multiple_of(2),
        zera_pontos: true,
    }
}

fn chave(comp: &str, de: u16, ate: u16, jogos: LegMode) -> EliminationDef {
    EliminationDef {
        entrada: EntrySource::FromOutcome {
            comp_id: comp.to_owned(),
            stage_idx: 0,
            from_rank: de,
            to_rank: ate,
        },
        jogos,
        mando: HomeRule::BetterSeed,
        sorteio: DrawConstraint::Seeded,
        datas: Vec::new(),
    }
}

/// Ida e volta pela maioria das `rodadas` primeiras posicoes; nota se variam.
fn legs(flags: &[bool], rodadas: usize, comp: &str, out: &mut Simplified) -> LegMode {
    let usadas = &flags[..rodadas.min(flags.len())];
    let ida_volta = usadas.iter().filter(|&&b| b).count();
    if ida_volta != 0 && ida_volta != usadas.len() {
        note(
            out,
            comp,
            "ida e volta varia por rodada do mata-mata: um modo so".to_owned(),
        );
    }
    if ida_volta * 2 > usadas.len() {
        LegMode::TwoLegs
    } else {
        LegMode::Single
    }
}

fn datas(fases: &[StageDef]) -> usize {
    fases.iter().map(StageDef::total_datas).sum()
}

/// Divisao nacional com `n` clubes (`2..=256`): as fases e as zonas.
/// `sobem`/`descem` sao as vagas de acesso e rebaixamento ja ajustadas a
/// piramide (0 = nenhuma).
pub fn national(
    comp: &str,
    n: u16,
    cfg: &BfLeagueConfig,
    sobem: u16,
    descem: u16,
    out: &mut Simplified,
) -> Vec<StageDef> {
    let turnos = match cfg.formula {
        0 => Turnos::TurnoEReturno,
        1 => Turnos::Unico,
        outra => {
            note(
                out,
                comp,
                format!("formula {outra} do .cfg sem equivalente: turno e returno"),
            );
            Turnos::TurnoEReturno
        }
    };
    if cfg.dois_turnos {
        note(
            out,
            comp,
            "dois turnos com campeao por turno: tabela unica".to_owned(),
        );
    }
    let mut primeira = liga(n, turnos, desempates(cfg.desempate, comp, out));

    // grupos
    let g = u16::try_from(cfg.n_grupos).unwrap_or(0);
    let mut grupos = None;
    if g >= 2 {
        if n.is_multiple_of(g) && n / g >= 2 {
            let pareamento = if cfg.jogos_dentro_grupo || !g.is_multiple_of(2) {
                if !cfg.jogos_dentro_grupo {
                    note(
                        out,
                        comp,
                        "jogos entre grupos com numero impar de grupos: dentro do grupo".to_owned(),
                    );
                }
                Pairing::IntraGroup
            } else {
                Pairing::CrossGroup
            };
            grupos = Some((g, pareamento));
            primeira.folga_prevista = !(n / g).is_multiple_of(2);
        } else {
            note(
                out,
                comp,
                format!("{g} grupos nao dividem os clubes: pontos corridos"),
            );
        }
    }
    let linhas = grupos.map_or(n, |(g, _)| n / g);
    if grupos.is_some() && cfg.classifica_pelo_geral {
        note(
            out,
            comp,
            "classificacao pela tabela geral: por grupo".to_owned(),
        );
    }

    // mata-mata dos primeiros da fase 1
    let k = u16::try_from(cfg.times_mata_mata).unwrap_or(0);
    let mut mata = None;
    if k >= 2 {
        if k.is_power_of_two() && k <= n {
            let rodadas = k.ilog2() as usize;
            mata = Some(StageDef::Knockout(chave(
                comp,
                1,
                k,
                legs(&cfg.ida_volta_mata_mata, rodadas, comp, out),
            )));
            let por_linha = grupos.map_or(Some(k), |(g, _)| k.is_multiple_of(g).then(|| k / g));
            // vagas que nao dividem os grupos: o ranking por nivel ja traz os
            // melhores seguintes (ex.: os melhores terceiros)
            if por_linha.is_none() && !cfg.melhores_terceiros {
                note(
                    out,
                    comp,
                    "vagas do mata-mata completadas pelos melhores seguintes".to_owned(),
                );
            }
            if let Some(q) = por_linha {
                push_zona(
                    &mut primeira.zonas,
                    zona(1, q, "Mata-mata", ZoneKind::Qualification),
                    linhas,
                );
            }
        } else {
            note(
                out,
                comp,
                format!("mata-mata de {k} clubes sem chave valida: ignorado"),
            );
        }
    }

    // acesso e rebaixamento (as zonas valem por grupo)
    let por_grupo = |v: u16| match grupos {
        None => Some(v),
        Some((g, _)) => v.is_multiple_of(g).then(|| v / g),
    };
    if sobem > 0 && mata.is_none() {
        let ok = por_grupo(sobem).is_some_and(|s| {
            push_zona(
                &mut primeira.zonas,
                zona(1, s, "Acesso", ZoneKind::Promotion),
                linhas,
            )
        });
        if !ok {
            note(out, comp, "zona de acesso nao cabe na tabela".to_owned());
        }
    }
    if descem > 0 && grupos.is_some() && !cfg.rebaixado_pelo_grupo {
        note(
            out,
            comp,
            "rebaixamento pela tabela geral: por grupo".to_owned(),
        );
    }
    if descem > 0 {
        let ok = por_grupo(descem).is_some_and(|d| {
            push_zona(
                &mut primeira.zonas,
                zona(
                    linhas + 1 - d.min(linhas),
                    linhas,
                    "Rebaixamento",
                    ZoneKind::Relegation,
                ),
                linhas,
            )
        });
        if !ok {
            note(
                out,
                comp,
                "zona de rebaixamento nao cabe na tabela".to_owned(),
            );
        }
    }
    if cfg.playoff_rebaixamento > 0 {
        let modo = if cfg.ida_volta_playoff_reb.first() == Some(&true) {
            "ida e volta"
        } else {
            "jogo unico"
        };
        note(
            out,
            comp,
            format!("playoff de rebaixamento ({modo}) nao suportado"),
        );
    }
    if cfg.vagas_sobem_mata_mata > 0 {
        let modo = if cfg.ida_volta_sobe.first() == Some(&true) {
            "ida e volta"
        } else {
            "jogo unico"
        };
        note(
            out,
            comp,
            format!("acesso pelo mata-mata ({modo}) nao suportado"),
        );
    }

    let fase = |liga: LeagueDef| match grupos {
        Some((grupos, pareamento)) => StageDef::Groups(GroupsDef {
            liga,
            grupos,
            restricao: GroupConstraint::default(),
            pareamento,
        }),
        None => StageDef::League(liga),
    };
    let mut fases = vec![fase(primeira.clone())];
    fases.extend(mata.clone());
    // cabe no calendario: turno unico, depois sem mata-mata
    if datas(&fases) > CAPACIDADE_NACIONAL_DENSA && primeira.turnos == Turnos::TurnoEReturno {
        note(out, comp, "turno unico para caber no calendario".to_owned());
        primeira.turnos = Turnos::Unico;
        fases = vec![fase(primeira.clone())];
        fases.extend(mata);
    }
    if datas(&fases) > CAPACIDADE_NACIONAL_DENSA && fases.len() > 1 {
        note(
            out,
            comp,
            "mata-mata retirado para caber no calendario".to_owned(),
        );
        fases.truncate(1);
    }
    fases
}

/// Divisao de estadual com `n` clubes (`MIN_ESTADUAL..=CLUBES_ESTADUAL`):
/// turno unico e mata-mata dos 4 (ou final dos 2) primeiros.
pub fn estadual(comp: &str, n: u16, div: &BfStateDivision, out: &mut Simplified) -> Vec<StageDef> {
    note(
        out,
        comp,
        format!(
            "formula {} do .ces: estadual em turno unico e mata-mata",
            div.formula
        ),
    );
    let mut primeira = liga(n, Turnos::Unico, desempates(div.desempate, comp, out));
    let q: u16 = if n >= 8 { 4 } else { 2 };
    push_zona(
        &mut primeira.zonas,
        zona(1, q, "Finais", ZoneKind::Qualification),
        n,
    );
    let descem = u16::try_from(div.n_rebaixados).unwrap_or(0);
    if descem > 0
        && !push_zona(
            &mut primeira.zonas,
            zona(
                n + 1 - descem.min(n),
                n,
                "Rebaixamento",
                ZoneKind::Relegation,
            ),
            n,
        )
    {
        note(
            out,
            comp,
            "zona de rebaixamento nao cabe na tabela".to_owned(),
        );
    }
    let ida_volta: Vec<bool> = div.finais_ida_volta.iter().map(|&v| v == 2).collect();
    let rodadas = q.ilog2() as usize;
    let jogos = legs(&ida_volta, rodadas, comp, out);
    let finais = if q == 4 {
        StageDef::Knockout(chave(comp, 1, 4, jogos))
    } else {
        StageDef::Final(chave(comp, 1, 2, jogos))
    };
    let mut fases = vec![StageDef::League(primeira), finais];
    if datas(&fases) > CAPACIDADE_ESTADUAL_DENSA {
        note(
            out,
            comp,
            "finais retiradas para caber no calendario".to_owned(),
        );
        fases.truncate(1);
    }
    fases
}

/// Quem disputa a divisao `i` na proxima temporada: os que caem de cima, os que
/// ficam e os que sobem de baixo. `divs` = `(id, clubes, descem)` em ordem;
/// `None` se as contas nao fecham.
pub fn renovacoes(divs: &[(String, u16, u16)]) -> Option<Vec<EntrySource>> {
    let de = |id: &str, from_rank: u16, to_rank: u16| EntrySource::FromOutcome {
        comp_id: id.to_owned(),
        stage_idx: 0,
        from_rank,
        to_rank,
    };
    let mut out = Vec::new();
    for (i, (id, n, descem)) in divs.iter().enumerate() {
        let descem = if i + 1 < divs.len() { *descem } else { 0 };
        let sobem = if i > 0 { divs[i - 1].2 } else { 0 };
        if sobem + descem >= *n || divs.get(i + 1).is_some_and(|b| descem > b.1) {
            return None;
        }
        let mut fontes = Vec::new();
        if sobem > 0 {
            let (acima, na, _) = &divs[i - 1];
            fontes.push(de(acima, na - sobem + 1, *na));
        }
        fontes.push(de(id, sobem + 1, n - descem));
        if descem > 0 {
            fontes.push(de(&divs[i + 1].0, 1, descem));
        }
        out.push(EntrySource::Combined(fontes));
    }
    Some(out)
}

/// Definicao basica de competicao importada.
pub fn definicao(
    id: &str,
    nome: String,
    ano: u16,
    participantes: Vec<String>,
    fases: Vec<StageDef>,
) -> CompetitionDef {
    CompetitionDef {
        id: id.to_owned(),
        nome,
        regras: "padrao".to_owned(),
        participantes,
        estado: None,
        serie: None,
        renovacao: None,
        valid_from: ano,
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
        fases,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> BfLeagueConfig {
        BfLeagueConfig {
            n_times: 20,
            rebaixados_direto: 4,
            jogos_dentro_grupo: true,
            ..BfLeagueConfig::default()
        }
    }

    #[test]
    fn pontos_corridos_com_zonas() {
        let mut out = Simplified::new();
        let fases = national("a", 20, &cfg(), 0, 4, &mut out);
        assert!(out.is_empty(), "{out:?}");
        assert!(
            matches!(fases.as_slice(), [StageDef::League(l)]
                if l.turnos == Turnos::TurnoEReturno && l.zonas[0].from_pos == 17),
            "{fases:?}"
        );
        assert!(fases.iter().all(|f| f.validate().is_ok()));
    }

    #[test]
    fn grupos_e_mata_mata() {
        let mut out = Simplified::new();
        let c = BfLeagueConfig {
            n_grupos: 4,
            times_mata_mata: 8,
            ida_volta_mata_mata: vec![true; 7],
            ..cfg()
        };
        let fases = national("d", 32, &c, 0, 0, &mut out);
        assert!(out.is_empty(), "{out:?}");
        assert!(matches!(&fases[0], StageDef::Groups(g) if g.grupos == 4));
        assert!(matches!(&fases[1], StageDef::Knockout(e) if e.jogos == LegMode::TwoLegs));
        assert!(fases.iter().all(|f| f.validate().is_ok()));
    }

    #[test]
    fn o_que_nao_cabe_vira_nota() {
        let mut out = Simplified::new();
        let c = BfLeagueConfig {
            formula: 3,
            n_grupos: 2,
            times_mata_mata: 1020,
            playoff_rebaixamento: 2,
            ..cfg()
        };
        let fases = national("x", 3, &c, 0, 0, &mut out);
        assert_eq!(fases.len(), 1);
        assert!(fases[0].validate().is_ok());
        assert_eq!(out.len(), 4, "{out:?}");
        // 68 clubes nao cabem em turno e returno nem a cada 2 dias
        let fases = national("y", 68, &cfg(), 0, 4, &mut out);
        assert!(matches!(&fases[0], StageDef::League(l) if l.turnos == Turnos::Unico));
    }

    #[test]
    fn competicao_grande_joga_a_cada_2_dias_antes_de_cortar() {
        let mut out = Simplified::new();
        // 50 clubes: 98 rodadas, acima das 80 com 3 dias de intervalo
        let fases = national("g", 50, &cfg(), 0, 4, &mut out);
        assert!(matches!(&fases[0], StageDef::League(l) if l.turnos == Turnos::TurnoEReturno));
        assert!(out.is_empty(), "{out:?}");
        let j = janela_nacional(&fases);
        assert_eq!(j.min_gap_days, 2);
        assert_eq!(j.preferred, PreferredWeekday::Any);
        // 20 clubes: 38 rodadas seguem com 3 dias
        let fases = national("p", 20, &cfg(), 0, 4, &mut out);
        assert_eq!(janela_nacional(&fases).min_gap_days, 3);
    }

    #[test]
    fn renovacao_fecha_as_contas() {
        let divs = [
            ("a".to_owned(), 20, 4),
            ("b".to_owned(), 20, 4),
            ("c".to_owned(), 10, 2),
        ];
        let r = renovacoes(&divs).unwrap_or_default();
        assert_eq!(r.len(), 3);
        assert!(r.iter().all(|e| e.vagas() == 20 || e.vagas() == 10));
        assert_eq!(r[2].vagas(), 10);
        assert!(renovacoes(&[("a".to_owned(), 4, 3), ("b".to_owned(), 2, 0)]).is_none());
    }
}
