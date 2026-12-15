//! UaiFoot em Bevy: o motor (`uaifoot-engine`) simula; este host desenha as
//! telas, le mouse e teclado e marca o ritmo da partida ao vivo.

mod career;
mod pitch;
mod playtest;
mod screens;
mod ui;

use std::time::{Duration, Instant};

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::window::WindowResolution;
use uaifoot_engine::dto::{AdvanceTransitionDto, TacticChangeDto, UserCommandDto};
use uaifoot_engine::{NivelPassado, Posture, Prelecao};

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
    SetChaos(u8),
    SetAutosave(u16),
    LiveFormation(String),
    OpenSubs,
    PickOut(u32),
    WizAttr(usize, i8),
    WizPast(Option<NivelPassado>),
    WizFocus(Field),
    WizSeed,
    StartCareer,
    CalMonth(i32),
    Tactic(TacticChangeDto),
    AutoLineup,
    Rotation,
    SquadFilter(u8),
    SquadYouth(bool),
    Save,
}

/// Campo de texto do assistente.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Name,
    Seed,
}

pub struct Wizard {
    pub name: String,
    pub seed: String,
    /// Tatica, Leitura, Motivacao, Gestao, Desenvolvimento, Negociacao.
    pub attrs: [u8; 6],
    pub past: Option<NivelPassado>,
    pub focus: Option<Field>,
}

impl Wizard {
    fn new() -> Self {
        Self {
            name: "Técnico".into(),
            seed: random_seed().to_string(),
            attrs: [5; 6],
            past: None,
            focus: None,
        }
    }

    pub fn points_left(&self) -> i32 {
        30 - self.attrs.iter().map(|&a| i32::from(a)).sum::<i32>()
    }
}

fn random_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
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
    pub inbox_tab: u8,
    /// Jogador com a ficha aberta.
    pub drawer: Option<u32>,
    pub help: bool,
    /// Dia aberto no detalhe do calendario (`0` = hoje).
    pub cal_day: u8,
    pub comp_tab: usize,
}

impl Game {
    fn go(&mut self, s: Screen) {
        self.drawer = None;
        if self.screen != s {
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

    fn handle(&mut self, a: Action) {
        self.dirty = true;
        if self.toast.as_ref().is_some_and(|t| t.1.is_infinite()) {
            self.toast = None;
        }
        match a {
            Action::Dismiss => {
                self.confirm = None;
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
                self.go(Screen::NewGame);
            }
            Action::StartCareer => {
                let w = &self.wizard;
                let seed = w
                    .seed
                    .trim()
                    .parse::<u64>()
                    .unwrap_or_else(|_| random_seed());
                match Career::new_with(seed, &w.name, w.attrs, w.past) {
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
            Action::SetChaos(v) => {
                if let Some(c) = &mut self.career
                    && let Err(e) = c.set_option(uaifoot_engine::OpcaoAjustavel::NivelCaos(v))
                {
                    self.fail(e);
                }
            }
            Action::SetAutosave(v) => {
                if let Some(c) = &mut self.career
                    && let Err(e) = c.set_option(uaifoot_engine::OpcaoAjustavel::AutosaveDias(v))
                {
                    self.fail(e);
                }
            }
            Action::LiveFormation(formation_id) => {
                let command = uaifoot_engine::dto::LiveCommandDto::Formacao { formation_id };
                self.cmd(UserCommandDto::AoVivo { command });
            }
            Action::OpenSubs => {
                self.live.subs = if self.live.subs.is_some() {
                    None
                } else {
                    Some(None)
                };
                self.live.paused = self.live.subs.is_some();
            }
            Action::PickOut(id) => self.live.subs = Some(Some(id)),
            Action::Tactic(change) => self.cmd(UserCommandDto::DefinirTatica { change }),
            Action::AutoLineup => self.cmd(UserCommandDto::AplicarEscalacaoAutomatica),
            Action::Rotation => self.cmd(UserCommandDto::AplicarRodizio),
            Action::SquadFilter(f) => self.squad_filter = f,
            Action::SquadYouth(y) => self.squad_youth = y,
            Action::Save => {
                if let Some(c) = &mut self.career {
                    match c.save() {
                        Ok(()) => self.toast = Some(("Carreira salva.".into(), 2.5)),
                        Err(e) => self.fail(e),
                    }
                }
            }
            Action::Continue => match Career::load() {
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
                        s.lineup
                            .iter()
                            .map(|p| {
                                let num = p
                                    .player
                                    .shirt_number
                                    .map(|n| n.to_string())
                                    .unwrap_or_default();
                                (p.player.id, p.player.pos.clone(), num)
                            })
                            .collect()
                    };
                    pitch::Pitch::new([side(&m.home), side(&m.away)])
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
                    // fechar o painel e voltar ao jogo
                    self.live.halftime = false;
                    self.live.paused = false;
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
                        // abaixo disso o layout nao cabe sem cortar (NFR-6)
                        resize_constraints: bevy::window::WindowResizeConstraints {
                            min_width: 960.0,
                            min_height: 600.0,
                            ..default()
                        },
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/assets").into(),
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
            inbox_tab: 0,
            drawer: None,
            help: false,
            cal_day: 0,
            comp_tab: 0,
        })
        .add_plugins(playtest::plugin)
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

fn on_click(mut click: On<PointerClick>, actions: Query<&Action>, mut game: ResMut<Game>) {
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
        let w = &mut game.wizard;
        let text = match field {
            Field::Name => &mut w.name,
            Field::Seed => &mut w.seed,
        };
        match &ev.logical_key {
            Key::Backspace => {
                text.pop();
            }
            Key::Enter | Key::Escape | Key::Tab => w.focus = None,
            Key::Character(c) => {
                let ok = match field {
                    Field::Name => text.chars().count() < 28,
                    Field::Seed => c.chars().all(|x| x.is_ascii_digit()) && text.len() < 18,
                };
                if ok {
                    text.push_str(c);
                }
            }
            Key::Space if field == Field::Name => text.push(' '),
            _ => {}
        }
        game.dirty = true;
    }
}

/// Roda do mouse rola o conteudo marcado com `Scrollable`.
fn wheel(
    mut ev: MessageReader<MouseWheel>,
    mut game: ResMut<Game>,
    mut q: Query<(&mut ScrollPosition, &ComputedNode), With<screens::Scrollable>>,
) {
    let dy: f32 = ev
        .read()
        .map(|e| match e.unit {
            MouseScrollUnit::Line => e.y * 40.0,
            MouseScrollUnit::Pixel => e.y,
        })
        .sum();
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
    if game.wizard.focus.is_some() {
        return;
    }
    // um atalho por quadro: a tela muda com a acao
    // com dialogo aberto, so os botoes dele respondem
    let modal = game.confirm.is_some() || game.drawer.is_some() || game.help;
    if let Some((_, a)) = buttons.iter().find(|(h, a)| {
        keys.just_pressed(h.0)
            && (!modal || matches!(a, Action::Accept(_) | Action::Dismiss | Action::Help))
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
    if game.compact != compact {
        game.compact = compact;
        game.dirty = true;
    }
}

fn quit(game: Res<Game>, mut exit: MessageWriter<AppExit>) {
    if game.quit {
        exit.write(AppExit::Success);
    }
}
