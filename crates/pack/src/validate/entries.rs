//! O grafo das entradas por origem: cada vaga aponta uma origem que existe, o
//! grafo de fases e aciclico e a origem termina antes de a fase abrir.

use std::collections::{BTreeMap, BTreeSet};

use uaifoot_rules::{CompetitionDef, EntrySource, StageDef};

use super::Records;
use crate::PackError;

/// `(competicao, fase)`.
type No<'a> = (&'a str, usize);

/// Uma dependencia de uma fase.
struct Aresta<'a> {
    alvo: No<'a>,
    vaga: String,
    /// `false` na exclusao do ranking: dependem-se dos participantes da outra
    /// competicao, nao do resultado dela.
    resultado: bool,
}

type Grafo<'a> = BTreeMap<No<'a>, Vec<Aresta<'a>>>;

pub(super) fn check_entries(r: &Records) -> Result<(), PackError> {
    let mut grafo = Grafo::new();
    for (id, def) in &r.competicoes {
        for (indice, fase) in def.fases.iter().enumerate() {
            let arestas = arestas(r, def, indice, fase)?;
            grafo.insert((id, indice), arestas);
            check_teto(r, def, fase)?;
        }
    }
    check_ciclos(&grafo)?;
    check_datas(r, &grafo)?;
    check_exclusoes(r, &grafo)
}

fn erro(competicao: &str, fase: usize, vaga: &str, motivo: &'static str) -> PackError {
    PackError::UnresolvedSlot {
        caminho: caminho(competicao),
        competicao: competicao.to_owned(),
        fase,
        vaga: vaga.to_owned(),
        motivo,
    }
}

fn caminho(competicao: &str) -> String {
    format!("competicoes/{competicao}.ron")
}

/// As dependencias da fase, recusando cada vaga sem origem.
fn arestas<'a>(
    r: &'a Records,
    def: &'a CompetitionDef,
    indice: usize,
    fase: &'a StageDef,
) -> Result<Vec<Aresta<'a>>, PackError> {
    let entrada = fase.entrada();
    let fontes = entrada.fontes();
    if fontes.is_empty() {
        return Err(erro(&def.id, indice, "Combined", "entrada sem fontes"));
    }
    let herda = fase.liga().is_some_and(|l| !l.zera_pontos);
    let agendada = r.calendario.competicoes.contains(&def.id);
    let mut arestas = Vec::new();
    let mut fixas = 0;
    // posicoes ja tomadas de cada fase de origem
    let mut tomadas: BTreeSet<(&str, u8, u16)> = BTreeSet::new();
    for (i, fonte) in fontes.iter().enumerate() {
        let vaga = format!("#{i} {fonte:?}");
        let recusa = |motivo| erro(&def.id, indice, &vaga, motivo);
        // a origem existe, vale em todas as temporadas da fase e e disputada
        let origem = |id: &str| {
            let outra = r
                .competicoes
                .get(id)
                .ok_or_else(|| recusa("competicao de origem inexistente"))?;
            if !cobre(outra, def) {
                return Err(recusa(
                    "a origem nao vale em todas as temporadas da competicao",
                ));
            }
            if agendada && !r.calendario.competicoes.contains(&outra.id) {
                return Err(recusa("competicao de origem fora do calendario"));
            }
            Ok(outra)
        };
        if herda
            && !matches!(fonte, EntrySource::FromOutcome { comp_id, stage_idx, .. }
                if comp_id == &def.id
                    && def.fases.get(usize::from(*stage_idx)).is_some_and(|f| f.liga().is_some()))
        {
            return Err(recusa(
                "pontos so se herdam de liga ou grupos da mesma competicao",
            ));
        }
        match fonte {
            EntrySource::Fixed(n) => {
                fixas += 1;
                if *n == 0 || fixas > 1 {
                    return Err(recusa("no maximo uma fonte Fixed, com ao menos 1 clube"));
                }
            }
            EntrySource::FromOutcome {
                comp_id,
                stage_idx,
                from_rank,
                to_rank,
            } => {
                let outra = origem(comp_id)?;
                let anterior = outra
                    .fases
                    .get(usize::from(*stage_idx))
                    .ok_or_else(|| recusa("fase de origem inexistente"))?;
                if *from_rank == 0 || from_rank > to_rank || *to_rank > anterior.clubes() {
                    return Err(recusa("posicoes fora da classificacao de origem"));
                }
                if !(*from_rank..=*to_rank)
                    .all(|p| tomadas.insert((comp_id.as_str(), *stage_idx, p)))
                {
                    return Err(recusa("posicoes repetidas na mesma entrada"));
                }
                arestas.push(Aresta {
                    alvo: (&outra.id, usize::from(*stage_idx)),
                    vaga,
                    resultado: true,
                });
            }
            EntrySource::StateQualifiers { state, slots } => {
                let mut estaduais = r.competicoes.values().filter(|c| {
                    c.estado.as_ref() == Some(state)
                        && se_cruzam(c, def)
                        && (!agendada || r.calendario.competicoes.contains(&c.id))
                });
                let estadual = estaduais
                    .next()
                    .ok_or_else(|| recusa("nenhum campeonato estadual da UF"))?;
                if estaduais.next().is_some() {
                    return Err(recusa("mais de um campeonato estadual da UF"));
                }
                let estadual = origem(&estadual.id)?;
                let clubes = estadual.fases.iter().map(StageDef::clubes).max();
                if *slots == 0 || clubes.is_none_or(|n| *slots > n) {
                    return Err(recusa("o estadual nao tem clubes para as vagas"));
                }
                arestas.extend((0..estadual.fases.len()).map(|f| Aresta {
                    alvo: (&estadual.id, f),
                    vaga: vaga.clone(),
                    resultado: true,
                }));
            }
            EntrySource::CbfRanking {
                from_rank,
                count,
                exclude_comp,
            } => {
                let ultima = (usize::from(*from_rank) + usize::from(*count)).saturating_sub(1);
                if *from_rank == 0 || *count == 0 || ultima > r.calendario.ranking_cbf.len() {
                    return Err(recusa("o ranking_cbf nao cobre as vagas"));
                }
                if let Some(excluida) = exclude_comp {
                    let outra = origem(excluida)?;
                    arestas.extend((0..outra.fases.len()).map(|f| Aresta {
                        alvo: (&outra.id, f),
                        vaga: vaga.clone(),
                        resultado: false,
                    }));
                }
            }
            EntrySource::Combined(_) => return Err(recusa("Combined nao se aninha")),
        }
    }
    Ok(arestas)
}

/// `a` vale em todas as temporadas de `b`.
fn cobre(a: &CompetitionDef, b: &CompetitionDef) -> bool {
    a.valid_from <= b.valid_from
        && a.valid_until
            .is_none_or(|ate| b.valid_until.is_some_and(|fim| fim <= ate))
}

/// `a` e `b` tem alguma temporada em comum.
fn se_cruzam(a: &CompetitionDef, b: &CompetitionDef) -> bool {
    b.valid_until.is_none_or(|fim| a.valid_from <= fim)
        && a.valid_until.is_none_or(|fim| b.valid_from <= fim)
}

/// O teto por UF so da para conferir nos `participantes` fixos; o resto depende
/// dos resultados.
fn check_teto(r: &Records, def: &CompetitionDef, fase: &StageDef) -> Result<(), PackError> {
    let StageDef::Groups(g) = fase else {
        return Ok(());
    };
    let fixa = g.liga.entrada.fontes();
    let (Some(teto), true) = (
        g.restricao.max_per_state,
        fixa.iter().any(|f| matches!(f, EntrySource::Fixed(_))),
    ) else {
        return Ok(());
    };
    let recusa = |motivo| PackError::InvalidCompetition {
        caminho: caminho(&def.id),
        motivo,
    };
    let mut por_uf: BTreeMap<&str, u32> = BTreeMap::new();
    for id in &def.participantes {
        let uf = r
            .clubes
            .get(id)
            .and_then(|c| c.estado.as_deref())
            .ok_or_else(|| recusa("participante sem estado numa fase com teto por UF"))?;
        let n = por_uf.entry(uf).or_default();
        *n += 1;
        if *n > u32::from(g.grupos) * u32::from(teto) {
            return Err(recusa(
                "participantes demais de uma UF para o teto por grupo",
            ));
        }
    }
    Ok(())
}

/// Busca em profundidade, sem recursao: o pack nao e confiavel.
fn check_ciclos(grafo: &Grafo) -> Result<(), PackError> {
    let mut prontos = BTreeSet::new();
    for &inicio in grafo.keys() {
        if prontos.contains(&inicio) {
            continue;
        }
        // o caminho atual: cada no com o indice da proxima aresta
        let mut pilha = vec![(inicio, 0)];
        let mut no_caminho = BTreeSet::from([inicio]);
        while let Some((no, proxima)) = pilha.last_mut() {
            let no = *no;
            let Some(aresta) = grafo.get(&no).and_then(|a| a.get(*proxima)) else {
                pilha.pop();
                no_caminho.remove(&no);
                prontos.insert(no);
                continue;
            };
            *proxima += 1;
            let alvo = aresta.alvo;
            if no_caminho.contains(&alvo) {
                let ciclo: Vec<String> = pilha
                    .iter()
                    .map(|&(n, _)| n)
                    .skip_while(|&n| n != alvo)
                    .chain([alvo])
                    .map(|(c, f)| format!("{c}:{f}"))
                    .collect();
                return Err(PackError::CycleDetected {
                    caminho: caminho(no.0),
                    competicao: no.0.to_owned(),
                    fase: no.1,
                    vaga: aresta.vaga.clone(),
                    ciclo: ciclo.join(" -> "),
                });
            }
            if !prontos.contains(&alvo) {
                no_caminho.insert(alvo);
                pilha.push((alvo, 0));
            }
        }
    }
    Ok(())
}

/// Cada resultado de que a fase depende sai antes da sua primeira rodada, no
/// mesmo ano; senao ela nunca abriria.
fn check_datas(r: &Records, grafo: &Grafo) -> Result<(), PackError> {
    let datas = |(c, f): No| r.competicoes.get(c)?.fases.get(f).map(StageDef::datas);
    for (&no, arestas) in grafo {
        let Some(abertura) = datas(no).and_then(<[_]>::first) else {
            continue;
        };
        for aresta in arestas {
            // na exclusao importam os resultados que trazem os clubes de fora
            // para a outra competicao
            let origens: Vec<No> = if aresta.resultado {
                vec![aresta.alvo]
            } else {
                let de_fora = grafo.get(&aresta.alvo).into_iter().flatten();
                de_fora
                    .filter(|a| a.resultado && a.alvo.0 != aresta.alvo.0)
                    .map(|a| a.alvo)
                    .collect()
            };
            for origem in origens {
                let fim = datas(origem).and_then(<[_]>::last);
                if fim.is_some_and(|f| (f.mes, f.dia) >= (abertura.mes, abertura.dia)) {
                    return Err(erro(
                        no.0,
                        no.1,
                        &aresta.vaga,
                        "a origem termina depois da abertura da fase",
                    ));
                }
            }
        }
    }
    Ok(())
}

/// A competicao excluida do ranking nao pode, ela mesma, excluir outra.
fn check_exclusoes(r: &Records, grafo: &Grafo) -> Result<(), PackError> {
    let exclui = |id: &str| {
        r.competicoes.get(id).is_some_and(|c| {
            c.fases.iter().flat_map(|f| f.entrada().fontes()).any(|f| {
                matches!(
                    f,
                    EntrySource::CbfRanking {
                        exclude_comp: Some(_),
                        ..
                    }
                )
            })
        })
    };
    for (&no, arestas) in grafo {
        if let Some(a) = arestas.iter().find(|a| !a.resultado && exclui(a.alvo.0)) {
            return Err(erro(no.0, no.1, &a.vaga, "exclusao encadeada no ranking"));
        }
    }
    Ok(())
}
