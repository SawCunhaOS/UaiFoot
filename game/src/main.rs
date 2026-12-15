//! UaiFoot em Bevy: o motor (`uaifoot-engine`) simula; este host desenha as
//! telas, le mouse e teclado e marca o ritmo da partida ao vivo.

mod career;
mod pitch;
mod playtest;
mod screens;
mod ui;
#[cfg(target_arch = "wasm32")]
mod web;

use std::time::Duration;

// `std::time` entra em panico no wasm; `web_time` e o `std` fora do navegador
use web_time::{Instant, SystemTime, UNIX_EPOCH};

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::window::WindowResolution;
use uaifoot_engine::dto::{AdvanceTransitionDto, TacticChangeDto, UserCommandDto};
use uaifoot_engine::{
    AtributosTecnico, FichaDto, FormationId, Licenca, Money, NationId, NivelPassado, PassadoAtleta,
    PlayStyle, Position, Posture, Prelecao, Pretensoes,
};

use career::{Career, Live, Stop};
use ui::{Fonts, Hotkey};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Title,
    NewGame,
    Offers,
    Squad,
    Calendar,
    Tactics,
    Career,
    Matches,
    Coaches,
    National,
    Settings,
    Hub,
    Table,
    Inbox,
    PreMatch,
    Live,
    PostMatch,
    SeasonEnd,
    Dismissal,
    Saves,
    Clubs,
    /// A ficha do clube em `Game::club`.
    Club,
    /// A ficha do tecnico em `Game::coach`.
    Coach,
    /// A ficha da competicao em `Game::competition`.
    Competition,
    /// Épico 10: Treinos & Base.
    Training,
    /// Story 10.7: Finanças.
    Finance,
}

#[derive(Component, Clone, Debug)]
pub enum Action {
    NewGame,
    Continue,
    Quit,
    SaveAndExit,
    Accept(u32),
    /// Abre o dialogo que confirma a proposta.
    AskAccept(u32),
    /// Fecha dialogo ou aviso de erro.
    Dismiss,
    /// Aba da Caixa: 0 todas, 1 pendentes, 2 urgentes.
    InboxTab(u8),
    /// Abre a ficha do jogador em gaveta.
    OpenPlayer(u32),
    /// Avanca um dia so.
    StepDay,
    /// Liga/desliga a lista de atalhos.
    Help,
    /// Dia escolhido na grade do calendario.
    CalDay(u8),
    /// Aba de Competicoes.
    CompTab(usize),
    ToggleAdvance,
    Go(Screen),
    Respond(u32, u8),
    StartMatch,
    Speed(u8),
    TogglePause,
    Talk(Prelecao),
    Posture(Posture),
    Sub(u32, u32),
    PlayHurt(u32),
    SkipMatch,
    AfterMatch,
    AfterSeason,
    LiveTab(bool),
    /// Uma opcao ajustavel do save (FR-36).
    Opt(Vec<uaifoot_engine::OpcaoAjustavel>),
    LiveFormation(String),
    OpenSubs,
    PickOut(u32),
    WizAttr(usize, i8),
    WizPast(Option<NivelPassado>),
    WizFocus(Field),
    WizSeed,
    WizStep(u8),
    WizAge(i8),
    WizNation(usize),
    WizUf(usize),
    WizLicense(Licenca),
    WizStyle(PlayStyle),
    WizCaos(u8),
    WizAutosave(u16),
    /// Preset de dificuldade (FR-43); o personalizado leva os multiplicadores.
    WizDificuldade(uaifoot_engine::DifficultyPreset),
    StartCareer,
    CalMonth(i32),
    Tactic(TacticChangeDto),
    AutoLineup,
    Rotation,
    SquadFilter(u8),
    SquadYouth(bool),
    Save,
    /// Para o clique dentro de um painel (nao fecha o fundo).
    Noop,
    OpenClub(u32),
    ClubDivision(Option<u8>),
    /// Abre (ou fecha) a busca global, Ctrl+K.
    Search,
    /// Abre o resultado `i` da busca.
    SearchPick(usize),
    LoadSave(String),
    /// Pede confirmacao para excluir o save.
    AskDelete(String),
    DeleteSave(String),
    ExportSave(String),
    ImportSaves,
    /// Abre ou fecha o detalhe de uma linha (o extrato da nota).
    Expand(u32),
    /// Tatica: escolhe um jogador; o segundo clique troca os dois (FR-16).
    TacticPick(u32),
    /// Ordena a tabela da tela pela coluna; de novo, inverte.
    Sort(u8),
    OpenCoach(u32),
    OpenCompetition(u32),
    /// Volta a tela anterior do historico de navegacao.
    Back,
    /// Story 14.2: inscreve no curso da proxima licenca.
    EnrollCourse,
    /// FR-53: candidata-se a vaga aberta do clube (ou da selecao) `id`.
    ApplyVacancy(u32),
    /// Épico 10: pedido à gestão do clube.
    Clube(uaifoot_core::PedidoClube),
    /// Celular: abre ou fecha o menu completo (a barra de baixo so tem 5 telas).
    Menu,
}

/// Campo de texto do assistente.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Name,
    Seed,
    Search,
    /// O filtro por nome das tabelas.
    Filter,
}

/// As 27 UFs: o estado natal do tecnico pesa nas propostas.
pub const UFS: [&str; 27] = [
    "AC", "AL", "AP", "AM", "BA", "CE", "DF", "ES", "GO", "MA", "MT", "MS", "MG", "PA", "PB", "PR",
    "PE", "PI", "RJ", "RN", "RS", "RO", "RR", "SC", "SP", "SE", "TO",
];

/// O assistente de novo jogo, em etapas (FR-1): 0 mundo, 1 ficha, 2 opcoes, 3 resumo.
pub struct Wizard {
    pub step: u8,
    pub name: String,
    pub seed: String,
    /// Tatica, Leitura, Motivacao, Gestao, Desenvolvimento, Negociacao.
    pub attrs: [u8; 6],
    pub past: Option<NivelPassado>,
    pub focus: Option<Field>,
    pub age: u8,
    pub license: Licenca,
    pub style: PlayStyle,
    /// Indice em `nations`.
    pub nation: usize,
    /// Indice em [`UFS`].
    pub uf: usize,
    pub caos: u8,
    pub autosave: u16,
    pub dificuldade: uaifoot_engine::DifficultyPreset,
    /// O pack montado uma vez por assistente, e as selecoes dele.
    pub pack: Option<(Vec<u8>, String)>,
    pub nations: Vec<(NationId, String)>,
}

impl Wizard {
    fn new() -> Self {
        Self {
            step: 0,
            name: "Técnico".into(),
            seed: random_seed().to_string(),
            attrs: [5; 6],
            past: None,
            focus: None,
            age: 40,
            license: Licenca::C,
            style: PlayStyle::ToqueCurto,
            nation: 0,
            uf: 12,
            caos: 50,
            autosave: 7,
            dificuldade: uaifoot_engine::DifficultyPreset::Classico,
            pack: None,
            nations: Vec::new(),
        }
    }

    /// Monta o pack e lista as selecoes (a nacionalidade comeca no Brasil).
    fn load_pack(&mut self) -> Result<(), String> {
        if self.pack.is_some() {
            return Ok(());
        }
        let pack = career::sample_pack()?;
        self.nations =
            uaifoot_engine::novo_jogo::pack_nations(&pack.0).map_err(|e| e.to_string())?;
        self.nation = self
            .nations
            .iter()
            .position(|(_, n)| n == "Brasil")
            .unwrap_or(0);
        self.pack = Some(pack);
        Ok(())
    }

    pub fn points_left(&self) -> i32 {
        30 - self.attrs.iter().map(|&a| i32::from(a)).sum::<i32>()
    }

    /// A ficha que o motor recebe.
    pub fn ficha(&self) -> FichaDto {
        let a = self.attrs;
        FichaDto {
            nome: self.name.trim().to_owned(),
            idade: self.age,
            nacionalidade: self.nations.get(self.nation).map_or(NationId(0), |n| n.0),
            estado_natal: UFS[self.uf].to_owned(),
            passado: self.past.map(|nivel| PassadoAtleta {
                posicao: Position::Mc,
                nivel,
            }),
            licenca: self.license,
            estilo: self.style,
            formacao_preferida: FormationId("4-3-3".to_owned()),
            pretensoes: Pretensoes {
                salario: Money(0),
                divisao_minima: 4,
            },
            apresentacao: String::new(),
            selecao_alvo: None,
            atributos: AtributosTecnico {
                tatica: a[0],
                leitura_de_jogo: a[1],
                motivacao: a[2],
                gestao_de_elenco: a[3],
                desenvolvimento: a[4],
                negociacao: a[5],
            },
        }
    }

    /// Reputacao inicial prevista pelo motor (`None` com a ficha invalida).
    pub fn reputation(&self) -> Option<u16> {
        let (pack, _) = self.pack.as_ref()?;
        uaifoot_engine::novo_jogo::preview_ficha(pack, &self.ficha()).ok()
    }
}

fn random_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(7, |d| d.as_nanos() as u64 % 1_000_000_000)
}

/// Estado da partida ao vivo que so o host conhece (ritmo e animacao).
#[derive(Default)]
pub struct LiveState {
    pub paused: bool,
    /// 1, 2 ou 4 minutos de jogo por segundo... escalado em `minute_secs`.
    pub speed: u8,
    pub acc: f32,
    pub halftime: bool,
    pub talked: bool,
    pub injury: Option<u32>,
    /// Os 22 discos e a bola; nasce no apito inicial.
    pub pitch: Option<pitch::Pitch>,
    /// Recomeco pendente depois de um gol: `(quem sofreu, segundos)`.
    pub kickoff: Option<(usize, f32)>,
    pub last_seq: Option<u32>,
    /// Aba "todas as partidas".
    pub all_games: bool,
    /// Painel de troca: `Some(None)` escolhendo quem sai, `Some(Some(id))` quem entra.
    pub subs: Option<Option<u32>>,
    /// Segundos restantes do "GOL!" na tela e o lado que marcou (0 casa, 1 fora).
    pub goal_flash: f32,
    pub goal_side: usize,
    pub transition: Option<AdvanceTransitionDto>,
}

impl LiveState {
    fn new() -> Self {
        Self {
            speed: 1,
            ..default()
        }
    }

    /// Segundos reais por minuto de jogo.
    pub fn minute_secs(&self) -> f32 {
        match self.speed {
            1 => 0.55,
            2 => 0.25,
            _ => 0.08,
        }
    }
}

#[derive(Resource)]
pub struct Game {
    pub career: Option<Career>,
    pub screen: Screen,
    pub dirty: bool,
    /// Avanco automatico de dias ligado.
    pub auto: bool,
    pub live: LiveState,
    pub toast: Option<(String, f32)>,
    pub quit: bool,
    pub has_save: bool,
    pub wizard: Wizard,
    pub cal_offset: i32,
    pub scroll: f32,
    pub squad_filter: u8,
    pub squad_youth: bool,
    /// A ultima partida do usuario, para as notas do pos-jogo.
    pub last_match: Option<u32>,
    /// Proposta esperando confirmacao no dialogo.
    pub confirm: Option<u32>,
    /// Janela estreita: o menu vira um trilho de icones.
    pub compact: bool,
    /// Tela de celular (largura logica < 720): barra de baixo, tabelas em cartoes.
    pub phone: bool,
    /// Celular: o menu completo aberto por cima da tela.
    pub menu: bool,
    pub inbox_tab: u8,
    /// Jogador com a ficha aberta.
    pub drawer: Option<u32>,
    pub help: bool,
    /// Dia aberto no detalhe do calendario (`0` = hoje).
    pub cal_day: u8,
    pub comp_tab: usize,
    /// Linha aberta num detalhe expansivel.
    pub expanded: Option<u32>,
    /// Save esperando confirmacao de exclusao.
    pub confirm_delete: Option<String>,
    /// Clube da ficha aberta e o filtro de divisao da lista.
    pub club: Option<u32>,
    pub club_division: Option<u8>,
    /// Texto da busca global aberta.
    pub search: Option<String>,
    /// Jogador escolhido na Tatica, esperando o segundo clique.
    pub tactic_pick: Option<u32>,
    /// Coluna da tabela ordenada e se e decrescente (FR-18).
    pub sort: Option<(u8, bool)>,
    /// Texto do filtro das tabelas.
    pub filter: String,
    /// Tecnico e competicao das fichas abertas.
    pub coach: Option<u32>,
    pub competition: Option<u32>,
    /// Telas visitadas, para o Voltar.
    pub history: Vec<Place>,
}

/// Uma tela e a ficha que ela mostrava.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Place {
    screen: Screen,
    club: Option<u32>,
    coach: Option<u32>,
    competition: Option<u32>,
}

impl Screen {
    /// Telas de consulta: o Voltar so passeia entre elas, nunca volta a um
    /// passo do fluxo (pre-jogo, partida, pos-jogo).
    fn browsable(self) -> bool {
        !matches!(
            self,
            Screen::Title
                | Screen::NewGame
                | Screen::Offers
                | Screen::PreMatch
                | Screen::Live
                | Screen::PostMatch
                | Screen::SeasonEnd
                | Screen::Dismissal
        )
    }
}

impl Game {
    fn go(&mut self, s: Screen) {
        self.drawer = None;
        self.menu = false;
        if self.screen != s {
            self.tactic_pick = None;
            self.sort = None;
            self.filter.clear();
            if self.wizard.focus == Some(Field::Filter) {
                self.wizard.focus = None;
            }
            self.scroll = 0.0;
            self.cal_offset = 0;
            self.cal_day = 0;
        }
        self.screen = s;
        self.dirty = true;
    }

    /// Erro nao some sozinho: fica ate a proxima acao do jogador.
    fn fail(&mut self, e: String) {
        self.auto = false;
        self.toast = Some((e, f32::INFINITY));
        self.dirty = true;
    }

    fn imported(&mut self, ok: Vec<String>, bad: Vec<String>) {
        match (ok.is_empty(), bad.is_empty()) {
            (true, true) => {
                #[cfg(not(target_arch = "wasm32"))]
                let msg = format!(
                    "Nada para importar. Coloque arquivos .uaifoot em {}",
                    career::exchange_dir().display()
                );
                #[cfg(target_arch = "wasm32")]
                let msg = "Nada para importar.".to_owned();
                self.toast = Some((msg, 6.0));
            }
            (_, true) => self.toast = Some((format!("Importado(s): {}", ok.join(", ")), 4.0)),
            _ => self.fail(format!(
                "Importado(s): {}. Recusado(s): {}",
                if ok.is_empty() {
                    "nenhum".into()
                } else {
                    ok.join(", ")
                },
                bad.join("; ")
            )),
        }
        self.has_save = career::has_save();
        self.dirty = true;
    }

    /// Para onde ir quando nada pede atencao.
    fn rest_screen(&self) -> Screen {
        match &self.career {
            Some(c) if c.my_club().is_none() => Screen::Offers,
            Some(_) => Screen::Hub,
            None => Screen::Title,
        }
    }

    fn cmd(&mut self, cmd: UserCommandDto) {
        if let Some(c) = &mut self.career
            && let Err(e) = c.command(cmd)
        {
            self.fail(e);
        }
    }

    fn route(&mut self, stop: Stop) {
        let next = match stop {
            Stop::None | Stop::Interrupt => return,
            Stop::PreMatch => {
                self.live = LiveState::new();
                Screen::PreMatch
            }
            Stop::Offers => Screen::Offers,
            Stop::Blocked => Screen::Inbox,
            Stop::SeasonEnd => Screen::SeasonEnd,
            Stop::Dismissal => Screen::Dismissal,
        };
        self.auto = false;
        self.go(next);
    }

    /// Abre o resultado `i` da busca: ficha do jogador ou do clube, ranking
    /// do tecnico, tabela da competicao.
    fn search_pick(&mut self, i: usize) {
        use uaifoot_engine::views::SearchHit as H;
        let (Some(c), Some(q)) = (&self.career, &self.search) else {
            return;
        };
        let Some(hit) = c.search(q).into_iter().nth(i) else {
            return;
        };
        self.search = None;
        self.wizard.focus = None;
        match hit {
            H::Player { id, .. } => self.drawer = Some(id.0),
            H::Club { id, .. } => self.act(Action::OpenClub(id.0)),
            H::Coach { id, .. } => self.act(Action::OpenCoach(id.0)),
            H::Competition { id, .. } => self.act(Action::OpenCompetition(id.0)),
        }
    }

    /// Troca dois jogadores da Tatica: titular com titular permuta as
    /// celulas; reserva toma a vaga do titular. Dois reservas: fica o segundo.
    fn swap_lineup(&mut self, a: u32, b: u32) {
        let Some(t) = self.career.as_ref().and_then(Career::tactics) else {
            return;
        };
        let cell = |id: u32| {
            let p = t.players.iter().find(|p| p.id == id)?;
            p.slot.as_ref().map(|s| s.cell)
        };
        let (player_id, cell) = match (cell(a), cell(b)) {
            (_, Some(c)) => (a, c),
            (Some(c), None) => (b, c),
            (None, None) => {
                self.tactic_pick = Some(b);
                return;
            }
        };
        self.cmd(UserCommandDto::DefinirEscalacao { player_id, cell });
    }

    fn place(&self) -> Place {
        Place {
            screen: self.screen,
            club: self.club,
            coach: self.coach,
            competition: self.competition,
        }
    }

    fn handle(&mut self, a: Action) {
        let before = self.place();
        let back = matches!(a, Action::Back);
        self.act(a);
        let now = self.place();
        if back || now == before {
            return;
        }
        if !now.screen.browsable() || self.career.is_none() {
            self.history.clear();
        } else if before.screen.browsable() {
            self.history.push(before);
            // ponytail: historico curto; o mais antigo sai
            if self.history.len() > 30 {
                self.history.remove(0);
            }
        }
    }

    fn act(&mut self, a: Action) {
        self.dirty = true;
        if self.toast.as_ref().is_some_and(|t| t.1.is_infinite()) {
            self.toast = None;
        }
        match a {
            Action::Dismiss => {
                self.confirm = None;
                self.confirm_delete = None;
                self.drawer = None;
                self.help = false;
            }
            Action::Help => self.help = !self.help,
            Action::StepDay => {
                let Some(c) = &mut self.career else { return };
                self.auto = false;
                match c.advance_day() {
                    Ok(stop) => self.route(stop),
                    Err(e) => self.fail(e),
                }
            }
            Action::OpenPlayer(id) => self.drawer = Some(id),
            Action::InboxTab(t) => self.inbox_tab = t,
            Action::AskAccept(id) => self.confirm = Some(id),
            Action::NewGame => {
                self.wizard = Wizard::new();
                if let Err(e) = self.wizard.load_pack() {
                    return self.fail(e);
                }
                self.go(Screen::NewGame);
            }
            Action::StartCareer => {
                let w = &self.wizard;
                let seed = w
                    .seed
                    .trim()
                    .parse::<u64>()
                    .unwrap_or_else(|_| random_seed());
                let Some((pack, pack_id)) = &w.pack else {
                    return;
                };
                let opts = [
                    uaifoot_engine::OpcaoAjustavel::NivelCaos(w.caos),
                    uaifoot_engine::OpcaoAjustavel::AutosaveDias(w.autosave),
                ];
                match Career::new_with(pack, pack_id, seed, w.ficha(), w.dificuldade, &opts) {
                    Ok(c) => {
                        self.career = Some(c);
                        self.wizard.focus = None;
                        // as propostas chegam com o primeiro dia
                        self.auto = true;
                        self.go(Screen::Offers);
                    }
                    Err(e) => self.fail(e),
                }
            }
            Action::WizStep(s) => {
                self.wizard.focus = None;
                self.wizard.step = s;
            }
            Action::WizAge(d) => {
                let a = i16::from(self.wizard.age) + i16::from(d);
                self.wizard.age = a.clamp(25, 75) as u8;
            }
            Action::WizNation(i) => self.wizard.nation = i,
            Action::WizUf(i) => self.wizard.uf = i,
            Action::WizLicense(l) => self.wizard.license = l,
            Action::WizStyle(st) => self.wizard.style = st,
            Action::WizCaos(v) => self.wizard.caos = v,
            Action::WizAutosave(v) => self.wizard.autosave = v,
            Action::WizDificuldade(d) => self.wizard.dificuldade = d,
            Action::WizAttr(i, d) => {
                let w = &mut self.wizard;
                let v = i32::from(w.attrs[i]) + i32::from(d);
                if (1..=20).contains(&v) && (d < 0 || w.points_left() > 0) {
                    w.attrs[i] = v as u8;
                }
            }
            Action::WizPast(p) => self.wizard.past = p,
            Action::WizFocus(f) => self.wizard.focus = Some(f),
            Action::WizSeed => self.wizard.seed = random_seed().to_string(),
            Action::CalMonth(d) => {
                self.cal_offset += d;
                self.cal_day = 0;
            }
            Action::CalDay(d) => self.cal_day = d,
            Action::CompTab(t) => self.comp_tab = t,
            Action::LiveTab(all) => self.live.all_games = all,
            Action::Opt(opts) => {
                let Some(c) = &mut self.career else { return };
                if let Err(e) = opts.into_iter().try_for_each(|o| c.set_option(o)) {
                    self.fail(e);
                }
            }
            Action::LiveFormation(formation_id) => {
                let command = uaifoot_engine::dto::LiveCommandDto::Formacao { formation_id };
                self.cmd(UserCommandDto::AoVivo { command });
            }
            Action::OpenSubs => {
                // no intervalo, "Trocar quem sai" volta a lista de quem sai
                if self.live.halftime {
                    self.live.subs = None;
                    return;
                }
                self.live.subs = if self.live.subs.is_some() {
                    None
                } else {
                    Some(None)
                };
                self.live.paused = self.live.subs.is_some();
            }
            Action::PickOut(id) => self.live.subs = Some(Some(id)),
            Action::Sort(col) => {
                self.sort = match self.sort {
                    Some((c, desc)) if c == col => Some((c, !desc)),
                    _ => Some((col, false)),
                };
            }
            Action::TacticPick(id) => match self.tactic_pick.take() {
                None => self.tactic_pick = Some(id),
                Some(a) if a == id => {}
                Some(a) => self.swap_lineup(a, id),
            },
            Action::Tactic(change) => self.cmd(UserCommandDto::DefinirTatica { change }),
            Action::AutoLineup => self.cmd(UserCommandDto::AplicarEscalacaoAutomatica),
            Action::EnrollCourse => {
                let r = self.career.as_mut().map(Career::enroll_course);
                match r {
                    Some(Err(e)) => self.fail(e),
                    Some(Ok(())) => {
                        self.toast = Some((
                            "Inscrição feita: o curso começa no próximo dia.".into(),
                            3.0,
                        ));
                        self.dirty = true;
                    }
                    None => {}
                }
            }
            Action::ApplyVacancy(clube) => {
                let r = self.career.as_mut().map(|c| c.apply_vacancy(clube));
                match r {
                    Some(Err(e)) => self.fail(e),
                    Some(Ok(())) => {
                        self.toast = Some((
                            "Candidatura enviada: a resposta chega na Caixa de entrada.".into(),
                            3.0,
                        ));
                        self.dirty = true;
                    }
                    None => {}
                }
            }
            Action::Rotation => self.cmd(UserCommandDto::AplicarRodizio),
            Action::SquadFilter(f) => self.squad_filter = f,
            Action::SquadYouth(y) => self.squad_youth = y,
            Action::Expand(id) => {
                self.expanded = (self.expanded != Some(id)).then_some(id);
            }
            Action::Save => {
                if let Some(c) = &mut self.career {
                    match c.save() {
                        Ok(()) => self.toast = Some(("Carreira salva.".into(), 2.5)),
                        Err(e) => self.fail(e),
                    }
                }
            }
            Action::OpenClub(id) => {
                self.search = None;
                self.wizard.focus = None;
                self.club = Some(id);
                self.go(Screen::Club);
            }
            Action::OpenCoach(id) => {
                self.search = None;
                self.wizard.focus = None;
                self.coach = Some(id);
                self.go(Screen::Coach);
            }
            Action::OpenCompetition(id) => {
                self.search = None;
                self.wizard.focus = None;
                self.competition = Some(id);
                self.go(Screen::Competition);
            }
            Action::Back => {
                if let Some(p) = self.history.pop() {
                    self.club = p.club;
                    self.coach = p.coach;
                    self.competition = p.competition;
                    self.go(p.screen);
                }
            }
            Action::Noop => {}
            Action::ClubDivision(d) => self.club_division = d,
            Action::Search => {
                if self.search.take().is_none() {
                    self.search = Some(String::new());
                    self.wizard.focus = Some(Field::Search);
                } else {
                    self.wizard.focus = None;
                }
            }
            Action::SearchPick(i) => self.search_pick(i),
            Action::LoadSave(slot) => {
                // a carreira aberta grava antes de dar lugar a outra
                if let Some(c) = &mut self.career
                    && let Err(e) = c.save()
                {
                    return self.fail(format!("Salve a carreira atual primeiro: {e}"));
                }
                match Career::load(&slot) {
                    Ok(c) => {
                        self.career = Some(c);
                        self.auto = false;
                        let s = self.rest_screen();
                        self.go(s);
                    }
                    Err(e) => self.fail(format!("Não deu para abrir o save: {e}")),
                }
            }
            Action::AskDelete(slot) => self.confirm_delete = Some(slot),
            Action::DeleteSave(slot) => {
                self.confirm_delete = None;
                if self.career.as_ref().is_some_and(|c| c.slot == slot) {
                    return self.fail("Esse é o save da carreira aberta.".into());
                }
                match career::delete_save(&slot) {
                    Ok(()) => self.toast = Some(("Save excluído.".into(), 2.5)),
                    Err(e) => self.fail(e),
                }
                self.has_save = career::has_save();
            }
            Action::ExportSave(slot) => match career::export_save(&slot) {
                Ok(msg) => self.toast = Some((msg, 6.0)),
                Err(e) => self.fail(e),
            },
            Action::ImportSaves => match career::import_saves() {
                Ok(Some((ok, bad))) => self.imported(ok, bad),
                Ok(None) => {}
                Err(e) => self.fail(e),
            },
            Action::Continue => match career::list_saves()
                .first()
                .ok_or_else(|| "nenhum save".to_owned())
                .and_then(|s| Career::load(&s.slot))
            {
                Ok(c) => {
                    self.career = Some(c);
                    let s = self.rest_screen();
                    self.go(s);
                }
                Err(e) => self.fail(format!("Não deu para abrir o save: {e}")),
            },
            Action::Quit => self.quit = true,
            Action::SaveAndExit => {
                if let Some(c) = &mut self.career
                    && let Err(e) = c.save()
                {
                    return self.fail(e);
                }
                self.career = None;
                self.auto = false;
                self.has_save = career::has_save();
                self.go(Screen::Title);
            }
            Action::Accept(id) => {
                self.confirm = None;
                let Some(c) = &mut self.career else { return };
                match c.accept_offer(id) {
                    // a posse sai quando o dia rodar
                    Ok(()) => self.auto = true,
                    Err(e) => self.fail(e),
                }
            }
            Action::ToggleAdvance => self.auto = !self.auto,
            Action::Go(s) => self.go(s),
            Action::Menu => {
                self.menu = !self.menu;
                self.scroll = 0.0;
            }
            Action::Clube(pedido) => {
                if let Some(c) = &mut self.career
                    && let Err(e) = c.session.send(uaifoot_engine::UserCommand::Clube(pedido))
                {
                    self.fail(e.to_string());
                }
            }
            Action::Respond(item, opt) => {
                let Some(c) = &mut self.career else { return };
                if let Err(e) = c.respond(item, opt) {
                    return self.fail(e);
                }
                if c.blocking().is_empty() {
                    let s = self.rest_screen();
                    self.go(s);
                }
            }
            Action::StartMatch => {
                self.live = LiveState::new();
                self.live.pitch = self.career.as_ref().and_then(|c| c.pre_match()).map(|m| {
                    let side = |s: &uaifoot_engine::dto::PreMatchClubDto| {
                        s.lineup.iter().map(|p| pitch::member(&p.player)).collect()
                    };
                    let rows = u8::try_from(m.grid.len()).unwrap_or(u8::MAX);
                    let cols = m
                        .grid
                        .first()
                        .map_or(0, |r| u8::try_from(r.len()).unwrap_or(u8::MAX));
                    pitch::Pitch::new([side(&m.home), side(&m.away)], (rows, cols))
                });
                self.last_match = self
                    .career
                    .as_ref()
                    .and_then(|c| c.pre_match())
                    .map(|m| m.match_id);
                self.go(Screen::Live);
            }
            Action::Speed(s) => {
                self.live.speed = s;
                self.live.paused = false;
            }
            Action::TogglePause => {
                // a lesao so sai com uma decisao (trocar ou seguir)
                if self.live.injury.is_some() {
                    return;
                }
                if self.live.halftime {
                    // o 2o tempo so comeca depois da prelecao
                    if !self.live.talked {
                        return;
                    }
                    self.live.halftime = false;
                    self.live.paused = false;
                    self.live.subs = None;
                } else {
                    self.live.paused = !self.live.paused;
                }
            }
            Action::Talk(t) => {
                let Some(c) = &mut self.career else { return };
                match c.team_talk(t) {
                    Ok(()) => self.live.talked = true,
                    Err(e) => self.fail(e),
                }
            }
            Action::Posture(p) => {
                let Some(c) = &mut self.career else { return };
                if let Err(e) = c.posture(p) {
                    self.fail(e);
                }
            }
            Action::Sub(sai, entra) => {
                let Some(c) = &mut self.career else { return };
                match c.substitute(sai, entra) {
                    Ok(()) => {
                        self.live.injury = None;
                        if self.live.subs.take().is_some() {
                            self.live.paused = false;
                        }
                    }
                    Err(e) => self.fail(e),
                }
            }
            Action::PlayHurt(p) => {
                let Some(c) = &mut self.career else { return };
                match c.play_hurt(p) {
                    Ok(()) => self.live.injury = None,
                    Err(e) => self.fail(e),
                }
            }
            Action::SkipMatch => {
                let Some(c) = &mut self.career else { return };
                if let Some(m) = c
                    .pre_match()
                    .map(|m| m.match_id)
                    .or(c.live().map(|m| m.match_id))
                {
                    self.last_match = Some(m);
                }
                match c.finish_match() {
                    Ok(t) => {
                        self.live.transition = t;
                        self.go(Screen::PostMatch);
                    }
                    Err(e) => self.fail(e),
                }
            }
            Action::AfterMatch => {
                if let Some(Err(e)) = self.career.as_mut().map(Career::save) {
                    self.fail(format!("O jogo continua, mas o autosave falhou: {e}"));
                }
                match self.live.transition.take() {
                    Some(AdvanceTransitionDto::SeasonEnd) => self.go(Screen::SeasonEnd),
                    Some(AdvanceTransitionDto::Dismissal) => self.go(Screen::Dismissal),
                    None => {
                        let s = self.rest_screen();
                        self.go(s);
                    }
                }
            }
            Action::AfterSeason => {
                let s = self.rest_screen();
                self.go(s);
                // sem clube: as propostas chegam com os dias
                self.auto = s == Screen::Offers;
            }
        }
    }
}

#[derive(Component)]
pub struct Root;

#[derive(Component)]
pub struct Ball;

/// Um dos 22 discos do campo 2D: lado (0 casa, 1 fora) e posicao na formacao.
#[derive(Component)]
pub struct Disc {
    pub side: usize,
    pub idx: usize,
}

#[derive(Component)]
pub struct GoalFlash;

#[derive(Component)]
pub struct Toast;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "UaiFoot".into(),
                        resolution: window_size(),
                        canvas: Some("#uaifoot".into()),
                        fit_canvas_to_parent: true,
                        // abaixo de 960 de largura o arranjo vira o de celular
                        resize_constraints: bevy::window::WindowResizeConstraints {
                            min_width: 320.0,
                            min_height: 480.0,
                            ..default()
                        },
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    // no navegador, `assets/` ao lado do `index.html`
                    file_path: if cfg!(target_arch = "wasm32") {
                        "assets".into()
                    } else {
                        concat!(env!("CARGO_MANIFEST_DIR"), "/assets").into()
                    },
                    ..default()
                }),
        )
        .insert_resource(ClearColor(ui::BG))
        .insert_resource(Game {
            career: None,
            screen: Screen::Title,
            dirty: true,
            auto: false,
            live: LiveState::new(),
            toast: None,
            quit: false,
            has_save: career::has_save(),
            wizard: Wizard::new(),
            cal_offset: 0,
            scroll: 0.0,
            squad_filter: 0,
            squad_youth: false,
            last_match: None,
            confirm: None,
            compact: false,
            phone: false,
            menu: false,
            inbox_tab: 0,
            drawer: None,
            help: false,
            cal_day: 0,
            comp_tab: 0,
            expanded: None,
            confirm_delete: None,
            club: None,
            club_division: Some(1),
            search: None,
            tactic_pick: None,
            sort: None,
            filter: String::new(),
            coach: None,
            competition: None,
            history: Vec::new(),
        })
        .init_resource::<TouchDrag>()
        .add_plugins(playtest::plugin)
        .add_plugins(host_plugin)
        .add_systems(Startup, setup)
        .add_observer(on_click)
        .add_systems(
            Update,
            (
                fit_ui,
                type_text,
                hotkeys,
                wheel,
                advance_days,
                play_live,
                rebuild,
                ui::hover_buttons,
                animate,
                quit,
            )
                .chain(),
        )
        .run();
}

/// `UAIFOOT_SIZE=1920x1080` abre a janela nesse tamanho (para testar formatos).
fn window_size() -> WindowResolution {
    let parsed = std::env::var("UAIFOOT_SIZE").ok().and_then(|v| {
        let (w, h) = v.split_once('x')?;
        Some((w.parse().ok()?, h.parse().ok()?))
    });
    let (w, h) = parsed.unwrap_or((1366, 820));
    WindowResolution::new(w, h)
}

fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn(Camera2d);
    commands.insert_resource(Fonts {
        regular: assets.load("fonts/NotoSans-Regular.ttf"),
        bold: assets.load("fonts/NotoSans-Bold.ttf"),
        display: assets.load("fonts/NotoSansDisplay-Bold.ttf"),
        mono: assets.load("fonts/NotoSansMono-Bold.ttf"),
        icons: assets.load("fonts/NotoSansSymbols2-Regular.ttf"),
    });
}

fn on_click(
    mut click: On<PointerClick>,
    actions: Query<&Action>,
    mut game: ResMut<Game>,
    drag: Res<TouchDrag>,
) {
    // o dedo que arrastou para rolar nao clica no que soltou em cima
    if drag.0 > 12.0 {
        return;
    }
    if let Ok(a) = actions.get(click.event_target()) {
        click.propagate(false);
        game.handle(a.clone());
    }
}

/// Digitacao nos campos do assistente; Enter/Esc/Tab saem do campo.
fn type_text(mut input: MessageReader<KeyboardInput>, mut game: ResMut<Game>) {
    let Some(field) = game.wizard.focus else {
        input.clear();
        return;
    };
    for ev in input.read() {
        if !ev.state.is_pressed() {
            continue;
        }
        if field == Field::Search {
            let Some(q) = &mut game.search else {
                game.wizard.focus = None;
                continue;
            };
            match &ev.logical_key {
                Key::Backspace => {
                    q.pop();
                }
                Key::Escape => {
                    game.search = None;
                    game.wizard.focus = None;
                }
                Key::Enter => game.handle(Action::SearchPick(0)),
                Key::Character(c) if q.chars().count() < 40 => q.push_str(c),
                Key::Space => q.push(' '),
                _ => {}
            }
            game.dirty = true;
            continue;
        }
        let g = &mut *game;
        let w = &mut g.wizard;
        let text = match field {
            Field::Name => &mut w.name,
            Field::Seed => &mut w.seed,
            Field::Filter => &mut g.filter,
            Field::Search => continue,
        };
        match &ev.logical_key {
            Key::Backspace => {
                text.pop();
            }
            Key::Enter | Key::Escape | Key::Tab => w.focus = None,
            Key::Character(c) => {
                let ok = match field {
                    Field::Name | Field::Filter => text.chars().count() < 28,
                    Field::Seed => c.chars().all(|x| x.is_ascii_digit()) && text.len() < 18,
                    Field::Search => false,
                };
                if ok {
                    text.push_str(c);
                }
            }
            Key::Space if matches!(field, Field::Name | Field::Filter) => text.push(' '),
            _ => {}
        }
        game.dirty = true;
    }
}

/// Quanto o dedo andou desde que tocou a tela (px logicos).
#[derive(Resource, Default)]
pub struct TouchDrag(f32);

/// Roda do mouse, ou dedo arrastado na tela, rola o conteudo `Scrollable`.
fn wheel(
    mut ev: MessageReader<MouseWheel>,
    touches: Res<Touches>,
    scale: Res<UiScale>,
    mut drag: ResMut<TouchDrag>,
    mut game: ResMut<Game>,
    mut q: Query<(&mut ScrollPosition, &ComputedNode), With<screens::Scrollable>>,
) {
    if touches.any_just_pressed() {
        drag.0 = 0.0;
    }
    let finger: f32 = touches.iter().map(|t| t.delta().y).sum::<f32>() / scale.0;
    drag.0 += touches.iter().map(|t| t.delta().length()).sum::<f32>() / scale.0;
    let dy: f32 = ev
        .read()
        .map(|e| match e.unit {
            MouseScrollUnit::Line => e.y * 40.0,
            MouseScrollUnit::Pixel => e.y,
        })
        .sum::<f32>()
        + finger;
    if dy == 0.0 {
        return;
    }
    for (mut pos, node) in &mut q {
        let max = (node.content_size().y - node.size().y).max(0.0) * node.inverse_scale_factor();
        game.scroll = (game.scroll - dy).clamp(0.0, max);
        pos.y = game.scroll;
    }
}

fn hotkeys(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Query<(&Hotkey, &Action)>,
    mut game: ResMut<Game>,
) {
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    if ctrl && keys.just_pressed(KeyCode::KeyK) && game.career.is_some() {
        game.handle(Action::Search);
        return;
    }
    if game.wizard.focus.is_some() {
        return;
    }
    // um atalho por quadro: a tela muda com a acao
    // com dialogo aberto, so os botoes dele respondem
    let modal = game.confirm.is_some()
        || game.confirm_delete.is_some()
        || game.drawer.is_some()
        || game.search.is_some()
        || game.help;
    if let Some((_, a)) = buttons.iter().find(|(h, a)| {
        keys.just_pressed(h.0)
            && (!modal
                || matches!(
                    a,
                    Action::Accept(_) | Action::DeleteSave(_) | Action::Dismiss | Action::Help
                ))
    }) {
        game.handle(a.clone());
    }
}

/// Avanca dias enquanto o automatico esta ligado, ate ~12 ms por quadro.
fn advance_days(mut game: ResMut<Game>) {
    if !game.auto || !matches!(game.screen, Screen::Hub | Screen::Table | Screen::Offers) {
        return;
    }
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(12) {
        let Some(c) = game.career.as_mut() else {
            return;
        };
        match c.advance_day() {
            Ok(Stop::None | Stop::Interrupt) => {
                // a posse saiu: apresenta o clube
                let hired = c.my_club().is_some();
                if game.screen == Screen::Offers && hired {
                    game.auto = false;
                    game.go(Screen::Hub);
                    break;
                }
            }
            Ok(stop) => {
                game.route(stop);
                break;
            }
            Err(e) => {
                game.fail(e);
                break;
            }
        }
    }
    game.dirty = true;
}

fn play_live(time: Res<Time>, mut game: ResMut<Game>) {
    if game.screen != Screen::Live {
        return;
    }
    let g = &mut *game;
    let l = &mut g.live;
    if l.paused || l.halftime || l.injury.is_some() {
        return;
    }
    l.acc += time.delta_secs();
    if l.acc < l.minute_secs() {
        return;
    }
    l.acc = 0.0;
    let Some(c) = g.career.as_mut() else { return };
    let result = c.play_minute();
    match result {
        Ok((live, transition)) => {
            match live {
                Live::Played => {}
                Live::HalfTime => g.live.halftime = true,
                Live::Injury { player } => g.live.injury = Some(player),
                Live::Finished => {
                    g.live.transition = transition;
                    g.go(Screen::PostMatch);
                    return;
                }
            }
            screens::follow_ball(g);
            g.dirty = true;
        }
        Err(e) => g.fail(e),
    }
}

fn rebuild(
    mut commands: Commands,
    mut game: ResMut<Game>,
    roots: Query<Entity, With<Root>>,
    fonts: Option<Res<Fonts>>,
) {
    if !game.dirty {
        return;
    }
    let Some(fonts) = fonts else { return };
    game.dirty = false;
    for e in &roots {
        commands.entity(e).despawn();
    }
    commands
        .spawn((
            Root,
            Node {
                // viewport, nao %: a raiz nunca cresce alem da janela
                width: Val::Vw(100.0),
                height: Val::Vh(100.0),
                overflow: Overflow::clip(),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(ui::BG),
        ))
        .with_children(|p| screens::build(p, &game, &fonts));
}

fn animate(
    time: Res<Time>,
    mut game: ResMut<Game>,
    mut ball: Query<&mut Node, (With<Ball>, Without<GoalFlash>)>,
    mut flash: Query<(&mut Node, &mut BackgroundColor), (With<GoalFlash>, Without<Ball>)>,
    mut toast: Query<&mut Node, (With<Toast>, Without<Ball>, Without<GoalFlash>)>,
    mut discs: Query<(&Disc, &mut Node), (Without<Toast>, Without<Ball>, Without<GoalFlash>)>,
) {
    let dt = time.delta_secs();
    let g = &mut *game;
    let l = &mut g.live;
    let t = time.elapsed_secs();
    let running = !l.paused && !l.halftime && l.injury.is_none();
    if let Some((conceded, left)) = &mut l.kickoff {
        *left -= dt;
        if *left <= 0.0 {
            let c = *conceded;
            l.kickoff = None;
            if let Some(p) = &mut l.pitch {
                p.kickoff(c);
            }
        }
    }
    let pass_every = l.minute_secs() * 0.55;
    if let Some(p) = &mut l.pitch {
        if running {
            p.tick(dt, t, pass_every.max(0.12));
        }
        for mut n in &mut ball {
            n.left = Val::Percent(p.ball.x.clamp(0.5, 99.5));
            n.top = Val::Percent(p.ball.y.clamp(1.0, 99.0));
        }
        for (d, mut n) in &mut discs {
            n.display = if p.gone.contains(&(d.side, d.idx)) {
                Display::None
            } else {
                Display::Flex
            };
            if let Some(v) = p.pos[d.side].get(d.idx) {
                n.left = Val::Percent(v.x);
                n.top = Val::Percent(v.y);
            }
        }
    }
    if l.goal_flash > 0.0 {
        l.goal_flash = (l.goal_flash - dt).max(0.0);
    }
    for (mut n, mut bg) in &mut flash {
        let a = (l.goal_flash / 1.6).clamp(0.0, 1.0);
        n.display = if a > 0.0 {
            Display::Flex
        } else {
            Display::None
        };
        bg.0 = bg.0.with_alpha(a * 0.85);
    }
    if let Some((_, left)) = &mut g.toast {
        *left -= dt;
        if *left <= 0.0 {
            g.toast = None;
            for mut n in &mut toast {
                n.display = Display::None;
            }
        }
    }
}

/// Tamanho de referencia do layout (o do prototipo).
const DESIGN: Vec2 = Vec2::new(1366.0, 800.0);

/// Escala a UI pelo lado que aperta primeiro: em monitores maiores tudo cresce
/// junto. A escala nunca cai abaixo de `MIN_FONT` virar 11 px; quando falta
/// largura, o menu vira trilho (`compact`) e o conteudo ganha o espaco.
fn fit_ui(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut scale: ResMut<UiScale>,
    mut game: ResMut<Game>,
) {
    let Ok(w) = windows.single() else { return };
    let s = (w.width() / DESIGN.x)
        .min(w.height() / DESIGN.y)
        .clamp(11.0 / ui::MIN_FONT, 4.0);
    if (scale.0 - s).abs() > 0.01 {
        scale.0 = s;
        debug!(
            "janela {}x{} (fator {}), escala da UI {s:.2}",
            w.width(),
            w.height(),
            w.scale_factor()
        );
    }
    let compact = w.width() / s < 1240.0;
    let phone = w.width() / s < 720.0;
    if game.compact != compact || game.phone != phone {
        game.compact = compact;
        game.phone = phone;
        game.menu &= phone;
        screens::PHONE.store(phone, std::sync::atomic::Ordering::Relaxed);
        game.dirty = true;
    }
}

/// No navegador: os saves chegam do IndexedDB depois do primeiro quadro e os
/// arquivos importados chegam depois do seletor.
#[cfg(target_arch = "wasm32")]
fn host_plugin(app: &mut App) {
    web::open();
    app.add_systems(Update, |mut game: ResMut<Game>| {
        let errors = web::take_errors();
        if !errors.is_empty() {
            game.fail(errors.join("; "));
        }
        if web::take_ready() {
            game.has_save = career::has_save();
            game.dirty = true;
        }
        let files = web::take_picked();
        if !files.is_empty() {
            let (ok, bad) = career::import_files(files);
            game.imported(ok, bad);
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn host_plugin(_: &mut App) {}

fn quit(game: Res<Game>, mut exit: MessageWriter<AppExit>) {
    if game.quit {
        exit.write(AppExit::Success);
    }
}
