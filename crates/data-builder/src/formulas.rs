//! Frente BF: traducao fiel das formulas do Brasfoot (`.ces` e `.cfg`) para
//! as fases do UaiFoot. A tabela de cada formula e as regras especiais saem do
//! proprio jogo (Brasfoot 22-23 do Mega-Patch 2026.6.40, classes `best.aq`,
//! `best.w`, `best.Z`, `f.s` e `f.B`); a evidencia e a comparacao com o
//! campeonato real estao em `Docs/brasfoot-formulas.md`.
//!
//! O que o motor nao representa vira nota no resumo da importacao (nunca
//! falha em silencio); formula desconhecida usa o formato generico, com nota.

use uaifoot_pack::rules::{
    DrawConstraint, EliminationDef, EntrySource, GroupConstraint, GroupsDef, HomeRule, LeagueDef,
    LegMode, Pairing, StageDef, Tiebreaker, Turnos, ZoneKind,
};

use crate::brasfoot::{BfLeagueConfig, BfStateDivision};
use crate::competitions::{
    CAPACIDADE_ESTADUAL_DENSA, CAPACIDADE_NACIONAL_DENSA, Simplified, datas, desempates, liga,
    note, push_zona, zona,
};

/// Uma formula de estadual: a linha `best.aq.sL[formula]` do Brasfoot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FormulaEstadual {
    /// Clubes da divisao.
    pub clubes: u16,
    /// Grupos da primeira fase (0 = tabela unica).
    pub grupos: u16,
    /// Classificados ao mata-mata: no total ou, com grupos, por grupo.
    pub classificados: u16,
    /// Turno e returno (`sL[f][3] == 1`); senao turno unico.
    pub returno: bool,
    /// Rebaixados (`sL[f][4]`; o Brasfoot ignora o `nRebaixados` do `.ces`).
    pub rebaixados: u16,
}

/// `best.aq.sL`, indexada pelo numero da formula do `.ces`:
/// `[clubes, grupos, classificados, turno e returno, rebaixados]`. As
/// formulas 7 e 10 jogam contra os clubes dos outros grupos
/// (`jogosDentroGrupo = false` em `best.w`).
const SL: [[u16; 5]; 11] = [
    [6, 0, 2, 1, 2],
    [8, 0, 4, 1, 2],
    [10, 0, 4, 0, 2],
    [11, 0, 4, 0, 2],
    [12, 0, 4, 0, 2],
    [12, 0, 8, 0, 2],
    [14, 0, 8, 0, 2],
    [16, 4, 2, 0, 2],
    [16, 0, 4, 0, 2],
    [16, 0, 8, 0, 2],
    [20, 4, 2, 0, 4],
];

/// Formula do UaiFoot, fora da tabela do Brasfoot, para o Mineiro real: 12
/// clubes em 3 grupos de 4, cada um contra os 8 dos outros grupos em turno
/// unico; os lideres e o melhor 2o vao a semifinal; 2 caem.
pub const FORMULA_MINEIRO: i32 = 100;
const MINEIRO: [u16; 5] = [12, 3, 1, 0, 2];

/// Os grupos padrao do Paulista no Brasfoot (`best.aq.sO`, lidos por
/// `best.w.z` com `usaGrupoPadraoEstadual`, ligado por padrao): o `.ban` de
/// cada clube, os grupos A a D em blocos de 4. So valem com os 16 no estado,
/// e entao eles sao a 1a divisao, seja qual for a forca.
pub const PAULISTA_GRUPOS: [&str; 16] = [
    "corinthians_bra",
    "santoandre_sp",
    "interlimeirasp_bra",
    "botafogosp_bra",
    "saopaulo_bra",
    "ferroviaria_sp",
    "pontepreta_bra",
    "saobento_bra",
    "bragantino_bra",
    "palmeiras",
    "ituano_sp",
    "novorinzontino_sp",
    "miirassol_sp",
    "santos",
    "guaranisp_bra",
    "saocaetano_bra",
];

/// A ordem que, com `GroupConstraint::potes` (o `k`-esimo ao grupo
/// `k mod grupos`), poe cada bloco consecutivo de `blocos` num grupo: o 1o de
/// cada bloco, depois o 2o de cada bloco, e assim por diante.
pub fn intercalar<T: Clone>(blocos: &[T], grupos: usize) -> Vec<T> {
    let tamanho = blocos.len() / grupos.max(1);
    (0..tamanho)
        .flat_map(|pos| (0..grupos).filter_map(move |g| blocos.get(g * tamanho + pos)))
        .cloned()
        .collect()
}

/// O Brasfoot so monta uma divisao de estadual com ao menos 6 clubes
/// sobrando no estado (`best.w.dY`).
pub const MIN_ESTADUAL: usize = 6;

/// A formula `f` do `.ces`; `None` se o Brasfoot nao a conhece.
pub fn formula_estadual(f: i32) -> Option<FormulaEstadual> {
    let [clubes, grupos, classificados, returno, rebaixados] = if f == FORMULA_MINEIRO {
        MINEIRO
    } else {
        *SL.get(usize::try_from(f).ok()?)?
    };
    Some(FormulaEstadual {
        clubes,
        grupos,
        classificados,
        returno: returno == 1,
        rebaixados,
    })
}

/// O formato real que substitui a divisao do `.ces` (decisao do usuario de
/// 16/12: dados do Brasfoot traduzidos para seguir o real). So os estaduais
/// em que o arquivo diverge do regulamento e o motor o representa: o
/// Paulista (16 clubes em 4 grupos contra os dos outros grupos, 2 por grupo
/// as quartas; quartas e semi em jogo unico, final em ida e volta), que e a
/// formula 7 do proprio Brasfoot e que o arquivo do Mega-Patch troca pela 9;
/// e o Mineiro (12 clubes em 3 grupos contra os dos outros grupos, os lideres
/// e o melhor 2o a semifinal; semi e final em ida e volta), a
/// [`FORMULA_MINEIRO`], que o arquivo traz como a 4 (tabela unica).
pub fn formula_real(uf: &str, div: &BfStateDivision) -> BfStateDivision {
    let real = |formula, finais: &[i32]| BfStateDivision {
        formula,
        finais_ida_volta: finais.to_vec(),
        ..div.clone()
    };
    match uf.to_ascii_uppercase().as_str() {
        "SP" if div.divisao == 1 => real(7, &[1, 1, 2]),
        "MG" if div.divisao == 1 => real(FORMULA_MINEIRO, &[2, 2]),
        _ => div.clone(),
    }
}

/// Clubes que a divisao do estadual pede: os da formula, ou 12 na formula
/// desconhecida.
pub fn clubes_do_estadual(formula: i32) -> usize {
    formula_estadual(formula).map_or(12, |f| usize::from(f.clubes))
}

/// Uma peca da classificacao final de uma divisao: as posicoes `de..=ate` da
/// fase `fase`. Em ordem, as pecas formam a tabela final (do 1o ao ultimo),
/// que decide o acesso e o rebaixamento.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Peca {
    pub fase: u8,
    pub de: u16,
    pub ate: u16,
}

/// As fases de uma divisao importada e a ordem final dela.
#[derive(Clone, Debug)]
pub struct Divisao {
    pub fases: Vec<StageDef>,
    pub ordem: Vec<Peca>,
}

impl Divisao {
    /// Uma tabela so (a da fase `fase`) com `n` clubes.
    fn tabela(fases: Vec<StageDef>, fase: u8, n: u16) -> Self {
        Self {
            fases,
            ordem: vec![Peca {
                fase,
                de: 1,
                ate: n,
            }],
        }
    }
}

fn de(comp: &str, fase: u8, de: u16, ate: u16) -> EntrySource {
    EntrySource::FromOutcome {
        comp_id: comp.to_owned(),
        stage_idx: fase,
        from_rank: de,
        to_rank: ate,
    }
}

fn eliminatoria(entrada: EntrySource, jogos: LegMode) -> EliminationDef {
    EliminationDef {
        entrada,
        jogos,
        mando: HomeRule::BetterSeed,
        sorteio: DrawConstraint::Seeded,
        datas: Vec::new(),
    }
}

fn modo(ida_volta: bool) -> LegMode {
    if ida_volta {
        LegMode::TwoLegs
    } else {
        LegMode::Single
    }
}

/// O mata-mata dos `k` primeiros da fase `origem` (`k` potencia de 2), com
/// ida e volta por rodada (`ida_volta[0]` e a primeira rodada, como o
/// `duasVoltasMataMata` do Brasfoot). O motor joga um modo por fase: cada
/// rodada que muda de modo vira um `Playoff` de uma rodada, e o trecho final
/// de mesmo modo vira o `Knockout` (ou a `Final`, com 2 clubes).
pub fn mata_mata(comp: &str, origem: u8, k: u16, ida_volta: &[bool]) -> Vec<StageDef> {
    mata_mata_desde(comp, (origem, 1), k, ida_volta, origem + 1)
}

/// [`mata_mata`] dos `k` clubes a partir da posicao `primeiro` da fase
/// `origem`, com a chave a comecar no indice `inicio` da competicao.
fn mata_mata_desde(
    comp: &str,
    (origem, primeiro): (u8, u16),
    k: u16,
    ida_volta: &[bool],
    inicio: u8,
) -> Vec<StageDef> {
    let rodadas = k.checked_ilog2().unwrap_or(0) as usize;
    let flag = |i: usize| ida_volta.get(i).copied().unwrap_or(false);
    let mut fases = Vec::new();
    let (mut entrada, mut clubes, mut i) = (de(comp, origem, primeiro, primeiro + k - 1), k, 0);
    while i < rodadas {
        let ate_o_fim = (i..rodadas).all(|r| flag(r) == flag(i));
        let e = eliminatoria(entrada, modo(flag(i)));
        if ate_o_fim {
            fases.push(if clubes == 2 {
                StageDef::Final(e)
            } else {
                StageDef::Knockout(e)
            });
            break;
        }
        fases.push(StageDef::Playoff(e));
        let fase = inicio + u8::try_from(fases.len() - 1).unwrap_or(u8::MAX);
        clubes /= 2;
        entrada = de(comp, fase, 1, clubes);
        i += 1;
    }
    fases
}

/// A formula `f` com grupos iguais para `n` clubes: a divisao que recebeu a
/// sobra do estado (decisao do usuario, 17/12/2026: 22 clubes no
/// `estadual-rj-4`, de 4 grupos de 5) fica com o divisor de `n` mais perto
/// dos grupos da formula, com ao menos 2 clubes por grupo (22: 2 grupos de
/// 11), e os mesmos classificados no total; sem divisor, tabela unica.
fn grupos_iguais(f: FormulaEstadual, n: u16, comp: &str, out: &mut Simplified) -> FormulaEstadual {
    if f.grupos < 2 || n.is_multiple_of(f.grupos) {
        return f;
    }
    let total = f.classificados * f.grupos;
    let grupos = (2..=n / 2)
        .filter(|&g| n.is_multiple_of(g))
        .min_by_key(|&g| (g.abs_diff(f.grupos), g))
        .unwrap_or(0);
    note(
        out,
        comp,
        format!(
            "{n} clubes nao formam {} grupos iguais: {}",
            f.grupos,
            n.checked_div(grupos)
                .map_or("tabela unica".to_owned(), |por| format!(
                    "{grupos} grupos de {por}"
                ))
        ),
    );
    FormulaEstadual {
        grupos,
        // sem grupos, `total` na tabela unica
        classificados: total.div_ceil(grupos.max(1)),
        ..f
    }
}

/// Divisao de estadual com `n` clubes (os que o estado tem para ela, ate os
/// da formula). `formula` ja vem trocada pela [`formula_real`] quando ha.
pub fn estadual(
    comp: &str,
    n: u16,
    formula: i32,
    div: &BfStateDivision,
    out: &mut Simplified,
) -> Divisao {
    let desempates = desempates(div.desempate, comp, out);
    let f = match formula_estadual(formula) {
        Some(f) => f,
        None => {
            note(
                out,
                comp,
                format!("formula {formula} do .ces desconhecida: turno unico e finais"),
            );
            FormulaEstadual {
                clubes: n,
                grupos: 0,
                classificados: if n >= 8 { 4 } else { 2 },
                returno: false,
                rebaixados: u16::try_from(div.n_rebaixados).unwrap_or(0),
            }
        }
    };
    // estado com menos clubes que a formula: o Brasfoot cai na de 6 clubes
    // (`best.w`), que tem turno e returno e final dos 2 primeiros
    let f = if n < f.clubes && (f.grupos > 0 || f.classificados * 2 > n) {
        note(
            out,
            comp,
            format!(
                "formula {formula} pede {} clubes e o estado tem {n}: turno e returno e final",
                f.clubes
            ),
        );
        FormulaEstadual {
            clubes: n,
            grupos: 0,
            classificados: 2,
            returno: true,
            rebaixados: 2,
        }
    } else {
        f
    };
    let f = grupos_iguais(f, n, comp, out);
    let turnos = if f.returno {
        Turnos::TurnoEReturno
    } else {
        Turnos::Unico
    };
    let mut primeira = liga(n, turnos, desempates);
    let (linhas, total, fase0) = if f.grupos >= 2 {
        // cada clube contra os dos outros grupos (`jogosDentroGrupo = false`):
        // 12 jogos no Paulista, 8 no Mineiro. Com classificados que nao
        // fecham uma chave (3 lideres no Mineiro), os melhores da posicao
        // seguinte completam (o melhor 2o): a ordem da fase de grupos poe os
        // lideres primeiro e depois os segundos pela campanha
        let por_grupo = n / f.grupos;
        primeira.folga_prevista = f.grupos % 2 == 1 && por_grupo % 2 == 1;
        let por = f.classificados.min(por_grupo);
        push_zona(
            &mut primeira.zonas,
            zona(1, por, "Finais", ZoneKind::Qualification),
            por_grupo,
        );
        let total = (por * f.grupos).next_power_of_two().min(n);
        (por_grupo, total, Some(f.grupos))
    } else {
        let k = f.classificados.min(n);
        push_zona(
            &mut primeira.zonas,
            zona(1, k, "Finais", ZoneKind::Qualification),
            n,
        );
        (n, k, None)
    };
    let descem = f.rebaixados.min(linhas.saturating_sub(total.min(linhas)));
    if descem > 0 && fase0.is_none() {
        push_zona(
            &mut primeira.zonas,
            zona(n + 1 - descem, n, "Rebaixamento", ZoneKind::Relegation),
            n,
        );
    }
    let fase = match fase0 {
        Some(grupos) => StageDef::Groups(GroupsDef {
            liga: primeira,
            grupos,
            // como no Brasfoot (`f.s.j`): pela ordem dos participantes, do
            // mais forte ao mais fraco (potes); o Paulista vem na ordem dos
            // grupos padrao
            restricao: GroupConstraint {
                potes: true,
                ..GroupConstraint::default()
            },
            pareamento: Pairing::OtherGroups,
            classificacao_geral: false,
        }),
        None => StageDef::League(primeira),
    };
    let ida_volta: Vec<bool> = div.finais_ida_volta.iter().map(|&v| v == 2).collect();
    let mut fases = vec![fase];
    if total.is_power_of_two() && total >= 2 {
        fases.extend(mata_mata(comp, 0, total, &ida_volta));
    } else {
        note(
            out,
            comp,
            format!("{total} classificados sem chave valida: sem finais"),
        );
    }
    if datas(&fases) > CAPACIDADE_ESTADUAL_DENSA {
        note(
            out,
            comp,
            "finais retiradas para caber no calendario".to_owned(),
        );
        fases.truncate(1);
    }
    // com grupos, a fase 0 lista os primeiros de cada grupo, depois os
    // segundos...: os ultimos da lista sao os piores de cada grupo
    if fases.len() == 1 {
        return Divisao::tabela(fases, 0, n);
    }
    // frente SC (decisao do usuario, 17/12/2026): a ordem final, que decide o
    // acesso, poe a chave das finais a frente (o campeao primeiro) e depois o
    // resto da fase 0; era so a fase 0, e o campeao das finais podia nao subir
    let mut ordem = ordem_da_chave(&fases, 1);
    if total < n {
        ordem.push(Peca {
            fase: 0,
            de: total + 1,
            ate: n,
        });
    }
    Divisao { fases, ordem }
}

/// A ordem final de uma chave que vai da fase `primeira` a ultima de
/// `fases`: a ultima traz o campeao (ou os vencedores) e os eliminados dela;
/// cada `Playoff` antes dela, os seus eliminados (a metade de baixo).
fn ordem_da_chave(fases: &[StageDef], primeira: u8) -> Vec<Peca> {
    let ultima = u8::try_from(fases.len().saturating_sub(1)).unwrap_or(u8::MAX);
    (primeira..=ultima)
        .rev()
        .filter_map(|f| {
            let clubes = fases.get(usize::from(f))?.clubes();
            let de_ = if f == ultima { 1 } else { clubes / 2 + 1 };
            Some(Peca {
                fase: f,
                de: de_,
                ate: clubes,
            })
        })
        .collect()
}

/// O playoff de acesso do Brasfoot (`f.B.BQ`, `vagasSobemPeloMataMata`): os
/// 4 clubes logo abaixo do acesso direto. Com 1 vaga, semifinal e final; com
/// 2, so a semifinal, e os 2 vencedores sobem. `ida_volta` vale por rodada
/// (`duasVoltasMataMataSobe`). `inicio` e o indice da primeira fase dele.
fn playoff_de_acesso(
    comp: &str,
    tabela: u8,
    direto: u16,
    vagas: u16,
    ida_volta: &[bool],
    inicio: u8,
) -> Vec<StageDef> {
    if vagas == 2 {
        let primeira = ida_volta.first().copied().unwrap_or(false);
        let entrada = de(comp, tabela, direto + 1, direto + PLAYOFF_ACESSO);
        return vec![StageDef::Playoff(eliminatoria(entrada, modo(primeira)))];
    }
    mata_mata_desde(
        comp,
        (tabela, direto + 1),
        PLAYOFF_ACESSO,
        ida_volta,
        inicio,
    )
}

/// Clubes do playoff de acesso do Brasfoot (`iconst_4` em `f.B.BQ`).
const PLAYOFF_ACESSO: u16 = 4;

/// Codigo do Brasfoot para a Serie C brasileira (`numeroTimesMataMata` no
/// `.cfg`, `var0` 1020 em `f.s`).
pub const SERIE_C: i32 = 1020;
/// Divisoes de 68 clubes viram o formato 1068 do Brasfoot (`f.s`): os 8 mais
/// fracos jogam uma previa.
pub const CLUBES_PREVIA: u16 = 68;
/// Id do Brasil nos `.cfg` e `.ban` (`best.w` compara `getPais() == 29`).
pub const PAIS_BRASIL: i32 = 29;

/// Turnos de uma liga nacional sem grupos, pela regra de `f.s` (o
/// `doisTurnos` do `.cfg` e ignorado nas ligas nacionais): 26, 28, 30 e 36
/// clubes em turno unico; 8 clubes em 4 turnos; 10 em 4 (`formula` 2 ou 3
/// fixa 2 ou 3); 12 e 14 em 3 (`formula` 2 fixa 2); o resto em 2.
pub fn turnos_nacionais(n: u16, formula: i32) -> u16 {
    match (n, formula) {
        (26 | 28 | 30 | 36, _) => 1,
        (8, _) => 4,
        (10, 2) | (12 | 14, 2) => 2,
        (10, 3) | (12 | 14, _) => 3,
        (10, _) => 4,
        _ => 2,
    }
}

/// A liga em `turnos` (1 a 4): o motor joga 1 ou 2 por fase, entao 3 e 4
/// turnos sao uma segunda fase que soma os pontos da primeira
/// (`zera_pontos = false`). Devolve as fases e o indice da fase da tabela.
fn liga_em_turnos(comp: &str, base: LeagueDef, n: u16, turnos: u16) -> (Vec<StageDef>, u8) {
    let mut primeira = base;
    primeira.turnos = if turnos == 1 {
        Turnos::Unico
    } else {
        Turnos::TurnoEReturno
    };
    if turnos <= 2 {
        return (vec![StageDef::League(primeira)], 0);
    }
    let mut segunda = primeira.clone();
    segunda.entrada = de(comp, 0, 1, n);
    segunda.turnos = if turnos == 3 {
        Turnos::Unico
    } else {
        Turnos::TurnoEReturno
    };
    segunda.zera_pontos = false;
    primeira.zonas.clear();
    primeira.premios.clear();
    (
        vec![StageDef::League(primeira), StageDef::League(segunda)],
        1,
    )
}

/// Divisao nacional com `n` clubes. `sobem`/`descem` sao as vagas de acesso e
/// rebaixamento ja ajustadas a piramide (0 = nenhuma).
pub fn national(
    comp: &str,
    n: u16,
    cfg: &BfLeagueConfig,
    sobem: u16,
    descem: u16,
    out: &mut Simplified,
) -> Divisao {
    let desempates = desempates(cfg.desempate, comp, out);
    if cfg.times_mata_mata == SERIE_C && n == 20 {
        return serie_c(comp, sobem, descem, desempates);
    }
    if n == CLUBES_PREVIA && cfg.n_times == i32::from(CLUBES_PREVIA) {
        return previa_68(comp, cfg, sobem, desempates, out);
    }
    if cfg.times_mata_mata == SERIE_C {
        note(
            out,
            comp,
            format!("formato da Serie C (1020) com {n} clubes: pontos corridos"),
        );
    }
    let g = u16::try_from(cfg.n_grupos).unwrap_or(0);
    let grupos = (g >= 2).then_some(g).filter(|&g| {
        let ok = n.is_multiple_of(g) && n / g >= 2;
        if !ok {
            note(
                out,
                comp,
                format!("{g} grupos nao dividem os {n} clubes: pontos corridos"),
            );
        }
        ok
    });
    let linhas = grupos.map_or(n, |g| n / g);
    // `jogosDentroGrupo = false`: contra todos os clubes dos outros grupos
    // (`best.t`)
    let pareamento = match grupos {
        Some(_) if !cfg.jogos_dentro_grupo => Pairing::OtherGroups,
        _ => Pairing::IntraGroup,
    };
    let mut base = liga(n, Turnos::TurnoEReturno, desempates);

    // classificados ao mata-mata: por grupo, mais os melhores terceiros
    // (`f.s.yR`: +2 com 3 grupos, +4 com 6, +8 com 12, +15 com 17)
    let k = u16::try_from(cfg.times_mata_mata)
        .ok()
        .filter(|_| cfg.times_mata_mata != SERIE_C)
        .unwrap_or(0);
    let total = match grupos {
        Some(g) if !cfg.classifica_pelo_geral => {
            let extra = if cfg.melhores_terceiros {
                match g {
                    3 => 2,
                    6 => 4,
                    12 => 8,
                    17 => 15,
                    _ => 0,
                }
            } else {
                0
            };
            k * g + extra
        }
        _ => k,
    };
    let tem_mata = k > 0 && total.is_power_of_two() && total >= 2 && total <= n;
    if k > 0 {
        if tem_mata {
            push_zona(
                &mut base.zonas,
                zona(1, k.min(linhas), "Mata-mata", ZoneKind::Qualification),
                linhas,
            );
        } else {
            note(
                out,
                comp,
                format!("mata-mata de {total} clubes sem chave valida: ignorado"),
            );
        }
    }
    if grupos.is_some() && cfg.classifica_pelo_geral {
        note(
            out,
            comp,
            "classificacao pela tabela geral: por grupo".to_owned(),
        );
    }

    // playoff de acesso (`f.B.BQ`): o Brasfoot zera vagas fora de 0 a 2. Os
    // 4 clubes logo abaixo do acesso direto, pela tabela geral (com grupos,
    // `classificacao_geral`); precisa caber antes da zona de rebaixamento
    let vagas_po = u16::try_from(cfg.vagas_sobem_mata_mata)
        .ok()
        .filter(|v| (1..=2).contains(v))
        .unwrap_or(0);
    let acesso_po = (vagas_po > 0 && sobem >= vagas_po)
        .then(|| sobem - vagas_po)
        .filter(|&direto| {
            let cabe = direto + PLAYOFF_ACESSO + descem <= n;
            if !cabe {
                note(
                    out,
                    comp,
                    "playoff de acesso nao cabe na tabela: acesso direto".to_owned(),
                );
            }
            cabe
        });
    let direto = acesso_po.unwrap_or(sobem);
    // com grupos, o acesso, o playoff e o rebaixamento saem da tabela geral,
    // como no Brasfoot (frente S7): uma faixa por grupo mentiria na tabela
    let geral = acesso_po.is_some() && grupos.is_some();
    if geral {
        note(
            out,
            comp,
            "playoff de acesso com grupos: acesso e rebaixamento pela tabela geral, sem faixa por grupo"
                .to_owned(),
        );
    }
    // sem o playoff, a faixa por grupo aproxima a tabela geral do Brasfoot; sem faixa (menos
    // rebaixados que grupos), a nota e a de baixo
    if grupos.is_some_and(|g| descem.is_multiple_of(g))
        && descem > 0
        && !cfg.rebaixado_pelo_grupo
        && !geral
    {
        note(
            out,
            comp,
            "rebaixamento pela tabela geral: os piores de cada grupo".to_owned(),
        );
    }

    // acesso e rebaixamento pela tabela (por grupo, quando ha grupos)
    let por_grupo = |v: u16| match grupos {
        None => Some(v),
        Some(g) => v.is_multiple_of(g).then(|| v / g),
    };
    if let (Some(direto), None) = (acesso_po, grupos) {
        push_zona(
            &mut base.zonas,
            zona(
                direto + 1,
                direto + PLAYOFF_ACESSO,
                "Playoff de acesso",
                ZoneKind::Qualification,
            ),
            linhas,
        );
    }
    if direto > 0 && !tem_mata && !geral {
        let ok = por_grupo(direto).is_some_and(|s| {
            push_zona(
                &mut base.zonas,
                zona(1, s, "Acesso", ZoneKind::Promotion),
                linhas,
            )
        });
        if !ok {
            note(out, comp, "zona de acesso nao cabe na tabela".to_owned());
        }
    }
    // frente SB: menos rebaixados que grupos (Argentina 3: 4 em 8 grupos;
    // Austria 3: 4 em 12) nao tem faixa por grupo. O rebaixamento em si sai
    // certo: a divisao de baixo pega as ultimas posicoes da ordem geral da
    // fase (os piores dos ultimos de cada grupo, `classificacao_da_fase`);
    // so a tabela fica sem a faixa
    if let Some(g) = grupos.filter(|&g| !geral && descem > 0 && !descem.is_multiple_of(g)) {
        note(
            out,
            comp,
            format!(
                "rebaixamento de {descem} pela ordem geral dos {g} grupos: sem faixa na tabela"
            ),
        );
    } else if descem > 0 && !geral {
        let ok = por_grupo(descem).is_some_and(|d| {
            push_zona(
                &mut base.zonas,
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
        note(
            out,
            comp,
            "playoff de rebaixamento nao suportado: rebaixamento direto".to_owned(),
        );
    }

    // grupos nas ligas nacionais: sempre turno e returno (`f.s`)
    let mut turnos = if grupos.is_some() {
        2
    } else {
        turnos_nacionais(n, cfg.formula)
    };
    let mut com_mata = tem_mata;
    loop {
        let (mut fases, tabela) = match grupos {
            Some(g) => {
                let mut liga = base.clone();
                liga.turnos = if turnos == 1 {
                    Turnos::Unico
                } else {
                    Turnos::TurnoEReturno
                };
                // contra os outros grupos, so folga com grupos e tamanho impares
                let impar = !(n / g).is_multiple_of(2);
                liga.folga_prevista = match pareamento {
                    Pairing::OtherGroups => impar && !g.is_multiple_of(2),
                    _ => impar,
                };
                (
                    vec![StageDef::Groups(GroupsDef {
                        liga,
                        grupos: g,
                        // frente PQ: como nos estaduais, potes e nao sorteio
                        // (o `f.s.j` do Brasfoot vale para as ligas nacionais);
                        // a 1a temporada na ordem do `.cfg`, depois pela forca
                        restricao: GroupConstraint {
                            potes: true,
                            ..GroupConstraint::default()
                        },
                        pareamento,
                        classificacao_geral: geral,
                    })],
                    0,
                )
            }
            None => liga_em_turnos(comp, base.clone(), n, turnos),
        };
        if com_mata {
            fases.extend(mata_mata(comp, tabela, total, &cfg.ida_volta_mata_mata));
        }
        let mut ordem = vec![Peca {
            fase: tabela,
            de: 1,
            ate: n,
        }];
        if let Some(direto) = acesso_po {
            // a ordem final: o acesso direto, a chave do playoff (vencedores
            // primeiro) e o resto da tabela
            let inicio = u8::try_from(fases.len()).unwrap_or(u8::MAX);
            fases.extend(playoff_de_acesso(
                comp,
                tabela,
                direto,
                vagas_po,
                &cfg.ida_volta_mata_mata_sobe,
                inicio,
            ));
            ordem = Vec::new();
            if direto > 0 {
                ordem.push(Peca {
                    fase: tabela,
                    de: 1,
                    ate: direto,
                });
            }
            ordem.extend(ordem_da_chave(&fases, inicio));
            if direto + PLAYOFF_ACESSO < n {
                ordem.push(Peca {
                    fase: tabela,
                    de: direto + PLAYOFF_ACESSO + 1,
                    ate: n,
                });
            }
        }
        // a janela adensa (a cada 2 dias) antes; so entao corta, com nota
        if datas(&fases) <= CAPACIDADE_NACIONAL_DENSA {
            return Divisao { fases, ordem };
        }
        if turnos > 1 {
            note(
                out,
                comp,
                format!(
                    "{turnos} turnos nao cabem no calendario: {} turno(s)",
                    turnos - 1
                ),
            );
            turnos -= 1;
        } else if com_mata {
            note(
                out,
                comp,
                "mata-mata retirado para caber no calendario".to_owned(),
            );
            com_mata = false;
        } else {
            return Divisao { fases, ordem };
        }
    }
}

/// Serie C (formato 1020 do Brasfoot, que e o real): 20 clubes em turno
/// unico; os 8 primeiros em 2 grupos de 4, turno e returno; os 2 primeiros
/// de cada grupo sobem e os lideres decidem a final (ida e volta).
fn serie_c(comp: &str, sobem: u16, descem: u16, desempates: Vec<Tiebreaker>) -> Divisao {
    let mut primeira = liga(20, Turnos::Unico, desempates.clone());
    push_zona(
        &mut primeira.zonas,
        zona(1, 8, "Quadrangulares", ZoneKind::Qualification),
        20,
    );
    if descem > 0 {
        push_zona(
            &mut primeira.zonas,
            zona(
                21 - descem.min(12),
                20,
                "Rebaixamento",
                ZoneKind::Relegation,
            ),
            20,
        );
    }
    let mut quadrangular = liga(8, Turnos::TurnoEReturno, desempates);
    quadrangular.entrada = de(comp, 0, 1, 8);
    // os lideres vao a final; com acesso, os 2 primeiros de cada grupo sobem
    let z = if sobem > 0 {
        zona(1, 2, "Acesso", ZoneKind::Promotion)
    } else {
        zona(1, 1, "Final", ZoneKind::Qualification)
    };
    push_zona(&mut quadrangular.zonas, z, 4);
    let fases = vec![
        StageDef::League(primeira),
        StageDef::Groups(GroupsDef {
            liga: quadrangular,
            grupos: 2,
            restricao: GroupConstraint::default(),
            pareamento: Pairing::IntraGroup,
            classificacao_geral: false,
        }),
        StageDef::Final(eliminatoria(de(comp, 1, 1, 2), LegMode::TwoLegs)),
    ];
    // os 4 do quadrangular que sobem (lideres e segundos) vem antes dos
    // outros 4 e do resto da tabela
    Divisao {
        fases,
        ordem: vec![
            Peca {
                fase: 1,
                de: 1,
                ate: 8,
            },
            Peca {
                fase: 0,
                de: 9,
                ate: 20,
            },
        ],
    }
}

/// Divisao de 68 clubes (formato 1068 do Brasfoot): os 8 mais fracos jogam
/// uma previa em ida e volta e os 4 que passam se juntam aos outros 60. No
/// Brasil (Serie D real): 16 grupos de 4, turno e returno, os 2 primeiros ao
/// mata-mata de 32 em ida e volta, e os 4 semifinalistas sobem. Nos outros
/// paises, o do Brasfoot: os grupos e os classificados do `.cfg`.
fn previa_68(
    comp: &str,
    cfg: &BfLeagueConfig,
    sobem: u16,
    desempates: Vec<Tiebreaker>,
    out: &mut Simplified,
) -> Divisao {
    let brasil = cfg.pais == PAIS_BRASIL;
    let (g, por) = if brasil {
        (16, 2)
    } else {
        let g = u16::try_from(cfg.n_grupos)
            .ok()
            .filter(|&g| g >= 2 && 64 % g == 0)
            .unwrap_or(8);
        (g, u16::try_from(cfg.times_mata_mata).unwrap_or(4).max(1))
    };
    let total = (g * por).min(64);
    let ida_volta = if brasil {
        vec![true; 7]
    } else {
        cfg.ida_volta_mata_mata.clone()
    };
    let previa = StageDef::Playoff(eliminatoria(
        EntrySource::Participants {
            from_pos: 61,
            to_pos: 68,
        },
        LegMode::TwoLegs,
    ));
    let mut grupos = liga(64, Turnos::TurnoEReturno, desempates);
    grupos.entrada = EntrySource::Combined(vec![
        EntrySource::Participants {
            from_pos: 1,
            to_pos: 60,
        },
        de(comp, 0, 1, 4),
    ]);
    push_zona(
        &mut grupos.zonas,
        zona(1, por.min(64 / g), "Mata-mata", ZoneKind::Qualification),
        64 / g,
    );
    let mut fases = vec![
        previa,
        StageDef::Groups(GroupsDef {
            liga: grupos,
            grupos: g,
            restricao: GroupConstraint::default(),
            pareamento: Pairing::IntraGroup,
            classificacao_geral: false,
        }),
    ];
    let ordem = if total.is_power_of_two() && total >= 4 {
        fases.extend(mata_mata(comp, 1, total, &ida_volta));
        // o mata-mata termina na fase 2 so com um modo de jogo; com mais de um,
        // a ordem final vem da ultima fase e das anteriores
        let mut ordem = ordem_da_chave(&fases, 2);
        ordem.push(Peca {
            fase: 1,
            de: total + 1,
            ate: 64,
        });
        ordem.push(Peca {
            fase: 0,
            de: 5,
            ate: 8,
        });
        ordem
    } else {
        note(
            out,
            comp,
            format!("previa de 68 com {total} classificados sem chave valida: so grupos"),
        );
        vec![
            Peca {
                fase: 1,
                de: 1,
                ate: 64,
            },
            Peca {
                fase: 0,
                de: 5,
                ate: 8,
            },
        ]
    };
    if sobem > 0 && !brasil {
        note(
            out,
            comp,
            "acesso de quem chega mais longe no mata-mata".to_owned(),
        );
    }
    Divisao { fases, ordem }
}

/// As fontes das posicoes `a..=b` (1-based) da ordem final `ordem` de `comp`.
pub fn fatia(comp: &str, ordem: &[Peca], a: u16, b: u16) -> Vec<EntrySource> {
    let mut out = Vec::new();
    let mut inicio = 1u16;
    for p in ordem {
        let tam = p.ate + 1 - p.de;
        let fim = inicio + tam - 1;
        let (x, y) = (a.max(inicio), b.min(fim));
        if x <= y {
            out.push(de(comp, p.fase, p.de + (x - inicio), p.de + (y - inicio)));
        }
        inicio = fim + 1;
    }
    out
}

/// Quem disputa cada divisao na proxima temporada: os que caem de cima, os
/// que ficam e os que sobem de baixo. `divs` = `(id, clubes, descem, ordem)`
/// em ordem de divisao; `None` se as contas nao fecham.
pub fn renovacoes(divs: &[(String, u16, u16, Vec<Peca>)]) -> Option<Vec<EntrySource>> {
    let mut out = Vec::new();
    for (i, (id, n, descem, ordem)) in divs.iter().enumerate() {
        let descem = if i + 1 < divs.len() { *descem } else { 0 };
        let sobem = if i > 0 { divs[i - 1].2 } else { 0 };
        if sobem + descem >= *n || divs.get(i + 1).is_some_and(|b| descem > b.1) {
            return None;
        }
        let mut fontes = Vec::new();
        if sobem > 0 {
            let (acima, na, _, ordem_acima) = &divs[i - 1];
            fontes.extend(fatia(acima, ordem_acima, na - sobem + 1, *na));
        }
        fontes.extend(fatia(id, ordem, sobem + 1, n - descem));
        if descem > 0 {
            let (abaixo, _, _, ordem_abaixo) = &divs[i + 1];
            fontes.extend(fatia(abaixo, ordem_abaixo, 1, descem));
        }
        out.push(EntrySource::Combined(fontes));
    }
    Some(out)
}

/// Gentilico de cada UF, para o nome real do estadual ("Campeonato Mineiro").
const GENTILICOS: [(&str, &str); 27] = [
    ("AC", "Acreano"),
    ("AL", "Alagoano"),
    ("AM", "Amazonense"),
    ("AP", "Amapaense"),
    ("BA", "Baiano"),
    ("CE", "Cearense"),
    ("DF", "Brasiliense"),
    ("ES", "Capixaba"),
    ("GO", "Goiano"),
    ("MA", "Maranhense"),
    ("MG", "Mineiro"),
    ("MS", "Sul-Mato-Grossense"),
    ("MT", "Mato-Grossense"),
    ("PA", "Paraense"),
    ("PB", "Paraibano"),
    ("PE", "Pernambucano"),
    ("PI", "Piauiense"),
    ("PR", "Paranaense"),
    ("RJ", "Carioca"),
    ("RN", "Potiguar"),
    ("RO", "Rondoniense"),
    ("RR", "Roraimense"),
    ("RS", "Gaúcho"),
    ("SC", "Catarinense"),
    ("SE", "Sergipano"),
    ("SP", "Paulista"),
    ("TO", "Tocantinense"),
];

/// Nome real do estadual da `uf` na `divisao` (1 = elite): "Campeonato
/// Mineiro", "Campeonato Mineiro - 2ª Divisão". UF desconhecida fica com a
/// sigla ("Campeonato Estadual XX").
pub fn nome_estadual(uf: &str, divisao: i32) -> String {
    let base = GENTILICOS
        .iter()
        .find(|(u, _)| u.eq_ignore_ascii_case(uf))
        .map_or_else(
            || format!("Campeonato Estadual {uf}"),
            |(_, g)| format!("Campeonato {g}"),
        );
    if divisao <= 1 {
        base
    } else {
        format!("{base} - {divisao}ª Divisão")
    }
}

#[cfg(test)]
mod tests;
