//! As competicoes de selecoes do pack importado do Brasfoot, que a base nao
//! descreve: Copa do Mundo (com eliminatorias por confederacao), Eurocopa,
//! Copa America, Copa Ouro, Copa da Africa, da Asia e da OFC, Liga das Nacoes
//! (Uefa e Concacaf) e Finalissima, nos anos das edicoes reais (Copa de 2026
//! em diante, de 4 em 4 anos).
//!
//! Formatos enxutos: o motor tem teto de desempenho e o pack completo tem 224
//! selecoes. Os torneios continentais tem 16 selecoes (8 na OFC) escolhidas
//! pela forca, sem eliminatorias proprias; a Copa tem 32, com eliminatorias
//! curtas no primeiro semestre do ano dela. Cada torneio e uma serie de
//! definicoes por vigencia (`build::ciclo`): a edicao no ano de disputa e uma
//! pausa sem fases ate a seguinte.

use std::collections::BTreeMap;

use uaifoot_pack::rules::{
    CompetitionDef, Confederation, DiaDoAno, DrawConstraint, EliminationDef, EntrySource,
    FifaWindow, HomeRule, LegMode, Pairing, PreferredWeekday, ScheduleWindow, StageDef, Turnos,
    WorldCupWindow, ZoneKind,
};

use crate::build::{chave, ciclo, de, formato, grupos, liga};
use crate::competitions::definicao;

/// Uma selecao que entra nas competicoes: o `id` no pack, a confederacao e a
/// forca da geracao (`1..=100`).
#[derive(Clone, Debug)]
pub struct Nacao {
    pub id: String,
    pub confederacao: Confederation,
    pub forca: u8,
}

/// Uma definicao do pack e a chave da taca do Brasfoot (`trofeus/`); `None`
/// nas pausas, que nao tem taca.
pub type ComTaca = (CompetitionDef, Option<&'static str>);

/// Anos de edicoes gerados a partir do ano-base; depois deles a serie fica na
/// pausa final.
// ponytail: horizonte fixo de 32 anos (8 Copas); a validacao aloca cada ano
// de vigencia, entao mais anos encarecem o build do pack
const HORIZONTE: u16 = 32;

/// Vagas de cada confederacao na Copa do Mundo de 32 (as de 2022 com as
/// repescagens arredondadas), com o sufixo do `id` e o nome das
/// eliminatorias.
const VAGAS_DA_COPA: [(Confederation, &str, &str, u16); 6] = [
    (Confederation::Uefa, "uefa", "Europa", 13),
    (Confederation::Caf, "caf", "África", 5),
    (Confederation::Conmebol, "conmebol", "América do Sul", 5),
    (Confederation::Afc, "afc", "Ásia", 4),
    (Confederation::Concacaf, "concacaf", "Concacaf", 4),
    (Confederation::Ofc, "ofc", "Oceania", 1),
];

/// Ate tantas selecoes as eliminatorias de pontos corridos (turno unico)
/// aceitam; com mais, sao grupos de 4.
const MAX_LIGA_ELIMINATORIA: usize = 10;

const fn dia(mes: u8, dia: u8) -> DiaDoAno {
    DiaDoAno { mes, dia }
}

/// Janela sem dia da semana preferido, com `min_gap_days` entre rodadas.
fn janela(inicio: (u8, u8), fim: (u8, u8), min_gap_days: u8) -> ScheduleWindow {
    ScheduleWindow {
        start: dia(inicio.0, inicio.1),
        end: dia(fim.0, fim.1),
        preferred: PreferredWeekday::Any,
        min_gap_days,
    }
}

/// Janela da Copa do Mundo (de 11/06 a 19/07, como a de 2026).
const COPA: ((u8, u8), (u8, u8)) = ((6, 11), (7, 19));

/// As janelas FIFA de amistosos de todo ano (as do sample).
pub fn janelas_fifa() -> Vec<FifaWindow> {
    [
        ((3, 18), (3, 28)),
        ((9, 1), (9, 9)),
        ((10, 6), (10, 14)),
        ((11, 3), (11, 11)),
    ]
    .map(|(i, f)| FifaWindow {
        start: dia(i.0, i.1),
        end: dia(f.0, f.1),
    })
    .to_vec()
}

/// As janelas das Copas do Mundo do horizonte a partir de `ano`.
pub fn janelas_da_copa(ano: u16) -> Vec<WorldCupWindow> {
    edicoes(ano, 2026, 4)
        .into_iter()
        .map(|year| WorldCupWindow {
            year,
            start: dia(COPA.0.0, COPA.0.1),
            end: dia(COPA.1.0, COPA.1.1),
        })
        .collect()
}

/// Os anos de `ano` ate o [`HORIZONTE`] com edicao de uma serie que teve
/// uma em `referencia` e se repete a cada `passo` anos.
fn edicoes(ano: u16, referencia: u16, passo: u16) -> Vec<u16> {
    (ano..ano.saturating_add(HORIZONTE))
        .filter(|&y| (i32::from(y) - i32::from(referencia)).rem_euclid(i32::from(passo)) == 0)
        .collect()
}

/// As definicoes da serie `serie` (de `ano` em diante): `fases(id, ano)` nas
/// edicoes, sem fases nas pausas. As edicoes levam a `janela` e a `taca`;
/// todas, os `participantes` (o recorte reconhece a serie como de selecoes).
fn serie(
    ano: u16,
    disputas: &[u16],
    (serie, nome, taca): (&str, &str, Option<&'static str>),
    participantes: &[String],
    janela: Option<ScheduleWindow>,
    fases: impl Fn(&str, u16) -> Vec<StageDef>,
) -> Vec<ComTaca> {
    ciclo(ano, disputas)
        .into_iter()
        .map(|(de_ano, ate, joga)| {
            let id = format!("{serie}-{de_ano}");
            let fases = if joga { fases(&id, de_ano) } else { Vec::new() };
            let mut def = definicao(&id, nome.to_owned(), de_ano, participantes.to_vec(), fases);
            if joga {
                def.window = janela;
            }
            (formato(def, serie, de_ano, ate), taca.filter(|_| joga))
        })
        .collect()
}

/// Grupos de 4 em turno unico (os 2 primeiros seguem) e mata-mata em jogo
/// unico ate o campeao: `n` (8, 16 ou 32) selecoes de `entrada`.
fn torneio(id: &str, entrada: EntrySource, n: u16) -> Vec<StageDef> {
    let tabela = liga(
        entrada,
        Turnos::Unico,
        &[(1, 2, "Mata-mata", ZoneKind::Qualification)],
    );
    vec![
        grupos(n / 4, tabela, Pairing::IntraGroup),
        StageDef::Knockout(chave(de(id, 0, 1, n / 2), LegMode::Single)),
    ]
}

/// Um torneio continental: `(confederacao, id, nome, taca do Brasfoot,
/// maximo de selecoes, (ano de uma edicao real, anos entre edicoes),
/// janela)`.
type Torneio = (
    Confederation,
    &'static str,
    &'static str,
    &'static str,
    usize,
    (u16, u16),
    ((u8, u8), (u8, u8)),
);

/// Os torneios continentais, nos anos e meses dos reais: Eurocopa e Copa
/// America em junho e julho de 2028 (a America com 6 convidadas da
/// Concacaf), Copa Ouro em junho dos anos impares, Copa da Africa (bienal) e
/// da Asia (quadrienal) em janeiro e fevereiro, e a da OFC com 8.
const TORNEIOS: [Torneio; 6] = [
    (
        Confederation::Uefa,
        "eurocopa",
        "Eurocopa",
        "tr_eurocopa",
        16,
        (2028, 4),
        ((6, 12), (7, 14)),
    ),
    (
        Confederation::Conmebol,
        "copa-america",
        "Copa América",
        "tr_copaamerica",
        16,
        (2028, 4),
        ((6, 18), (7, 14)),
    ),
    (
        Confederation::Concacaf,
        "copa-ouro",
        "Copa Ouro",
        "tr_copaouro",
        16,
        (2027, 2),
        ((6, 15), (7, 12)),
    ),
    (
        Confederation::Caf,
        "copa-da-africa",
        "Copa da África",
        "tr_copaafrica",
        16,
        (2027, 2),
        ((1, 10), (2, 8)),
    ),
    (
        Confederation::Afc,
        "copa-da-asia",
        "Copa da Ásia",
        "tr_copaasia",
        16,
        (2027, 4),
        ((1, 9), (2, 8)),
    ),
    (
        Confederation::Ofc,
        "copa-ofc",
        "Copa das Nações da OFC",
        "tr_copaofc",
        8,
        (2028, 4),
        ((6, 14), (6, 30)),
    ),
];

/// As `n` primeiras de `lista`, com `n` a maior de 16 e 8 que cabe; `None`
/// com menos de 8.
fn as_melhores(lista: &[&Nacao], maximo: usize) -> Option<Vec<String>> {
    let n = [16usize, 8]
        .into_iter()
        .find(|&n| n <= maximo && n <= lista.len())?;
    Some(lista.iter().take(n).map(|s| s.id.clone()).collect())
}

/// Todas as competicoes de selecoes de `nacoes` a partir de `ano`, na ordem
/// do calendario (as eliminatorias antes da Copa).
pub fn competicoes(nacoes: &[Nacao], ano: u16) -> Vec<ComTaca> {
    // por confederacao, da mais forte a mais fraca (empate: o menor `id`)
    let mut por_conf: BTreeMap<Confederation, Vec<&Nacao>> = BTreeMap::new();
    for n in nacoes {
        por_conf.entry(n.confederacao).or_default().push(n);
    }
    for lista in por_conf.values_mut() {
        lista.sort_by(|a, b| b.forca.cmp(&a.forca).then_with(|| a.id.cmp(&b.id)));
    }
    let da = |c: Confederation| por_conf.get(&c).map_or(&[][..], Vec::as_slice);

    let mut defs = copa_do_mundo(&da, ano);
    for (conf, id, nome, taca, maximo, (referencia, passo), (inicio, fim)) in TORNEIOS {
        // Copa America: a Conmebol e convidadas da Concacaf ate 16
        let mut lista = da(conf).to_vec();
        if conf == Confederation::Conmebol {
            lista.extend(da(Confederation::Concacaf));
        }
        let Some(participantes) = as_melhores(&lista, maximo) else {
            continue;
        };
        let n = u16::try_from(participantes.len()).unwrap_or(0);
        defs.extend(serie(
            ano,
            &edicoes(ano, referencia, passo),
            (id, nome, Some(taca)),
            &participantes,
            Some(janela(inicio, fim, 3)),
            |id, _| torneio(id, EntrySource::Fixed(n), n),
        ));
    }
    // a Finalissima precisa das duas series
    let tem = |s: &str| defs.iter().any(|(d, _)| d.serie_id() == s);
    let lados = (
        da(Confederation::Uefa).first(),
        da(Confederation::Conmebol).first(),
    );
    if let (true, (Some(uefa), Some(conmebol))) = (tem("eurocopa") && tem("copa-america"), lados) {
        defs.extend(finalissima(ano, [uefa.id.clone(), conmebol.id.clone()]));
    }
    for (conf, id, nome, taca) in [
        (
            Confederation::Uefa,
            "liga-das-nacoes",
            "Liga das Nações",
            "tr_liganacoes",
        ),
        (
            Confederation::Concacaf,
            "liga-das-nacoes-concacaf",
            "Liga das Nações da Concacaf",
            "tr_liganacoesc",
        ),
    ] {
        let Some(participantes) = as_melhores(da(conf), 16) else {
            continue;
        };
        defs.extend(serie(
            ano,
            &edicoes(ano, 2026, 2),
            (id, nome, Some(taca)),
            &participantes,
            Some(janela((9, 1), (11, 25), 3)),
            |id, _| liga_das_nacoes(id, u16::try_from(participantes.len()).unwrap_or(0)),
        ));
    }
    defs
}

/// Liga das Nacoes de `n` (8 ou 16): grupos de 4 em turno e returno nas datas
/// FIFA do segundo semestre; os campeoes dos grupos decidem em jogo unico.
// ponytail: so a Liga A, e a fase final no mesmo outono (a real e em junho do
// ano seguinte); divisoes com acesso se o jogo precisar delas
fn liga_das_nacoes(id: &str, n: u16) -> Vec<StageDef> {
    let tabela = liga(
        EntrySource::Fixed(n),
        Turnos::TurnoEReturno,
        &[(1, 1, "Fase final", ZoneKind::Qualification)],
    );
    let g = n / 4;
    let decisao = chave(de(id, 0, 1, g), LegMode::Single);
    vec![
        grupos(g, tabela, Pairing::IntraGroup),
        if g == 2 {
            StageDef::Final(decisao)
        } else {
            StageDef::Knockout(decisao)
        },
    ]
}

/// A Finalissima: o campeao da Eurocopa contra o da Copa America, em marco do
/// ano seguinte, em jogo unico. A edicao entra pela renovacao; antes da
/// primeira, as mais fortes de cada lado (`reservas`: Uefa e Conmebol)
/// reservam as vagas.
fn finalissima(ano: u16, reservas: [String; 2]) -> Vec<ComTaca> {
    let participantes = reservas.to_vec();
    let mut defs = serie(
        ano,
        &edicoes(ano, 2029, 4),
        ("finalissima", "Finalíssima", Some("tr_finalissima")),
        &participantes,
        None,
        |_, _| {
            vec![StageDef::Final(EliminationDef {
                entrada: EntrySource::Fixed(2),
                jogos: LegMode::Single,
                mando: HomeRule::Draw,
                sorteio: DrawConstraint::Open,
                datas: vec![dia(3, 26)],
            })]
        },
    );
    // os campeoes do ano anterior; a pausa segue com as reservadas
    for (def, _) in &mut defs {
        if !def.fases.is_empty() {
            def.renovacao = Some(EntrySource::Combined(vec![
                de("eurocopa", 1, 1, 1),
                de("copa-america", 1, 1, 1),
            ]));
        }
    }
    defs
}

/// As eliminatorias de cada confederacao e a Copa do Mundo, nos anos dela.
/// A Copa tem 32 selecoes pelas [`VAGAS_DA_COPA`]; uma confederacao com
/// menos de duas selecoes por vaga perde as que nao enche, e a Copa encolhe
/// para 16 ou 8 (tirando primeiro das confederacoes com mais vagas). Menos de
/// 8 vagas: sem Copa.
fn copa_do_mundo<'a>(da: &dyn Fn(Confederation) -> &'a [&'a Nacao], ano: u16) -> Vec<ComTaca> {
    let mut vagas: Vec<(Confederation, &str, &str, u16)> = VAGAS_DA_COPA
        .iter()
        .map(|&(c, id, nome, v)| {
            let cabem = u16::try_from(da(c).len() / 2).unwrap_or(u16::MAX);
            (c, id, nome, v.min(cabem))
        })
        .collect();
    let total: u16 = vagas.iter().map(|v| v.3).sum();
    let Some(tamanho) = [32u16, 16, 8].into_iter().find(|&t| t <= total) else {
        return Vec::new();
    };
    for _ in tamanho..total {
        // a primeira com mais vagas (a ordem da lista desempata)
        let maior = vagas.iter().map(|v| v.3).max().unwrap_or(0);
        if let Some(v) = vagas.iter_mut().find(|v| v.3 == maior) {
            v.3 -= 1;
        }
    }
    let anos = edicoes(ano, 2026, 4);
    let mut defs = Vec::new();
    let mut fontes = Vec::new();
    for (conf, sufixo, nome, v) in vagas.into_iter().filter(|v| v.3 > 0) {
        let lista = da(conf);
        let serie_id = format!("eliminatorias-{sufixo}");
        let (participantes, fase) = eliminatoria(lista, v);
        defs.extend(serie(
            ano,
            &anos,
            (&serie_id, &format!("Eliminatórias da Copa - {nome}"), None),
            &participantes,
            // depois da Copa da Africa e da Asia, antes da Copa
            Some(janela((2, 15), (5, 31), 5)),
            |_, _| vec![fase.clone()],
        ));
        fontes.push((serie_id, v));
    }
    defs.extend(serie(
        ano,
        &anos,
        ("copa-do-mundo", "Copa do Mundo", Some("tr_copamundo")),
        &[],
        Some(janela(COPA.0, COPA.1, 3)),
        |id, y| {
            let entrada = EntrySource::Combined(
                fontes
                    .iter()
                    .map(|(serie_id, v)| de(&format!("{serie_id}-{y}"), 0, 1, *v))
                    .collect(),
            );
            torneio(id, entrada, tamanho)
        },
    ));
    defs
}

/// As eliminatorias de uma confederacao com `vagas` vagas (`lista` da mais
/// forte a mais fraca): ate [`MAX_LIGA_ELIMINATORIA`] selecoes (ou uma vaga
/// so), pontos corridos em turno unico com as `vagas` primeiras na Copa;
/// senao, `vagas` grupos de ate 4 em turno e returno com os campeoes na Copa
/// (as mais fracas ficam de fora). Devolve os participantes e a fase.
fn eliminatoria(lista: &[&Nacao], vagas: u16) -> (Vec<String>, StageDef) {
    let v = usize::from(vagas);
    let zona = |ate| [(1, ate, "Copa do Mundo", ZoneKind::Qualification)];
    if v == 1 || lista.len() <= MAX_LIGA_ELIMINATORIA {
        let n = lista.len().min(MAX_LIGA_ELIMINATORIA);
        let participantes = lista[..n].iter().map(|s| s.id.clone()).collect();
        let n = u16::try_from(n).unwrap_or(0);
        let mut tabela = liga(EntrySource::Fixed(n), Turnos::Unico, &zona(vagas));
        // confederacao com numero impar de selecoes: uma folga por rodada
        tabela.folga_prevista = !n.is_multiple_of(2);
        return (participantes, StageDef::League(tabela));
    }
    let por_grupo = (lista.len() / v).min(4);
    let n = v * por_grupo;
    let participantes = lista[..n].iter().map(|s| s.id.clone()).collect();
    let mut tabela = liga(
        EntrySource::Fixed(u16::try_from(n).unwrap_or(0)),
        Turnos::TurnoEReturno,
        &zona(1),
    );
    // grupos de 3 (confederacao com menos de 4 selecoes por vaga): folga
    tabela.folga_prevista = !por_grupo.is_multiple_of(2);
    (participantes, grupos(vagas, tabela, Pairing::IntraGroup))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nacoes(conf: Confederation, prefixo: &str, n: u8) -> Vec<Nacao> {
        (0..n)
            .map(|k| Nacao {
                id: format!("{prefixo}{k}"),
                confederacao: conf,
                forca: 90 - k,
            })
            .collect()
    }

    fn mundo() -> Vec<Nacao> {
        let mut todas = nacoes(Confederation::Uefa, "u", 56);
        todas.extend(nacoes(Confederation::Caf, "f", 54));
        todas.extend(nacoes(Confederation::Afc, "a", 46));
        todas.extend(nacoes(Confederation::Concacaf, "c", 41));
        todas.extend(nacoes(Confederation::Ofc, "o", 17));
        todas.extend(nacoes(Confederation::Conmebol, "s", 10));
        todas
    }

    #[test]
    fn eliminatoria_com_numero_impar_de_selecoes_joga_com_folga() {
        let n = nacoes(Confederation::Afc, "afc", 15);
        let lista: Vec<&Nacao> = n.iter().collect();
        // pontos corridos (5) e grupos (15 / 4 vagas = 3 por grupo): todas
        // jogam, com folga, e a fase passa na validacao do motor
        let (quem, fase) = eliminatoria(&lista[..5], 2);
        assert_eq!((quem.len(), fase.validate()), (5, Ok(())));
        let (quem, fase) = eliminatoria(&lista, 4);
        assert_eq!((quem.len(), fase.validate()), (12, Ok(())));
    }

    #[test]
    fn copa_de_32_com_as_vagas_de_cada_confederacao() {
        let defs = competicoes(&mundo(), 2026);
        let copa = defs
            .iter()
            .map(|(d, _)| d)
            .find(|d| d.id == "copa-do-mundo-2026")
            .map(|d| d.fases[0].clubes());
        assert_eq!(copa, Some(32));
        let uefa = defs
            .iter()
            .find(|(d, _)| d.id == "eliminatorias-uefa-2026")
            .map(|(d, _)| d.participantes.len());
        // 13 grupos de 4: as 4 mais fracas ficam de fora
        assert_eq!(uefa, Some(52));
        // a Conmebol em pontos corridos com as 10
        let conmebol = defs
            .iter()
            .find(|(d, _)| d.id == "eliminatorias-conmebol-2026")
            .map(|(d, _)| (d.participantes.len(), d.fases[0].liga().is_some()));
        assert_eq!(conmebol, Some((10, true)));
    }

    #[test]
    fn torneios_nos_anos_das_edicoes_e_pausas_sem_taca() {
        let defs = competicoes(&mundo(), 2026);
        let joga = |id: &str| {
            defs.iter()
                .find(|(d, _)| d.id == id)
                .map(|(d, t)| (d.fases.is_empty(), t.is_some()))
        };
        assert_eq!(joga("eurocopa-2028"), Some((false, true)));
        assert_eq!(joga("eurocopa-2026"), Some((true, false)));
        assert_eq!(joga("copa-da-africa-2027"), Some((false, true)));
        assert_eq!(joga("liga-das-nacoes-2026"), Some((false, true)));
        assert_eq!(joga("finalissima-2029"), Some((false, true)));
        // a Copa America com as 10 da Conmebol e 6 convidadas
        let america = defs
            .iter()
            .find(|(d, _)| d.id == "copa-america-2028")
            .map(|(d, _)| d.participantes.len());
        assert_eq!(america, Some(16));
    }

    #[test]
    fn poucas_selecoes_encolhem_a_copa_ou_tiram_o_torneio() {
        // 8 da Uefa e 6 da Conmebol: 4 + 3 vagas = 7, sem Copa
        let mut poucas = nacoes(Confederation::Uefa, "u", 8);
        poucas.extend(nacoes(Confederation::Conmebol, "s", 6));
        let defs = competicoes(&poucas, 2026);
        assert!(!defs.iter().any(|(d, _)| d.serie_id() == "copa-do-mundo"));
        // a Eurocopa com 8; sem a Copa America (6), sem Finalissima
        assert!(
            defs.iter()
                .any(|(d, _)| d.id == "eurocopa-2028" && d.participantes.len() == 8)
        );
        assert!(!defs.iter().any(|(d, _)| d.serie_id() == "finalissima"));
        // com 16 da Uefa e 10 da Conmebol: 8 + 5 = 13 vagas, Copa de 8
        let mut mais = nacoes(Confederation::Uefa, "u", 16);
        mais.extend(nacoes(Confederation::Conmebol, "s", 10));
        let defs = competicoes(&mais, 2026);
        let copa = defs
            .iter()
            .find(|(d, _)| d.id == "copa-do-mundo-2026")
            .map(|(d, _)| d.fases[0].clubes());
        assert_eq!(copa, Some(8));
    }

    /// Achado da frente RV: confederacao com numero impar de selecoes (ou
    /// grupos de 3) gerava liga sem folga e o pack nao fechava. Toda fase de
    /// todo tamanho de confederacao tem de passar na validacao do motor.
    #[test]
    fn toda_fase_valida_com_qualquer_numero_de_selecoes() {
        for n in 1..=60u8 {
            let mut lista = mundo();
            lista.retain(|s| s.confederacao != Confederation::Caf);
            lista.extend(nacoes(Confederation::Caf, "f", n));
            for (def, _) in competicoes(&lista, 2026) {
                for fase in &def.fases {
                    assert_eq!(fase.validate(), Ok(()), "{} com {n} da Caf", def.id);
                }
            }
        }
    }
}
