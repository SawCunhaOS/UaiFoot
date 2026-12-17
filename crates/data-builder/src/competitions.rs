//! Regulamentos das competicoes importadas do Brasfoot (I1 e I2): traduz os
//! campos do `.cfg` e do `.ces` em fases de [`CompetitionDef`]. O que nao tem
//! equivalente vira nota de "formato simplificado" no resumo.
//!
//! A traducao de cada formula esta em [`crate::formulas`] (frente BF); aqui
//! ficam as janelas do calendario e as pecas comuns das fases.

use std::collections::BTreeMap;

use uaifoot_pack::rules::{
    CompetitionDef, DiaDoAno, DrawConstraint, EliminationDef, EntrySource, HomeRule, LeagueDef,
    LegMode, PointsDef, PreferredWeekday, ScheduleWindow, StageDef, Tiebreaker, Turnos, ZoneDef,
    ZoneKind,
};

use crate::formulas::{Peca, fatia};

/// Motivo -> `id`s das competicoes simplificadas.
pub type Simplified = BTreeMap<String, Vec<String>>;

/// Datas que cabem com folga numa janela: com 3 dias entre rodadas (uma no
/// fim de semana e outra no meio) e, nas competicoes grandes, com 2 dias
/// (segunda, quarta e sexta, por exemplo).
const CAPACIDADE_NACIONAL: usize = 80;
pub(crate) const CAPACIDADE_NACIONAL_DENSA: usize = 125;
const CAPACIDADE_ESTADUAL: usize = 24;
pub(crate) const CAPACIDADE_ESTADUAL_DENSA: usize = 36;
pub(crate) fn note(out: &mut Simplified, comp: &str, why: String) {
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

/// Teto de clubes da copa nacional importada: 6 rodadas de mata-mata.
pub const MAX_CLUBES_COPA: usize = 64;
/// Abaixo disto o pais nao tem copa nacional (3 rodadas).
pub const MIN_CLUBES_COPA: usize = 8;

/// A copa nacional de um pais importado do Brasfoot, que a base nao descreve:
/// mata-mata em jogo unico, mando sorteado, com a maior potencia de 2 de
/// clubes (8 a [`MAX_CLUBES_COPA`]) que as divisoes tem. Entram os melhores
/// pela ordem das divisoes: no primeiro ano, `participantes` (ja nessa ordem);
/// depois, a tabela final de cada divisao da temporada que termina. `divs` =
/// `(id, clubes, ordem final)` em ordem de divisao. Nas datas de meio de
/// semana da temporada do pais (`europeia`: agosto a maio). `None` com menos
/// de [`MIN_CLUBES_COPA`] clubes.
pub fn copa_nacional(
    id: &str,
    nome: String,
    ano: u16,
    participantes: &[String],
    divs: &[(&str, u16, &[Peca])],
    europeia: bool,
) -> Option<CompetitionDef> {
    let total = participantes.len().min(MAX_CLUBES_COPA);
    if total < MIN_CLUBES_COPA {
        return None;
    }
    // a maior potencia de 2 que cabe
    let n = 1u16 << total.ilog2();
    let mut fontes = Vec::new();
    let mut faltam = n;
    for &(div, clubes, ordem) in divs {
        let pega = faltam.min(clubes);
        if pega == 0 {
            break;
        }
        fontes.extend(fatia(div, ordem, 1, pega));
        faltam -= pega;
    }
    let chave = EliminationDef {
        entrada: EntrySource::Fixed(n),
        jogos: LegMode::Single,
        mando: HomeRule::Draw,
        sorteio: DrawConstraint::Open,
        datas: Vec::new(),
    };
    let mut def = definicao(
        id,
        nome,
        ano,
        participantes[..usize::from(n)].to_vec(),
        vec![StageDef::Knockout(chave)],
    );
    def.renovacao = Some(EntrySource::Combined(fontes));
    // uma rodada por semana, fora do fim de semana das ligas
    let (inicio, fim) = if europeia {
        def.virada = Some(VIRADA_EUROPEIA);
        ((9, 1), (5, 15))
    } else {
        ((3, 1), (11, 30))
    };
    let mut janela = janela(inicio, fim, false, false);
    janela.preferred = PreferredWeekday::Midweek;
    janela.min_gap_days = 7;
    def.window = Some(janela);
    Some(def)
}

/// A supercopa de um pais importado: jogo unico, mando sorteado, entre o
/// campeao da copa nacional `copa` e o da liga de elite (na dobradinha, o vice
/// da liga), antes da temporada do pais (`europeia`: no comeco de agosto). No
/// primeiro ano, os dois primeiros de `participantes`.
pub fn supercopa(
    id: &str,
    nome: String,
    ano: u16,
    participantes: &[String],
    copa: &str,
    elite: (&str, &[Peca]),
    europeia: bool,
) -> Option<CompetitionDef> {
    let decisao = EliminationDef {
        entrada: EntrySource::Fixed(2),
        jogos: LegMode::Single,
        mando: HomeRule::Draw,
        sorteio: DrawConstraint::Open,
        datas: vec![if europeia { dia(8, 4) } else { dia(1, 25) }],
    };
    let mut def = definicao(
        id,
        nome,
        ano,
        participantes.get(..2)?.to_vec(),
        vec![StageDef::Final(decisao)],
    );
    let mut fontes = vec![EntrySource::FromOutcome {
        comp_id: copa.to_owned(),
        stage_idx: 0,
        from_rank: 1,
        to_rank: 1,
    }];
    // as duas primeiras posicoes: na dobradinha a vaga do campeao cai no vice
    fontes.extend(fatia(elite.0, elite.1, 1, 1));
    def.renovacao = Some(EntrySource::Combined(fontes));
    if europeia {
        def.virada = Some(VIRADA_EUROPEIA);
    }
    Some(def)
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
pub(crate) fn desempates(codigo: i32, comp: &str, out: &mut Simplified) -> Vec<Tiebreaker> {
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

pub(crate) fn zona(from_pos: u16, to_pos: u16, label: &str, kind: ZoneKind) -> ZoneDef {
    ZoneDef {
        from_pos,
        to_pos,
        label: label.to_owned(),
        kind,
    }
}

/// Acrescenta a zona se ela cabe em `1..=linhas` sem sobrepor as outras.
pub(crate) fn push_zona(zonas: &mut Vec<ZoneDef>, z: ZoneDef, linhas: u16) -> bool {
    let cabe = z.from_pos >= 1 && z.from_pos <= z.to_pos && z.to_pos <= linhas;
    let livre = zonas
        .iter()
        .all(|o| o.to_pos < z.from_pos || z.to_pos < o.from_pos);
    if cabe && livre {
        zonas.push(z);
    }
    cabe && livre
}

pub(crate) fn liga(n: u16, turnos: Turnos, desempates: Vec<Tiebreaker>) -> LeagueDef {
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

pub(crate) fn datas(fases: &[StageDef]) -> usize {
    fases.iter().map(StageDef::total_datas).sum()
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

    #[test]
    fn competicao_grande_joga_a_cada_2_dias_antes_de_cortar() {
        // 50 clubes em turno e returno: 98 rodadas, acima das 80 com 3 dias
        let mut l = liga(
            50,
            Turnos::TurnoEReturno,
            desempates(0, "g", &mut Simplified::new()),
        );
        l.zonas.clear();
        let fases = vec![StageDef::League(l)];
        let j = janela_nacional(&fases);
        assert_eq!(j.min_gap_days, 2);
        assert_eq!(j.preferred, PreferredWeekday::Any);
        let l = liga(
            20,
            Turnos::TurnoEReturno,
            desempates(0, "p", &mut Simplified::new()),
        );
        assert_eq!(janela_nacional(&[StageDef::League(l)]).min_gap_days, 3);
    }
}
