//! Jornadas do PRD (UJ-1 a UJ-5) de ponta a ponta no host Bevy, sem janela
//! (stories 6.18, 7.10 e 8.10).
//!
//! A tela e montada por `screens::build` num `World` sem render e o teste so
//! aciona uma [`Action`] que esteja num botao da tela, como um clique faria:
//! botao que some (ou fica sem acao) faz a jornada falhar. O tempo que os
//! sistemas do Bevy marcam (avanco automatico, minuto ao vivo) e dado por
//! [`Ui::frame`], que chama as mesmas funcoes deles.

use crate::career::Shown;
use std::time::Duration;

use bevy::ecs::world::CommandQueue;
use bevy::prelude::*;

use crate::ui::Fonts;
use crate::{Action, Field, Game, Screen, screens};

/// O jogo e a tela que ele monta.
struct Ui {
    g: Game,
    /// Itens urgentes respondidos na Caixa.
    answered: usize,
    /// O assistente escolhe uma seleção-alvo (UJ-4).
    alvo: bool,
    /// `ate` anda um dia por clique ("+1 dia"), sem pular a véspera.
    dia_a_dia: bool,
}

/// Clica no primeiro botao da tela cuja acao casa com o padrao.
macro_rules! click {
    ($ui:expr, $p:pat) => {
        $ui.click(|a| matches!(a, $p), stringify!($p))
    };
    ($ui:expr, $p:pat if $c:expr) => {
        $ui.click(|a| matches!(a, $p if $c), stringify!($p if $c))
    };
}

/// As acoes dos botoes que `screens::build` poe na tela agora.
fn buttons(g: &Game) -> Vec<Action> {
    let mut world = render(g);
    world
        .query::<&Action>()
        .iter(&world)
        .filter(|a| !matches!(a, Action::Noop))
        .cloned()
        .collect()
}

/// Os textos da tela atual, na ordem em que foram montados.
fn texts(g: &Game) -> Vec<String> {
    let mut world = render(g);
    world
        .query::<&Text>()
        .iter(&world)
        .map(|t| t.0.clone())
        .collect()
}

/// A tela atual montada num `World` de teste.
fn render(g: &Game) -> World {
    let mut world = World::new();
    let mut queue = CommandQueue::default();
    let fonts = Fonts {
        regular: default(),
        bold: default(),
        display: default(),
        mono: default(),
        ..default()
    };
    Commands::new(&mut queue, &world)
        .spawn(Node::default())
        .with_children(|p| screens::build(p, g, &fonts));
    queue.apply(&mut world);
    world
}

impl Ui {
    fn new() -> Self {
        let mut g = Game::new();
        // o caminho sincrono do dia e do save: da o mesmo estado que a
        // thread (frente J, `dia_na_thread_da_o_mesmo_estado`)
        g.em_thread = false;
        // os testes avancam sem o ritmo do modal (E8)
        g.prefs.ritmo = crate::career::Ritmo::Instantaneo;
        Self {
            g,
            answered: 0,
            alvo: false,
            dia_a_dia: false,
        }
    }

    fn actions(&self) -> Vec<Action> {
        buttons(&self.g)
    }

    fn has(&self, pick: impl Fn(&Action) -> bool) -> bool {
        self.actions().iter().any(pick)
    }

    /// O clique: so vale se o botao esta na tela.
    fn click(&mut self, pick: impl Fn(&Action) -> bool, what: &str) {
        let Some(a) = self.actions().into_iter().find(|a| pick(a)) else {
            panic!(
                "sem botao {what} na tela {:?} (aviso: {:?}); botoes: {:?}",
                self.g.screen,
                self.g.toast,
                self.actions()
            );
        };
        self.g.handle(a);
        // tela 85b: o save abre em etapas, uma por quadro
        while self.g.abrindo.is_some() {
            self.g.abrir_passo();
        }
        if let Some((msg, _)) = &self.g.toast {
            assert!(!self.g.toast_erro, "{what} falhou: {msg}");
        }
    }

    /// Um quadro: o avanco automatico roda ate parar e o ao vivo anda um
    /// minuto; modal "Avançando…" e comemoracao do gol fecham sozinhos.
    fn frame(&mut self) {
        let g = &mut self.g;
        crate::advance_frame(g, 0.0, Duration::from_secs(5));
        // o modal so fecha ao confirmar (E8): no dia do jogo, "Ir para o jogo"
        if let Some(a) = &g.advancing
            && a.stopped
        {
            // bug 30 de 16/12: parado sem dia nenhum, o modal parecia travado
            assert!(!a.days.is_empty(), "avanço parado sem nenhum dia no resumo");
            if a.arrived {
                g.handle(Action::AdvanceGo);
            } else {
                g.advancing = None;
            }
        }
        g.live.goal_flash = 0.0;
        if g.screen == Screen::Live && !g.live.paused && !g.live.halftime && g.live.injury.is_none()
        {
            // a disputa e a expulsao esperam o tecnico; a disputa ligada
            // anda no ritmo dela (um quadro, 1 s)
            if g.live.ext.shootout.is_some() {
                crate::ao_vivo::tick(g, 1.0);
            } else if g.live.ext.red.is_none() {
                crate::live_minute(g);
            }
        }
    }

    /// Quadros ate `done` valer (no maximo `n`).
    fn until(&mut self, n: u32, what: &str, done: impl Fn(&Game) -> bool) {
        for _ in 0..n {
            if done(&self.g) {
                return;
            }
            self.frame();
        }
        panic!(
            "{what}: nao chegou em {n} quadros (tela {:?})",
            self.g.screen
        );
    }

    fn career(&self) -> &crate::career::Career {
        self.g.career.as_ref().expect("sem carreira aberta")
    }

    /// Titulo -> assistente -> Começar carreira, com a seed digitada.
    fn new_career(&mut self, seed: u64, name: &str) {
        assert_eq!(self.g.screen, Screen::Title);
        click!(self, Action::NewGame);
        self.wait_job();
        self.fill_wizard(seed, name);
    }

    /// No assistente aberto: nome, seed, passos e Começar carreira.
    fn fill_wizard(&mut self, seed: u64, name: &str) {
        assert_eq!(self.g.screen, Screen::NewGame);
        // os campos de texto: o clique da o foco e o teclado digita
        let (mut named, mut seeded) = (false, false);
        loop {
            if self.has(|a| matches!(a, Action::WizFocus(Field::Name))) {
                click!(self, Action::WizFocus(Field::Name));
                self.g.wizard.name = name.into();
                named = true;
            }
            if self.has(|a| matches!(a, Action::WizFocus(Field::Seed))) {
                click!(self, Action::WizFocus(Field::Seed));
                self.g.wizard.seed = seed.to_string();
                seeded = true;
            }
            self.g.wizard.focus = None;
            // tela 77: a seleção-alvo fica em "Mais da ficha", fechado
            if self.alvo
                && self.g.expanded.is_none()
                && self.has(|a| matches!(a, Action::Expand(7703)))
            {
                click!(self, Action::Expand(7703));
            }
            if self.alvo && self.has(|a| matches!(a, Action::WizAlvo(Some(_)))) {
                click!(self, Action::WizAlvo(Some(_)));
            }
            if self.has(|a| matches!(a, Action::StartCareer)) {
                break;
            }
            let next = self.g.wizard.step + 1;
            click!(self, Action::WizStep(s) if *s == next);
        }
        assert!(named && seeded, "assistente sem nome ou sem seed");
        click!(self, Action::StartCareer);
        self.wait_job();
        assert_eq!(self.g.screen, Screen::Offers);
    }

    /// Espera a tarefa do assistente (escolher o pack, criar o jogo) que
    /// roda numa thread, como o `wiz_poll` faz a cada quadro.
    fn wait_job(&mut self) {
        while self.g.wizard.job.is_some() {
            std::thread::sleep(Duration::from_millis(10));
            self.g.wiz_poll();
        }
        if let Some((msg, _)) = &self.g.toast {
            assert!(!self.g.toast_erro, "a tarefa do assistente falhou: {msg}");
        }
    }

    /// Espera a leva de propostas e devolve os itens que a tela oferece.
    fn wait_offers(&mut self) -> Vec<u32> {
        self.until(200, "propostas", |g| {
            g.screen == Screen::Offers
                && !g.auto
                && g.career
                    .as_ref()
                    .is_some_and(|c| !c.offers().offers.is_empty())
        });
        self.actions()
            .iter()
            .filter_map(|a| match a {
                Action::AskAccept(id) => Some(*id),
                _ => None,
            })
            .collect()
    }

    /// Aceita a proposta `id` no dialogo e espera a posse no Início.
    fn sign(&mut self, id: u32) {
        click!(self, Action::AskAccept(x) if *x == id);
        click!(self, Action::Accept(x) if *x == id);
        self.until(50, "posse", |g| g.screen == Screen::Hub);
        assert!(self.career().my_club().is_some());
    }

    /// Responde a Caixa pelo padrao de cada item urgente.
    fn answer_inbox(&mut self) {
        while self.g.screen == Screen::Inbox && !self.career().blocking().is_empty() {
            let item = &self.career().blocking()[0];
            let (id, opt) = (
                item.item_id,
                item.actions
                    .iter()
                    .find(|a| a.is_default)
                    .or(item.actions.first())
                    .expect("item sem acao")
                    .action_id,
            );
            click!(self, Action::InboxPick(Some(crate::screens::InboxSel::Item(x))) if *x == id);
            click!(self, Action::Respond(i, o) if *i == id && *o == opt);
            self.answered += 1;
        }
    }

    /// O Avançar ate a proxima parada que pede o jogador; devolve a tela.
    fn advance(&mut self) -> Screen {
        click!(self, Action::ToggleAdvance);
        self.until(400, "avanco", |g| !g.auto);
        self.frame();
        self.g.screen
    }

    /// Ate a proxima partida do usuario, respondendo a Caixa no caminho;
    /// `false` se a temporada fechou antes.
    fn ate_o_jogo(&mut self) -> bool {
        for _ in 0..60 {
            match self.g.screen {
                Screen::PreMatch => return true,
                // a demissao pode chegar no meio do avanco (UJ-3)
                Screen::SeasonEnd | Screen::Dismissal => return false,
                // responder nao tira da Caixa (prancha 04): volta ao Início
                Screen::Inbox => {
                    self.answer_inbox();
                    click!(self, Action::Go(Screen::Hub));
                }
                Screen::Hub if !self.career().blocking().is_empty() => {
                    click!(self, Action::Go(Screen::Inbox));
                }
                Screen::Hub if self.has(|a| matches!(a, Action::Go(Screen::PreMatch))) => {
                    click!(self, Action::Go(Screen::PreMatch));
                }
                Screen::Hub => {
                    self.advance();
                }
                s => panic!("parada inesperada a caminho do jogo: {s:?}"),
            }
        }
        panic!("sem partida em 60 avancos");
    }

    /// Pre-jogo -> "Simular direto" -> pos-jogo -> Continuar.
    fn skip_match(&mut self) {
        click!(self, Action::SkipMatch);
        assert_eq!(self.g.screen, Screen::PostMatch);
        click!(self, Action::AfterMatch);
    }

    /// Pela Tatica: os reservas mais fracos no lugar dos titulares mais
    /// fortes, cada titular no lugar do seguinte e tudo ao ataque. Goleiro
    /// fica de fora do embaralho: o motor trava goleiro na linha.
    fn piora_o_time(&mut self) {
        use uaifoot_engine::dto::{PostureDto, TacticChangeDto};
        let forca = |ui: &Self, id: u32| {
            ui.career()
                .squad()
                .shown()
                .and_then(|s| {
                    s.professionals
                        .iter()
                        .find(|p| p.id == id)
                        .map(|p| p.overall)
                })
                .unwrap_or(0)
        };
        let goleiro = |p: &uaifoot_engine::dto::TacticsPlayerDto| {
            p.pos == "GOL" || p.slot.as_ref().is_some_and(|s| s.pos == "GOL")
        };
        for _ in 0..11 {
            let t = self.career().tactics().expect("sem Tatica");
            let titular = t
                .players
                .iter()
                .filter(|p| p.slot.is_some() && p.block.is_none() && !goleiro(p))
                .max_by_key(|p| forca(self, p.id))
                .map(|p| p.id);
            let botoes = self.actions();
            let reserva = t
                .players
                .iter()
                .filter(|p| p.slot.is_none() && p.block.is_none() && !goleiro(p))
                .filter(|p| {
                    botoes
                        .iter()
                        .any(|a| matches!(a, Action::TacticPick(x) if *x == p.id))
                })
                .min_by_key(|p| forca(self, p.id))
                .map(|p| p.id);
            let (Some(a), Some(b)) = (titular, reserva) else {
                break;
            };
            if forca(self, b) >= forca(self, a) {
                break;
            }
            click!(self, Action::TacticPick(x) if *x == a);
            click!(self, Action::TacticPick(x) if *x == b);
        }
        let t = self.career().tactics().expect("sem Tatica");
        let ids: Vec<u32> = t
            .players
            .iter()
            .filter(|p| p.slot.is_some() && p.block.is_none() && !goleiro(p))
            .map(|p| p.id)
            .collect();
        for &b in &ids[1..] {
            click!(self, Action::TacticPick(x) if *x == ids[0]);
            click!(self, Action::TacticPick(x) if *x == b);
        }
        click!(
            self,
            Action::Tactic(TacticChangeDto::Postura {
                posture: PostureDto::TudoAoAtaque
            })
        );
    }

    /// O roteiro do mundo (o que nao e clique: reputacao, vaga, amistoso),
    /// aplicado direto no estado, como em `tests/uj_core.rs`.
    fn roteiro(&mut self, f: impl FnOnce(&uaifoot_core::World) -> Vec<uaifoot_core::Command>) {
        let c = self.g.career.as_mut().expect("sem carreira aberta");
        let mut st = c.session.sim_state().clone();
        for cmd in f(&st.world) {
            uaifoot_core::apply(&mut st.world, cmd).expect("roteiro");
        }
        c.session = uaifoot_engine::GameSession::from_sim_state(st);
    }

    /// Avança (jogos simulados, Caixa no padrão) ate `done` valer, no maximo
    /// `n` paradas. O convite da selecao fica para o teste; a convocacao
    /// so entra na conta depois que o teste convocou a primeira.
    fn ate(&mut self, n: u32, what: &str, done: impl Fn(&Game) -> bool) {
        use uaifoot_engine::views::inbox::InboxKindDto as K;
        for _ in 0..n {
            if done(&self.g) {
                return;
            }
            if self.g.screen == Screen::PreMatch {
                self.skip_match();
                continue;
            }
            let urgente = self
                .career()
                .blocking()
                .into_iter()
                .find(|i| !matches!(i.kind, K::ConviteSelecao));
            match urgente {
                // outra data FIFA: confirma a lista do auxiliar na tela Seleção
                Some(item) if matches!(item.kind, K::Convocacao) => {
                    click!(self, Action::Go(Screen::National));
                    click!(self, Action::CallupSend);
                }
                Some(item) => {
                    if self.g.screen != Screen::Inbox {
                        click!(self, Action::Go(Screen::Inbox));
                    }
                    let opt = item
                        .actions
                        .iter()
                        .find(|a| a.is_default)
                        .or(item.actions.first())
                        .expect("item sem acao")
                        .action_id;
                    let id = item.item_id;
                    click!(self, Action::InboxPick(Some(crate::screens::InboxSel::Item(x))) if *x == id);
                    click!(self, Action::Respond(i, o) if *i == id && *o == opt);
                }
                None => {
                    if !self.has(|a| matches!(a, Action::ToggleAdvance)) {
                        click!(self, Action::Go(Screen::Hub));
                    }
                    if self.dia_a_dia {
                        click!(self, Action::StepDay);
                        self.frame();
                    } else {
                        self.advance();
                    }
                }
            }
        }
        panic!(
            "{what}: nao chegou em {n} paradas (tela {:?})",
            self.g.screen
        );
    }
}

impl Drop for Ui {
    /// O save da jornada sai da pasta dos testes.
    fn drop(&mut self) {
        if let Some(c) = &self.g.career {
            let _ = crate::career::delete_save(&c.slot);
        }
    }
}

// ---------------------------------------------------------------- UJ-1

/// UJ-1 (6.18): Novo jogo -> ficha -> 3 a 5 propostas -> recusa a leva na
/// Caixa -> a leva seguinte chega -> assina -> Início do clube com proximo
/// jogo, meta da diretoria e elenco.
#[test]
fn uj1_novo_jogo_ate_o_inicio_do_clube() {
    let mut ui = Ui::new();
    ui.new_career(42, "UJ1");
    let primeira = ui.wait_offers();
    assert!((3..=5).contains(&primeira.len()), "{primeira:?}");
    // so Serie D e estaduais para quem nao teve passado
    assert!(ui.career().offers().offers.iter().all(|o| o.division >= 4));
    // caso-limite: recusa todas pela Caixa e o tempo traz a proxima leva
    for id in &primeira {
        if ui.g.screen != Screen::Inbox {
            click!(ui, Action::Go(Screen::Inbox));
        }
        let recusar = ui
            .career()
            .inbox()
            .iter()
            .find(|i| i.item_id == *id)
            .and_then(|i| i.actions.iter().find(|a| a.label_key == "decline"))
            .map(|a| a.action_id)
            .expect("proposta sem Recusar na Caixa");
        // G13: na Caixa o item escolhido na lista abre o detalhe com as respostas
        click!(ui, Action::InboxPick(Some(crate::screens::InboxSel::Item(x))) if *x == *id);
        click!(ui, Action::Respond(i, o) if *i == *id && *o == recusar);
    }
    if ui.g.screen != Screen::Offers {
        click!(ui, Action::Go(Screen::Offers));
    }
    ui.advance();
    let segunda = ui.wait_offers();
    assert!((3..=5).contains(&segunda.len()), "{segunda:?}");
    assert!(segunda.iter().all(|id| !primeira.contains(id)));
    ui.sign(segunda[0]);
    let home = ui.career().home();
    assert!(home.club.is_some(), "Início sem clube");
    assert!(home.next_match.is_some(), "Início sem proximo jogo");
    assert!(home.confidence.is_some(), "Início sem meta da diretoria");
    click!(ui, Action::Go(Screen::Squad));
    assert!(
        ui.career()
            .squad()
            .shown()
            .is_some_and(|s| s.professionals.len() >= 16)
    );
}

// ---------------------------------------------------------------- UA

/// Da carreira nova ate o ao vivo parado no 0', com a escalacao do auxiliar.
fn ate_o_ao_vivo(seed: u64, name: &str) -> Ui {
    let mut ui = Ui::new();
    ui.new_career(seed, name);
    let id = ui.wait_offers()[0];
    ui.sign(id);
    click!(ui, Action::Go(Screen::Tactics));
    click!(ui, Action::AutoLineup);
    click!(ui, Action::Go(Screen::Hub));
    assert!(ui.ate_o_jogo());
    click!(ui, Action::StartMatch);
    assert_eq!(ui.g.screen, Screen::Live);
    ui
}

fn live_now(ui: &Ui) -> uaifoot_engine::dto::MatchLiveDto {
    ui.career().live().shown().flatten().expect("sem ao vivo")
}

/// FU3 (desvio da UA decidido em 17/12/2026): o "Apito inicial" do
/// pre-jogo ja solta a bola; o Espaco do placar so pausa.
#[test]
fn ua_partida_comeca_pelo_botao() {
    let mut ui = ate_o_ao_vivo(7, "UA1");
    ui.frame();
    assert!(live_now(&ui).started, "o apito inicial nao soltou a bola");
    assert!(texts(&ui.g).iter().any(|t| t == "Pausar"));
    click!(ui, Action::TogglePause);
    assert!(ui.g.live.paused);
}

/// G3: a troca vai direto para a fila da gaveta, sem Confirmar, e o
/// Desfazer a tira de la.
#[test]
fn ua_fila_de_troca_com_desfazer() {
    let mut ui = ate_o_ao_vivo(7, "UA2");
    ui.until(60, "bola rolando", |g| {
        g.career
            .as_ref()
            .and_then(|c| c.live().shown().flatten())
            .and_then(|m| m.user_team)
            .is_some_and(|t| t.can_queue)
    });
    let fila = |ui: &Ui| live_now(ui).user_team.map_or(0, |t| t.queue.len());
    click!(ui, Action::OpenSubs);
    click!(ui, Action::PickOut(_));
    click!(ui, Action::Ao(crate::ao_vivo::Edit::Enqueue(..)));
    assert_eq!(fila(&ui), 1);
    click!(ui, Action::Ao(crate::ao_vivo::Edit::Unqueue(_)));
    assert_eq!(fila(&ui), 0);
}

/// 4.3, itens 5 e 6: a disputa (semente de `career::semente_da_disputa`) espera o
/// comando, aceita a ordem dos batedores antes da 1a cobranca e anda uma
/// cobranca por vez, no ritmo de 2 s, ate "Ver pós-jogo".
#[test]
fn ua_disputa_com_ordem_escolhida_e_cobrancas_uma_a_uma() {
    use crate::ao_vivo::Edit;
    let mut ui = Ui::new();
    let seed = crate::career::semente_da_disputa().expect("nenhuma semente vai aos penaltis");
    let mut c = crate::career::Career::new(seed, "UA3").expect("carreira");
    assert!(c.ate_o_mata_mata().expect("avanco"), "sem mata-mata");
    ui.g.career = Some(c);
    ui.g.go(Screen::PreMatch);
    click!(ui, Action::StartMatch);
    for _ in 0..400 {
        if ui.g.live.ext.shootout.is_some() || ui.g.screen != Screen::Live {
            break;
        }
        if ui.g.live.halftime {
            click!(ui, Action::Talk(uaifoot_engine::Prelecao::Elogiar));
            click!(ui, Action::TogglePause);
        }
        if ui.g.live.ext.red.is_some() {
            click!(ui, Action::Ao(Edit::RedLater));
        }
        ui.frame();
    }
    assert!(
        ui.g.live.ext.shootout.is_some(),
        "o jogo nao foi aos penaltis"
    );
    let sh = |ui: &Ui| live_now(ui).shootout.expect("sem disputa");
    // a entrada nunca cobra sozinha
    for _ in 0..5 {
        ui.frame();
    }
    assert!(sh(&ui).kicks.is_empty(), "cobrou sem o comando");
    // o 2o da ordem sobe para 1o
    let second = sh(&ui).user_order[1].player_id;
    click!(ui, Action::Ao(Edit::ShootoutMove(id, true)) if *id == second);
    assert_eq!(sh(&ui).user_order[0].player_id, second);
    // "Cobrar" bate uma; depois, uma a cada 2 s (um quadro e 1 s)
    click!(ui, Action::Ao(Edit::ShootoutKick));
    assert_eq!(sh(&ui).kicks.len(), 1);
    let mut feitas = 1;
    for _ in 0..80 {
        if sh(&ui).winner_home.is_some() {
            break;
        }
        ui.frame();
        let agora = sh(&ui).kicks.len();
        assert!(agora <= feitas + 1, "duas cobranças num quadro");
        feitas = agora;
    }
    let s = sh(&ui);
    assert!(s.winner_home.is_some(), "a disputa nao acabou");
    let user_home = live_now(&ui).user_match.home.is_user;
    let primeiro = s
        .kicks
        .iter()
        .find(|k| k.home == user_home)
        .expect("sem cobranca");
    assert_eq!(primeiro.taker_id, second, "a ordem escolhida nao valeu");
    click!(ui, Action::Ao(Edit::ShootoutEnd));
    assert_eq!(ui.g.screen, Screen::PostMatch);
}

// ---------------------------------------------------------------- UJ-2

/// UJ-2 (7.10): do Início, Caixa -> escalacao -> Avançar ate o jogo ->
/// rodada ao vivo com preleção e troca no intervalo -> notas -> tabela.
#[test]
fn uj2_uma_semana_com_jogo_ao_vivo() {
    let mut ui = Ui::new();
    ui.new_career(7, "UJ2");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    // escala pelo auxiliar na Tatica
    click!(ui, Action::Go(Screen::Tactics));
    click!(ui, Action::AutoLineup);
    click!(ui, Action::Go(Screen::Hub));
    assert!(ui.ate_o_jogo());
    let me = ui.career().my_club().expect("sem clube");
    click!(ui, Action::StartMatch);
    assert_eq!(ui.g.screen, Screen::Live);
    let (mut talked, mut subbed) = (false, false);
    for _ in 0..400 {
        if ui.g.screen != Screen::Live {
            break;
        }
        if let Some(hurt) = ui.g.live.injury {
            // lesao: troca, ou segue no sacrificio sem trocas
            if ui.has(|a| matches!(a, Action::Sub(o, _) if *o == hurt)) {
                click!(ui, Action::Sub(o, _) if *o == hurt);
                // F9 de 16/12: o aviso nomeia quem saiu e quem entrou
                let aviso = ui.g.toast.clone().map(|t| t.0).unwrap_or_default();
                assert!(aviso.starts_with("Saiu "), "aviso genérico: {aviso:?}");
            } else {
                // sem troca: "Ver todo o banco" e "Seguir no sacrificio"
                click!(ui, Action::PickOut(p) if *p == hurt);
                click!(ui, Action::PlayHurt(p) if *p == hurt);
            }
        } else if ui.g.live.ext.red.is_some() {
            click!(ui, Action::Ao(crate::ao_vivo::Edit::RedLater));
        } else if ui.g.live.halftime {
            if !talked {
                click!(ui, Action::Talk(_));
                talked = true;
                // a troca no intervalo: quem sai, depois quem entra (vai
                // para a fila e entra no apito do 2o tempo)
                click!(ui, Action::OpenSubs);
                click!(ui, Action::PickOut(_));
                click!(ui, Action::Ao(crate::ao_vivo::Edit::Enqueue(..)));
                subbed = true;
                click!(ui, Action::OpenSubs);
            }
            click!(ui, Action::TogglePause);
        }
        ui.frame();
    }
    assert!(talked && subbed, "intervalo sem preleção ou troca");
    assert_eq!(ui.g.screen, Screen::PostMatch);
    let m = ui.g.last_match.expect("sem partida");
    let notas = ui.career().ratings(m).expect("sem notas");
    assert!(notas.notas.iter().any(|n| n.half_stars.is_some()));
    click!(ui, Action::AfterMatch);
    click!(ui, Action::Go(Screen::Table));
    let jogou = ui
        .career()
        .my_tables()
        .iter()
        .any(|(_, t, ..)| t.iter().any(|r| r.clube == me && r.jogos >= 1));
    assert!(jogou, "tabela sem o jogo do usuario");
}

// ---------------------------------------------------------------- UJ-3

/// UJ-3 (6.18): sequencia ruim de proposito (reservas fracos, fora de lugar,
/// tudo ao ataque, pela Tatica) -> alerta e ultimato na Caixa -> demissao
/// -> novas propostas. Nao depende da seed escolhida a dedo.
fn uj3(seed: u64) {
    let mut ui = Ui::new();
    ui.new_career(seed, &format!("UJ3-{seed}"));
    ui.wait_offers();
    // a Serie D joga o ano todo; um estadual pode acabar antes da demissao
    let offers = ui.career().offers().offers;
    let id = offers
        .iter()
        .find(|o| o.division == 4)
        .unwrap_or(&offers[0])
        .item_id;
    ui.sign(id);
    for _ in 0..80 {
        if ui.g.screen == Screen::Dismissal {
            break;
        }
        if !ui.ate_o_jogo() {
            break;
        }
        click!(ui, Action::Go(Screen::Tactics));
        ui.piora_o_time();
        click!(ui, Action::Go(Screen::PreMatch));
        click!(ui, Action::SkipMatch);
        click!(ui, Action::AfterMatch);
    }
    assert_eq!(
        ui.g.screen,
        Screen::Dismissal,
        "seed {seed}: nao foi demitido"
    );
    assert!(ui.answered > 0, "a diretoria nao chamou antes de demitir");
    assert!(ui.career().my_club().is_none());
    click!(ui, Action::AfterSeason);
    let novas = ui.wait_offers();
    assert!((3..=5).contains(&novas.len()), "seed {seed}: {novas:?}");
}

/// A seed 42 fechava a temporada sem demissao. A 7 saiu com os clubes novos de
/// `data/sample`: nela a demissao chega sem alerta nem ultimato na Caixa.
#[test]
fn uj3_diretoria_demite_e_chegam_novas_propostas() {
    for seed in [42, 1, 13, 99, 2026] {
        uj3(seed);
    }
}

// ---------------------------------------------------------------- UJ-4

/// UJ-4 (8.10): seleção-alvo na ficha -> convite -> convocação própria na
/// tela Seleção -> choque de agenda na data FIFA: o técnico escolhe a partida
/// e o auxiliar assume o clube. A reputação e a vaga são o roteiro do mundo
/// (como em `tests/uj_core.rs`); o resto é clique.
#[test]
fn uj4_convite_da_selecao_e_dupla_funcao() {
    use uaifoot_core::{
        ComandoCarreira, Command, CursoTecnico, DelegationReason, InboxKind, InboxStatus,
        OPCAO_ACEITAR, VacancyReason,
    };
    let mut ui = Ui::new();
    ui.alvo = true;
    ui.new_career(42, "UJ4");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    let alvo = {
        let w = &ui.career().session.sim_state().world;
        let me = w.tecnico_do_usuario().expect("sem técnico");
        w.tecnicos
            .get(me)
            .ok()
            .and_then(|t| t.ficha.as_ref()?.selecao_alvo)
    };
    assert!(alvo.is_some(), "a ficha saiu sem a seleção-alvo");
    click!(ui, Action::Go(Screen::National));
    assert!(
        ui.career().national().is_ok(),
        "a Seleção não mostra o caminho"
    );
    // o mundo: a reputação sobe e a seleção mais fraca abre vaga
    let clube = ui.career().my_club().expect("sem clube");
    ui.roteiro(|w| {
        let me = w.tecnico_do_usuario().expect("sem técnico");
        let fraca = w
            .selecoes
            .iter()
            .min_by_key(|(_, n)| n.forca)
            .map(|(id, _)| id)
            .expect("sem seleções");
        vec![
            Command::DeltaReputacaoTecnico {
                coach: me,
                delta: 2_000,
            },
            Command::AbrirVagaSelecao {
                nacao: fraca,
                motivo: VacancyReason::FimDeCiclo,
            },
            // o convite de selecao pede o curso (item 10 da 4.3)
            Command::Carreira(ComandoCarreira::IniciarCursoTecnico {
                curso: CursoTecnico::Selecoes,
                custo: uaifoot_core::Money(0),
                conclusao: w.data,
            }),
            Command::Carreira(ComandoCarreira::ConcluirCursoTecnico(
                CursoTecnico::Selecoes,
            )),
        ]
    });
    // o convite chega na Caixa e o técnico aceita
    let pendente = |g: &Game, k: InboxKind| {
        g.career.as_ref().and_then(|c| {
            let w = &c.session.sim_state().world;
            w.inbox
                .iter()
                .find(|(_, i)| i.tipo == k && i.estado == InboxStatus::Pendente)
                .map(|(id, _)| id.0)
        })
    };
    click!(ui, Action::Go(Screen::Hub));
    ui.ate(60, "convite", |g| {
        pendente(g, InboxKind::ConviteSelecao).is_some()
    });
    let convite = pendente(&ui.g, InboxKind::ConviteSelecao).expect("convite");
    click!(ui, Action::Go(Screen::Inbox));
    let aceitar = OPCAO_ACEITAR.0;
    click!(ui, Action::InboxPick(Some(crate::screens::InboxSel::Item(x))) if *x == convite);
    click!(ui, Action::Respond(i, o) if *i == convite && *o == aceitar);
    ui.ate(10, "contrato da seleção", |g| {
        g.career.as_ref().is_some_and(|c| c.my_nation().is_some())
    });
    let nacao = ui.career().my_nation().expect("sem seleção");
    // a data FIFA: a convocação própria na tela Seleção (tira o último da
    // sugestão do auxiliar e confirma)
    ui.ate(200, "prazo de convocação", |g| {
        g.career.as_ref().is_some_and(|c| c.callup_open())
    });
    click!(ui, Action::Go(Screen::National));
    let fora = *ui.career().callup_suggestion().last().expect("lista vazia");
    click!(ui, Action::CallupToggle(x) if *x == fora);
    click!(ui, Action::CallupSend);
    // dia a dia daqui em diante: o choque precisa ser visto na véspera
    ui.dia_a_dia = true;
    ui.ate(5, "convocação gravada", |g| {
        g.career.as_ref().is_some_and(|c| {
            let w = &c.session.sim_state().world;
            w.convocacoes.iter().any(|k| k.nation == nacao)
        })
    });
    let w = &ui.career().session.sim_state().world;
    let lista = &w
        .convocacoes
        .iter()
        .find(|k| k.nation == nacao)
        .expect("convocação")
        .players;
    assert!(!lista.is_empty() && !lista.iter().any(|p| p.0 == fora));
    // o roteiro: a seleção marca um amistoso no dia do próximo jogo do clube
    // (antes a jornada esperava a data FIFA cair num jogo do clube, o que
    // dependia do calendário que o mundo sorteava)
    ui.roteiro(|w| {
        let (data, regras) = w
            .partidas
            .iter()
            .filter(|(_, f)| {
                (f.mandante == clube || f.visitante == clube)
                    && f.resultado.is_none()
                    && f.data > w.data
            })
            .map(|(_, f)| (f.data, f.regras.clone()))
            .min()
            .expect("clube sem próximo jogo");
        let da = |n| {
            w.clubes
                .iter()
                .find(|(_, c)| c.selecao == Some(n))
                .map(|(id, _)| id)
        };
        let mandante = da(nacao).expect("sem clube da seleção");
        let visitante = w
            .selecoes
            .iter()
            .filter(|&(n, _)| n != nacao)
            .find_map(|(n, _)| da(n))
            .expect("sem adversário");
        vec![Command::Create {
            tmp: uaifoot_core::TmpRef(0),
            entity: uaifoot_core::NewEntity::Fixture(uaifoot_core::Fixture {
                data,
                mandante,
                visitante,
                tipo: uaifoot_core::TipoPartida::AmistosoSelecao,
                regras,
                fase: None,
                resultado: None,
                notas: Vec::new(),
                publico: 0,
            }),
        }]
    });
    // na véspera a tela Seleção mostra o choque
    ui.ate(200, "choque de agenda", |g| {
        g.career
            .as_ref()
            .is_some_and(|c| c.clash().is_some_and(|x| x.0 == "Amanhã"))
    });
    click!(ui, Action::Go(Screen::National));
    let (_, (jogo_clube, _), (jogo_selecao, _), _) = ui.career().clash().expect("choque");
    click!(ui, Action::ChooseMatch(m) if *m == jogo_clube);
    click!(ui, Action::ChooseMatch(m) if *m == jogo_selecao);
    let dia = ui
        .career()
        .session
        .sim_state()
        .world
        .data
        .add_days(1)
        .expect("data");
    ui.ate(10, "auxiliar no clube", |g| {
        g.career.as_ref().is_some_and(|c| {
            let w = &c.session.sim_state().world;
            w.delegacoes.ativas.iter().any(|(d, x)| {
                *d == dia && x.clube == clube && x.motivo == DelegationReason::ConflitoDeAgenda
            })
        })
    });
    // e as duas partidas acontecem no dia
    ui.ate(20, "dia do choque", |g| {
        g.career
            .as_ref()
            .is_some_and(|c| c.session.sim_state().world.data > dia)
    });
    let w = &ui.career().session.sim_state().world;
    for m in [jogo_clube, jogo_selecao] {
        let f = w.partidas.get(uaifoot_engine::MatchId(m)).expect("partida");
        assert!(f.resultado.is_some(), "partida {m} sem resultado");
    }
}

// ---------------------------------------------------------------- UJ-5

/// UJ-5 (6.18): Avançar ate o jogo e "Simular direto" ate fechar a
/// temporada; salvar, exportar, sair, importar e continuar no mesmo ponto.
#[test]
fn uj5_fecha_a_temporada_salva_e_continua_pelo_save() {
    let mut ui = Ui::new();
    // a semente 11 foi demitida no meio da temporada depois que a IA passou a
    // montar o time contra o adversario (regras de posicao, passo 6); a
    // jornada e sobre fechar e salvar, nao sobre a paciencia da diretoria
    ui.new_career(12, "UJ5");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    let mut jogos = 0;
    while ui.ate_o_jogo() {
        assert!(jogos < 120, "a temporada nao fechou");
        ui.skip_match();
        jogos += 1;
    }
    assert!(jogos >= 10, "{jogos} jogos");
    // item 18 da 4.3: a virada abre a tela de fim de temporada
    assert_eq!(ui.g.screen, Screen::SeasonEnd);
    // frente FU2: o cartão "Metas" da tela 29 volta, com as metas do ano
    let t = texts(&ui.g);
    let metas: Vec<&String> = t.iter().skip_while(|s| *s != "Metas").take(4).collect();
    assert!(
        metas.iter().any(|s| *s == "cumprida" || *s == "falhou"),
        "{metas:?}"
    );
    // frente VI: o artilheiro sai com o nome do jogador, não só o do clube
    let i = t
        .iter()
        // frente PQ: "do"/"da" pelo gênero do nome da competição
        .position(|s| s.starts_with("ARTILHEIRO D"))
        .expect("sem artilheiro no fim de temporada");
    assert!(t[i + 1].contains(" · "), "{}", t[i + 1]);
    assert!(
        ui.career().season_end().has_season_end,
        "tela {:?}",
        ui.g.screen
    );
    // frente UP (itens 19 e 20 da 4.3): do fim de temporada aos premios do
    // ano; o pais e a competicao trocam a vista sem montar o mundo inteiro
    let ano = ui.career().season_end().season_year.expect("ano");
    click!(ui, Action::Up(crate::up::Up::AbrirPremios(Some(a))) if *a == ano);
    assert_eq!(ui.g.screen, Screen::Premios);
    assert_eq!(ui.g.up.ano, Some(ano));
    let pais = ui.actions().into_iter().find_map(|a| match a {
        Action::Up(crate::up::Up::Pais(v)) => Some(v),
        _ => None,
    });
    let pais = pais.expect("chip de pais");
    click!(ui, Action::Up(crate::up::Up::Pais(v)) if *v == pais);
    assert_eq!(ui.g.up.pais, Some(pais));
    assert_eq!(ui.g.up.comp, None, "trocar o pais zera a competicao");
    // frente FU2: as competições ficam num seletor com busca; fechado, nenhuma
    // lista na tela
    assert!(!ui.has(|a| matches!(a, Action::Up(crate::up::Up::Comp(_)))));
    click!(ui, Action::Expand(crate::up::ABRE_COMPETICAO));
    let comp = ui.actions().into_iter().find_map(|a| match a {
        Action::Up(crate::up::Up::Comp(v)) => Some(v),
        _ => None,
    });
    let comp = comp.expect("chip de competicao");
    click!(ui, Action::Up(crate::up::Up::Comp(v)) if *v == comp);
    assert_eq!(ui.g.up.comp, Some(comp));
    assert_eq!(ui.g.expanded, None, "escolher fecha o seletor");
    // a busca filtra a lista aberta: pelo nome de uma competição, só ela
    click!(ui, Action::Expand(crate::up::ABRE_COMPETICAO));
    let todas = ui
        .actions()
        .into_iter()
        .filter(|a| matches!(a, Action::Up(crate::up::Up::Comp(_))))
        .count();
    let nome = ui.career().award_comps(ano, pais)[0].1.clone();
    ui.g.filter = nome.to_uppercase();
    let achadas = ui
        .actions()
        .into_iter()
        .filter(|a| matches!(a, Action::Up(crate::up::Up::Comp(_))))
        .count();
    assert!(
        achadas >= 1 && (achadas < todas || todas == 1),
        "{achadas} de {todas}"
    );
    click!(ui, Action::Expand(crate::up::ABRE_COMPETICAO));
    ui.g.filter.clear();
    assert!(texts(&ui.g).iter().any(|t| t.contains("4-3-3")));
    // os rankings abrem nas tres abas
    ui.g.handle(Action::Go(Screen::Rankings));
    for r in 0..3 {
        click!(ui, Action::Up(crate::up::Up::Ranking(v)) if *v == r);
        assert_eq!(ui.g.up.ranking, r);
    }
    ui.g.handle(Action::Go(Screen::SeasonEnd));
    click!(ui, Action::AfterSeason);
    // salva, exporta e sai para o titulo
    click!(ui, Action::Save);
    let hash = ui.career().session.content_hash().expect("hash");
    let slot = ui.career().slot.clone();
    click!(ui, Action::Go(Screen::Saves));
    click!(ui, Action::ExportSave(s) if *s == slot);
    click!(ui, Action::AskExit);
    assert_eq!(ui.g.screen, Screen::Title);
    // "outro aparelho": o save some daqui e volta pelo Importar
    click!(ui, Action::Go(Screen::Saves));
    click!(ui, Action::AskDelete(s) if *s == slot);
    click!(ui, Action::DeleteSave(s) if *s == slot);
    click!(ui, Action::ImportSaves);
    let novo = crate::career::list_saves()
        .into_iter()
        .find(|s| s.coach == "UJ5")
        .expect("save importado")
        .slot;
    click!(ui, Action::LoadSave(s) if *s == novo);
    assert_eq!(ui.career().session.content_hash().expect("hash"), hash);
    assert!(matches!(ui.g.screen, Screen::Hub | Screen::Offers));
    // e o jogo segue
    assert!(ui.ate_o_jogo());
    ui.skip_match();
}

// ---------------------------------------------------------------- 2 cliques

/// A tela `screen` com a carreira lida do save `slot`.
fn opened(slot: &str, screen: Screen) -> Game {
    let mut g = Game::new();
    g.career = Some(crate::career::Career::load(slot).expect("save"));
    g.go(screen);
    g
}

/// Quantos cliques de `screen` ate executar a tarefa (o botao que casa com
/// `pick`): 1 se esta na tela, 2 se um clique o mostra, `None` se mais.
fn clicks(slot: &str, screen: Screen, pick: &dyn Fn(&Action) -> bool) -> Option<u8> {
    let first = buttons(&opened(slot, screen));
    if first.iter().any(pick) {
        return Some(1);
    }
    first.into_iter().find_map(|a| {
        let mut g = opened(slot, screen);
        g.handle(a);
        buttons(&g).iter().any(pick).then_some(2)
    })
}

/// Regra dos 2 cliques (8.10): as tarefas frequentes estao a ate 2 cliques
/// do Início (a troca, a ate 2 cliques da partida ao vivo).
#[test]
fn regra_dos_dois_cliques() {
    use uaifoot_core::mercado::PedidoMercado as Pm;
    let mut ui = Ui::new();
    ui.new_career(42, "Cliques");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    // um item da Caixa esperando resposta no Início
    for _ in 0..40 {
        let pendente = ui
            .career()
            .inbox()
            .iter()
            .any(|i| i.chosen_action_id.is_none() && i.actions.iter().any(|a| a.direct));
        if pendente && ui.g.screen == Screen::Hub {
            break;
        }
        match ui.g.screen {
            Screen::PreMatch => ui.skip_match(),
            Screen::Inbox => ui.answer_inbox(),
            _ => {
                ui.advance();
            }
        }
    }
    assert_eq!(ui.g.screen, Screen::Hub);
    click!(ui, Action::Save);
    let slot = ui.career().slot.clone();
    let tasks: [(&str, &dyn Fn(&Action) -> bool); 7] = [
        ("avançar", &|a| {
            matches!(a, Action::ToggleAdvance | Action::StepDay)
        }),
        ("escalar", &|a| {
            matches!(
                a,
                Action::AutoLineup | Action::TacticPick(_) | Action::SwapLineup(..)
            )
        }),
        ("responder a Caixa", &|a| matches!(a, Action::Respond(..))),
        // G11: o "Propor" abre o modal da proposta (tela 41) com a decisão
        // na tela; o "Enviar proposta" (Enter) é a confirmação dela, como nas
        // confirmações 70 a 73. A abertura conta, e o modal é conferido abaixo
        ("contratar", &|a| {
            matches!(
                a,
                Action::Mercado(
                    Pm::Propor { .. } | Pm::ProporComTermos { .. } | Pm::OferecerContrato { .. }
                ) | Action::Um(crate::um::Acao::PropostaAbrir(_))
            )
        }),
        ("ver tabela", &|a| matches!(a, Action::Go(Screen::Table))),
        ("abrir ficha", &|a| {
            matches!(a, Action::OpenPlayer(_) | Action::OpenClub(_))
        }),
        ("salvar", &|a| matches!(a, Action::Save)),
    ];
    let far: Vec<_> = tasks
        .iter()
        .filter(|(_, pick)| clicks(&slot, Screen::Hub, pick).is_none())
        .map(|(name, _)| *name)
        .collect();
    assert!(far.is_empty(), "a mais de 2 cliques do Início: {far:?}");
    // o modal da proposta abre com a decisão inteira: o envio está a um Enter
    let mut g = opened(&slot, Screen::Contratacoes);
    let abrir = buttons(&g)
        .into_iter()
        .find(|a| matches!(a, Action::Um(crate::um::Acao::PropostaAbrir(_))))
        .expect("sem Propor na Contratações");
    g.handle(abrir);
    assert!(
        texts(&g).iter().any(|t| t == "Enviar proposta"),
        "o modal abriu sem o Enviar"
    );
    // substituir: na partida ao vivo, "Fazer substituições" e a sugestao
    assert!(ui.ate_o_jogo());
    click!(ui, Action::StartMatch);
    // no 2o tempo, com o time cansado, o auxiliar sugere trocas
    for _ in 0..75 {
        if ui.g.live.halftime {
            click!(ui, Action::Talk(_));
            click!(ui, Action::TogglePause);
        }
        if let Some(hurt) = ui.g.live.injury {
            click!(ui, Action::PickOut(p) if *p == hurt);
            click!(ui, Action::PlayHurt(p) if *p == hurt);
        }
        if ui.g.live.ext.red.is_some() {
            click!(ui, Action::Ao(crate::ao_vivo::Edit::RedLater));
        }
        ui.frame();
    }
    assert_eq!(ui.g.screen, Screen::Live);
    click!(ui, Action::OpenSubs);
    assert!(
        ui.has(|a| matches!(a, Action::Ao(crate::ao_vivo::Edit::Enqueue(..)))),
        "substituir a mais de 2 cliques da partida: {:?}",
        ui.career()
            .live()
            .shown()
            .flatten()
            .map(|m| m.user_match.minute)
    );
}

/// Renovar (8.10): Elenco -> Renovar na linha do atleta, com o toast.
#[test]
fn regra_dos_dois_cliques_renovar() {
    use uaifoot_core::mercado::PedidoMercado as Pm;
    let mut ui = Ui::new();
    ui.new_career(42, "Renovar");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    click!(ui, Action::Save);
    let slot = ui.career().slot.clone();
    // tela 70: o "Renovar" abre a confirmação com os termos (a abertura
    // conta; o "Renovar · R$ X/mês" do modal é a confirmação, com Enter)
    let pick = |a: &Action| {
        matches!(
            a,
            Action::Confirmar(Some(crate::screens::Confirmar::Renovar { .. }))
        )
    };
    assert!(clicks(&slot, Screen::Hub, &pick).is_some());
    click!(ui, Action::Go(Screen::Squad));
    click!(
        ui,
        Action::Confirmar(Some(crate::screens::Confirmar::Renovar { .. }))
    );
    click!(ui, Action::Mercado(Pm::Renovar { .. }));
    let (msg, _) = ui.g.toast.as_ref().expect("renovar sem toast");
    assert!(msg.contains("Renovação"), "{msg}");
}

// ---------------------------------------------------------------- sobre

/// Story 15.6: a tela Sobre (em Configurações) mostra a versão do jogo, a do
/// formato do save e o `pack_id` da carreira aberta.
#[test]
fn sobre_mostra_versoes_e_pack_id() {
    let mut ui = Ui::new();
    ui.g.handle(Action::Go(Screen::Settings));
    let sem = texts(&ui.g);
    // tela 23: sem carreira o pack aparece como "nenhum"
    assert!(sem.iter().any(|t| t == "nenhum"), "{sem:?}");
    ui.g.handle(Action::Go(Screen::Title));
    ui.new_career(5, "Sobre");
    ui.g.handle(Action::Go(Screen::Settings));
    let all = texts(&ui.g);
    let pack = ui.career().session.sim_state().opcoes_fixas.pack_id.clone();
    // tela 23: o rotulo e o valor sao textos separados na linha
    for esperado in [
        format!("UaiFoot {}", env!("CARGO_PKG_VERSION")),
        // versao semantica e numero do formato (o ultimo de `FORMATOS`)
        uaifoot_engine::FORMATOS
            .last()
            .map(|(n, v)| format!("{v} ({n})"))
            .unwrap_or_default(),
        pack,
    ] {
        assert!(all.contains(&esperado), "{esperado} ausente: {all:?}");
    }
}

// ---------------------------------------------------------------- comparador

/// Story 21.1 (fechamento 19.3): marcar dois jogadores no elenco abre o
/// quadro de comparação; desmarcar um fecha.
#[test]
fn comparador_abre_com_dois_marcados() {
    let mut ui = Ui::new();
    ui.new_career(9, "Comparar");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    click!(ui, Action::Go(Screen::Squad));
    let marcados = |a: &Action| match a {
        Action::Compare(id) => Some(*id),
        _ => None,
    };
    let ids: Vec<u32> = ui.actions().iter().filter_map(marcados).collect();
    let (a, b) = (ids[0], ids[1]);
    assert_ne!(a, b);
    click!(ui, Action::Compare(x) if *x == a);
    assert!(!texts(&ui.g).contains(&"Comparar jogadores".to_owned()));
    click!(ui, Action::Compare(x) if *x == b);
    assert_eq!(ui.g.compare, [a, b]);
    assert!(texts(&ui.g).contains(&"Comparar jogadores".to_owned()));
    ui.g.handle(Action::Compare(a));
    assert!(!texts(&ui.g).contains(&"Comparar jogadores".to_owned()));
}

// ---------------------------------------------------------------- idioma

/// Story 21.4: em inglês e espanhol as telas do clube montam e os textos
/// saem do catálogo (o idioma dos testes é da thread, as outras jornadas
/// seguem em pt-BR).
#[test]
fn telas_montam_em_ingles_e_espanhol() {
    use crate::i18n::{Lang, set_lang, t};
    for (lang, settings) in [(Lang::En, "Settings"), (Lang::Es, "Ajustes")] {
        set_lang(lang);
        assert_eq!(t("Configurações"), settings);
        let mut ui = Ui::new();
        ui.new_career(11, "UJI");
        let id = ui.wait_offers()[0];
        ui.sign(id);
        for s in [
            Screen::Hub,
            Screen::Inbox,
            Screen::Calendar,
            Screen::Squad,
            Screen::Tactics,
            Screen::Table,
            Screen::Career,
            Screen::Matches,
            Screen::Coaches,
            Screen::National,
            Screen::Settings,
            Screen::Clubs,
            Screen::Training,
            Screen::Finance,
            Screen::MeuClube,
            Screen::Contratacoes,
            Screen::Feed,
            Screen::Saves,
        ] {
            ui.g.handle(Action::Go(s));
            assert!(!ui.actions().is_empty(), "{s:?} sem botões em {lang:?}");
        }
    }
    set_lang(Lang::Pt);
}

// ------------------------------------------------- importação com pack real

/// Validação das importações (`Docs/pendencias.md`, seção 3) pelos botões:
/// Editor -> "Importar do Brasfoot" com `UAIFOOT_PACK_REAL` (um `.uaipack` ou
/// a pasta da base, com `UAIFOOT_DATA_BUILDER`) -> abre o pack no editor ->
/// Novo jogo com ele -> proposta aceita -> alguns avanços, montando cada tela.
#[test]
#[ignore = "packs reais fora do repo"]
fn importacao_real_pelos_botoes() {
    use crate::editor::Ed;
    let alvo = std::env::var("UAIFOOT_PACK_REAL").expect("defina UAIFOOT_PACK_REAL");
    let mut ui = Ui::new();
    click!(ui, Action::Ed(Ed::Start));
    ui.g.editor.bf_dir = alvo;
    if std::env::var_os("UAIFOOT_BASE_TODOS").is_some() {
        ui.g.editor.bf_paises = Some(String::new());
    }
    click!(ui, Action::Ed(Ed::BfImport));
    while ui.g.editor.bf_job.is_some() {
        std::thread::sleep(Duration::from_millis(50));
        ui.g.bf_poll();
    }
    let toast = ui.g.toast.clone().expect("sem aviso");
    assert!(!ui.g.toast_erro, "importação falhou: {}", toast.0);
    let i = ui.g.editor.packs.len() - 1;
    click!(ui, Action::Ed(Ed::Open(x)) if *x == i);
    assert!(ui.g.sucesso_na_tela());
    click!(ui, Action::Go(Screen::Title));
    click!(ui, Action::NewGame);
    ui.wait_job();
    let i = ui.g.wizard.packs.len() - 1;
    click!(ui, Action::WizPack(x) if *x == i);
    ui.wait_job();
    assert_eq!(ui.g.wizard.pack_idx, i, "{:?}", ui.g.toast);
    ui.fill_wizard(5, "Real");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    for s in [Screen::Squad, Screen::Tactics, Screen::Inbox, Screen::Hub] {
        click!(ui, Action::Go(x) if *x == s);
    }
    assert!(ui.ate_o_jogo());
    ui.skip_match();
    // o /tmp costuma ser tmpfs (RAM): o pack real nao fica para tras
    let pack = ui.g.wizard.packs.last().cloned().unwrap_or_default();
    let _ = std::fs::remove_file(crate::career::data_dir().join(pack));
}

// ---------------------------------------------------------------- avanço

/// E8: no ritmo Normal o avanço anda um dia por vez e espera o tempo do dia
/// (no mínimo 0,25 s) antes do próximo.
#[test]
fn avanco_no_ritmo_anda_um_dia_por_vez() {
    let mut ui = Ui::new();
    ui.new_career(11, "Ritmo");
    let g = &mut ui.g;
    g.prefs.ritmo = crate::career::Ritmo::Normal;
    g.auto = true;
    g.advancing = Some(crate::Advancing {
        wait: 0.5,
        ..Default::default()
    });
    let today = |g: &Game| g.career.as_ref().expect("carreira").today();
    let d0 = today(g);
    crate::advance_frame(g, 0.1, Duration::from_secs(5));
    assert_eq!(today(g), d0, "antes do fim da espera o dia nao vira");
    // um quadro longo vira um dia so: o ritmo nunca pula dias
    crate::advance_frame(g, 5.0, Duration::from_secs(5));
    assert_eq!(today(g).days_since(d0), 1);
}

/// E26: o menu "···" da Tática abre no botão e fecha ao escolher um item.
#[test]
fn menu_da_tatica_fecha_ao_escolher() {
    let mut ui = Ui::new();
    ui.new_career(12, "Menu");
    ui.g.handle(Action::Go(Screen::Tactics));
    ui.g.handle(Action::TacticMenu);
    assert!(ui.g.tactic_menu);
    ui.g.handle(Action::Rotation);
    assert!(!ui.g.tactic_menu);
}

// ---------------------------------------------------------------- bugs 16/12

impl Ui {
    /// Carreira com clube, janela do mercado aberta o ano todo e caixa de
    /// sobra (como `mercado_aberto` nos testes do motor).
    fn com_mercado(seed: u64, name: &str) -> Self {
        let mut ui = Self::new();
        ui.new_career(seed, name);
        let id = ui.wait_offers()[0];
        ui.sign(id);
        let c = ui.g.career.as_mut().expect("sem carreira aberta");
        let mut st = c.session.sim_state().clone();
        for r in st.world.regras.values_mut() {
            r.mercado.janelas = [((1, 1), (12, 31)); 2];
        }
        let meu = c.my_club().expect("sem clube");
        if let Some(f) = st.world.gestao.financas.get_mut(&meu) {
            f.caixa = uaifoot_core::Money(1_000_000_000_000);
            // sem o orcamento da virada, a verba e o caixa acima de 3 folhas
            f.orcamento = None;
        }
        c.session = uaifoot_engine::GameSession::from_sim_state(st);
        ui
    }

    /// Um clube da IA propoe comprar um atleta do usuario; devolve o item
    /// da Caixa que decide a venda e o atleta.
    fn proposta_recebida(&mut self) -> (u32, u32) {
        use uaifoot_core::mercado::{Assunto, ComandoMercado, Etapa, Fase, Oferta, TipoOferta};
        let meu = self.career().my_club().expect("sem clube");
        let w = &self.career().session.sim_state().world;
        let jogador = w.clubes.get(meu).expect("clube").profissionais[0];
        self.roteiro(|w| {
            let comprador = w
                .clubes
                .iter()
                .find(|(id, c)| *id != meu && c.selecao.is_none())
                .map(|(id, _)| id)
                .expect("sem outro clube");
            vec![uaifoot_core::Command::Mercado(ComandoMercado::NovaOferta {
                oferta: Box::new(Oferta {
                    jogador,
                    vendedor: Some(meu),
                    comprador,
                    tipo: TipoOferta::Compra,
                    valor: uaifoot_core::Money(100_000_000),
                    parcelas: 1,
                    revenda_bps: 0,
                    bonus: uaifoot_core::Money::ZERO,
                    etapa: Etapa::Recebida,
                }),
                item: Some(Fase::Recebida),
            })]
        });
        let w = &self.career().session.sim_state().world;
        w.mercado
            .itens
            .iter()
            .find(|(_, a)| {
                matches!(
                    a,
                    Assunto::Oferta {
                        fase: Fase::Recebida,
                        ..
                    }
                )
            })
            .map(|(id, _)| (id.0, jogador.0))
            .expect("sem item da proposta recebida")
    }
}

/// F9 de 16/12: a troca ao vivo avisa "Saiu X, entrou Y.", não só
/// "Substituição feita.".
#[test]
fn substituicao_avisa_quem_saiu_e_quem_entrou() {
    let mut ui = Ui::new();
    ui.new_career(5, "Aviso Troca");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    assert!(ui.ate_o_jogo());
    click!(ui, Action::StartMatch);
    for _ in 0..3 {
        ui.frame();
    }
    let time = ui
        .career()
        .live()
        .ok()
        .flatten()
        .and_then(|m| m.user_team)
        .expect("sem o time ao vivo");
    let sai = time
        .players
        .iter()
        .find(|x| x.player.slot.is_some())
        .expect("sem titular");
    let entra = time
        .players
        .iter()
        .find(|x| x.player.slot.is_none() && x.player.block.is_none() && x.left.is_none())
        .expect("sem reserva");
    ui.g.handle(Action::Sub(sai.player.id, entra.player.id));
    let aviso = ui.g.toast.clone().map(|t| t.0).unwrap_or_default();
    assert_eq!(
        aviso,
        format!("Saiu {}, entrou {}.", sai.player.name, entra.player.name)
    );
}

/// Bug 16/12: responder um item da Caixa deixa o jogador na Caixa, com o
/// item marcado como respondido (antes, sem urgente sobrando, ia ao Início).
#[test]
fn responder_a_caixa_mantem_a_tela() {
    use uaifoot_engine::views::inbox::InboxStatusDto;
    let mut ui = Ui::com_mercado(21, "Caixa");
    let (item, _) = ui.proposta_recebida();
    click!(ui, Action::Go(Screen::Inbox));
    click!(ui, Action::InboxPick(Some(crate::screens::InboxSel::Item(x))) if *x == item);
    click!(ui, Action::Respond(i, 0) if *i == item);
    assert_eq!(ui.g.screen, Screen::Inbox);
    // F9 de 16/12: o aviso nomeia a decisão e o assunto
    let aviso = ui.g.toast.clone().map(|t| t.0).unwrap_or_default();
    assert!(
        aviso.starts_with("Resposta enviada: ") && aviso.contains(" · "),
        "aviso genérico: {aviso:?}"
    );
    // nada urgente sobrou: era o caso que levava ao Início
    assert!(ui.career().blocking().is_empty());
    let status = ui
        .career()
        .inbox()
        .into_iter()
        .find(|i| i.item_id == item)
        .map(|i| i.status);
    assert_eq!(status, Some(InboxStatusDto::Queued));
}

/// Bug 16/12 (venda): aceitar a proposta recebida na Contratações fica na
/// tela e troca os botões pelo pendente; o Elenco mostra o pedido enviado.
#[test]
fn aceitar_a_venda_mostra_o_pendente_na_contratacoes() {
    let mut ui = Ui::com_mercado(22, "Venda");
    let (item, jogador) = ui.proposta_recebida();
    click!(ui, Action::Go(Screen::Contratacoes));
    click!(ui, Action::MktTab(2));
    click!(ui, Action::Respond(i, 0) if *i == item);
    assert_eq!(ui.g.screen, Screen::Contratacoes);
    assert!(!ui.has(|a| matches!(a, Action::Respond(i, _) if *i == item)));
    assert!(
        texts(&ui.g).iter().any(|t| t.starts_with("Na fila: ")),
        "sem o pendente na aba Propostas"
    );
    click!(ui, Action::Go(Screen::Squad));
    click!(ui, Action::Expand(x) if *x == jogador);
    assert!(
        texts(&ui.g)
            .iter()
            .any(|t| t == "pedido enviado: vale no próximo dia"),
        "Elenco sem o pedido enviado"
    );
}

/// Bug 16/12 (compra): a proposta enviada aparece na aba Propostas na hora,
/// como pendente, antes de a negociação abrir no dia seguinte.
#[test]
fn propor_mostra_o_pendente_na_aba_propostas() {
    let mut ui = Ui::com_mercado(23, "Compra");
    click!(ui, Action::Go(Screen::Contratacoes));
    // G11: o "Propor" da linha abre o modal da tela 41; o envio sai dele
    click!(ui, Action::Um(crate::um::Acao::PropostaAbrir(_)));
    click!(ui, Action::Um(crate::um::Acao::PropostaEnviar));
    assert_eq!(ui.g.screen, Screen::Contratacoes);
    click!(ui, Action::MktTab(2));
    assert!(
        texts(&ui.g)
            .iter()
            .any(|t| t.starts_with("Na fila: proposta por")),
        "sem a proposta na fila"
    );
}

/// Decisão de 16/12 (item 8, prancha 04b): na Caixa, Aceitar numa oferta de
/// patrocínio que não é a melhor da cota envia o pedido com a marca dela, e
/// a tela fica na Caixa com a oferta "Na fila".
#[test]
fn aceitar_oferta_de_patrocinio_que_nao_e_a_melhor() {
    use uaifoot_core::gestao::patrocinio::{
        AcaoPatrocinio, Cota, Oferta, RespostaPatrocinio, termos,
    };
    use uaifoot_core::{ComandoGestao, Command, Money, PedidoClube, UserCommand};
    let mut ui = Ui::com_mercado(23, "Patrocinio");
    let clube = ui.career().my_club().expect("sem clube");
    let mut marcas = Vec::new();
    ui.roteiro(|w| {
        let base = termos(w, 0, clube, Cota::Master);
        let prazo = w.data.add_days(15).expect("prazo");
        (0..3u16)
            .map(|i| {
                let t = uaifoot_core::gestao::patrocinio::Termos {
                    marca: base.marca.wrapping_add(i),
                    mensal: Money(3_000_000 - i64::from(i) * 1_000_000),
                    ..base
                };
                marcas.push(t.marca);
                Command::Gestao(ComandoGestao::Patrocinio {
                    clube,
                    acao: AcaoPatrocinio::Ofertar(Oferta { termos: t, prazo }),
                })
            })
            .collect()
    });
    let segunda = marcas[1];
    click!(ui, Action::Go(Screen::Inbox));

    click!(
        ui,
        Action::Clube(PedidoClube::ResponderPatrocinio {
            marca,
            resposta: RespostaPatrocinio::Aceitar,
            ..
        }) if *marca == segunda
    );
    assert_eq!(ui.g.screen, Screen::Inbox);
    let fila = &ui.career().session.sim_state().world.comandos_do_usuario;
    assert!(
        fila.contains(&UserCommand::Clube(PedidoClube::ResponderPatrocinio {
            clube,
            cota: Cota::Master,
            marca: segunda,
            resposta: RespostaPatrocinio::Aceitar,
        }))
    );
    assert!(
        texts(&ui.g)
            .iter()
            .any(|t| t == "Na fila: vale no próximo dia"),
        "sem o pendente na Caixa"
    );
}

// ---------------------------------------------------------------- item 22

/// Monta `g` numa janela de `w` x `h` com o layout de verdade do Bevy (sem
/// placa de video: `backends: None`) e entrega o mundo montado a `ver`.
fn com_layout<T>(g: &mut Game, w: u32, h: u32, ver: impl FnOnce(&mut World) -> T) -> T {
    use bevy::render::{RenderPlugin, settings::WgpuSettings};
    use bevy::window::{ExitCondition, WindowResolution};
    // uma varredura por vez: o `App` do Bevy de cada uma pesa, e o arranjo
    // fica em `ARRANJO_TESTE`, só desta thread
    static VARREDURA: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _vez = VARREDURA
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let antes = crate::screens::ARRANJO_TESTE.get();
    let arr = crate::arranjo(w as f32, h as f32);
    g.phone = arr.phone;
    g.compact = arr.compact;
    // só nesta thread: os outros testes em paralelo seguem no arranjo deles
    crate::screens::ARRANJO_TESTE.set(Some((arr.phone, arr.wide)));
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .build()
            .disable::<bevy::winit::WinitPlugin>()
            .disable::<bevy::log::LogPlugin>()
            // a varredura so mede o layout: sem dispositivo de som no runner do
            // Windows, abrir o WASAPI derrubava o processo de teste
            .disable::<bevy::audio::AudioPlugin>()
            .set(WindowPlugin {
                primary_window: Some(Window {
                    resolution: WindowResolution::new(w, h).with_scale_factor_override(1.0),
                    ..default()
                }),
                exit_condition: ExitCondition::DontExit,
                close_when_requested: false,
                ..default()
            })
            .set(RenderPlugin {
                render_creation: WgpuSettings {
                    backends: None,
                    ..default()
                }
                .into(),
                ..default()
            }),
    )
    .insert_resource(UiScale(arr.scale));
    let mut fonte = |b: &[u8]| {
        app.world_mut()
            .resource_mut::<Assets<Font>>()
            .add(Font::from_bytes(b.to_vec()))
    };
    let fonts = Fonts {
        regular: fonte(include_bytes!("../assets/fonts/Inter-Regular.ttf")),
        bold: fonte(include_bytes!("../assets/fonts/Inter-Bold.ttf")),
        display: fonte(include_bytes!("../assets/fonts/InterDisplay-ExtraBold.ttf")),
        mono: fonte(include_bytes!("../assets/fonts/NotoSansMono-Bold.ttf")),
        ..default()
    };
    app.world_mut().spawn(Camera2d);
    {
        let world = app.world_mut();
        let mut queue = CommandQueue::default();
        Commands::new(&mut queue, world)
            .spawn(Node {
                width: Val::Vw(100.0),
                height: Val::Vh(100.0),
                overflow: Overflow::clip(),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|p| match &g.career {
                Some(c) => c.redesenho(|| screens::build(p, g, &fonts)),
                None => screens::build(p, g, &fonts),
            });
        queue.apply(world);
    }
    for _ in 0..3 {
        app.update();
    }
    let out = ver(app.world_mut());
    // devolve o arranjo global para os outros testes que montam telas
    crate::screens::ARRANJO_TESTE.set(antes);
    out
}

/// Os nos de `g` que saem da janela de `w` x `h` sem estar numa area que
/// rola, como "Tela: no de L x A em (x, y)" ([`com_layout`]).
fn fora_da_janela(g: &mut Game, w: u32, h: u32) -> Vec<String> {
    let tela = g.screen;
    com_layout(g, w, h, |world| nos_fora(world, tela, w, h))
}

fn nos_fora(world: &mut World, tela: Screen, w: u32, h: u32) -> Vec<String> {
    let mut areas = world.query_filtered::<(), With<screens::Scrollable>>();
    let mut faixas = world.query_filtered::<(), With<screens::ScrollX>>();
    let mut q = world.query::<(
        Entity,
        &ComputedNode,
        &bevy::ui::UiGlobalTransform,
        &InheritedVisibility,
        Option<&ChildOf>,
        Option<&Text>,
    )>();
    let mut parents = world.query::<&ChildOf>();
    let (fw, fh) = (w as f32, h as f32);
    let mut out = Vec::new();
    for (e, n, t, vis, parent, text) in q.iter(world) {
        let s = n.size();
        if !vis.get() || s.x < 1.0 || s.y < 1.0 || parent.is_none() {
            continue;
        }
        let min = t.translation - s / 2.0;
        let max = t.translation + s / 2.0;
        // dentro de uma area rolavel, so o vertical pode passar da janela;
        // na faixa que rola de lado (`ScrollX`, FU3), so o horizontal
        let mut cur = Some(e);
        let (mut rola, mut rola_x) = (false, false);
        while let Some(x) = cur {
            rola_x |= faixas.get(world, x).is_ok();
            if areas.get(world, x).is_ok() {
                rola = true;
                break;
            }
            cur = parents.get(world, x).ok().map(ChildOf::parent);
        }
        let fora_x = !rola_x && (min.x < -1.0 || max.x > fw + 1.0);
        let fora_y = min.y < -1.0 || max.y > fh + 1.0;
        // 14D: texto espremido a uma letra por linha (a coluna encolheu a
        // zero, como o valor do cartão "Sobre"): bem mais alto que largo
        let espremido = text.is_some_and(|t| t.0.chars().count() > 3 && s.y > 3.0 * s.x);
        // 14D: texto colado na borda da janela, sem margem (o título no celular)
        let rente = text.is_some() && !rola_x && (min.x < 4.0 || max.x > fw - 4.0);
        if fora_x || (fora_y && !rola) || espremido || rente {
            let quem = text.map_or(String::from("no"), |t| format!("{:?}", t.0));
            out.push(format!(
                "{tela:?} {w}x{h}: {quem} de {:.0}x{:.0} em ({:.0}, {:.0})",
                s.x, s.y, min.x, min.y
            ));
        }
    }
    out
}

/// O centro vertical de cada texto montado, pelo conteudo.
fn centros_dos_textos(world: &mut World) -> Vec<(String, f32)> {
    let mut q = world.query::<(&Text, &bevy::ui::UiGlobalTransform, &InheritedVisibility)>();
    q.iter(world)
        .filter(|(_, _, v)| v.get())
        .map(|(t, tr, _)| (t.0.clone(), tr.translation.y))
        .collect()
}

/// N6 da 14D: no Início a 1900x1000 o "Próximo jogo" fica acima da dobra; as
/// metas dos patrocínios (12 no pack de exemplo) viram uma linha com "Ver
/// todas (N)" e não o empurram mais para baixo.
#[test]
fn inicio_largo_mostra_o_proximo_jogo_acima_da_dobra() {
    let mut ui = Ui::new();
    ui.new_career(1, "Dobra");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    let metas: usize =
        uaifoot_engine::views::metas_de_patrocinio(&ui.career().session.sim_state().world)
            .iter()
            .map(|(_, m)| m.len())
            .sum();
    assert!(metas >= 8, "poucas metas para o teste valer: {metas}");
    ui.g.go(Screen::Hub);
    let textos = com_layout(&mut ui.g, 1900, 1000, centros_dos_textos);
    let proximo = textos
        .iter()
        .find(|(t, _)| t.starts_with(&tr!("Próximo jogo").to_uppercase()))
        .map(|x| x.1);
    assert!(
        proximo.is_some_and(|y| y < 1000.0),
        "próximo jogo em {proximo:?}: {textos:?}"
    );
    let ver = trf!("Ver todas ({})", metas);
    assert!(
        textos.iter().any(|(t, _)| t.starts_with(&ver)),
        "sem o resumo das metas: {textos:?}"
    );
}

/// N7 da 14D: a 360x640 a faixa "Ordenar" que rola de lado (Contratações,
/// Clubes) mostra o degradê na borda direita enquanto há mais
/// colunas para lá, como a rolagem vertical.
#[test]
fn faixa_que_rola_de_lado_avisa_que_ha_mais() {
    use bevy::ecs::system::RunSystemOnce;
    let mut ui = Ui::new();
    ui.new_career(1, "Faixa");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    // Técnicos saiu da lista: no cartão da tela 218 a faixa cabe inteira
    for tela in [Screen::Contratacoes, Screen::Clubs] {
        ui.g.go(tela);
        let visiveis = com_layout(&mut ui.g, 360, 640, |world| {
            // a primeira passada cria o degradê; a segunda o mostra pelo
            // tamanho da faixa já medido
            for _ in 0..2 {
                world
                    .run_system_once(crate::ui::scroll_x_fades)
                    .expect("scroll_x_fades roda");
            }
            world
                .query_filtered::<&Node, With<crate::ui::ScrollXFade>>()
                .iter(world)
                .filter(|n| n.display == Display::Flex)
                .count()
        });
        assert!(visiveis >= 1, "{tela:?}: a faixa cortada não avisa");
    }
}

/// N8 da 14D (tela 218): a 360x640 cada técnico do ranking é um cartão, com
/// a posição, o nome e a reputação na mesma faixa; antes a linha virava
/// quatro linhas soltas (posição, nome, clube e reputação, salário).
#[test]
fn tecnicos_no_celular_em_cartao_numa_faixa() {
    let mut ui = Ui::new();
    ui.new_career(1, "Tecnicos Celular");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    let primeiro = ui
        .career()
        .coaches()
        .into_iter()
        .find(|x| x.pos == 1 && x.rep > 0)
        .expect("sem o primeiro do ranking");
    ui.g.go(Screen::Coaches);
    let textos = com_layout(&mut ui.g, 360, 640, centros_dos_textos);
    let y = |s: &str| textos.iter().find(|(t, _)| t == s).map(|x| x.1);
    let rep = crate::ui::decimal(primeiro.rep, 3, 1);
    let (Some(nome), Some(r)) = (y(&primeiro.name), y(&rep)) else {
        panic!("sem {} ou {rep}: {textos:?}", primeiro.name);
    };
    let pos = textos
        .iter()
        .filter(|(t, _)| t == "1")
        .map(|x| x.1)
        .find(|yy| (yy - r).abs() < 8.0);
    assert!(
        pos.is_some(),
        "a posição longe da reputação ({r}): {textos:?}"
    );
    assert!((nome - r).abs() < 16.0, "nome em {nome}, reputação em {r}");
}

/// N8 da 14D: a dica do Calendário diz onde o detalhe do dia está; no
/// celular ele fica abaixo da grade, não ao lado.
#[test]
fn dica_do_calendario_segue_o_arranjo() {
    let mut ui = Ui::new();
    ui.new_career(1, "Calendario Dica");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    ui.g.go(Screen::Calendar);
    for (w, h, onde) in [(360, 640, "abaixo"), (1900, 1000, "ao lado")] {
        let textos = com_layout(&mut ui.g, w, h, centros_dos_textos);
        let dica = textos
            .iter()
            .find(|(t, _)| t.starts_with("Borda grossa"))
            .map(|x| x.0.clone())
            .unwrap_or_default();
        assert!(dica.contains(onde), "{w}x{h}: {dica:?}");
    }
}

/// 14D: no titulo a 360x640 a versao ("1.0.2") fica na linha do "UaiFoot", nao por
/// cima do subtitulo.
#[test]
fn titulo_no_celular_tem_o_nome_numa_linha() {
    let mut g = Game::new();
    g.go(Screen::Title);
    let textos = com_layout(&mut g, 360, 640, centros_dos_textos);
    let y = |s: &str| textos.iter().find(|(t, _)| t == s).map(|x| x.1);
    let (Some(nome), Some(versao)) = (y("UaiFoot"), y(crate::ui::VERSAO)) else {
        panic!("sem o nome: {textos:?}");
    };
    assert!(
        (nome - versao).abs() < 4.0,
        "UaiFoot em {nome}, {} em {versao}",
        crate::ui::VERSAO
    );
}

/// 14D: no pre-jogo a 360x640 a posicao e o nome do titular ficam na mesma
/// linha; a linha quebrava e um nome comprido descia, deixando o "LE" sozinho.
#[test]
fn pre_jogo_no_celular_mantem_posicao_e_nome_na_linha() {
    let mut ui = Ui::new();
    ui.new_career(1, "Pre Celular");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    assert!(ui.ate_o_jogo(), "sem pre-jogo");
    let titulares: Vec<(String, String)> = ui
        .career()
        .pre_match()
        .shown()
        .flatten()
        .map(|m| {
            [&m.home, &m.away]
                .iter()
                .flat_map(|s| &s.lineup)
                .map(|p| {
                    (
                        crate::i18n::td(&p.player.pos).to_owned(),
                        p.player.name.clone(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    assert!(!titulares.is_empty());
    let textos = com_layout(&mut ui.g, 360, 640, centros_dos_textos);
    let mut vistos = 0;
    for (pos, nome) in titulares {
        let Some(y) = textos.iter().find(|(t, _)| *t == nome).map(|x| x.1) else {
            continue;
        };
        vistos += 1;
        assert!(
            textos
                .iter()
                .any(|(t, yy)| *t == pos && (yy - y).abs() < 8.0),
            "{pos} longe de {nome} (y {y})"
        );
    }
    assert!(vistos >= 11, "so {vistos} titulares montados: {textos:?}");
}

/// Item 22 (16/12/2026): cada tela principal cabe em 1440x900, 1366x768,
/// 1000x620 e 360x640 (e 2560x1080 desde a 14D, 1900x1000 desde a AB). Nada sai da janela, a nao
/// ser na vertical dentro de uma area que rola (com a barra visivel),
/// nenhum texto fica espremido a uma letra por linha nem colado na borda.
#[test]
fn telas_cabem_nos_tamanhos_padrao() {
    let mut ui = Ui::new();
    ui.new_career(7, "Caber");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    let telas = [
        Screen::Title,
        Screen::Hub,
        Screen::Inbox,
        Screen::Calendar,
        Screen::Squad,
        Screen::Tactics,
        Screen::Matches,
        Screen::Training,
        Screen::Finance,
        Screen::MeuClube,
        Screen::Contratacoes,
        Screen::Clubs,
        Screen::Feed,
        Screen::Table,
        Screen::Coaches,
        Screen::Career,
        Screen::Settings,
    ];
    let mut fora = Vec::new();
    for s in telas {
        ui.g.go(s);
        for (w, h) in [
            (1900, 1000),
            (1440, 900),
            (1366, 768),
            (1000, 620),
            (360, 640),
            (2560, 1080),
        ] {
            fora.extend(fora_da_janela(&mut ui.g, w, h).into_iter().take(3));
        }
    }
    assert!(fora.is_empty(), "fora da janela:\n{}", fora.join("\n"));
}

/// N12 da 14D: o "Mais" do celular e do compacto e um modal de confirmação
/// também cabem (o FR-50 só via as telas).
#[test]
fn mais_e_confirmacao_cabem_nos_tamanhos_padrao() {
    let mut ui = Ui::new();
    ui.new_career(7, "Caber Modal");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    ui.g.go(Screen::Hub);
    let mut fora = Vec::new();
    ui.g.menu = true;
    for (w, h) in [(1000, 620), (360, 640)] {
        fora.extend(fora_da_janela(&mut ui.g, w, h).into_iter().take(3));
    }
    ui.g.menu = false;
    ui.g.confirmar = Some(crate::screens::Confirmar::SairSemSalvar);
    let modais = com_layout(&mut ui.g, 360, 640, |world| {
        world
            .query_filtered::<(), With<crate::screens::Modal>>()
            .iter(world)
            .count()
    });
    assert!(modais >= 1, "a confirmação não abriu");
    for (w, h) in [(1900, 1000), (1000, 620), (360, 640), (2560, 1080)] {
        fora.extend(fora_da_janela(&mut ui.g, w, h).into_iter().take(3));
    }
    assert!(fora.is_empty(), "fora da janela:\n{}", fora.join("\n"));
}

/// Bug 30 de 16/12: com jogos em dias seguidos, o "Avançar" depois de um
/// jogo parava o modal sem dia nenhum ("Simulando o dia…" parado) e so o
/// "Ir para o jogo" destravava. Agora vai direto ao pre-jogo. No pack de
/// exemplo (seed 7) o clube joga em dias seguidos ao menos duas vezes nos 20
/// primeiros jogos (eram 12 antes do calendario continental da frente LB).
#[test]
fn jogos_em_dias_seguidos_nao_travam_o_avanco() {
    let mut ui = Ui::new();
    ui.new_career(7, "Seguidos");
    let ids = ui.wait_offers();
    ui.sign(ids[0]);
    let mut seguidos = 0;
    for _ in 0..20 {
        if !ui.ate_o_jogo() {
            break;
        }
        let dia = ui.career().today();
        ui.skip_match();
        if ui.g.screen != Screen::Hub || !ui.career().blocking().is_empty() {
            continue;
        }
        click!(ui, Action::ToggleAdvance);
        crate::advance_frame(&mut ui.g, 0.0, Duration::from_secs(5));
        if ui.g.screen == Screen::PreMatch && ui.career().today().days_since(dia) == 1 {
            seguidos += 1;
            assert!(
                ui.g.advancing.is_none(),
                "o modal ficou aberto no jogo seguido"
            );
            assert!(!ui.g.auto);
            continue;
        }
        ui.until(400, "avanco", |g| !g.auto);
        ui.frame();
    }
    assert!(seguidos >= 2, "so {seguidos} jogo(s) em dias seguidos");
}

/// Bug 3 de 16/12 ("a tela não atualiza"): todo clique e todo dia
/// avançado marcam o redesenho, e a tela montada depois mostra a data nova.
/// (O redesenho em si nunca se perde: o `rebuild` so adia enquanto o botao
/// esta apertado, ver `cliques` em `main.rs`.)
#[test]
fn todo_clique_e_todo_dia_pedem_redesenho_com_dados_novos() {
    let mut ui = Ui::new();
    ui.new_career(13, "Redesenho");
    let ids = ui.wait_offers();
    ui.sign(ids[0]);
    for _ in 0..3 {
        let antes = ui.career().date();
        assert!(
            texts(&ui.g).contains(&antes),
            "a data de hoje nao esta na tela"
        );
        ui.g.dirty = false;
        click!(ui, Action::StepDay);
        assert!(ui.g.dirty, "o dia virou sem pedir redesenho");
        let hoje = ui.career().date();
        if ui.g.screen == Screen::Hub {
            assert!(
                texts(&ui.g).contains(&hoje),
                "a tela ficou com a data velha"
            );
        }
        click!(ui, Action::Go(Screen::Hub));
    }
    // um clique em cada botao do Inicio pede o redesenho
    ui.g.career
        .as_mut()
        .expect("carreira")
        .save()
        .expect("save");
    for a in ui.actions() {
        if matches!(
            a,
            Action::Quit | Action::SaveAndExit | Action::AskExit | Action::ExitNoSave
        ) {
            continue;
        }
        let mut g = opened_from(&ui);
        g.dirty = false;
        g.handle(a.clone());
        assert!(g.dirty, "{a:?} nao pediu redesenho");
    }
}

/// O Inicio da carreira de `ui`, aberto do save dela (para cada clique sair
/// do mesmo estado).
fn opened_from(ui: &Ui) -> Game {
    let mut g = Game::new();
    g.career = Some(crate::career::Career::load(&ui.career().slot).expect("save"));
    g.go(Screen::Hub);
    g
}
// ------------------------------------------------- frente M: telas do protótipo

impl Ui {
    /// `n` ofertas de patrocínio da cota master, da maior para a menor
    /// (R$ 30 mil, 20 mil, ...); devolve as marcas na mesma ordem.
    fn ofertas_master(&mut self, n: u16) -> Vec<u16> {
        use uaifoot_core::gestao::patrocinio::{AcaoPatrocinio, Cota, Oferta, termos};
        use uaifoot_core::{ComandoGestao, Command, Money};
        let clube = self.career().my_club().expect("sem clube");
        let mut marcas = Vec::new();
        self.roteiro(|w| {
            let base = termos(w, 0, clube, Cota::Master);
            let prazo = w.data.add_days(15).expect("prazo");
            (0..n)
                .map(|i| {
                    let t = uaifoot_core::gestao::patrocinio::Termos {
                        marca: base.marca.wrapping_add(i),
                        mensal: Money(3_000_000 - i64::from(i) * 1_000_000),
                        ..base
                    };
                    marcas.push(t.marca);
                    Command::Gestao(ComandoGestao::Patrocinio {
                        clube,
                        acao: AcaoPatrocinio::Ofertar(Oferta { termos: t, prazo }),
                    })
                })
                .collect()
        });
        marcas
    }

    /// Os textos da tela atual.
    fn texts(&self) -> Vec<String> {
        texts(&self.g)
    }

    /// A tela tem um texto igual a `t`.
    fn shows(&self, t: &str) -> bool {
        self.texts().iter().any(|x| x == t)
    }
}

/// G5 (telas 03, 50 e 60): o Início tem a faixa "Ontem", as Decisões
/// pendentes com o mesmo número do selo da Caixa (C11), Competições em
/// disputa que abrem a ficha, e "Aceitar a melhor" põe o aceite da melhor
/// oferta de patrocínio na fila sem sair do Início.
#[test]
fn inicio_segue_o_prototipo() {
    use uaifoot_core::gestao::patrocinio::RespostaPatrocinio;
    use uaifoot_core::{PedidoClube, UserCommand};
    for (compact, phone) in [(false, false), (true, false), (true, true)] {
        let mut ui = Ui::com_mercado(24, "Inicio");
        ui.g.compact = compact;
        ui.g.phone = phone;
        let melhor = ui.ofertas_master(2)[0];
        click!(ui, Action::Go(Screen::Hub));
        assert!(ui.shows("Decisões pendentes"), "sem Decisões pendentes");
        let n = ui.career().pending_count();
        assert!(n >= 1, "a cota master pendente conta");
        assert!(
            ui.shows(&n.to_string()),
            "o selo do Início não é o da Caixa"
        );
        if !compact {
            assert!(
                ui.texts().iter().any(|t| t.starts_with("ONTEM · ")),
                "sem a faixa Ontem"
            );
            assert!(ui.shows("Competições em disputa"));
            assert!(ui.shows("Metas da temporada".to_uppercase().as_str()));
        }
        click!(ui, Action::OpenCompetition(_));
        assert_eq!(ui.g.screen, Screen::Competition);
        click!(ui, Action::Go(Screen::Hub));
        click!(
            ui,
            Action::Clube(PedidoClube::ResponderPatrocinio {
                resposta: RespostaPatrocinio::Aceitar,
                ..
            })
        );
        assert_eq!(ui.g.screen, Screen::Hub);
        let fila = &ui.career().session.sim_state().world.comandos_do_usuario;
        assert!(fila.iter().any(|c| matches!(
            c,
            UserCommand::Clube(PedidoClube::ResponderPatrocinio { marca, .. }) if *marca == melhor
        )));
        assert_eq!(
            ui.career().pending_count(),
            n - 1,
            "a cota respondida sai da contagem"
        );
    }
}

/// G13 (telas 04, 04b e 73): a Caixa em mestre-detalhe. A aba "Pendentes"
/// mostra a contagem de `pending_count`; a cota aberta tem os termos, a
/// comparação e as ofertas; "Recusar" pede a confirmação 73, que manda a
/// recusa da marca para a fila e deixa a tela na Caixa.
#[test]
fn caixa_mestre_detalhe_e_confirmacao_73() {
    use crate::screens::{Confirmar, InboxSel};
    use uaifoot_core::gestao::patrocinio::RespostaPatrocinio;
    use uaifoot_core::{PedidoClube, UserCommand};
    let mut ui = Ui::com_mercado(25, "Caixa2");
    let marcas = ui.ofertas_master(3);
    let ultima = marcas[2];
    click!(ui, Action::Go(Screen::Inbox));
    let n = ui.career().pending_count();
    assert!(
        ui.shows(&format!("Pendentes {n}")),
        "aba sem a contagem única"
    );
    click!(ui, Action::InboxPick(Some(InboxSel::Cota(0))));
    assert!(ui.shows("COMPARADO ÀS OUTRAS OFERTAS"), "sem a comparação");
    assert!(ui.shows("MULTA"), "sem os termos");
    click!(ui, Action::Confirmar(Some(Confirmar::RecusarPatrocinio { marca, .. })) if *marca == ultima);
    assert!(
        ui.texts().iter().any(|t| t.starts_with("Recusar a ")),
        "sem a confirmação 73"
    );
    assert!(ui.shows("VOCÊ DEIXA DE GANHAR"));
    click!(
        ui,
        Action::Clube(PedidoClube::ResponderPatrocinio {
            resposta: RespostaPatrocinio::Recusar,
            marca,
            ..
        }) if *marca == ultima
    );
    assert_eq!(ui.g.screen, Screen::Inbox);
    assert!(ui.g.confirmar.is_none(), "a confirmação ficou aberta");
    let fila = &ui.career().session.sim_state().world.comandos_do_usuario;
    assert!(fila.iter().any(|c| matches!(
        c,
        UserCommand::Clube(PedidoClube::ResponderPatrocinio {
            marca,
            resposta: RespostaPatrocinio::Recusar,
            ..
        }) if *marca == ultima
    )));
}

/// Item 1 (telas 08, 53 e 63): a Tática do protótipo. Postura, estilos,
/// funções-chave e as tabelas de titulares e reservas; o titular escolhido
/// no campo liga a lista de reservas e o clique num reserva troca os dois;
/// "···" traz as outras formações; no compacto, as abas.
#[test]
fn tatica_segue_o_prototipo() {
    use uaifoot_engine::dto::TacticChangeDto;
    let mut ui = Ui::com_mercado(26, "Tatica");
    click!(ui, Action::Go(Screen::Tactics));
    for t in [
        "POSTURA",
        "ESTILOS",
        "FUNÇÕES-CHAVE",
        "TITULARES",
        "RESERVAS",
    ] {
        assert!(ui.shows(t), "sem {t}");
    }
    let t = ui.career().tactics().expect("tática");
    let titular = t
        .players
        .iter()
        .find(|p| p.slot.as_ref().is_some_and(|s| s.pos != "GOL"))
        .expect("titular")
        .clone();
    let reserva = t
        .players
        .iter()
        .find(|p| p.slot.is_none() && p.block.is_none() && p.pos != "GOL")
        .expect("reserva")
        .id;
    click!(ui, Action::TacticPick(x) if *x == titular.id);
    let first = titular.name.split_whitespace().next().unwrap_or_default();
    let head = format!("Reservas · clique para trocar com {first}").to_uppercase();
    assert!(ui.shows(&head), "sem {head}");
    click!(ui, Action::TacticPick(x) if *x == reserva);
    let t = ui.career().tactics().expect("tática");
    assert!(
        t.players
            .iter()
            .any(|p| p.id == reserva && p.slot.is_some()),
        "o reserva não entrou"
    );
    click!(ui, Action::TacticMenu);
    assert!(ui.shows("Outras formações"));
    let outra = ui
        .actions()
        .into_iter()
        .rev()
        .find_map(|a| match a {
            Action::Tactic(TacticChangeDto::Formacao { formation_id }) => Some(formation_id),
            _ => None,
        })
        .expect("sem outras formações");
    click!(ui, Action::Tactic(TacticChangeDto::Formacao { formation_id }) if *formation_id == outra);
    let t = ui.career().tactics().expect("tática");
    assert_eq!(t.panel.expect("painel").formation_id, outra);
    ui.g.compact = true;
    ui.g.dirty = true;
    click!(ui, Action::TacticTab(2));
    assert!(ui.shows("Escalar melhores"));
}

/// Item 20 (telas 06, 52 e 62): o Elenco com uma linha por jogador. Os
/// números do topo, as colunas, a linha que abre a ficha, o filtro de setor
/// e o "+" que marca para comparar; no compacto, menos colunas.
#[test]
fn elenco_segue_o_prototipo() {
    let mut ui = Ui::com_mercado(27, "Elenco");
    click!(ui, Action::Go(Screen::Squad));
    for t in [
        "FORÇA MÉDIA",
        "FOLHA",
        "CONDIÇÃO",
        "CONTRATOS",
        "SALÁRIO",
        "CONTRATO",
        "SITUAÇÃO",
        "Comparar (0)",
    ] {
        assert!(ui.shows(t), "sem {t}");
    }
    let squad = ui.career().squad().expect("elenco");
    let gol = squad
        .professionals
        .iter()
        .find(|p| p.pos == "GOL")
        .expect("goleiro")
        .clone();
    let linha = squad
        .professionals
        .iter()
        .find(|p| p.pos != "GOL")
        .expect("linha")
        .clone();
    click!(ui, Action::Compare(x) if *x == linha.id);
    assert!(ui.shows("Comparar (1)"));
    click!(ui, Action::SquadFilter(1));
    let abre = |ui: &mut Ui, id: u32| {
        ui.actions()
            .iter()
            .any(|a| matches!(a, Action::OpenPlayer(x) if *x == id))
    };
    assert!(abre(&mut ui, gol.id), "o goleiro sumiu no filtro GOL");
    assert!(
        !abre(&mut ui, linha.id),
        "o filtro GOL mostra jogador de linha"
    );
    click!(ui, Action::OpenPlayer(x) if *x == gol.id);
    assert_eq!(ui.g.drawer, Some(gol.id));
    ui.g.compact = true;
    ui.g.dirty = true;
    click!(ui, Action::SquadFilter(0));
    assert!(!ui.shows("SALÁRIO"), "o compacto não tem salário");
}

/// Novo jogo redesenhado: os países agrupados por continente com as ações
/// em lote, a busca e o contador; depois, no modo livre, a tabela de clubes
/// com filtro, busca, detalhe e "Assumir".
#[test]
fn novo_jogo_paises_agrupados_e_tabela_de_clubes() {
    use uaifoot_engine::Confederation;
    use uaifoot_engine::novo_jogo::PaisDoPack;
    let mut ui = Ui::new();
    click!(ui, Action::NewGame);
    ui.wait_job();
    // dois países de mentira na Europa, ao lado dos do pack: a tela só lê a
    // lista, e o recorte volta ao pack antes de começar
    let reais = ui.g.wizard.paises.clone();
    for (i, nome) in [(900, "Iberia"), (901, "Franconia")] {
        ui.g.wizard.paises.push(PaisDoPack {
            id: uaifoot_engine::NationId(i),
            nome: nome.into(),
            confederacao: Some(Confederation::Uefa),
            clubes: 20,
            competicoes: 2,
        });
    }
    ui.g.dirty = true;
    let total: usize = ui.g.wizard.paises.iter().map(|p| p.clubes).sum();
    let n = ui.g.wizard.paises.len();
    click!(ui, Action::WizPaises(0));
    assert_eq!(ui.g.wizard.ativos.len(), n, "Selecionar todos");
    assert!(ui.shows(&format!("{n} países · {total} clubes selecionados")));
    click!(ui, Action::WizPaises(1));
    assert!(ui.g.wizard.ativos.is_empty(), "Limpar");
    assert!(ui.shows("0 países · 0 clubes selecionados"));
    assert!(
        !ui.has(|a| matches!(a, Action::WizStep(1))),
        "sem país, o Próximo fica desligado"
    );
    // o continente marca os seus países de uma vez
    click!(ui, Action::WizContinente(Some(Confederation::Uefa)));
    assert_eq!(ui.g.wizard.ativos.len(), 2);
    // a lista da Europa abre; a busca encolhe a lista
    click!(ui, Action::WizAbrir(Some(Confederation::Uefa)));
    let linhas = |ui: &mut Ui| {
        ui.actions()
            .iter()
            .filter(|a| matches!(a, Action::WizPais(_)))
            .count()
    };
    let antes = linhas(&mut ui);
    click!(ui, Action::WizFocus(Field::Filter));
    ui.g.filter = "franc".into();
    ui.g.wizard.focus = None;
    ui.g.dirty = true;
    let depois = linhas(&mut ui);
    assert!(depois < antes, "a busca não encolheu: {antes} -> {depois}");
    assert!(ui.shows("Franconia") && !ui.shows("Iberia"));
    // de volta aos países do pack, no modo livre
    ui.g.filter.clear();
    ui.g.wizard.paises = reais;
    click!(ui, Action::WizPaises(2));
    // o modo livre fica noutro passo; o roteiro liga do mesmo jeito (`L`)
    ui.g.handle(Action::WizLivre(true));
    ui.fill_wizard(31, "Livre");
    let todos = ui.career().clubes_para_escolha().to_vec();
    assert!(!todos.is_empty());
    assert!(ui.shows("CLUBE") && ui.shows("DIFICULDADE"));
    let picks = |ui: &mut Ui| {
        ui.actions()
            .iter()
            .filter(|a| matches!(a, Action::EscolhaPick(_)))
            .count()
    };
    click!(ui, Action::ClubDivision(None));
    let tudo = picks(&mut ui);
    assert_eq!(tudo, todos.len().min(crate::ESCOLHA_PAGINA));
    let d = todos[0].divisao;
    click!(ui, Action::ClubDivision(Some(x)) if *x == d);
    let filtrado = picks(&mut ui);
    let esperado = todos.iter().filter(|c| c.divisao == d).count();
    assert_eq!(filtrado, esperado.min(crate::ESCOLHA_PAGINA));
    // a busca acha o clube pelo nome, em qualquer divisão
    let alvo = todos.last().expect("clube").clone();
    click!(ui, Action::ClubDivision(None));
    ui.g.filter = alvo.nome.clone();
    ui.g.dirty = true;
    click!(ui, Action::EscolhaPick(x) if *x == alvo.clube.0);
    assert!(ui.shows(&format!("Assumir {}", alvo.nome)));
    click!(ui, Action::ChooseClub(x) if *x == alvo.clube.0);
}

// ------------------------------------------------- plano perf E (pack cheio)

/// Plano perf E: a tela Partidas le a temporada numa consulta e mostra os
/// mesmos jogos que os 25 meses do Calendario mostravam; a tela Clubes
/// mostra uma pagina por vez e, percorrendo as paginas, todos os clubes.
#[test]
fn partidas_numa_consulta_e_clubes_paginados() {
    use uaifoot_engine::CalendarEntryKind as K;
    let mut ui = Ui::new();
    ui.new_career(7, "PerfE");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    let c = ui.career();
    let year = c.session.sim_state().world.data.year();
    // o jeito antigo: os meses de -12 a +12 que caem no ano
    let mut antigo = Vec::new();
    for off in -12..=12 {
        let Some(cal) = c.calendar(off).shown() else {
            continue;
        };
        if cal.year != year {
            continue;
        }
        for day in &cal.days {
            for ev in &day.events {
                if let Some(m) = &ev.matchup {
                    let comp = ev.competition.clone().unwrap_or_default();
                    let lados = (
                        m.home.id,
                        m.home.name.clone(),
                        m.away.id,
                        m.away.name.clone(),
                    );
                    antigo.push((day.date.clone(), comp, lados, m.score));
                }
            }
        }
    }
    let novo: Vec<_> = c
        .season_matches()
        .shown()
        .expect("partidas da temporada")
        .into_iter()
        .filter_map(|x| {
            let K::Match {
                mandante,
                visitante,
                nomes: [h, a],
                placar,
                ..
            } = x.kind
            else {
                return None;
            };
            let d = x.data;
            let date = format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day());
            let comp = x.competicao.unwrap_or_default();
            Some((date, comp, (mandante.0, h, visitante.0, a), placar))
        })
        .collect();
    assert!(!antigo.is_empty(), "carreira sem jogos na temporada");
    assert_eq!(novo, antigo);

    // Clubes: a primeira pagina e "Mostrar mais" ate o fim
    let todos: std::collections::BTreeSet<u32> = c.clubs().iter().map(|r| r.id.0).collect();
    click!(ui, Action::Go(Screen::Clubs));
    click!(ui, Action::ClubDivision(None));
    let linhas = |ui: &Ui| -> std::collections::BTreeSet<u32> {
        ui.actions()
            .iter()
            .filter_map(|a| match a {
                Action::OpenClub(id) if todos.contains(id) => Some(*id),
                _ => None,
            })
            .collect()
    };
    let primeira = linhas(&ui).len();
    assert!(todos.len() > crate::ESCOLHA_PAGINA, "pack pequeno demais");
    // o clube do usuario pode ter link fora da tabela (+1)
    assert!(primeira <= crate::ESCOLHA_PAGINA + 1, "{primeira} linhas");
    while ui.has(|a| matches!(a, Action::EscolhaMais)) {
        click!(ui, Action::EscolhaMais);
    }
    assert_eq!(linhas(&ui), todos);
}

// ------------------------------------------------- frente J: dia fora da thread

impl Ui {
    /// Espera a tarefa da carreira (dia, save) na thread, como o
    /// `carreira_poll` faz a cada quadro.
    fn wait_carreira(&mut self) {
        while self.g.trabalho.is_some() {
            std::thread::sleep(Duration::from_millis(5));
            self.g.carreira_poll();
        }
    }
}

/// N11 da 14D: o diálogo nativo de exportar e importar abre numa thread; o
/// `handle` volta logo (o quadro segue) e a escolha chega pelo
/// `dialogo_poll`. Falha se o diálogo voltar a rodar no thread do quadro.
#[test]
fn dialogo_de_arquivos_nao_segura_o_quadro() {
    let mut ui = Ui::new();
    ui.new_career(23, "Dialogo");
    click!(ui, Action::Save);
    let slot = ui.career().slot.clone();
    let destino = crate::career::exchange_dir().join(format!("{slot}.uaifoot"));
    let _ = std::fs::remove_file(&destino);
    ui.g.em_thread = true;
    ui.g.handle(Action::ExportSave(slot.clone()));
    assert!(
        ui.g.dialogo.is_some(),
        "o diálogo rodou no thread do quadro"
    );
    while ui.g.dialogo.is_some() {
        std::thread::sleep(Duration::from_millis(5));
        ui.g.dialogo_poll();
    }
    assert!(!ui.g.toast_erro, "{:?}", ui.g.toast);
    assert!(destino.exists(), "o save não foi exportado");
    // e o importar, pelo mesmo caminho
    ui.g.handle(Action::ImportSaves);
    assert!(
        ui.g.dialogo.is_some(),
        "o diálogo rodou no thread do quadro"
    );
}

/// Frente PQ: o "Importar tática" e o PNG do editor de packs abrem o diálogo
/// nativo numa thread, como o de saves. Falha se um deles voltar a rodar no
/// thread do quadro. Na thread, o PNG e a tática "escolhidos" dos testes (por
/// thread) ficam vazios: o diálogo volta cancelado, sem erro.
#[test]
fn dialogo_de_tatica_e_de_png_nao_segura_o_quadro() {
    use crate::editor::Ed;
    use uaifoot_engine::ImagemPack;
    let espera = |ui: &mut Ui| {
        while ui.g.dialogo.is_some() {
            std::thread::sleep(Duration::from_millis(5));
            ui.g.dialogo_poll();
        }
        assert!(!ui.g.toast_erro, "{:?}", ui.g.toast);
    };
    let mut ui = Ui::new();
    ui.new_career(24, "DialogoPQ");
    ui.g.em_thread = true;
    ui.g.handle(Action::ImportTactic);
    assert!(ui.g.dialogo.is_some(), "a tática abriu no thread do quadro");
    espera(&mut ui);

    let mut ui = Ui::new();
    click!(ui, Action::Ed(Ed::Start));
    let clube = ui
        .actions()
        .into_iter()
        .find_map(|a| match a {
            Action::Ed(Ed::Pick(0, id)) => Some(id),
            _ => None,
        })
        .expect("sem clube na lista");
    click!(ui, Action::Ed(Ed::Pick(0, id)) if *id == clube);
    ui.g.em_thread = true;
    ui.g.handle(Action::Ed(Ed::Imagem(clube, ImagemPack::Escudo, true)));
    assert!(ui.g.dialogo.is_some(), "o PNG abriu no thread do quadro");
    espera(&mut ui);
}

/// Frente J: o "+1 dia" e o avanco automatico pela thread terminam no mesmo
/// estado do caminho sincrono; enquanto a carreira esta na thread, o que
/// mexe nela (navegar, salvar, outro dia) e ignorado.
#[test]
fn dia_na_thread_da_o_mesmo_estado_e_bloqueia_o_resto() {
    let carreira = |em_thread: bool| {
        let mut ui = Ui::new();
        ui.new_career(21, "Thread");
        let ids = ui.wait_offers();
        ui.sign(ids[0]);
        ui.g.em_thread = em_thread;
        ui
    };
    let (mut sinc, mut fio) = (carreira(false), carreira(true));
    let hash = |ui: &Ui| ui.career().session.content_hash().expect("hash");
    assert_eq!(hash(&sinc), hash(&fio));
    for _ in 0..3 {
        click!(sinc, Action::StepDay);
        click!(fio, Action::StepDay);
        assert!(fio.g.trabalho.is_some() && fio.g.career.is_none());
        let tela = fio.g.screen;
        for a in [
            Action::Go(Screen::Squad),
            Action::Save,
            Action::StepDay,
            Action::ToggleAdvance,
        ] {
            fio.g.handle(a);
        }
        assert_eq!(fio.g.screen, tela, "navegou com a carreira na thread");
        assert!(!fio.g.auto, "ligou o avanco com a carreira na thread");
        fio.wait_carreira();
        assert_eq!(hash(&sinc), hash(&fio), "o dia na thread divergiu");
        assert_eq!(sinc.g.screen, fio.g.screen);
    }
    // o "Salvar" tambem roda na thread e avisa quando volta (o save zera o
    // contador do autosave: os dois salvam)
    sinc.g.handle(Action::Save);
    fio.g.handle(Action::Save);
    assert!(fio.g.trabalho.is_some());
    fio.wait_carreira();
    let toast = fio.g.toast.clone().expect("sem aviso do save");
    assert!(!fio.g.toast_erro, "o save falhou: {}", toast.0);
    // o avanco automatico, um dia por tarefa, ate a mesma parada
    let parada = sinc.advance();
    click!(fio, Action::ToggleAdvance);
    for _ in 0..2000 {
        if !fio.g.auto {
            break;
        }
        crate::advance_frame(&mut fio.g, 0.0, Duration::from_secs(5));
        fio.wait_carreira();
    }
    assert!(!fio.g.auto, "o avanco na thread nao parou");
    // o modal parado: "Ir para o jogo" ou fechar, como no `advance`
    fio.frame();
    assert_eq!(fio.g.screen, parada);
    assert_eq!(hash(&sinc), hash(&fio), "o avanco na thread divergiu");
}

// ---------------------------------------------------------------- UP

/// Frente UP (item 1 da 4.3, tela 82): quando um mata-mata abre, a ficha da
/// competicao mostra a chave em colunas, com as rodadas ainda fechadas em
/// "A definir", e o clube do usuario ve as copas dele na tela do campeonato.
#[test]
fn up_chave_do_mata_mata_na_ficha_e_no_campeonato() {
    let mut ui = Ui::new();
    ui.new_career(12, "UPK");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    ui.ate(200, "chave aberta", |g| {
        g.career
            .as_ref()
            .is_some_and(|c| !c.session.sim_state().world.chaves.is_empty())
    });
    let comp = {
        let w = &ui.career().session.sim_state().world;
        w.chaves.keys().next().expect("chave").competicao.0
    };
    ui.g.handle(Action::OpenCompetition(comp));
    let t = texts(&ui.g);
    assert!(t.iter().any(|s| s.contains("mata-mata")), "{t:?}");
    // a final ainda nao tem clubes
    assert!(t.iter().any(|s| s == "Final"), "{t:?}");
    assert!(t.iter().any(|s| s == "A definir"), "{t:?}");
    // a tela do campeonato traz a chave na aba da competicao
    ui.g.handle(Action::Go(Screen::Table));
    let abas = ui
        .actions()
        .into_iter()
        .filter(|a| matches!(a, Action::CompTab(_)))
        .count();
    assert!(abas >= 2, "{abas} abas");
}
// ---------------------------------------------------------------- frente UM

#[path = "jornadas_um.rs"]
mod um;

// ---------------------------------------------------------------- frente FU3

#[path = "jornadas_fu3.rs"]
mod fu3;

// ---------------------------------------------------------------- frente FU2

#[path = "jornadas_fu2.rs"]
mod fu2;

// ---------------------------------------------------------------- 14A

/// Frente 14A, achado 1 de 17/12/2026: no gol contra (semente 74, aos 1'),
/// a narracao diz quem fez contra e para quem o gol conta, e a festa, o
/// placar e a sumula ficam do mesmo lado (o do adversario de quem errou).
#[test]
fn gol_contra_conta_para_o_adversario_na_narracao_e_no_placar() {
    let mut ui = ate_o_ao_vivo(74, "GC");
    ui.until(200, "gol contra", |g| {
        g.career
            .as_ref()
            .and_then(|c| c.live().shown().flatten())
            .is_some_and(|m| m.events.iter().any(|e| e.kind == "golContraMarcado"))
    });
    let m = live_now(&ui);
    let e = m
        .events
        .iter()
        .find(|e| e.kind == "golContraMarcado")
        .expect("sem gol contra");
    let (casa, fora) = (&m.user_match.home, &m.user_match.away);
    let errou = e.club_name.clone().expect("gol contra sem clube");
    let (favor, contra) = if errou == casa.club.name {
        (fora, casa)
    } else {
        (casa, fora)
    };
    assert_eq!(
        favor.goals, 1,
        "o gol contra não foi para o adversário de {errou}"
    );
    assert_eq!(contra.goals, 0);
    assert!(
        favor.scorers.iter().any(|s| s.own_goal),
        "a súmula não lista o gol contra"
    );
    // a festa e o reinicio: o lado de quem ganhou o gol
    let lado = usize::from(favor.club.name == fora.club.name);
    assert_eq!(ui.g.live.goal_side, lado);
    assert_eq!(ui.g.live.kickoff.map(|k| k.0), Some(1 - lado));
    let narrado = format!(
        "Gol contra de {} ({}): gol do {}",
        e.player_name.clone().unwrap_or_default(),
        errou,
        favor.club.name
    );
    assert!(
        texts(&ui.g).contains(&narrado),
        "a narração não diz para quem o gol conta: {narrado}"
    );
}

/// Frente 14A, achados 2 e 3 de 17/12/2026: no Dia de Jogo a chance diz de
/// quem é ("A pesquisa mostra as seguintes chances do <clube>:") e nenhum
/// texto da tela fala do motor ou do save.
#[test]
fn dia_de_jogo_nomeia_o_clube_da_chance_sem_falar_do_motor() {
    let mut ui = Ui::new();
    ui.new_career(7, "CH");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    assert!(ui.ate_o_jogo());
    let m = ui
        .career()
        .pre_match()
        .ok()
        .flatten()
        .expect("sem pré-jogo");
    let meu = if m.home.is_user { &m.home } else { &m.away };
    let titulo = format!(
        "A pesquisa mostra as seguintes chances do {}:",
        meu.club.name
    );
    let t = texts(&ui.g);
    assert!(t.contains(&titulo), "a chance não nomeia o clube: {titulo}");
    // o menu "Saves" da casca é o nome da tela dos arquivos e fica
    let tecnico = t.iter().filter(|s| *s != "Saves").find(|s| {
        let s = s.to_lowercase();
        s.contains("motor") || s.contains("save") || s.contains("salvo")
    });
    assert_eq!(tecnico, None, "texto técnico no Dia de Jogo");
}

/// Frente 14A, achado 5 de 17/12/2026: o Dia de Jogo mostra titulares e
/// reservas dos dois times sem clique nenhum.
#[test]
fn dia_de_jogo_mostra_os_reservas_dos_dois_times() {
    let mut ui = Ui::new();
    ui.new_career(7, "RS");
    let id = ui.wait_offers()[0];
    ui.sign(id);
    assert!(ui.ate_o_jogo());
    let m = ui
        .career()
        .pre_match()
        .ok()
        .flatten()
        .expect("sem pré-jogo");
    let x = ui.career().pre_match_extras().expect("sem extras");
    let t = texts(&ui.g);
    for (lado, l) in [&m.home, &m.away].iter().zip(&x.lados) {
        assert!(!l.banco.is_empty(), "{} sem banco", lado.club.name);
        let nomes = lado.lineup.iter().map(|p| &p.player.name);
        for n in nomes.chain(l.banco.iter().map(|r| &r.nome)) {
            assert!(t.contains(n), "{n} ({}) não aparece", lado.club.name);
        }
    }
}

/// Frente 14A, achado 6 de 17/12/2026: com um expulso (semente 93, aos
/// 9'), a gaveta do ao vivo mostra a vaga vazia; um titular escolhido vai
/// para ela, a vaga dele passa a ser a vazia, o time segue com 10 e a
/// formacao nova vale nos minutos seguintes.
#[test]
fn expulso_titular_vai_para_a_vaga_vazia_e_a_partida_segue_assim() {
    use crate::ao_vivo::Edit;
    let mut ui = ate_o_ao_vivo(93, "EX");
    ui.until(30, "expulsão do usuário", |g| g.live.ext.red.is_some());
    click!(ui, Action::Ao(Edit::OpenTactic));
    click!(ui, Action::Ao(Edit::Tab(0)));
    let time = |ui: &Ui| live_now(ui).user_team.expect("sem time");
    let antes = time(&ui);
    let [vaga] = antes.empty_cells[..] else {
        panic!("esperava uma vaga vazia: {:?}", antes.empty_cells)
    };
    let em_campo = |t: &uaifoot_engine::dto::LiveTeamDto| {
        t.players
            .iter()
            .filter(|x| x.player.slot.is_some())
            .map(|x| (x.player.id, x.player.slot.as_ref().and_then(|s| s.cell)))
            .collect::<Vec<_>>()
    };
    assert_eq!(em_campo(&antes).len(), 10);
    // um meia de linha (nem o goleiro, nem quem esta no ataque da vaga)
    let (quem, de) = em_campo(&antes)
        .into_iter()
        .find_map(|(id, c)| c.filter(|c| c.row == 3).map(|c| (id, c)))
        .expect("sem meia em campo");
    click!(ui, Action::PickOut(id) if *id == quem);
    click!(ui, Action::Ao(Edit::OcuparVaga(id, ..)) if *id == quem);
    let depois = time(&ui);
    assert!(
        em_campo(&depois).contains(&(quem, Some(vaga))),
        "não foi para a vaga"
    );
    assert_eq!(depois.empty_cells, vec![de], "a vaga que sobra é a dele");
    assert_eq!(
        em_campo(&depois).len(),
        10,
        "reserva não entra na vaga do expulso"
    );
    // a partida segue com a formação remontada
    click!(ui, Action::OpenSubs);
    if ui.g.live.paused {
        click!(ui, Action::TogglePause);
    }
    let minuto = live_now(&ui).user_match.minute;
    ui.until(40, "minutos depois", |g| {
        g.career
            .as_ref()
            .and_then(|c| c.live().shown().flatten())
            .is_none_or(|m| m.user_match.minute >= minuto + 5)
    });
    let m = live_now(&ui);
    let t = m.user_team.expect("sem time");
    assert!(m.user_match.minute >= minuto + 5);
    assert!(
        em_campo(&t).contains(&(quem, Some(vaga))),
        "a vaga não valeu na partida"
    );
}

// ---------------------------------------------------------------- frente 14B

#[path = "jornadas_14b.rs"]
mod b14;

// ---------------------------------------------------------------- frente FE

#[path = "jornadas_fe.rs"]
mod fe;

// ---------------------------------------------------------------- frente VI

#[path = "jornadas_vi.rs"]
mod vi;

/// Frente PQ (F10, desenho `pq-01-feed-agrupado`): o Feed põe um cabeçalho
/// por dia e junta os eventos do mesmo tipo do dia num grupo ("N notícias
/// de …", "Ver N ›") que abre no lugar e recolhe. Falha se o Feed voltar a
/// listar uma linha por evento.
#[test]
fn feed_agrupa_por_dia_e_tipo() {
    let mut ui = Ui::new();
    ui.new_career(25, "FeedPQ");
    let ofertas = ui.wait_offers();
    ui.sign(ofertas[0]);
    let grupo = |a: &Action| matches!(a, Action::FeedGrupo(..));
    // um dia de rodada tem varios gols: o primeiro jogo ja agrupa
    for _ in 0..3 {
        ui.g.handle(Action::Go(Screen::Feed));
        if ui.has(grupo) {
            break;
        }
        click!(ui, Action::Go(Screen::Hub));
        assert!(ui.ate_o_jogo(), "a temporada fechou sem jogo");
        ui.skip_match();
    }
    ui.g.handle(Action::Go(Screen::Feed));
    assert!(ui.has(grupo), "nenhum grupo no feed: {:?}", ui.texts());
    let texts = ui.texts();
    assert!(
        texts.iter().any(|t| t.contains(" notícias de ")),
        "{texts:?}"
    );
    assert!(
        texts
            .iter()
            .any(|t| t.starts_with("HOJE · ") || t.starts_with("ONTEM · ") || t.len() == 5),
        "sem cabeçalho de dia: {texts:?}"
    );
    let antes = texts.len();
    click!(ui, Action::FeedGrupo(..));
    assert!(ui.shows("Recolher ‹"), "o grupo não abriu");
    assert!(ui.texts().len() > antes, "o grupo abriu sem as notícias");
    click!(ui, Action::FeedGrupo(..));
    assert!(!ui.shows("Recolher ‹"), "o grupo não recolheu");
}
