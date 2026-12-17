//! Definicoes declarativas de competicoes e calendario.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Uma competicao (`competicoes/<id>.ron`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompetitionDef {
    pub id: String,
    pub nome: String,
    /// `id` do [`RuleSet`](crate::RuleSet).
    pub regras: String,
    /// `id`s dos clubes participantes.
    pub participantes: Vec<String>,
    /// UF de quem e o campeonato estadual; as vagas
    /// [`EntrySource::StateQualifiers`] saem da classificacao dele.
    #[serde(default)]
    pub estado: Option<String>,
    /// `id` logico comum as definicoes que sao formatos sucessivos da mesma
    /// competicao; `None` = o proprio `id`. As vigencias nao se sobrepoem.
    #[serde(default)]
    pub serie: Option<String>,
    /// Quem disputa a temporada, resolvido na virada sobre os resultados da
    /// que termina; `None` = os `participantes` nao mudam. Aqui os `comp_id`
    /// podem ser `id`s logicos.
    #[serde(default)]
    pub renovacao: Option<EntrySource>,
    /// Primeira temporada em que a definicao vale.
    pub valid_from: u16,
    /// Ultima temporada; `None` = sem fim.
    pub valid_until: Option<u16>,
    /// A competicao tem estrutura de VAR; sem isto a opcao do save nao o liga.
    #[serde(default)]
    pub var_disponivel: bool,
    /// Estado do VAR quando o save nao diz nada.
    #[serde(default)]
    pub var_padrao_ativo: bool,
    /// So se aplica com o VAR efetivo ligado.
    #[serde(default)]
    pub impedimento_semiautomatico: bool,
    /// So se aplica com o VAR efetivo ligado.
    #[serde(default)]
    pub var_revisa_escanteio: bool,
    /// Janela onde o calendario aloca as rodadas das fases sem `datas`.
    #[serde(default)]
    pub window: Option<ScheduleWindow>,
    /// Nao joga dentro das [`Calendario::world_cup_windows`].
    #[serde(default)]
    pub world_cup_pause: bool,
    /// Os classificados em [`Calendario::conmebol`] nao entram (copas
    /// regionais).
    #[serde(default)]
    pub exclude_continental: bool,
    /// Story 18.2: o dia em que a temporada desta competicao vira, quando
    /// difere do [`Calendario::virada`] (ligas europeias, de agosto a maio). Os
    /// dias depois dele sao do ano anterior ao da temporada. `None` = a do
    /// calendario.
    #[serde(default)]
    pub virada: Option<DiaDoAno>,
    /// Story 18.3: a divisao da liga no pais (`1` = elite), para as propostas
    /// e as faixas de salario; `None` = a de
    /// `OfertasRules::divisao_por_serie`.
    #[serde(default)]
    pub divisao: Option<u8>,
    /// Fases na ordem de disputa; sem fases a competicao nao gera jogos.
    #[serde(default)]
    pub fases: Vec<StageDef>,
}

impl CompetitionDef {
    /// A definicao vale na temporada `ano`?
    pub fn vigente(&self, ano: u16) -> bool {
        self.valid_from <= ano && self.valid_until.is_none_or(|ate| ano <= ate)
    }

    /// Torneio continental: alguma fase recebe uma fonte
    /// [`EntrySource::continental`]. Joga nas datas que
    /// [`Calendario::continental_reserve`] guarda para os classificados.
    pub fn continental(&self) -> bool {
        self.fases
            .iter()
            .flat_map(|f| f.entrada().fontes())
            .any(EntrySource::continental)
    }

    /// O dia `d` cai no ano anterior ao da temporada (depois da virada
    /// propria)?
    pub fn ano_anterior(&self, d: DiaDoAno) -> bool {
        self.virada.is_some_and(|v| d > v)
    }

    /// O `id` logico: o da [`serie`](Self::serie) ou o proprio.
    pub fn serie_id(&self) -> &str {
        self.serie.as_deref().unwrap_or(&self.id)
    }
}

/// Confederacao continental de uma selecao e dos seus clubes.
// INVARIANTE: variante nova vai no fim (o serde grava a posicao).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Confederation {
    Conmebol,
    Uefa,
    Concacaf,
    Caf,
    Afc,
    Ofc,
}

/// Competicoes disputadas (`calendario.ron`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calendario {
    /// `id`s de [`CompetitionDef`], em ordem de prioridade na alocacao das
    /// janelas.
    pub competicoes: Vec<String>,
    /// Dia em que a temporada vira, em dezembro e nunca antes de uma data ou
    /// fim de janela das competicoes agendadas; `None` = sem virada.
    #[serde(default)]
    pub virada: Option<DiaDoAno>,
    /// `id`s de clubes, do melhor para o pior: a origem das vagas
    /// [`EntrySource::CbfRanking`].
    /// A lista do pack vale ate a primeira virada com [`Self::cbf`].
    #[serde(default)]
    pub ranking_cbf: Vec<String>,
    /// `id`s dos clubes com vaga continental.
    /// A lista do pack vale ate a primeira virada com [`Self::continental`].
    #[serde(default)]
    pub conmebol: Vec<String>,
    /// Datas dos torneios continentais: ficam vazias para os `conmebol`.
    #[serde(default)]
    pub continental_reserve: Vec<DiaDoAno>,
    /// Paradas de Copa do Mundo, uma por ano de Copa.
    #[serde(default)]
    pub world_cup_windows: Vec<WorldCupWindow>,
    /// Janelas FIFA anuais (inclusivas) em que as selecoes sem jogo marcado
    /// ganham amistosos.
    #[serde(default)]
    pub fifa_windows: Vec<FifaWindow>,
    /// Como a virada distribui as vagas continentais; `None` = nao apura.
    #[serde(default)]
    pub continental: Option<ContinentalSlotRule>,
    /// Como a virada recalcula o [`Self::ranking_cbf`]; `None` = nao recalcula.
    #[serde(default)]
    pub cbf: Option<CbfRankingSetup>,
    /// Story 20.1: por `id` logico, a tabela da ultima temporada de cada liga
    /// de elite (`divisao` 1) fora da [`Self::continental`]: a origem das
    /// vagas [`EntrySource::ConfederationQualifiers`]. O `new_game` a preenche
    /// com os participantes (o pack os lista do mais forte ao mais fraco) e a
    /// virada de cada liga, com a classificacao final.
    #[serde(default)]
    pub tabelas_continentais: BTreeMap<String, TabelaContinental>,
}

/// A tabela de uma liga de elite que da vagas na sua confederacao.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TabelaContinental {
    pub confederacao: Confederation,
    /// `id`s dos clubes, do primeiro ao ultimo.
    pub clubes: Vec<String>,
}

impl Calendario {
    /// As tabelas da `confederacao`, na ordem dos `id`s logicos.
    pub fn tabelas_de(&self, confederacao: Confederation) -> impl Iterator<Item = &[String]> {
        self.tabelas_continentais
            .values()
            .filter(move |t| t.confederacao == confederacao)
            .map(|t| t.clubes.as_slice())
    }

    /// As posicoes `de..=ate` das tabelas da `confederacao`, posicao por
    /// posicao e na ordem dos `id`s: quem pode vir pelas vagas
    /// [`EntrySource::ConfederationQualifiers`] das ligas (a ordem do sorteio
    /// e a do coeficiente, no core).
    pub fn classificados_de(&self, confederacao: Confederation, de: u16, ate: u16) -> Vec<&str> {
        let tabelas: Vec<&[String]> = self.tabelas_de(confederacao).collect();
        (de.max(1)..=ate)
            .flat_map(|p| {
                let i = usize::from(p) - 1;
                tabelas
                    .iter()
                    .filter_map(move |t| t.get(i).map(String::as_str))
            })
            .collect()
    }
}

/// As origens dos pontos do Ranking CBF e a janela de cada clube.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CbfRankingSetup {
    /// `id` do [`RuleSet`](crate::RuleSet) com a formula.
    pub regras: String,
    /// Por divisao, a liga que a pontua.
    pub ligas: BTreeMap<u8, RankedLeague>,
    /// `id` logico da copa que pontua pela fase alcancada.
    pub copa: String,
    /// Por `id` de clube, os pontos brutos de cada temporada da janela, da mais
    /// recente para a mais antiga. No pack, os do ano-base; cada virada acresce
    /// a temporada encerrada.
    pub pontos: BTreeMap<String, Vec<u32>>,
}

/// A liga de uma divisao.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RankedLeague {
    /// `id` logico da competicao.
    pub comp_id: String,
    /// Fase de pontos cuja tabela da as colocacoes (a de um playoff que nao
    /// decide o campeao fica de fora); `None` = a classificacao final.
    #[serde(default)]
    pub fase: Option<u8>,
}

/// As vagas Conmebol: as das copas primeiro, depois as faixas da liga, na ordem
/// Libertadores (grupos, previa) e Sul-Americana. Quem ja tem vaga ou caiu
/// ([`ZoneKind::Relegation`] da liga) nao a ocupa: ela passa pela tabela.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContinentalSlotRule {
    /// `id` logico da liga cuja tabela distribui as vagas.
    pub liga: String,
    /// Indice da fase de pontos corridos da `liga`.
    #[serde(default)]
    pub fase: u8,
    pub libertadores_grupos: u16,
    #[serde(default)]
    pub libertadores_previa: u16,
    #[serde(default)]
    pub sul_americana: u16,
    #[serde(default)]
    pub copas: Vec<ContinentalCup>,
    /// Reputacao somada a cada classificado, por torneio.
    #[serde(default)]
    pub reputacao_libertadores: u16,
    #[serde(default)]
    pub reputacao_sul_americana: u16,
}

/// Vagas na Libertadores pela classificacao final de uma copa: os `grupos`
/// primeiros vao a fase de grupos e os `previa` seguintes a previa.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContinentalCup {
    /// `id` logico da copa.
    pub comp_id: String,
    pub grupos: u16,
    #[serde(default)]
    pub previa: u16,
}

/// A parada de um ano de Copa do Mundo, inclusiva nas duas pontas.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldCupWindow {
    pub year: u16,
    pub start: DiaDoAno,
    pub end: DiaDoAno,
}

/// Uma janela FIFA, que se repete todo ano, inclusiva nas duas pontas.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FifaWindow {
    pub start: DiaDoAno,
    pub end: DiaDoAno,
}

/// Dias da semana que a janela prefere. Se as rodadas nao cabem neles, vale
/// qualquer dia.
// O serde grava a posicao da declaracao: variante nova vai no fim.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum PreferredWeekday {
    #[default]
    Any,
    /// Sabado e domingo.
    Weekend,
    /// Terca a quinta.
    Midweek,
}

/// Intervalo do ano, inclusivo nas duas pontas, onde cabem as rodadas.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScheduleWindow {
    pub start: DiaDoAno,
    pub end: DiaDoAno,
    #[serde(default)]
    pub preferred: PreferredWeekday,
    /// Distancia minima, em dias, entre duas rodadas da mesma fase.
    #[serde(default = "intervalo_padrao")]
    pub min_gap_days: u8,
}

/// Uma rodada por fim de semana (ou por meio de semana).
fn intervalo_padrao() -> u8 {
    3
}

/// Um dia que existe todo ano (29/02 e recusado por `pack validate`).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiaDoAno {
    pub mes: u8,
    pub dia: u8,
}

/// Maximo de clubes de uma liga: os jogos de turno e returno precisam caber nos
/// 16 bits da chave do `TmpRef`.
pub const MAX_CLUBES_LIGA: u16 = 256;

/// Criterio de desempate da tabela, na ordem em que o pack os lista.
// O serde grava a posicao da declaracao: variante nova vai no fim.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Tiebreaker {
    Points,
    Wins,
    GoalDiff,
    GoalsFor,
    HeadToHead,
    FewestRedCards,
    FewestYellowCards,
    DrawLot,
}

/// Natureza de uma zona da tabela.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ZoneKind {
    Promotion,
    Qualification,
    Neutral,
    Relegation,
}

/// Faixa de posicoes (1-based, inclusiva) com rotulo textual vindo do pack.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZoneDef {
    pub from_pos: u16,
    pub to_pos: u16,
    pub label: String,
    pub kind: ZoneKind,
}

/// De onde vem os participantes de uma fase. A soma das vagas e o numero exato
/// de clubes da fase.
// O serde grava a posicao da declaracao: variante nova vai no fim.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum EntrySource {
    /// Numero fixo de clubes: os `participantes` da competicao.
    Fixed(u16),
    /// As posicoes `from_rank..=to_rank` (1-based) da fase `stage_idx` de
    /// `comp_id`, na mesma temporada. Em fase de grupos vem os primeiros de
    /// cada grupo, depois os segundos, e assim por diante, cada leva por
    /// campanha; em eliminatoria, o campeao (ou os vencedores) e depois os
    /// eliminados, da ultima rodada para a primeira.
    FromOutcome {
        comp_id: String,
        stage_idx: u8,
        from_rank: u16,
        to_rank: u16,
    },
    /// Os `slots` melhores do campeonato estadual de `state`, saltando quem ja
    /// entrou por uma fonte anterior da mesma lista.
    StateQualifiers { state: String, slots: u16 },
    /// `count` clubes do ranking a partir de `from_rank`, saltando os de
    /// `exclude_comp` e quem ja entrou por uma fonte anterior da mesma lista.
    CbfRanking {
        from_rank: u16,
        count: u16,
        exclude_comp: Option<String>,
    },
    /// Varias fontes, na ordem de campanha. Nao se aninha.
    Combined(Vec<EntrySource>),
    /// As posicoes `from_pos..=to_pos` (1-based) dos `participantes`: para
    /// competicoes em que cada fase recebe uma parte deles.
    Participants { from_pos: u16, to_pos: u16 },
    /// As posicoes `from_pos..=to_pos` (1-based) de [`Calendario::conmebol`],
    /// que lista os classificados na ordem Libertadores (grupos, previa) e
    /// Sul-Americana. Competicao com esta fonte joga nas
    /// [`Calendario::continental_reserve`].
    ContinentalQualifiers { from_pos: u16, to_pos: u16 },
    /// `count` clubes estrangeiros gerados da `confederacao` a partir de
    /// `from_rank` (1-based) na classificacao sorteada da temporada. Tambem
    /// joga nas datas reservadas.
    ForeignDraw {
        confederacao: Confederation,
        from_rank: u16,
        count: u16,
    },
    /// Story 20.1: `count` clubes da `confederacao`. Primeiro as posicoes
    /// `from_pos..=to_pos` (1-based) de cada tabela de
    /// [`Calendario::tabelas_continentais`] dela, posicao por posicao e com as
    /// ligas na ordem do coeficiente (o core a calcula); as vagas que sobram vao aos estrangeiros gerados a
    /// partir de `from_rank`, como em [`Self::ForeignDraw`]. Sem pais ativo da
    /// confederacao, fica igual a `ForeignDraw`.
    ConfederationQualifiers {
        confederacao: Confederation,
        from_pos: u16,
        to_pos: u16,
        from_rank: u16,
        count: u16,
    },
}

impl EntrySource {
    /// As fontes simples, na ordem do pack.
    pub fn fontes(&self) -> &[Self] {
        match self {
            Self::Combined(fontes) => fontes,
            simples => std::slice::from_ref(simples),
        }
    }

    /// Quantos clubes a entrada traz.
    pub fn vagas(&self) -> u16 {
        match self {
            Self::Fixed(n) => *n,
            Self::FromOutcome {
                from_rank, to_rank, ..
            } => to_rank
                .checked_sub(*from_rank)
                .map_or(0, |d| d.saturating_add(1)),
            Self::StateQualifiers { slots, .. } => *slots,
            Self::CbfRanking { count, .. } => *count,
            Self::Combined(fontes) => fontes
                .iter()
                .fold(0, |soma, f| soma.saturating_add(f.vagas())),
            Self::Participants { from_pos, to_pos }
            | Self::ContinentalQualifiers { from_pos, to_pos } => to_pos
                .checked_sub(*from_pos)
                .map_or(0, |d| d.saturating_add(1)),
            Self::ForeignDraw { count, .. } | Self::ConfederationQualifiers { count, .. } => *count,
        }
    }

    /// Fonte das continentais: classificados de [`Calendario::conmebol`], das
    /// ligas de uma confederacao ou estrangeiros sorteados.
    pub fn continental(&self) -> bool {
        matches!(
            self,
            Self::ContinentalQualifiers { .. }
                | Self::ForeignDraw { .. }
                | Self::ConfederationQualifiers { .. }
        )
    }
}

/// Premio por posicao final, em centavos.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrizeRule {
    pub posicao: u16,
    pub valor: u64,
}

/// Turno unico ou turno e returno.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Turnos {
    Unico,
    TurnoEReturno,
}

/// Pontos por resultado (zeraveis por fase).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PointsDef {
    pub vitoria: u8,
    pub empate: u8,
    pub derrota: u8,
}

impl Default for PointsDef {
    fn default() -> Self {
        Self {
            vitoria: 3,
            empate: 1,
            derrota: 0,
        }
    }
}

/// Fase de pontos corridos.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeagueDef {
    pub entrada: EntrySource,
    pub turnos: Turnos,
    /// Uma data por rodada, em ordem, dentro do ano da temporada; vazia = o
    /// calendario aloca na [`CompetitionDef::window`].
    #[serde(default)]
    pub datas: Vec<DiaDoAno>,
    #[serde(default)]
    pub pontos: PointsDef,
    pub desempates: Vec<Tiebreaker>,
    #[serde(default)]
    pub zonas: Vec<ZoneDef>,
    #[serde(default)]
    pub premios: Vec<PrizeRule>,
    /// Numero impar de clubes e aceito: cada rodada um clube folga.
    #[serde(default)]
    pub folga_prevista: bool,
    /// `false` leva para esta fase a campanha das fases de origem (so com
    /// entradas [`EntrySource::FromOutcome`] de ligas da mesma competicao).
    #[serde(default = "sim")]
    pub zera_pontos: bool,
}

fn sim() -> bool {
    true
}

/// Restricoes da distribuicao dos clubes nos grupos.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupConstraint {
    /// Teto de clubes da mesma UF por grupo.
    #[serde(default)]
    pub max_per_state: Option<u16>,
    /// Grupos por proximidade (regiao, UF, ranking) em vez de sorteio.
    #[serde(default)]
    pub regional: bool,
    /// Grupos pela ordem da entrada, sem sorteio: o `k`-esimo clube vai ao
    /// grupo `k mod grupos`, como potes (o Brasfoot em `f.s.j`, com a lista do
    /// mais forte ao mais fraco). Tem precedencia sobre o teto por UF e o
    /// `regional`.
    #[serde(default)]
    pub potes: bool,
}

/// Quem joga com quem numa fase de grupos.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum Pairing {
    /// Todos contra todos dentro do grupo.
    #[default]
    IntraGroup,
    /// Cada clube enfrenta todos os do grupo (ou conferencia) vizinho: 1o x 2o,
    /// 3o x 4o... A classificacao segue por grupo.
    CrossGroup,
    /// Cada clube enfrenta todos os clubes de **todos os outros** grupos, e
    /// nenhum do proprio (Paulista: 4 grupos de 4, 12 jogos; Mineiro: 3 grupos
    /// de 4, 8 jogos; `jogosDentroGrupo = false` do Brasfoot, `best.t`). A
    /// classificacao segue por grupo.
    OtherGroups,
}

/// Fase de grupos de mesmo tamanho. `liga.entrada` traz os clubes da fase
/// inteira; zonas e premios valem por posicao dentro do grupo.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupsDef {
    pub liga: LeagueDef,
    pub grupos: u16,
    #[serde(default)]
    pub restricao: GroupConstraint,
    #[serde(default)]
    pub pareamento: Pairing,
    /// A classificacao da fase para as entradas seguintes (`FromOutcome`) e a
    /// renovacao segue a tabela geral, todos os clubes por campanha, e nao os
    /// primeiros de cada grupo, depois os segundos. E a do Brasfoot no playoff
    /// de acesso com grupos (`f.B.BQ`). As zonas continuam por grupo.
    #[serde(default)]
    pub classificacao_geral: bool,
}

impl GroupsDef {
    /// Clubes por grupo.
    pub fn tamanho(&self) -> u16 {
        self.liga.clubes().checked_div(self.grupos).unwrap_or(0)
    }

    /// Numero de rodadas: as de uma liga do tamanho do grupo ou, nos
    /// cruzamentos, uma por adversario (em dobro com returno). Contra os
    /// outros grupos, so com grupos e tamanho impares ha folga: `g` blocos de
    /// `n` rodadas no lugar de `g - 1`.
    pub fn rodadas(&self) -> usize {
        let n = usize::from(self.tamanho());
        let g = usize::from(self.grupos);
        match self.pareamento {
            Pairing::IntraGroup => rodadas_de(n, self.liga.turnos),
            Pairing::CrossGroup => n.saturating_mul(self.liga.turnos.vezes()),
            Pairing::OtherGroups => {
                let blocos = if g % 2 == 1 && n % 2 == 1 {
                    g
                } else {
                    g.saturating_sub(1)
                };
                blocos
                    .saturating_mul(n)
                    .saturating_mul(self.liga.turnos.vezes())
            }
        }
    }

    /// Numero de partidas da fase.
    pub fn jogos(&self) -> usize {
        let (g, n) = (usize::from(self.grupos), usize::from(self.tamanho()));
        let turno = match self.pareamento {
            Pairing::IntraGroup => g * (n * n.saturating_sub(1) / 2),
            Pairing::CrossGroup => g / 2 * n * n,
            Pairing::OtherGroups => g * g.saturating_sub(1) / 2 * n * n,
        };
        turno.saturating_mul(self.liga.turnos.vezes())
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        let n = self.liga.clubes();
        if !(2..=MAX_CLUBES_LIGA).contains(&n) {
            return Err("a fase de grupos precisa de 2 a 256 clubes");
        }
        if self.grupos == 0 || !n.is_multiple_of(self.grupos) || self.tamanho() < 2 {
            return Err("os clubes precisam formar grupos iguais de ao menos 2");
        }
        match self.pareamento {
            Pairing::CrossGroup if !self.grupos.is_multiple_of(2) => {
                return Err("o cruzamento precisa de um numero par de grupos");
            }
            Pairing::OtherGroups if self.grupos < 2 => {
                return Err("o jogo contra os outros grupos precisa de 2 grupos ou mais");
            }
            Pairing::OtherGroups
                if !self.grupos.is_multiple_of(2)
                    && !self.tamanho().is_multiple_of(2)
                    && !self.liga.folga_prevista =>
            {
                return Err("numero impar de clubes sem folga prevista");
            }
            Pairing::IntraGroup
                if !self.tamanho().is_multiple_of(2) && !self.liga.folga_prevista =>
            {
                return Err("numero impar de clubes sem folga prevista");
            }
            _ => {}
        }
        if self.restricao.max_per_state == Some(0) {
            return Err("max_per_state deve ser ao menos 1");
        }
        self.liga.validar(self.tamanho(), self.rodadas())
    }
}

impl Turnos {
    /// Quantas vezes cada confronto se repete: 1 no turno unico, 2 com returno.
    pub fn vezes(self) -> usize {
        match self {
            Self::Unico => 1,
            Self::TurnoEReturno => 2,
        }
    }
}

/// `n - 1` rodadas por turno com `n` par, `n` com folga.
fn rodadas_de(n: usize, turnos: Turnos) -> usize {
    let turno = if n.is_multiple_of(2) {
        n.saturating_sub(1)
    } else {
        n
    };
    turno.saturating_mul(turnos.vezes())
}

/// Maximo de clubes de uma chave eliminatoria.
pub const MAX_CLUBES_CHAVE: u16 = 256;

/// Jogos de um confronto eliminatorio. Empate (no jogo ou no agregado) vai
/// direto aos penaltis: nao ha gol qualificado fora de casa.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum LegMode {
    Single,
    TwoLegs,
}

impl LegMode {
    pub fn jogos(self) -> usize {
        match self {
            Self::Single => 1,
            Self::TwoLegs => 2,
        }
    }
}

/// Quem manda os jogos do confronto.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum HomeRule {
    /// Sorteio.
    Draw,
    /// O melhor colocado manda o jogo unico ou o de volta.
    BetterSeed,
    /// Campo neutro no estadio de `id` dado; o mandante nominal e sorteado.
    NeutralVenue { stadium: String },
}

/// Restricao do sorteio da primeira rodada. A campanha e a ordem dos
/// `participantes` da competicao, do melhor para o pior; as rodadas seguintes
/// seguem a chave (vencedor do confronto 1 x do 2, e assim por diante).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum DrawConstraint {
    /// Pote unico.
    Open,
    /// A metade de melhor campanha so enfrenta a outra metade.
    TwoPots,
    /// Cruzamento fixo por campanha (1 x ultimo), sem sorteio: o 1o e o 2o so
    /// se encontram na decisao.
    Seeded,
}

/// Fase eliminatoria.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EliminationDef {
    pub entrada: EntrySource,
    pub jogos: LegMode,
    pub mando: HomeRule,
    pub sorteio: DrawConstraint,
    /// Uma data por jogo de cada rodada, em ordem, dentro do ano da temporada;
    /// vazia = o calendario aloca na [`CompetitionDef::window`].
    #[serde(default)]
    pub datas: Vec<DiaDoAno>,
}

impl EliminationDef {
    /// Numero de clubes da fase.
    pub fn clubes(&self) -> u16 {
        self.entrada.vagas()
    }

    /// As regras comuns as tres fases eliminatorias, para `rodadas` rodadas.
    fn validate(&self, rodadas: usize) -> Result<(), &'static str> {
        if !(2..=MAX_CLUBES_CHAVE).contains(&self.clubes()) {
            return Err("a chave precisa de 2 a 256 clubes");
        }
        if !self.datas.is_empty() && self.datas.len() != rodadas * self.jogos.jogos() {
            return Err("a chave precisa de exatamente uma data por jogo de cada rodada");
        }
        if !self
            .datas
            .is_sorted_by(|a, b| (a.mes, a.dia) < (b.mes, b.dia))
        {
            return Err("datas dos jogos fora de ordem ou repetidas");
        }
        if matches!(&self.mando, HomeRule::NeutralVenue { stadium } if stadium.is_empty()) {
            return Err("sede neutra sem estadio");
        }
        Ok(())
    }
}

/// Fase de uma competicao.
// O serde grava a posicao da declaracao: variante nova vai no fim.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum StageDef {
    League(LeagueDef),
    /// Rodadas eliminatorias ate sobrar o campeao.
    Knockout(EliminationDef),
    /// Uma unica rodada de confrontos: metade dos clubes vence (ex.: acesso).
    Playoff(EliminationDef),
    /// Um unico confronto entre dois clubes.
    Final(EliminationDef),
    Groups(GroupsDef),
}

impl LeagueDef {
    /// Numero de clubes da fase.
    pub fn clubes(&self) -> u16 {
        self.entrada.vagas()
    }

    /// Numero de rodadas: `n - 1` por turno com `n` par, `n` com folga.
    pub fn rodadas(&self) -> usize {
        rodadas_de(usize::from(self.clubes()), self.turnos)
    }

    /// Numero de partidas da liga.
    pub fn jogos(&self) -> usize {
        let n = usize::from(self.clubes());
        (n * n.saturating_sub(1) / 2).saturating_mul(self.turnos.vezes())
    }

    /// Recusa definicoes que o motor nao sabe executar; o motivo e fixo para
    /// o `PackError::InvalidCompetition`. A existencia de cada data no
    /// calendario e conferida pelo pack.
    pub fn validate(&self) -> Result<(), &'static str> {
        let n = self.clubes();
        if !(2..=MAX_CLUBES_LIGA).contains(&n) {
            return Err("a liga precisa de 2 a 256 clubes");
        }
        if !n.is_multiple_of(2) && !self.folga_prevista {
            return Err("numero impar de clubes sem folga prevista");
        }
        self.validar(n, self.rodadas())
    }

    /// As regras comuns a liga e aos grupos: `linhas` e o tamanho da tabela.
    fn validar(&self, linhas: u16, rodadas: usize) -> Result<(), &'static str> {
        if !self.datas.is_empty() && self.datas.len() != rodadas {
            return Err("a liga precisa de exatamente uma data por rodada");
        }
        if !self
            .datas
            .is_sorted_by(|a, b| (a.mes, a.dia) < (b.mes, b.dia))
        {
            return Err("datas das rodadas fora de ordem ou repetidas");
        }
        if self.pontos.vitoria < self.pontos.empate {
            return Err("a vitoria nao pode valer menos que o empate");
        }
        if self.desempates.is_empty() {
            return Err("lista de desempates vazia");
        }
        for (i, t) in self.desempates.iter().enumerate() {
            if self.desempates.iter().take(i).any(|o| o == t) {
                return Err("desempate repetido");
            }
        }
        if !self.desempates.contains(&Tiebreaker::Points) {
            return Err("os desempates precisam incluir Points");
        }
        if self.desempates.last() != Some(&Tiebreaker::DrawLot) {
            return Err("o ultimo desempate deve ser o sorteio");
        }
        for (i, z) in self.zonas.iter().enumerate() {
            if z.from_pos == 0 || z.from_pos > z.to_pos || z.to_pos > linhas {
                return Err("zona fora da tabela");
            }
            let sobrepoe = |o: &ZoneDef| o.from_pos <= z.to_pos && z.from_pos <= o.to_pos;
            if self.zonas.iter().take(i).any(sobrepoe) {
                return Err("zonas sobrepostas");
            }
        }
        if self
            .premios
            .iter()
            .any(|p| p.posicao == 0 || p.posicao > linhas)
        {
            return Err("premio para posicao fora da tabela");
        }
        Ok(())
    }
}

impl StageDef {
    /// De onde vem os clubes da fase.
    pub fn entrada(&self) -> &EntrySource {
        match self {
            Self::League(l) => &l.entrada,
            Self::Groups(g) => &g.liga.entrada,
            Self::Knockout(e) | Self::Playoff(e) | Self::Final(e) => &e.entrada,
        }
    }

    /// [`Self::entrada`] para trocar a fonte (o recorte encolhe as
    /// continentais).
    pub fn entrada_mut(&mut self) -> &mut EntrySource {
        match self {
            Self::League(l) => &mut l.entrada,
            Self::Groups(g) => &mut g.liga.entrada,
            Self::Knockout(e) | Self::Playoff(e) | Self::Final(e) => &mut e.entrada,
        }
    }

    /// Numero de clubes da fase.
    pub fn clubes(&self) -> u16 {
        self.entrada().vagas()
    }

    /// Pontuacao e desempates das fases de pontos (liga ou grupos).
    pub fn liga(&self) -> Option<&LeagueDef> {
        match self {
            Self::League(l) => Some(l),
            Self::Groups(g) => Some(&g.liga),
            Self::Knockout(_) | Self::Playoff(_) | Self::Final(_) => None,
        }
    }

    /// Os dias do ano dos jogos da fase.
    pub fn datas(&self) -> &[DiaDoAno] {
        match self {
            Self::League(l) => &l.datas,
            Self::Groups(g) => &g.liga.datas,
            Self::Knockout(e) | Self::Playoff(e) | Self::Final(e) => &e.datas,
        }
    }

    /// Quantas datas a fase ocupa: uma por rodada e, em eliminatoria, uma por
    /// jogo de cada rodada.
    pub fn total_datas(&self) -> usize {
        match self {
            Self::League(l) => l.rodadas(),
            Self::Groups(g) => g.rodadas(),
            Self::Knockout(e) | Self::Playoff(e) | Self::Final(e) => self
                .eliminatoria()
                .map_or(0, |(_, rodadas)| rodadas * e.jogos.jogos()),
        }
    }

    /// A definicao e o numero de rodadas de uma fase eliminatoria.
    pub fn eliminatoria(&self) -> Option<(&EliminationDef, usize)> {
        match self {
            Self::League(_) | Self::Groups(_) => None,
            // log2 do numero de clubes
            Self::Knockout(e) => Some((e, e.clubes().checked_ilog2().unwrap_or(0) as usize)),
            Self::Playoff(e) | Self::Final(e) => Some((e, 1)),
        }
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        match self {
            Self::League(l) => l.validate(),
            Self::Groups(g) => g.validate(),
            Self::Final(e) if e.clubes() != 2 => Err("a final precisa de exatamente 2 clubes"),
            Self::Knockout(e) if !e.clubes().is_power_of_two() => {
                Err("a chave precisa de 2, 4, 8 ... 256 clubes")
            }
            // uma rodada so: basta formar pares
            Self::Playoff(e) if !e.clubes().is_multiple_of(2) => {
                Err("o playoff precisa de um numero par de clubes")
            }
            Self::Playoff(e)
                if e.sorteio == DrawConstraint::Seeded && !e.clubes().is_power_of_two() =>
            {
                Err("o cruzamento fixo precisa de 2, 4, 8 ... 256 clubes")
            }
            Self::Knockout(e) | Self::Playoff(e) | Self::Final(e) => {
                e.validate(self.eliminatoria().map_or(0, |(_, rodadas)| rodadas))
            }
        }
    }
}
