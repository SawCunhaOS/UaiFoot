//! Clubes (story 8-4) e a busca global (story 8-8): projecoes puras do mundo.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use uaifoot_core::{ClubId, CoachId, CompetitionId, MatchId, PlayerId, World, divisao_do_clube};

use crate::EngineError;
use crate::views::competitions::nome_clube;
use crate::views::squad::squad_view;

/// Uma linha da lista de clubes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClubRowView {
    pub id: ClubId,
    pub name: String,
    /// `1` = Serie A; o maior numero e estadual ou sem divisao.
    pub division: u8,
    pub state: Option<String>,
    /// Story 18.3: o pais do clube.
    pub country: String,
    /// `None` = cargo vago.
    pub coach: Option<(CoachId, String)>,
    pub stadium: String,
    /// Media dos 11 melhores `overall` do elenco profissional (`0..=100`).
    pub strength: u8,
}

/// Um jogo encerrado do clube, do ponto de vista dele.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClubMatchView {
    pub id: MatchId,
    pub date: uaifoot_core::Date,
    pub home: bool,
    pub opponent: (ClubId, String),
    /// Gols do clube e do adversario.
    pub score: (u8, u8),
    pub competition: Option<String>,
}

/// A ficha do clube: fatos, competicoes da temporada, ultimos jogos e elenco.
#[derive(Clone, Debug, PartialEq)]
pub struct ClubSheetView {
    pub row: ClubRowView,
    pub capacity: u32,
    pub colors: (String, String),
    pub competitions: Vec<(CompetitionId, String)>,
    pub last_matches: Vec<ClubMatchView>,
    pub squad: crate::dto::SquadView,
    /// Recordes historicos (FR-46).
    pub records: crate::views::ClubRecordsView,
    /// V10: o primeiro rival declarado no pack.
    pub rival: Option<(ClubId, String)>,
    /// Item 19 de 16/12/2026: cada rival (declarado por qualquer dos lados) e
    /// o retrospecto oficial contra ele desde o inicio do save.
    pub classicos: Vec<(ClubId, String, uaifoot_core::Retrospecto)>,
    /// V10/K7: ano de fundacao.
    pub founded: Option<u16>,
    /// V10: o caixa do clube hoje; `None` sem financas (selecao, estrangeiro).
    pub balance: Option<uaifoot_core::Money>,
    /// V10: a colocacao de cada temporada encerrada, da mais recente.
    pub history: Vec<crate::views::ClubSeasonView>,
}

fn nome(world: &World, id: uaifoot_core::NameId) -> String {
    world.nomes.get(id).unwrap_or_default().to_owned()
}

/// Media dos 11 melhores do elenco profissional.
fn strength(world: &World, id: ClubId) -> u8 {
    let Ok(v) = squad_view(world, id) else {
        return 0;
    };
    let mut o: Vec<u32> = v
        .professionals
        .iter()
        .map(|p| u32::from(p.overall))
        .collect();
    o.sort_unstable_by_key(|&x| Reverse(x));
    o.truncate(11);
    u8::try_from(o.iter().sum::<u32>() / (o.len().max(1) as u32)).unwrap_or(0)
}

fn club_row(world: &World, id: ClubId) -> Result<ClubRowView, EngineError> {
    let c = world.clubes.get(id)?;
    let regras = world.regras_carreira()?;
    let coach = world
        .tecnicos
        .get(c.tecnico)
        .ok()
        .map(|t| (c.tecnico, nome(world, t.nome)));
    let stadium = world
        .estadios
        .get(c.estadio)
        .map(|e| nome(world, e.nome))
        .unwrap_or_default();
    Ok(ClubRowView {
        id,
        name: nome(world, c.nome),
        division: divisao_do_clube(world, c, &regras.ofertas),
        state: c.estado.clone(),
        country: world
            .selecoes
            .get(c.pais)
            .map(|n| nome(world, n.nome))
            .unwrap_or_default(),
        coach,
        stadium,
        strength: strength(world, id),
    })
}

/// Os clubes (sem selecoes), da divisao mais alta para a mais baixa e por
/// nome; `division` filtra, `query` busca no nome sem acento nem caixa.
pub fn clubs_view(
    world: &World,
    division: Option<u8>,
    query: &str,
) -> Result<Vec<ClubRowView>, EngineError> {
    let q = fold(query);
    let mut out = Vec::new();
    for (id, c) in world.clubes.iter() {
        if c.selecao.is_some() || !fold(&nome(world, c.nome)).contains(&q) {
            continue;
        }
        let row = club_row(world, id)?;
        if division.is_none_or(|d| d == row.division) {
            out.push(row);
        }
    }
    out.sort_by(|a, b| (a.division, &a.name).cmp(&(b.division, &b.name)));
    Ok(out)
}

/// A ficha de um clube; `ClubId` inexistente devolve `NotFound`.
pub fn club_sheet_view(world: &World, id: ClubId) -> Result<ClubSheetView, EngineError> {
    let row = club_row(world, id)?;
    let c = world.clubes.get(id)?;
    let capacity = world.estadios.get(c.estadio).map_or(0, |e| e.capacidade);
    let origem = c.origem.as_ref().map(|s| s.as_str().to_owned());
    let mut competitions: Vec<(CompetitionId, String)> = world
        .competicoes
        .iter()
        .filter(|(_, k)| {
            let d = &k.def;
            d.valid_from <= world.season
                && d.valid_until.is_none_or(|u| world.season <= u)
                && origem
                    .as_deref()
                    .is_some_and(|o| d.participantes.iter().any(|p| p == o))
        })
        .map(|(cid, k)| (cid, k.def.nome.clone()))
        .collect();
    competitions.dedup_by(|a, b| a.1 == b.1);
    let mut last_matches: Vec<ClubMatchView> = world
        .partidas
        .iter()
        .filter(|(_, f)| f.mandante == id || f.visitante == id)
        .filter_map(|(mid, f)| {
            let r = f.resultado.as_ref()?;
            let home = f.mandante == id;
            let other = if home { f.visitante } else { f.mandante };
            let score = if home {
                (r.gols_mandante, r.gols_visitante)
            } else {
                (r.gols_visitante, r.gols_mandante)
            };
            let competition = f
                .fase
                .and_then(|fase| world.competicoes.get(fase.competicao).ok())
                .map(|k| k.def.nome.clone());
            Some(ClubMatchView {
                id: mid,
                date: f.data,
                home,
                opponent: (other, nome_clube(world, other)),
                score,
                competition,
            })
        })
        .collect();
    last_matches.sort_by_key(|m| Reverse((m.date, m.id)));
    last_matches.truncate(5);
    Ok(ClubSheetView {
        row,
        capacity,
        colors: (c.cores.primaria.clone(), c.cores.secundaria.clone()),
        competitions,
        last_matches,
        squad: squad_view(world, id)?,
        records: crate::views::club_records_view(world, id),
        rival: c.rivais.first().map(|&r| (r, nome_clube(world, r))),
        classicos: world
            .clubes
            .iter()
            .filter(|&(k, _)| k != id && world.rivais(id, k))
            .map(|(k, _)| {
                let r = world
                    .recordes
                    .clubes
                    .get(&id)
                    .and_then(|x| x.classicos.get(&k))
                    .copied()
                    .unwrap_or_default();
                (k, nome_clube(world, k), r)
            })
            .collect(),
        founded: world.historico.anteriores.get(&id).and_then(|h| h.fundacao),
        balance: world.gestao.financas.get(&id).map(|f| f.caixa),
        history: crate::views::club_seasons_view(world, id),
    })
}

/// Um resultado da busca global.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SearchHit {
    Player {
        id: PlayerId,
        name: String,
        club: Option<String>,
    },
    Club {
        id: ClubId,
        name: String,
    },
    Coach {
        id: CoachId,
        name: String,
        club: Option<String>,
    },
    Competition {
        id: CompetitionId,
        name: String,
    },
}

/// Minusculas e sem acento: "São" acha "sao".
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// Busca global (FR-18): jogadores, clubes, tecnicos e competicoes cujo nome
/// contem `query`. Clubes e competicoes vem primeiro; `offset`/`limit` paginam
/// a lista inteira. Menos de 2 letras nao busca.
pub fn search_view(world: &World, query: &str, offset: usize, limit: usize) -> Vec<SearchHit> {
    let q = fold(query.trim());
    if q.chars().count() < 2 {
        return Vec::new();
    }
    let hit = |n: &str| fold(n).contains(&q);
    // quem joga e quem treina onde: uma varredura dos clubes
    let mut player_club: BTreeMap<PlayerId, String> = BTreeMap::new();
    let mut coach_club: BTreeMap<CoachId, String> = BTreeMap::new();
    let mut clubs = Vec::new();
    for (id, c) in world.clubes.iter() {
        let n = nome(world, c.nome);
        for &p in c.profissionais.iter().chain(&c.juniores) {
            player_club.insert(p, n.clone());
        }
        coach_club.entry(c.tecnico).or_insert_with(|| n.clone());
        if c.selecao.is_none() && hit(&n) {
            clubs.push(SearchHit::Club { id, name: n });
        }
    }
    let mut out = clubs;
    let mut seen = Vec::new();
    for (id, k) in world.competicoes.iter() {
        if hit(&k.def.nome) && !seen.contains(&k.def.nome) {
            seen.push(k.def.nome.clone());
            out.push(SearchHit::Competition {
                id,
                name: k.def.nome.clone(),
            });
        }
    }
    for (id, t) in world.tecnicos.iter() {
        let n = nome(world, t.nome);
        if hit(&n) {
            out.push(SearchHit::Coach {
                id,
                name: n,
                club: coach_club.get(&id).cloned(),
            });
        }
    }
    for (id, p) in world.jogadores.iter() {
        let n = nome(world, p.nome);
        if hit(&n) {
            out.push(SearchHit::Player {
                id,
                name: n,
                club: player_club.get(&id).cloned(),
            });
        }
    }
    out.into_iter().skip(offset).take(limit).collect()
}

/// C14: uma tela ou acao achada pela busca Ctrl+K (grupo "Telas e acoes").
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ScreenActionHit {
    /// Chave estavel que o jogo liga a tela ou a acao.
    pub key: &'static str,
    pub label: &'static str,
    /// `false` = abre uma tela; `true` = executa uma acao.
    pub action: bool,
    /// O atalho do protótipo (tela 43).
    pub shortcut: Option<&'static str>,
}

/// As telas e as acoes que a busca acha: chave, rotulo, se e acao, atalho e
/// palavras a mais para achar (sem acento).
const TELAS_E_ACOES: &[(&str, &str, bool, Option<&str>, &str)] = &[
    ("inicio", "Início", false, Some("H"), "home painel"),
    (
        "caixa",
        "Caixa de entrada",
        false,
        Some("I"),
        "inbox mensagens propostas decisoes",
    ),
    (
        "calendario",
        "Calendário",
        false,
        Some("C"),
        "agenda jogos datas",
    ),
    ("elenco", "Elenco", false, Some("E"), "jogadores plantel"),
    ("tatica", "Tática", false, Some("A"), "escalacao formacao"),
    ("partidas", "Partidas", false, Some("P"), "jogos resultados"),
    (
        "treinos",
        "Treinos & Base",
        false,
        Some("R"),
        "treino base juniores",
    ),
    (
        "financas",
        "Finanças",
        false,
        Some("F"),
        "dinheiro caixa orcamento folha",
    ),
    (
        "meuClube",
        "Meu clube",
        false,
        Some("M"),
        "estadio patrocinio",
    ),
    (
        "contratacoes",
        "Contratações",
        false,
        Some("J"),
        "mercado transferencias comprar vender",
    ),
    ("clubes", "Clubes", false, Some("B"), "times"),
    ("feed", "Feed", false, Some("N"), "noticias"),
    (
        "competicoes",
        "Competições",
        false,
        Some("T"),
        "tabela campeonatos",
    ),
    (
        "tecnicos",
        "Técnicos",
        false,
        Some("O"),
        "treinadores ranking",
    ),
    ("selecao", "Seleção", false, Some("L"), "convocacao"),
    (
        "carreira",
        "Carreira",
        false,
        Some("K"),
        "atributos pontos historico",
    ),
    ("saves", "Saves", false, Some("V"), "carregar jogos salvos"),
    (
        "configuracoes",
        "Configurações",
        false,
        Some("G"),
        "opcoes preferencias",
    ),
    (
        "avancar",
        "Avançar até o próximo jogo",
        true,
        Some("Espaço"),
        "continuar",
    ),
    ("avancarDia", "Avançar um dia", true, Some("D"), "+1 dia"),
    ("salvar", "Salvar", true, Some("F5"), "gravar"),
    (
        "atalhos",
        "Atalhos do teclado",
        true,
        Some("?"),
        "ajuda teclas",
    ),
    (
        "sairAoTitulo",
        "Sair ao título",
        true,
        Some("Ctrl+Q"),
        "menu sair",
    ),
];

/// C14: as telas e acoes cujo rotulo ou palavras contem `query`, na ordem da
/// barra lateral e depois as acoes. Menos de 2 letras nao busca, como
/// [`search_view`].
pub fn search_screens_actions(query: &str) -> Vec<ScreenActionHit> {
    let q = fold(query.trim());
    if q.chars().count() < 2 {
        return Vec::new();
    }
    TELAS_E_ACOES
        .iter()
        .filter(|(_, label, _, _, extra)| fold(label).contains(&q) || fold(extra).contains(&q))
        .map(|&(key, label, action, shortcut, _)| ScreenActionHit {
            key,
            label,
            action,
            shortcut,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clubs_list_sheet_and_search() -> Result<(), Box<dyn std::error::Error>> {
        let session = crate::tests::sample_game()?;
        let world = &session.sim_state().world;
        let all = clubs_view(world, None, "")?;
        assert!(!all.is_empty());
        assert!(all.windows(2).all(|w| w[0].division <= w[1].division));
        let first = &all[0];
        let only = clubs_view(world, Some(first.division), "")?;
        assert!(only.iter().all(|c| c.division == first.division));
        // a busca do nome sem acento e em maiusculas acha o clube
        let q = fold(&first.name).to_uppercase();
        let found = clubs_view(world, None, &q)?;
        assert!(found.iter().any(|c| c.id == first.id));
        let sheet = club_sheet_view(world, first.id)?;
        assert_eq!(sheet.row.id, first.id);
        assert!(!sheet.squad.professionals.is_empty());
        assert!(matches!(
            club_sheet_view(world, ClubId(u32::MAX)),
            Err(crate::EngineError::Core(
                uaifoot_core::CoreError::NotFound { kind: "ClubId", .. }
            ))
        ));
        let hits = search_view(world, &first.name, 0, 20);
        assert!(hits.iter().any(|h| *h
            == SearchHit::Club {
                id: first.id,
                name: first.name.clone()
            }));
        assert!(search_view(world, "a", 0, 20).is_empty());
        // C14: telas e acoes pelo nome sem acento ou por palavra a mais
        let telas = search_screens_actions("contrata");
        assert_eq!(
            telas.first().map(|h| (h.key, h.action)),
            Some(("contratacoes", false))
        );
        assert!(
            search_screens_actions("mercado")
                .iter()
                .any(|h| h.key == "contratacoes")
        );
        assert!(search_screens_actions("avanc").iter().all(|h| h.action));
        assert!(search_screens_actions("a").is_empty());
        assert!(search_view(world, &first.name, 0, 0).is_empty());
        Ok(())
    }
}
