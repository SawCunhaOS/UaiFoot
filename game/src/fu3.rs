//! Frente FU3 (13ª rodada, frente única de UI): o estado e as ações das
//! telas desta frente (colunas e filtros salvos, Estaduais, amistosos), num
//! módulo próprio como os da UP e da UM: um campo no `Game` ([`Estado`]) e
//! uma variante no `Action` (`Action::Fu3`).

use crate::career::Tabela;
use crate::{Game, Screen};

/// O que as telas da FU3 lembram entre um redesenho e outro.
#[derive(Clone, Debug, Default)]
pub struct Estado {
    /// Story 8.1: a escolha de colunas da tabela aberta.
    pub colunas: bool,
    /// Story 10.6 (tela 10b): o amistoso em montagem: a página das datas
    /// livres, a data, o mando e o adversário escolhidos (`None`: o primeiro
    /// da lista; uma escolha que saiu da lista volta ao primeiro).
    pub am_pagina: usize,
    pub am_data: Option<uaifoot_core::Date>,
    pub am_fora: bool,
    pub am_rival: Option<u32>,
    /// Competições sem participação (tela 16c): o país aberto na aba
    /// "Outras competições".
    pub pais: Option<String>,
}

/// As ações da FU3.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Acao {
    /// Story 8.1: abre ou fecha a escolha de colunas.
    Colunas,
    /// Story 8.1: mostra ou esconde a coluna (pela chave de ordenação).
    Coluna(u8),
    /// Story 8.1: volta a tabela da tela ao padrão (ordem, filtro, colunas).
    Restaurar,
    /// Story 10.6: anda as páginas de datas livres (`-1` ou `+1`).
    AmPagina(i8),
    AmData(uaifoot_core::Date),
    /// Story 10.6: `true` = fora de casa.
    AmFora(bool),
    AmRival(u32),
    /// Tela 16c: abre o país (de novo: fecha) na aba "Outras competições".
    Pais(String),
}

/// O nome de uma tela nas preferências das tabelas.
pub fn chave(s: Screen) -> String {
    format!("{s:?}")
}

/// As telas de tabela cujas escolhas ficam guardadas; as dos passos de um
/// fluxo (o filtro de países do Novo jogo) começam sempre limpas.
pub fn guarda(s: Screen) -> bool {
    matches!(
        s,
        Screen::Squad
            | Screen::Clubs
            | Screen::Table
            | Screen::Coaches
            | Screen::Contratacoes
            | Screen::National
    )
}

pub fn act(g: &mut Game, a: Acao) {
    match a {
        Acao::Colunas => g.fu3.colunas = !g.fu3.colunas,
        Acao::Coluna(c) => {
            let mut t = g.tabela_atual();
            if let Some(i) = t.ocultas.iter().position(|x| *x == c) {
                t.ocultas.remove(i);
            } else {
                t.ocultas.push(c);
                t.ocultas.sort_unstable();
                // a coluna escondida nao segue ordenando
                if t.sort.is_some_and(|s| s.0 == c) {
                    t.sort = None;
                }
            }
            g.sort = t.sort;
            g.guardar_tabela(t);
        }
        Acao::AmPagina(d) => {
            g.fu3.am_pagina = g.fu3.am_pagina.saturating_add_signed(isize::from(d));
        }
        Acao::AmData(d) => g.fu3.am_data = Some(d),
        Acao::AmFora(f) => g.fu3.am_fora = f,
        Acao::AmRival(r) => g.fu3.am_rival = Some(r),
        Acao::Pais(p) => {
            g.fu3.pais = (g.fu3.pais.as_ref() != Some(&p)).then_some(p);
        }
        Acao::Restaurar => {
            g.sort = None;
            g.filter.clear();
            g.guardar_tabela(Tabela::default());
        }
    }
}

impl Game {
    /// Story 8.1: as escolhas da tabela da tela aberta, com a ordem e o
    /// filtro de agora.
    pub fn tabela_atual(&self) -> Tabela {
        Tabela {
            sort: self.sort,
            filtro: self.filter.clone(),
            ..self.tabelas.de(&chave(self.screen))
        }
    }

    /// Story 8.1: as colunas escondidas da tela aberta.
    pub fn ocultas(&self) -> Vec<u8> {
        self.tabelas.de(&chave(self.screen)).ocultas
    }

    /// Guarda as escolhas da tela aberta e grava, se mudaram. Erro de disco
    /// nao interrompe o jogo: a escolha vale na sessao e o aviso aparece.
    pub fn guardar_tabela(&mut self, t: Tabela) {
        let tela = chave(self.screen);
        if self.tabelas.guardar(&tela, t)
            && let Err(e) = self.tabelas.save()
        {
            self.fail(e);
        }
    }

    /// Ao sair da tela: o filtro e a ordem dela ficam para a proxima vez.
    pub fn guardar_ao_sair(&mut self) {
        if !guarda(self.screen) {
            return;
        }
        let t = self.tabela_atual();
        self.guardar_tabela(t);
    }
}

// ------------------------------------------------- regulamento (8.2 e 8.3)

use uaifoot_core::rules::{
    CompetitionDef, DiaDoAno, EliminationDef, LegMode, StageDef, Tiebreaker, Turnos, ZoneKind,
};
use uaifoot_core::{ClubId, CompetitionId, World};

/// Uma linha do cartão "Sobre" (telas 17 e 17b): o rótulo, o texto e, nas
/// zonas, o tipo (para a cor; o texto já diz o que é).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinhaRegra {
    pub rotulo: String,
    pub valor: String,
    pub zona: Option<ZoneKind>,
}

/// Stories 8.2 e 8.3: o regulamento de uma competição, lido da definição
/// dela no mundo (o motor não monta uma View para isso): formato de cada
/// fase, desempate, zonas (acesso, vagas, rebaixamento), datas e, no
/// Estadual, as divisões do estado. Mostra o que a definição disser: a regra
/// de acesso entre divisões estaduais vem das zonas e da renovação do pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Regulamento {
    pub linhas: Vec<LinhaRegra>,
    /// A UF do Estadual e as divisões dele (`id`, nome), a 1ª primeiro.
    pub uf: Option<String>,
    pub divisoes: Vec<(u32, String)>,
}

fn linha(rotulo: &str, valor: String, zona: Option<ZoneKind>) -> LinhaRegra {
    LinhaRegra {
        rotulo: rotulo.to_owned(),
        valor,
        zona,
    }
}

fn mata_mata(e: &EliminationDef, rotulo: &str) -> String {
    let jogos = match e.jogos {
        LegMode::Single => tr!("jogo único"),
        LegMode::TwoLegs => tr!("ida e volta"),
    };
    trf!("{} com {} · {}", rotulo, e.clubes(), jogos)
}

/// "8 clubes · turno único", "grupos de 4 · 16 clubes", "mata-mata com 4 ·
/// ida e volta".
fn formato(f: &StageDef) -> String {
    let turnos = |t: Turnos| match t {
        Turnos::Unico => tr!("turno único"),
        Turnos::TurnoEReturno => tr!("turno e returno"),
    };
    match f {
        StageDef::League(l) => trf!("{} clubes · {}", l.clubes(), turnos(l.turnos)),
        StageDef::Groups(g) => trf!(
            "{} grupos de {} · {}",
            g.grupos,
            g.tamanho(),
            turnos(g.liga.turnos)
        ),
        StageDef::Knockout(e) => mata_mata(e, tr!("mata-mata")),
        StageDef::Playoff(e) => mata_mata(e, tr!("repescagem")),
        StageDef::Final(e) => mata_mata(e, tr!("final")),
    }
}

fn desempate(t: Tiebreaker) -> &'static str {
    match t {
        Tiebreaker::Points => tr!("pontos"),
        Tiebreaker::Wins => tr!("vitórias"),
        Tiebreaker::GoalDiff => tr!("saldo"),
        Tiebreaker::GoalsFor => tr!("gols pró"),
        Tiebreaker::HeadToHead => tr!("confronto direto"),
        Tiebreaker::FewestRedCards => tr!("menos vermelhos"),
        Tiebreaker::FewestYellowCards => tr!("menos amarelos"),
        Tiebreaker::DrawLot => tr!("sorteio"),
    }
}

fn dia(d: DiaDoAno) -> String {
    format!("{:02}/{:02}", d.dia, d.mes)
}

/// As definições vigentes na temporada de cada uma, uma por série.
fn vigentes(w: &World) -> impl Iterator<Item = (CompetitionId, &CompetitionDef)> {
    w.competicoes
        .iter()
        .map(|(id, c)| (id, &c.def))
        .filter(|(_, d)| d.vigente(uaifoot_core::competitions::temporada_em(d, w.data)))
}

/// O `estado` de um Estadual é uma UF de duas letras; as copas regionais
/// usam o mesmo campo com o nome da região ("NORDESTE").
fn uf(d: &CompetitionDef) -> Option<&str> {
    d.estado
        .as_deref()
        .filter(|e| e.len() == 2 && e.chars().all(|c| c.is_ascii_uppercase()))
}

/// As divisões do estado `uf`, da 1ª para baixo (`divisao`, depois nome).
fn divisoes_de(w: &World, uf: &str) -> Vec<(u32, String)> {
    let mut v: Vec<_> = vigentes(w)
        .filter(|(_, d)| self::uf(d) == Some(uf))
        .map(|(id, d)| (d.divisao.unwrap_or(u8::MAX), d.nome.clone(), id.0))
        .collect();
    v.sort();
    v.dedup_by(|a, b| a.1 == b.1);
    v.into_iter().map(|(_, n, id)| (id, n)).collect()
}

pub fn regulamento(w: &World, id: u32) -> Option<Regulamento> {
    let def = &w.competicoes.get(CompetitionId(id)).ok()?.def;
    let mut linhas = Vec::new();
    for (i, f) in def.fases.iter().enumerate() {
        let rotulo = if def.fases.len() == 1 {
            tr!("Formato").to_owned()
        } else {
            trf!("Fase {}", i + 1)
        };
        linhas.push(linha(&rotulo, formato(f), None));
    }
    // o desempate e as zonas da primeira fase de pontos (a que tem tabela)
    let liga = def.fases.iter().find_map(|f| match f {
        StageDef::League(l) => Some(l),
        StageDef::Groups(g) => Some(&g.liga),
        _ => None,
    });
    if let Some(l) = liga {
        let d: Vec<_> = l
            .desempates
            .iter()
            .filter(|t| **t != Tiebreaker::Points)
            .map(|t| desempate(*t))
            .collect();
        if !d.is_empty() {
            linhas.push(linha(tr!("Desempate"), d.join(", "), None));
        }
        for z in l.zonas.iter().filter(|z| z.kind != ZoneKind::Neutral) {
            let rotulo = match z.kind {
                ZoneKind::Promotion => tr!("Acesso"),
                ZoneKind::Relegation => tr!("Rebaixamento"),
                _ => tr!("Classificação"),
            };
            let faixa = if z.from_pos == z.to_pos {
                format!("{}º", z.from_pos)
            } else {
                trf!("{}º a {}º", z.from_pos, z.to_pos)
            };
            linhas.push(linha(
                rotulo,
                format!("{faixa} · {}", z.label),
                Some(z.kind),
            ));
        }
    }
    // inicio e fim: as datas fixas das fases, senao a janela do calendario
    let datas: Vec<DiaDoAno> = def
        .fases
        .iter()
        .flat_map(|f| match f {
            StageDef::League(l) => l.datas.clone(),
            StageDef::Groups(g) => g.liga.datas.clone(),
            StageDef::Knockout(e) | StageDef::Playoff(e) | StageDef::Final(e) => e.datas.clone(),
        })
        .collect();
    let (ini, fim) = match (datas.first(), datas.last(), def.window) {
        (Some(a), Some(b), _) => (Some(*a), Some(*b)),
        (_, _, Some(j)) => (Some(j.start), Some(j.end)),
        _ => (None, None),
    };
    if let (Some(a), Some(b)) = (ini, fim) {
        linhas.push(linha(tr!("Início"), dia(a), None));
        linhas.push(linha(tr!("Final"), dia(b), None));
    }
    let uf = self::uf(def).map(ToOwned::to_owned);
    let divisoes = uf.as_deref().map(|u| divisoes_de(w, u)).unwrap_or_default();
    Some(Regulamento {
        linhas,
        uf,
        divisoes,
    })
}

/// Story 8.3: um estado na aba Estaduais.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Estadual {
    pub uf: String,
    pub divisoes: Vec<(u32, String)>,
    /// Campeão e vice da última edição encerrada da 1ª divisão, e o ano.
    pub campeao: Option<(u32, String, u16)>,
    pub vice: Option<(u32, String)>,
    /// Os clubes inscritos em todas as divisões do estado.
    pub clubes: usize,
}

fn nome_clube(w: &World, c: ClubId) -> String {
    w.clubes
        .get(c)
        .ok()
        .and_then(|x| w.nomes.get(x.nome).ok())
        .map_or_else(|| "—".into(), ToOwned::to_owned)
}

/// A classificação final mais recente de `id` (encerrada na temporada, nas
/// completas ou nas compactadas), com o ano.
fn ultima_final(w: &World, id: CompetitionId) -> Option<(u16, Vec<ClubId>)> {
    let h = &w.historico;
    let resumos = h
        .decidido
        .encerradas
        .iter()
        .rev()
        .chain(h.recent_seasons.iter().rev().map(|(a, s)| (a, &s.summary)))
        .chain(h.archived_seasons.iter().rev());
    resumos
        .filter_map(|(ano, s)| {
            let c = s.competitions.get(&id)?;
            let mut ordem = c.classificacao.clone();
            if ordem.is_empty() {
                ordem.extend(c.campeao);
            }
            (!ordem.is_empty()).then_some((*ano, ordem))
        })
        .next()
}

/// Story 8.3: os estados com Estadual no mundo, em ordem de UF.
pub fn estaduais(w: &World) -> Vec<Estadual> {
    let ufs: std::collections::BTreeSet<String> = vigentes(w)
        .filter_map(|(_, d)| uf(d).map(ToOwned::to_owned))
        .collect();
    ufs.into_iter()
        .map(|uf| {
            let divisoes = divisoes_de(w, &uf);
            let clubes = divisoes
                .iter()
                .filter_map(|(id, _)| w.competicoes.get(CompetitionId(*id)).ok())
                .map(|c| c.def.participantes.len())
                .sum();
            let final_ = divisoes
                .first()
                .and_then(|(id, _)| ultima_final(w, CompetitionId(*id)));
            let campeao = final_
                .as_ref()
                .and_then(|(ano, o)| o.first().map(|c| (c.0, nome_clube(w, *c), *ano)));
            let vice = final_
                .as_ref()
                .and_then(|(_, o)| o.get(1).map(|c| (c.0, nome_clube(w, *c))));
            Estadual {
                uf,
                divisoes,
                campeao,
                vice,
                clubes,
            }
        })
        .collect()
}

/// A UF do Estadual que `clube` disputa nesta temporada (alguma fase de
/// pontos de uma competicao com `estado`).
pub fn uf_do_clube(w: &World, clube: ClubId) -> Option<String> {
    w.ligas
        .iter()
        .filter(|(_, l)| l.clubes.contains(&clube))
        .find_map(|(fase, _)| {
            uf(&w.competicoes.get(fase.competicao).ok()?.def).map(ToOwned::to_owned)
        })
}

#[cfg(any(test, target_arch = "wasm32"))]
impl Game {
    /// FU3 (taticas na web): aplica as taticas escolhidas no seletor, na
    /// ordem; a ultima vale. Sem carreira aberta, avisa.
    pub fn importar_taticas(&mut self, files: Vec<(String, Vec<u8>)>) {
        for (name, bytes) in files {
            let Some(c) = self.career.as_mut() else {
                self.fail(tr!("Abra uma carreira para importar a tática.").to_owned());
                return;
            };
            match c.import_tactic_bytes(&name, &bytes) {
                Ok(n) => self.ok(trf!(
                    "Tática importada de {}; quem não está no elenco virou escolha automática.",
                    n
                )),
                Err(e) => self.fail(e),
            }
        }
    }
}
